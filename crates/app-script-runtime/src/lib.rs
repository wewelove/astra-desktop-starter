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
    #[cfg(feature = "script-runtime")]
    context: rune_lang::Context,
    #[cfg(feature = "script-runtime")]
    runtime: std::sync::Arc<rune_lang::runtime::RuntimeContext>,
    #[cfg(feature = "script-runtime")]
    budget: usize,
    #[cfg(not(feature = "script-runtime"))]
    #[allow(dead_code)]
    budget: u64,
}

impl ScriptRuntime {
    /// Creates a runtime with the given instruction budget.
    ///
    /// Returns [`ScriptError::Disabled`] unless the `script-runtime` feature
    /// is enabled. A zero budget is rejected as a limit error.
    #[cfg(feature = "script-runtime")]
    pub fn new(budget: u64) -> Result<Self, ScriptError> {
        if budget == 0 {
            return Err(ScriptError::Limit(
                "budget must be greater than zero".to_owned(),
            ));
        }
        if budget > usize::MAX as u64 {
            return Err(ScriptError::Limit("budget is too large".to_owned()));
        }

        let mut module = rune_lang::Module::new();
        module
            .function("add", |a: i64, b: i64| a + b)
            .build()
            .map_err(|error| ScriptError::Compile(format!("host module: {error}")))?;

        let mut context = rune_lang::Context::with_default_modules()
            .map_err(|error| ScriptError::Compile(format!("context: {error}")))?;
        context
            .install(module)
            .map_err(|error| ScriptError::Compile(format!("host module: {error}")))?;
        let runtime = std::sync::Arc::new(
            context
                .runtime()
                .map_err(|error| ScriptError::Compile(format!("runtime: {error}")))?,
        );

        Ok(Self {
            context,
            runtime,
            budget: budget as usize,
        })
    }

    /// Feature-off stub: the runtime cannot be created.
    #[cfg(not(feature = "script-runtime"))]
    pub fn new(budget: u64) -> Result<Self, ScriptError> {
        let _ = budget;
        Err(ScriptError::Disabled)
    }

    /// Runs a script that calls the approved `add` function and returns an
    /// `i64`. Compilation failures become [`ScriptError::Compile`], execution
    /// failures become [`ScriptError::Runtime`], and budget exhaustion becomes
    /// [`ScriptError::Limit`].
    #[cfg(feature = "script-runtime")]
    pub fn run(&self, source: &str, a: i64, b: i64) -> Result<i64, ScriptError> {
        use rune_lang::runtime::budget;

        let mut sources = rune_lang::Sources::new();
        sources
            .insert(
                rune_lang::Source::memory(source)
                    .map_err(|e| ScriptError::Compile(e.to_string()))?,
            )
            .map_err(|e| ScriptError::Compile(e.to_string()))?;

        let unit = rune_lang::prepare(&mut sources)
            .with_context(&self.context)
            .build()
            .map_err(|error| ScriptError::Compile(error.to_string()))?;
        let mut vm = rune_lang::Vm::new(self.runtime.clone(), std::sync::Arc::new(unit));

        let value = budget::with(self.budget, || vm.call(["main"], (a, b)))
            .call()
            .map_err(|error| ScriptError::Limit(error.to_string()))?;

        rune_lang::from_value::<i64>(value).map_err(|error| ScriptError::Runtime(error.to_string()))
    }

    /// Feature-off stub: nothing can run.
    #[cfg(not(feature = "script-runtime"))]
    pub fn run(&self, source: &str, a: i64, b: i64) -> Result<i64, ScriptError> {
        let _ = (source, a, b);
        Err(ScriptError::Disabled)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(not(feature = "script-runtime"))]
    #[test]
    fn runtime_is_disabled_when_feature_is_off() {
        assert!(matches!(
            ScriptRuntime::new(1000),
            Err(ScriptError::Disabled)
        ));
    }

    #[cfg(feature = "script-runtime")]
    #[test]
    fn approved_script_returns_the_sum() {
        let runtime = ScriptRuntime::new(10_000).expect("runtime enabled");
        let result = runtime
            .run("pub fn main(a, b) { add(a, b) }", 10, 20)
            .expect("script succeeds");
        assert_eq!(result, 30);
    }

    #[cfg(feature = "script-runtime")]
    #[test]
    fn compile_error_is_a_plugin_failure() {
        let runtime = ScriptRuntime::new(10_000).expect("runtime enabled");
        assert!(matches!(
            runtime.run("pub fn main(a, b) {", 1, 2),
            Err(ScriptError::Compile(_))
        ));
    }

    #[cfg(feature = "script-runtime")]
    #[test]
    fn infinite_loop_hits_the_instruction_budget() {
        let runtime = ScriptRuntime::new(1_000).expect("runtime enabled");
        let result = runtime.run("pub fn main(a, b) { loop { a = a + 1; } }", 1, 2);
        assert!(matches!(result, Err(ScriptError::Limit(_))));
    }

    #[cfg(feature = "script-runtime")]
    #[test]
    fn unknown_host_function_fails_to_compile() {
        let runtime = ScriptRuntime::new(10_000).expect("runtime enabled");
        assert!(matches!(
            runtime.run("pub fn main(a, b) { raw_open(a) }", 1, 2),
            Err(ScriptError::Compile(_))
        ));
    }

    #[cfg(feature = "script-runtime")]
    #[test]
    fn zero_budget_is_rejected_immediately() {
        assert!(matches!(ScriptRuntime::new(0), Err(ScriptError::Limit(_))));
    }
}
