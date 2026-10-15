pub mod diagnostic;
pub mod delivery;
pub mod action;
pub mod engine;
pub mod event;
pub mod opportunity;
pub mod recognition;
pub mod recognition_engagement;
pub mod runtime;
pub mod storage;

pub use diagnostic::{
    engine::DiagnosticEngine,
    Diagnosis,
    DiagnosticEvidence,
    DiagnosticHypothesis,
    DiagnosticRecommendation,
    DiagnosticTarget,
};
pub use engine::{EngineOutput, ScoutEngine};
pub use event::{EventSource, EventType, ScoutEvent, Severity};
pub use opportunity::{
    DeliverySurface,
    Opportunity,
    OpportunityStatus,
};
pub use recognition::{
    Recognition,
    RecognitionInteractionType,
    RecognitionStatus,
};
pub use recognition_engagement::{
    RecognitionActorRole,
    RecognitionEngagement,
    RecognitionEngagementType,
};
pub use delivery::{
    DeliveryAttempt,
    DeliveryStatus,
};
pub use runtime::ScoutRuntime;
pub use storage::{
    ActionStore,
    DeliveryStore,
    EventStore,
    OpportunityStore,
    RecognitionStore,
};

pub use action::{
    ActionStatus,
    ScoutAction,
};

use anyhow::{Context, Result};
use std::fs;
use std::path::{Path, PathBuf};

pub const SCOUT_DIR: &str = ".scout";

pub const DATA_DIR: &str = "data";
pub const LOGS_DIR: &str = "logs";
pub const CACHE_DIR: &str = "cache";
pub const ARTIFACTS_DIR: &str = "artifacts";
pub const RUNTIME_DIR: &str = "runtime";

pub fn scout_directory(project_root: &Path) -> PathBuf {
    project_root.join(SCOUT_DIR)
}

pub fn initialize_runtime(project_root: &Path) -> Result<PathBuf> {
    let scout_dir = scout_directory(project_root);

    let directories = [
        scout_dir.clone(),
        scout_dir.join(DATA_DIR),
        scout_dir.join(LOGS_DIR),
        scout_dir.join(CACHE_DIR),
        scout_dir.join(ARTIFACTS_DIR),
        scout_dir.join(RUNTIME_DIR),
    ];

    for directory in directories {
        fs::create_dir_all(&directory)
            .with_context(|| format!("Failed to create {}", directory.display()))?;
    }

    Ok(scout_dir)
}

pub fn is_initialized(project_root: &Path) -> bool {
    scout_directory(project_root).is_dir()
}
