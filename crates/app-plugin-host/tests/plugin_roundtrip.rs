//! End-to-end test: spawn a real v1 plugin binary and exchange a ping over
//! actual stdio pipes through `PluginHost`.

use std::path::Path;
use std::sync::Arc;

use app_plugin_api::{Capability, PluginManifest};
use app_plugin_host::{AuditEvent, MemoryAuditSink, PluginHost};

fn manifest() -> PluginManifest {
    PluginManifest {
        id: "org.astra.ping".to_owned(),
        name: "Astra Ping Plugin".to_owned(),
        version: "1.0.0".to_owned(),
        requested_capabilities: vec![Capability::ReadWorkspace],
    }
}

#[test]
fn ping_round_trip_records_audit_events() {
    let sink = Arc::new(MemoryAuditSink::default());
    let dyn_sink: Arc<dyn app_plugin_host::AuditSink> = sink.clone();
    let host = PluginHost::with_sink(vec![], dyn_sink);

    let executable = Path::new(env!("CARGO_BIN_EXE_astra-ping-plugin"));
    let mut process = host
        .launch(&manifest(), executable)
        .expect("launch real ping plugin");
    assert_eq!(process.granted(), &[] as &[Capability]);

    process.ping(42).expect("plugin answered ping");
    process.shutdown().expect("shutdown plugin");
    drop(process);

    let events = sink.events();
    assert!(events.iter().any(|event| matches!(
        event,
        AuditEvent::GrantPlan { plugin_id, granted }
            if plugin_id == "org.astra.ping" && granted.is_empty()
    )));
    assert!(events.iter().any(|event| matches!(
        event,
        AuditEvent::Launch { plugin_id, .. } if plugin_id == "org.astra.ping"
    )));
    assert!(events.iter().any(|event| matches!(
        event,
        AuditEvent::Shutdown { plugin_id } if plugin_id == "org.astra.ping"
    )));
    assert!(
        !events
            .iter()
            .any(|event| matches!(event, AuditEvent::InvalidResponse { .. }))
    );
}
