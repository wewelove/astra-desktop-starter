//! Rune Language runtime, disabled by default.
//!
//! This crate is separate from the Rune UI backend. Scripts are untrusted
//! input: only approved host functions are available and budgets are
//! best-effort limits, not a security sandbox.

/// Failures raised by script compilation and execution.
#[derive(Debug, thiserror::Error)]
pub enum ScriptError {
    #[error("script runtime is disabled; enable the script-runtime feature")]
    Disabled,
    #[error("script compilation failed: {0}")]
    Compile(String),
    #[error("script execution failed: {0}")]
    Runtime(String),
    #[error("script exceeded its resource limit: {0}")]
    Limit(String),
}

/// An embedded Rune Language runtime with a bounded instruction budget.
pub struct ScriptRuntime {
    #[allow(dead_code)]
    budget: u64,
}

impl ScriptRuntime {
    /// Creates a runtime with the given instruction budget.
    ///
    /// Returns [`ScriptError::Disabled`] unless the `script-runtime` feature
    /// is enabled.
    pub fn new(budget: u64) -> Result<Self, ScriptError> {
        let _ = budget;
        Err(ScriptError::Disabled)
    }

    /// Runs a trusted script that calls the approved `add` function.
    pub fn run(&self, source: &str, a: i64, b: i64) -> Result<i64, ScriptError> {
        let _ = (source, a, b);
        Err(ScriptError::Disabled)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn runtime_is_disabled_when_feature_is_off() {
        assert!(matches!(
            ScriptRuntime::new(1000),
            Err(ScriptError::Disabled)
        ));
    }
}
