//! Out-of-process plugin host with a versioned IPC protocol.
//!
//! Plugin code is never executed in the main process. The caller supplies the
//! executable path; plugin manifests cannot choose which binary runs.

mod audit;
mod host;

pub use app_plugin_protocol::{
    Command, HostRequest, MAX_LINE_BYTES, PROTOCOL_VERSION, PluginResponse, ProtocolError, decode,
    encode, validate_request,
};
pub use audit::{AuditEvent, AuditSink, MemoryAuditSink, TracingAuditSink};
pub use host::{HostError, PluginHost, PluginProcess, validate_response};
