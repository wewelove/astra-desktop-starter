//! Plugin-side SDK for the v1 newline-delimited JSON IPC protocol.
//!
//! A plugin implements [`PluginHandler`] and calls [`serve`] to read requests
//! from stdin and write responses to stdout. All input is untrusted: malformed
//! lines never panic and produce an error response instead.

use std::io::{BufRead, Write};

use app_plugin_protocol::{
    Command, HostRequest, MAX_LINE_BYTES, PROTOCOL_VERSION, PluginResponse, ProtocolError, decode,
    encode, validate_request,
};

/// Errors produced while serving the plugin protocol.
#[derive(Debug, thiserror::Error)]
pub enum SdkError {
    /// The transport (stdin/stdout) failed.
    #[error("plugin IPC IO failed: {0}")]
    Io(#[from] std::io::Error),
    /// Encoding a response failed.
    #[error("IPC protocol error: {0}")]
    Protocol(#[from] ProtocolError),
}

/// Handles a validated command from the host.
///
/// Implementations must not perform actions outside their granted
/// capabilities; the host communicates grants in each request.
pub trait PluginHandler {
    /// Handles one command, returning `Ok(())` or an error message that is
    /// serialised back to the host as `PluginResponse::result`.
    fn handle(&mut self, command: &Command) -> Result<(), String>;
}

/// Reads host requests from `reader` and writes responses to `writer` until
/// EOF.
///
/// `expected_id` is stamped on every response so a malformed or spoofed
/// request cannot make the plugin answer as another plugin. The request's own
/// grant list is the host's authority: it is validated for version and a
/// non-empty plugin id but not re-approved here (that is the host's job).
pub fn serve<R: BufRead, W: Write>(
    reader: &mut R,
    writer: &mut W,
    expected_id: &str,
    handler: &mut impl PluginHandler,
) -> Result<(), SdkError> {
    loop {
        let mut line = String::new();
        let read = reader.read_line(&mut line)?;
        if read == 0 {
            return Ok(());
        }
        if line.len() > MAX_LINE_BYTES {
            write_error(writer, expected_id, 0, "IPC line too large")?;
            continue;
        }

        let request = match decode::<HostRequest>(&line) {
            Ok(request) => request,
            Err(error) => {
                write_error(writer, expected_id, 0, &error.to_string())?;
                continue;
            }
        };
        let nonce = nonce_from(&request.command);
        // The host is the grant authority: validating against its own list
        // checks version/id while accepting exactly what the host sent.
        if let Err(error) = validate_request(&request, &request.granted) {
            write_error(writer, expected_id, nonce, &error.to_string())?;
            continue;
        }
        if request.plugin_id != expected_id {
            write_error(writer, expected_id, nonce, "plugin id mismatch")?;
            continue;
        }

        let result = handler.handle(&request.command);
        let response = PluginResponse {
            protocol: PROTOCOL_VERSION,
            plugin_id: expected_id.to_owned(),
            nonce,
            result,
        };
        let encoded = encode(&response)?;
        writer.write_all(encoded.as_bytes())?;
        writer.flush()?;
    }
}

fn nonce_from(command: &Command) -> u64 {
    match command {
        Command::Ping { nonce } => *nonce,
    }
}

fn write_error<W: Write>(
    writer: &mut W,
    plugin_id: &str,
    nonce: u64,
    message: &str,
) -> Result<(), SdkError> {
    let response = PluginResponse {
        protocol: PROTOCOL_VERSION,
        plugin_id: plugin_id.to_owned(),
        nonce,
        result: Err(message.to_owned()),
    };
    let encoded = encode(&response)?;
    writer.write_all(encoded.as_bytes())?;
    writer.flush()?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use app_plugin_protocol::encode;
    use std::io::Cursor;

    struct OkHandler;

    impl PluginHandler for OkHandler {
        fn handle(&mut self, _command: &Command) -> Result<(), String> {
            Ok(())
        }
    }

    fn request(protocol: u32, nonce: u64) -> HostRequest {
        HostRequest {
            protocol,
            plugin_id: "org.example.demo".to_owned(),
            granted: vec![],
            command: Command::Ping { nonce },
        }
    }

    fn run_line(line: &str) -> PluginResponse {
        let mut reader = Cursor::new(line.as_bytes().to_vec());
        let mut writer = Vec::new();
        let mut handler = OkHandler;
        serve(&mut reader, &mut writer, "org.example.demo", &mut handler).expect("serve failed");
        let out = String::from_utf8(writer).expect("output not utf8");
        decode(&out).expect("response not decodable")
    }

    #[test]
    fn valid_ping_gets_ok_response_with_matching_nonce() {
        let line = encode(&request(PROTOCOL_VERSION, 42)).expect("encode failed");
        let response = run_line(&line);
        assert_eq!(response.protocol, PROTOCOL_VERSION);
        assert_eq!(response.plugin_id, "org.example.demo");
        assert_eq!(response.nonce, 42);
        assert_eq!(response.result, Ok(()));
    }

    #[test]
    fn wrong_protocol_version_gets_error_response() {
        let line = encode(&request(PROTOCOL_VERSION + 1, 7)).expect("encode failed");
        let response = run_line(&line);
        assert!(response.result.is_err());
    }

    #[test]
    fn oversized_line_is_rejected_without_panicking() {
        let line = format!("{{\"padding\":\"{}\"}}", "x".repeat(MAX_LINE_BYTES));
        let response = run_line(&line);
        assert!(response.result.is_err());
        assert_eq!(response.plugin_id, "org.example.demo");
        assert_eq!(response.nonce, 0);
    }
}
