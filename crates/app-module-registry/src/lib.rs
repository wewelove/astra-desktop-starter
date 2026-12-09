//! Framework-agnostic registry of built-in functions and their capabilities.
//!
//! This crate describes which approved host functions a plugin may call. It
//! contains no Rune or other UI/scripting dependency and performs no IO.

use app_plugin_api::Capability;

/// Errors raised while building or querying the registry.
#[derive(Debug, thiserror::Error)]
pub enum RegistryError {
    #[error("built-in function already registered: {0}")]
    DuplicateName(String),
    #[error("unknown built-in function: {0}")]
    UnknownName(String),
}

/// A built-in function descriptor: a stable name and the capability required
/// to call it. `None` means a pure helper available to every plugin.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BuiltinFunction {
    pub name: &'static str,
    pub capability: Option<Capability>,
}

impl BuiltinFunction {
    /// Returns true when `granted` contains the capability this function needs.
    pub fn is_available_to(&self, granted: &[Capability]) -> bool {
        match &self.capability {
            None => true,
            Some(required) => granted.contains(required),
        }
    }
}

/// A default-deny registry of approved built-in functions.
#[derive(Debug, Clone)]
pub struct BuiltinRegistry {
    functions: Vec<BuiltinFunction>,
}

impl Default for BuiltinRegistry {
    fn default() -> Self {
        Self::new()
    }
}

impl BuiltinRegistry {
    /// Creates a registry preloaded with the built-in descriptors.
    pub fn new() -> Self {
        Self {
            functions: vec![
                BuiltinFunction {
                    name: "add",
                    capability: None,
                },
                BuiltinFunction {
                    name: "notify",
                    capability: Some(Capability::Notifications),
                },
                BuiltinFunction {
                    name: "read_workspace",
                    capability: Some(Capability::ReadWorkspace),
                },
                BuiltinFunction {
                    name: "network_fetch",
                    capability: Some(Capability::Network),
                },
            ],
        }
    }

    /// Registers an additional descriptor; duplicate names are rejected.
    pub fn register(&mut self, function: BuiltinFunction) -> Result<(), RegistryError> {
        if self.functions.iter().any(|f| f.name == function.name) {
            return Err(RegistryError::DuplicateName(function.name.to_owned()));
        }
        self.functions.push(function);
        Ok(())
    }

    /// Returns the descriptors available to the given granted capabilities.
    pub fn granted(&self, granted: &[Capability]) -> Vec<BuiltinFunction> {
        self.functions
            .iter()
            .filter(|function| function.is_available_to(granted))
            .cloned()
            .collect()
    }

    /// Looks up a descriptor by its stable name.
    pub fn lookup(&self, name: &str) -> Result<BuiltinFunction, RegistryError> {
        self.functions
            .iter()
            .find(|function| function.name == name)
            .cloned()
            .ok_or_else(|| RegistryError::UnknownName(name.to_owned()))
    }

    /// Returns all descriptors in registration order.
    pub fn names(&self) -> Vec<&'static str> {
        self.functions
            .iter()
            .map(|function| function.name)
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_grants_expose_only_pure_helpers() {
        let registry = BuiltinRegistry::new();
        let granted = registry.granted(&[]);
        assert_eq!(granted.len(), 1);
        assert_eq!(granted[0].name, "add");
    }

    #[test]
    fn granted_capability_exposes_matching_function_only() {
        let registry = BuiltinRegistry::new();
        let granted = registry.granted(&[Capability::Notifications]);
        let names: Vec<_> = granted.iter().map(|f| f.name).collect();
        assert!(names.contains(&"add"));
        assert!(names.contains(&"notify"));
        assert!(!names.contains(&"network_fetch"));
    }

    #[test]
    fn duplicate_registration_is_rejected() {
        let mut registry = BuiltinRegistry::new();
        assert!(matches!(
            registry.register(BuiltinFunction {
                name: "add",
                capability: None,
            }),
            Err(RegistryError::DuplicateName(_))
        ));
    }

    #[test]
    fn unknown_name_lookup_is_an_error() {
        let registry = BuiltinRegistry::new();
        assert!(matches!(
            registry.lookup("missing"),
            Err(RegistryError::UnknownName(_))
        ));
    }
}
