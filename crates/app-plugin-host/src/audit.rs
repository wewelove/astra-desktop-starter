//! Structured audit events for plugin security decisions and lifecycle changes.
//!
//! The host records events through an [`AuditSink`]. The default sink writes
//! structured `tracing` events; tests can install a [`MemoryAuditSink`] to
//! assert what was recorded.

use app_plugin_api::Capability;

/// A security-relevant plugin event emitted by the host.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AuditEvent {
    /// The capabilities a plugin would be granted (default deny applied).
    GrantPlan {
        plugin_id: String,
        granted: Vec<Capability>,
    },
    /// A plugin process was launched successfully.
    Launch {
        plugin_id: String,
        executable: String,
    },
    /// Launching a plugin process failed.
    LaunchFailed { plugin_id: String, reason: String },
    /// A plugin response failed validation or reported an error.
    InvalidResponse { plugin_id: String, nonce: u64 },
    /// A plugin process was shut down (its grants were revoked).
    Shutdown { plugin_id: String },
}

/// Sink that receives audit events.
///
/// Implementations must be safe to share across threads because a
/// [`PluginHost`](crate::PluginHost) may launch several plugins.
pub trait AuditSink: Send + Sync + std::fmt::Debug {
    /// Records one audit event.
    fn record(&self, event: &AuditEvent);
}

/// Default [`AuditSink`] that writes structured `tracing` events.
#[derive(Debug, Default, Clone, Copy)]
pub struct TracingAuditSink;

impl AuditSink for TracingAuditSink {
    fn record(&self, event: &AuditEvent) {
        match event {
            AuditEvent::GrantPlan { plugin_id, granted } => {
                tracing::info!(plugin_id = %plugin_id, granted = ?granted, "plugin grant plan");
            }
            AuditEvent::Launch {
                plugin_id,
                executable,
            } => {
                tracing::info!(plugin_id = %plugin_id, executable = %executable, "plugin launched");
            }
            AuditEvent::LaunchFailed { plugin_id, reason } => {
                tracing::warn!(plugin_id = %plugin_id, reason = %reason, "plugin launch failed");
            }
            AuditEvent::InvalidResponse { plugin_id, nonce } => {
                tracing::warn!(plugin_id = %plugin_id, nonce = nonce, "invalid plugin response");
            }
            AuditEvent::Shutdown { plugin_id } => {
                tracing::info!(plugin_id = %plugin_id, "plugin shut down");
            }
        }
    }
}

/// In-memory [`AuditSink`] for assertions in tests.
///
/// It is public so downstream integration tests can assert on host behaviour,
/// but it has no production use.
#[derive(Debug, Default, Clone)]
pub struct MemoryAuditSink {
    events: std::sync::Arc<std::sync::Mutex<Vec<AuditEvent>>>,
}

impl MemoryAuditSink {
    /// Returns a snapshot of the events recorded so far.
    pub fn events(&self) -> Vec<AuditEvent> {
        // A poisoned lock still holds the recorded events; recovering them is
        // safe because the events are owned values and no invariant depends on
        // the lock being unpoisoned.
        let guard = self
            .events
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        guard.clone()
    }
}

impl AuditSink for MemoryAuditSink {
    fn record(&self, event: &AuditEvent) {
        let mut guard = self
            .events
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        guard.push(event.clone());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn memory_sink_records_events() {
        let sink = MemoryAuditSink::default();
        sink.record(&AuditEvent::GrantPlan {
            plugin_id: "org.example.demo".to_owned(),
            granted: vec![Capability::ReadWorkspace],
        });
        let events = sink.events();
        assert_eq!(events.len(), 1);
        assert!(matches!(
            &events[0],
            AuditEvent::GrantPlan { plugin_id, granted }
                if plugin_id == "org.example.demo" && granted == &vec![Capability::ReadWorkspace]
        ));
    }

    #[test]
    fn tracing_sink_accepts_an_event() {
        let sink = TracingAuditSink;
        sink.record(&AuditEvent::Shutdown {
            plugin_id: "org.example.demo".to_owned(),
        });
    }
}
