use crate::core::ScoutRuntime;
use crate::errors::ScoutResult;

pub trait ScoutEngine {
    /// Stable engine identifier.
    fn name(&self) -> &'static str;

    /// Human-readable description.
    fn description(&self) -> &'static str;

    /// Execute the engine.
    fn run(&self, runtime: &mut ScoutRuntime) -> ScoutResult<EngineOutput>;
}

#[derive(Debug)]
pub struct EngineOutput {
    pub engine: &'static str,
    pub message: String,
    pub events_created: usize,
    pub success: bool,
}

impl EngineOutput {
    pub fn success(
        engine: &'static str,
        message: impl Into<String>,
        events_created: usize,
    ) -> Self {
        Self {
            engine,
            message: message.into(),
            events_created,
            success: true,
        }
    }
  
     pub fn failure(
        engine: &'static str,
        message: impl Into<String>,
        events_created: usize,
    ) -> Self {
        Self {
            engine,
            message: message.into(),
            events_created,
            success: false,
        }
    }
}