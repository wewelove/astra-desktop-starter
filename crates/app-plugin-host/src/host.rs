//! Out-of-process plugin lifecycle and request/response exchange.
//!
//! The executable path is supplied by the caller and never taken from plugin
//! data. Plugin code is never loaded into this process.

use std::io::{BufRead, BufReader, Write};
use std::path::Path;
use std::process::{Child, ChildStdin, ChildStdout, Command, Stdio};
use std::sync::Arc;

use app_plugin_api::{Capability, ManifestError, PluginManifest};

use crate::{
    AuditEvent, AuditSink, Command as IpcCommand, HostRequest, PROTOCOL_VERSION, PluginResponse,
    ProtocolError, TracingAuditSink, decode, encode, validate_request,
};

/// Errors in plugin host setup or IPC exchange.
#[derive(Debug, thiserror::Error)]
pub enum HostError {
    #[error("invalid plugin manifest: {0}")]
    Manifest(#[from] ManifestError),
    #[error("IPC protocol error: {0}")]
    Protocol(#[from] ProtocolError),
    #[error("plugin process IO failed: {0}")]
    Io(#[from] std::io::Error),
    #[error("plugin response did not match the request")]
    InvalidResponse,
}

/// Validates that a response matches the request that produced it.
pub fn validate_response(
    response: &PluginResponse,
    plugin_id: &str,
    nonce: u64,
) -> Result<(), HostError> {
    if response.protocol != PROTOCOL_VERSION
        || response.plugin_id != plugin_id
        || response.nonce != nonce
    {
        return Err(HostError::InvalidResponse);
    }
    Ok(())
}

/// Host that manages out-of-process plugins under a fixed approval policy.
#[derive(Debug, Clone)]
pub struct PluginHost {
    approved: Vec<Capability>,
    sink: Arc<dyn AuditSink>,
}

impl PluginHost {
    /// Creates a host that may grant only the listed capabilities and audits
    /// through the default [`TracingAuditSink`].
    pub fn new(approved: Vec<Capability>) -> Self {
        Self::with_sink(approved, Arc::new(TracingAuditSink))
    }

    /// Creates a host with a custom audit sink.
    pub fn with_sink(approved: Vec<Capability>, sink: Arc<dyn AuditSink>) -> Self {
        Self { approved, sink }
    }

    /// Returns the capabilities a manifest would be granted: default deny,
    /// only capabilities present in the approved set are kept.
    pub fn plan_grants(&self, manifest: &PluginManifest) -> Vec<Capability> {
        manifest.granted_subset(&self.approved)
    }

    /// Launches a plugin process from the caller-supplied executable path.
    ///
    /// The manifest is validated first. The executable path is never taken
    /// from plugin-controlled data.
    pub fn launch(
        &self,
        manifest: &PluginManifest,
        executable: &Path,
    ) -> Result<PluginProcess, HostError> {
        manifest.validate()?;
        let granted = self.plan_grants(manifest);
        self.sink.record(&AuditEvent::GrantPlan {
            plugin_id: manifest.id.clone(),
            granted: granted.clone(),
        });
        let mut child = Command::new(executable)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .map_err(|error| {
                self.sink.record(&AuditEvent::LaunchFailed {
                    plugin_id: manifest.id.clone(),
                    reason: error.to_string(),
                });
                HostError::Io(error)
            })?;
        let stdin = child.stdin.take().ok_or(HostError::InvalidResponse)?;
        let stdout = child.stdout.take().ok_or(HostError::InvalidResponse)?;
        self.sink.record(&AuditEvent::Launch {
            plugin_id: manifest.id.clone(),
            executable: executable.to_string_lossy().into_owned(),
        });
        Ok(PluginProcess {
            child,
            stdin,
            stdout: BufReader::new(stdout),
            plugin_id: manifest.id.clone(),
            granted,
            sink: Arc::clone(&self.sink),
            shutdown_complete: false,
        })
    }
}

/// A running plugin process. Dropping it kills and reaps the child.
#[derive(Debug)]
pub struct PluginProcess {
    child: Child,
    stdin: ChildStdin,
    stdout: BufReader<ChildStdout>,
    plugin_id: String,
    granted: Vec<Capability>,
    sink: Arc<dyn AuditSink>,
    shutdown_complete: bool,
}

impl PluginProcess {
    /// Returns the capabilities granted to this plugin.
    pub fn granted(&self) -> &[Capability] {
        &self.granted
    }

    /// Sends a ping request and validates the single response line.
    pub fn ping(&mut self, nonce: u64) -> Result<(), HostError> {
        let request = HostRequest {
            protocol: PROTOCOL_VERSION,
            plugin_id: self.plugin_id.clone(),
            granted: self.granted.clone(),
            command: IpcCommand::Ping { nonce },
        };
        validate_request(&request, &self.granted)?;
        self.stdin.write_all(encode(&request)?.as_bytes())?;
        self.stdin.flush()?;

        let mut line = String::new();
        self.stdout.read_line(&mut line)?;
        let response: PluginResponse = decode(&line)?;
        if let Err(error) = validate_response(&response, &self.plugin_id, nonce) {
            record_invalid_response(&*self.sink, &self.plugin_id, nonce);
            return Err(error);
        }
        response
            .result
            .map_err(|message| HostError::Protocol(ProtocolError::InvalidJson(message)))
    }

    /// Kills and reaps the plugin process. Idempotent: a second call does not
    /// emit a second audit event.
    pub fn shutdown(&mut self) -> Result<(), HostError> {
        if !mark_shutdown(&mut self.shutdown_complete) {
            return Ok(());
        }
        let _ = self.child.kill();
        self.child.wait()?;
        self.sink.record(&AuditEvent::Shutdown {
            plugin_id: self.plugin_id.clone(),
        });
        Ok(())
    }
}

fn record_invalid_response(sink: &dyn AuditSink, plugin_id: &str, nonce: u64) {
    sink.record(&AuditEvent::InvalidResponse {
        plugin_id: plugin_id.to_owned(),
        nonce,
    });
}

/// Returns `true` only for the first call, so shutdown is recorded once.
fn mark_shutdown(shutdown_complete: &mut bool) -> bool {
    if *shutdown_complete {
        return false;
    }
    *shutdown_complete = true;
    true
}

impl Drop for PluginProcess {
    fn drop(&mut self) {
        let _ = self.shutdown();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::MemoryAuditSink;
    use std::path::Path;

    fn manifest() -> PluginManifest {
        PluginManifest {
            id: "org.example.demo".to_owned(),
            name: "Demo".to_owned(),
            version: "1.0.0".to_owned(),
            requested_capabilities: vec![Capability::ReadWorkspace, Capability::Network],
        }
    }

    #[test]
    fn grants_are_default_deny() {
        let host = PluginHost::new(vec![Capability::ReadWorkspace]);
        let grants = host.plan_grants(&manifest());
        assert_eq!(grants, vec![Capability::ReadWorkspace]);
    }

    #[test]
    fn no_approved_capabilities_grant_nothing() {
        let host = PluginHost::new(vec![]);
        assert!(host.plan_grants(&manifest()).is_empty());
    }

    #[test]
    fn launch_with_missing_executable_is_a_typed_io_error() {
        let host = PluginHost::new(vec![Capability::ReadWorkspace]);
        assert!(matches!(
            host.launch(&manifest(), Path::new("/nonexistent/astra-plugin")),
            Err(HostError::Io(_))
        ));
    }

    #[test]
    fn response_with_wrong_nonce_or_plugin_id_is_rejected() {
        let response = PluginResponse {
            protocol: PROTOCOL_VERSION,
            plugin_id: "org.example.demo".to_owned(),
            nonce: 7,
            result: Ok(()),
        };
        assert!(matches!(
            validate_response(&response, "org.example.demo", 8),
            Err(HostError::InvalidResponse)
        ));
        assert!(matches!(
            validate_response(&response, "other.plugin", 7),
            Err(HostError::InvalidResponse)
        ));
        assert!(validate_response(&response, "org.example.demo", 7).is_ok());
    }

    #[test]
    fn launch_failure_is_audited() {
        let sink = Arc::new(MemoryAuditSink::default());
        let dyn_sink: Arc<dyn AuditSink> = sink.clone();
        let host = PluginHost::with_sink(vec![Capability::ReadWorkspace], dyn_sink);
        assert!(
            host.launch(&manifest(), Path::new("/nonexistent/astra-plugin"))
                .is_err()
        );
        let events = sink.events();
        assert!(events.iter().any(|event| matches!(
            event,
            AuditEvent::LaunchFailed { plugin_id, reason }
                if plugin_id == "org.example.demo" && !reason.is_empty()
        )));
    }

    #[test]
    fn invalid_response_is_audited_with_nonce() {
        let sink = MemoryAuditSink::default();
        record_invalid_response(&sink, "org.example.demo", 99);
        assert!(sink.events().iter().any(|event| matches!(
            event,
            AuditEvent::InvalidResponse { plugin_id, nonce }
                if plugin_id == "org.example.demo" && *nonce == 99
        )));
    }

    #[test]
    fn shutdown_is_recorded_once() {
        let mut complete = false;
        assert!(mark_shutdown(&mut complete));
        assert!(!mark_shutdown(&mut complete));
    }
}
