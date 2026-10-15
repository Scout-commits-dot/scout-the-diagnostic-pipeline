use crate::core::{EngineOutput, ScoutEngine, ScoutRuntime};
use crate::errors::ScoutResult;

pub struct LinkEngine;

impl ScoutEngine for LinkEngine {
    fn name(&self) -> &'static str {
        "link"
    }

    fn description(&self) -> &'static str {
        "Local event and automation pipeline engine"
    }

    fn run(&self, _runtime: &mut ScoutRuntime) -> ScoutResult<EngineOutput> {
        Ok(EngineOutput::success(
            self.name(),
            "SCOUT Link engine initialized.",
            0,
        ))
    }
}
