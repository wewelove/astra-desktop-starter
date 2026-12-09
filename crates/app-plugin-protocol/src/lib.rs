//! Versioned, untrusted-input-hardened IPC wire protocol for plugin processes.
//!
//! This crate is the single source of truth for the v1 JSON-line protocol. It
//! is dependency-free (no I/O) so both `app-plugin-host` and `app-plugin-sdk`
//! can share the exact same types.
//!
//! Every line received from a plugin is untrusted. Decode checks the byte
//! length before parsing JSON, and validation rejects unknown protocol versions,
//! empty plugin ids and capabilities that were not approved by the host.

use app_plugin_api::Capability;
use serde::{Deserialize, Serialize};

/// Current IPC protocol version. Both sides must agree on it.
pub const PROTOCOL_VERSION: u32 = 1;

/// Maximum bytes allowed in one IPC line, including the newline.
pub const MAX_LINE_BYTES: usize = 64 * 1024;

/// Errors in encoding, decoding or validating an IPC message.
#[derive(Debug, thiserror::Error)]
pub enum ProtocolError {
    #[error("unsupported IPC protocol version: {0}")]
    InvalidVersion(u32),
    #[error("plugin id must be non-empty")]
    InvalidPluginId,
    #[error("IPC line exceeds {MAX_LINE_BYTES} bytes")]
    TooLarge,
    #[error("invalid IPC JSON: {0}")]
    InvalidJson(String),
    #[error("capability was not approved by the host: {0:?}")]
    UnapprovedCapability(Capability),
}

/// A command sent from the host to a plugin process.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Command {
    Ping { nonce: u64 },
}

/// A request sent from the host to a plugin process.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HostRequest {
    pub protocol: u32,
    pub plugin_id: String,
    pub granted: Vec<Capability>,
    pub command: Command,
}

/// A response sent from a plugin process to the host.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PluginResponse {
    pub protocol: u32,
    pub plugin_id: String,
    pub nonce: u64,
    /// `Ok` is represented as `null`, errors as a string, so the wire format
    /// stays simple and serde-friendly.
    pub result: Result<(), String>,
}

/// Encodes a value as a single newline-terminated JSON line.
pub fn encode<T: Serialize>(value: &T) -> Result<String, ProtocolError> {
    let mut line = serde_json::to_string(value)
        .map_err(|error| ProtocolError::InvalidJson(error.to_string()))?;
    line.push('\n');
    Ok(line)
}

/// Decodes a single IPC line, rejecting oversized input before parsing.
pub fn decode<T: serde::de::DeserializeOwned>(line: &str) -> Result<T, ProtocolError> {
    if line.len() > MAX_LINE_BYTES {
        return Err(ProtocolError::TooLarge);
    }
    serde_json::from_str(line.trim_end())
        .map_err(|error| ProtocolError::InvalidJson(error.to_string()))
}

/// Validates a request against the host's approved capabilities.
pub fn validate_request(
    request: &HostRequest,
    approved: &[Capability],
) -> Result<(), ProtocolError> {
    if request.protocol != PROTOCOL_VERSION {
        return Err(ProtocolError::InvalidVersion(request.protocol));
    }
    if request.plugin_id.trim().is_empty() {
        return Err(ProtocolError::InvalidPluginId);
    }
    for capability in &request.granted {
        if !approved.contains(capability) {
            return Err(ProtocolError::UnapprovedCapability(capability.clone()));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn request() -> HostRequest {
        HostRequest {
            protocol: PROTOCOL_VERSION,
            plugin_id: "org.example.demo".to_owned(),
            granted: vec![Capability::ReadWorkspace],
            command: Command::Ping { nonce: 42 },
        }
    }

    #[test]
    fn request_round_trips_through_json() {
        let line = encode(&request()).unwrap();
        let decoded: HostRequest = decode(&line).unwrap();
        assert_eq!(decoded.plugin_id, "org.example.demo");
        assert_eq!(decoded.granted, vec![Capability::ReadWorkspace]);
    }

    #[test]
    fn wrong_protocol_version_is_rejected() {
        let mut request = request();
        request.protocol = PROTOCOL_VERSION + 1;
        assert!(matches!(
            validate_request(&request, &[Capability::ReadWorkspace]),
            Err(ProtocolError::InvalidVersion(_))
        ));
    }

    #[test]
    fn empty_plugin_id_is_rejected() {
        let mut request = request();
        request.plugin_id.clear();
        assert!(matches!(
            validate_request(&request, &[Capability::ReadWorkspace]),
            Err(ProtocolError::InvalidPluginId)
        ));
    }

    #[test]
    fn oversized_line_is_rejected_before_parsing() {
        let line = format!("{{\"padding\":\"{}\"}}", "x".repeat(MAX_LINE_BYTES));
        assert!(matches!(
            decode::<HostRequest>(&line),
            Err(ProtocolError::TooLarge)
        ));
    }

    #[test]
    fn unapproved_capability_is_rejected() {
        let request = request();
        assert!(matches!(
            validate_request(&request, &[Capability::Network]),
            Err(ProtocolError::UnapprovedCapability(_))
        ));
    }
}
