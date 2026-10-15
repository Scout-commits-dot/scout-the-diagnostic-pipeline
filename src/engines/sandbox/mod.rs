use crate::core::{EngineOutput, ScoutEngine, ScoutRuntime};
use crate::errors::ScoutResult;

pub struct SandboxEngine;

impl ScoutEngine for SandboxEngine {
    fn name(&self) -> &'static str {
        "sandbox"
    }

    fn description(&self) -> &'static str {
        "Local isolated technical validation environment"
    }

    fn run(&self, _runtime: &mut ScoutRuntime) -> ScoutResult<EngineOutput> {
        Ok(EngineOutput::success(
            self.name(),
            "SCOUT Sandbox engine initialized.",
            0,
        ))
    }
}
