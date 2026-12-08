use serde::{Deserialize, Serialize};
use thiserror::Error;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PluginManifest {
    pub id: String,
    pub name: String,
    pub version: String,
    #[serde(default)]
    pub requested_capabilities: Vec<Capability>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "snake_case")]
pub enum Capability {
    ReadWorkspace,
    WriteWorkspace,
    Network,
    Notifications,
    SystemTray,
}

#[derive(Debug, Clone)]
pub struct PluginIdentity {
    pub instance_id: Uuid,
    pub plugin_id: String,
}

#[derive(Debug, Error)]
pub enum ManifestError {
    #[error(
        "plugin id must be non-empty and contain only lowercase ASCII, digits, dot, dash or underscore"
    )]
    InvalidId,
    #[error("plugin name and version must be non-empty")]
    MissingMetadata,
}

impl PluginManifest {
    pub fn validate(&self) -> Result<(), ManifestError> {
        let id_ok = !self.id.is_empty()
            && self.id.bytes().all(|b| {
                b.is_ascii_lowercase() || b.is_ascii_digit() || matches!(b, b'.' | b'-' | b'_')
            });
        if !id_ok {
            return Err(ManifestError::InvalidId);
        }
        if self.name.trim().is_empty() || self.version.trim().is_empty() {
            return Err(ManifestError::MissingMetadata);
        }
        Ok(())
    }

    pub fn granted_subset(&self, approved: &[Capability]) -> Vec<Capability> {
        self.requested_capabilities
            .iter()
            .filter(|cap| approved.contains(cap))
            .cloned()
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn capabilities_are_default_deny() {
        let manifest = PluginManifest {
            id: "org.example.demo".into(),
            name: "Demo".into(),
            version: "1.0.0".into(),
            requested_capabilities: vec![Capability::Network, Capability::ReadWorkspace],
        };
        assert_eq!(
            manifest.granted_subset(&[Capability::ReadWorkspace]),
            vec![Capability::ReadWorkspace]
        );
    }
}
