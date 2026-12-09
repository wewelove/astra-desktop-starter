//! Out-of-process plugin lifecycle and request/response exchange.
//!
//! The executable path is supplied by the caller and never taken from plugin
//! data. Plugin code is never loaded into this process.

use std::io::{BufRead, BufReader, Write};
use std::path::Path;
use std::process::{Child, ChildStdin, ChildStdout, Command, Stdio};

use app_plugin_api::{Capability, ManifestError, PluginManifest};

use crate::ProtocolError;
use crate::protocol::{
    Command as IpcCommand, HostRequest, PROTOCOL_VERSION, PluginResponse, decode, encode,
    validate_request,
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
}

impl PluginHost {
    /// Creates a host that may grant only the listed capabilities.
    pub fn new(approved: Vec<Capability>) -> Self {
        Self { approved }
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
        let mut child = Command::new(executable)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()?;
        let stdin = child.stdin.take().ok_or(HostError::InvalidResponse)?;
        let stdout = child.stdout.take().ok_or(HostError::InvalidResponse)?;
        Ok(PluginProcess {
            child,
            stdin,
            stdout: BufReader::new(stdout),
            plugin_id: manifest.id.clone(),
            granted,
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
        validate_response(&response, &self.plugin_id, nonce)?;
        response
            .result
            .map_err(|message| HostError::Protocol(ProtocolError::InvalidJson(message)))
    }

    /// Kills and reaps the plugin process.
    pub fn shutdown(&mut self) -> Result<(), HostError> {
        let _ = self.child.kill();
        self.child.wait()?;
        Ok(())
    }
}

impl Drop for PluginProcess {
    fn drop(&mut self) {
        let _ = self.shutdown();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
}
