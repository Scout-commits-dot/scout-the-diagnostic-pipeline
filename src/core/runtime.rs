use std::path::{Path, PathBuf};

use anyhow::Result;

use super::storage::{
    ActionStore,
    DeliveryStore,
    EventStore,
    OpportunityStore,
    RecognitionEngagementStore,
    RecognitionStore,
};

use super::{
    ARTIFACTS_DIR,
    CACHE_DIR,
    DATA_DIR,
    LOGS_DIR,
    RUNTIME_DIR,
    Diagnosis,
    ScoutEvent,
    initialize_runtime,
    scout_directory,
};

pub struct ScoutRuntime {
    project_root: PathBuf,
    scout_root: PathBuf,

    events: Vec<ScoutEvent>,
    diagnoses: Vec<Diagnosis>,

    event_store: EventStore,
    opportunity_store: OpportunityStore,
    delivery_store: DeliveryStore,
    action_store: ActionStore,
    recognition_store: RecognitionStore,
    recognition_engagement_store: RecognitionEngagementStore,
}

impl ScoutRuntime {
    // ============================================================
    // INITIALIZE
    // ============================================================

    pub fn initialize(project_root: impl AsRef<Path>) -> Result<Self> {
        let project_root = project_root.as_ref().to_path_buf();

        let scout_root = initialize_runtime(&project_root)?;

        let data_dir = scout_root.join(DATA_DIR);

        let event_store = EventStore::open(&data_dir)?;

        let opportunity_store =
            OpportunityStore::open(&data_dir)?;

        let delivery_store =
            DeliveryStore::open(&data_dir)?;

        let action_store =
            ActionStore::open(scout_root.join(DATA_DIR))?;
        
        let recognition_store =
            RecognitionStore::open(&data_dir)?;
      
       let recognition_engagement_store =
           RecognitionEngagementStore::open(&data_dir)?;

        Ok(Self {
            project_root,
            scout_root,

            events: Vec::new(),
            diagnoses: Vec::new(),

            event_store,
            opportunity_store,
            delivery_store,
            action_store,
            recognition_store,
            recognition_engagement_store,
        })
    }

    // ============================================================
    // OPEN EXISTING SCOUT RUNTIME
    // ============================================================

    pub fn open(project_root: impl AsRef<Path>) -> Result<Self> {
        let project_root = project_root.as_ref().to_path_buf();

        let scout_root = scout_directory(&project_root);

        if !scout_root.is_dir() {
            anyhow::bail!(
                "SCOUT is not initialized in {}",
                project_root.display()
            );
        }

        let data_dir = scout_root.join(DATA_DIR);

        let event_store = EventStore::open(&data_dir)?;

        let opportunity_store =
            OpportunityStore::open(&data_dir)?;

        let delivery_store =
            DeliveryStore::open(&data_dir)?;

        let action_store =
            ActionStore::open(&data_dir)?;
    
        let recognition_store =
            RecognitionStore::open(&data_dir)?;

        let recognition_engagement_store =
            RecognitionEngagementStore::open(&data_dir)?;


        let events = event_store.read_all()?;

        let diagnoses = event_store.read_diagnoses()?;

        Ok(Self {
            project_root,
            scout_root,

            events,
            diagnoses,

            event_store,
            opportunity_store,
            delivery_store,
            action_store,
            recognition_store,
            recognition_engagement_store,
        })
    }

    // ============================================================
    // PATHS
    // ============================================================

    pub fn project_root(&self) -> &Path {
        &self.project_root
    }

    pub fn scout_root(&self) -> &Path {
        &self.scout_root
    }

    pub fn data_dir(&self) -> PathBuf {
        self.scout_root.join(DATA_DIR)
    }

    pub fn logs_dir(&self) -> PathBuf {
        self.scout_root.join(LOGS_DIR)
    }

    pub fn cache_dir(&self) -> PathBuf {
        self.scout_root.join(CACHE_DIR)
    }

    pub fn artifacts_dir(&self) -> PathBuf {
        self.scout_root.join(ARTIFACTS_DIR)
    }

    pub fn runtime_dir(&self) -> PathBuf {
        self.scout_root.join(RUNTIME_DIR)
    }

    // ============================================================
    // EVENTS
    // ============================================================

    pub fn add_event(&mut self, event: ScoutEvent) -> Result<()> {
        self.event_store.append(&event)?;

        self.events.push(event);

        Ok(())
    }

    pub fn events(&self) -> &[ScoutEvent] {
        &self.events
    }

    pub fn event_count(&self) -> usize {
        self.events.len()
    }

    pub fn event_store(&self) -> &EventStore {
        &self.event_store
    }

    pub fn persisted_events(&self) -> Result<Vec<ScoutEvent>> {
        self.event_store.read_all()
    }

    // ============================================================
    // DIAGNOSES
    // ============================================================

    pub fn add_diagnosis(
        &mut self,
        diagnosis: Diagnosis,
    ) -> Result<()> {
        self.event_store.append_diagnosis(&diagnosis)?;

        self.diagnoses.push(diagnosis);

        Ok(())
    }

    pub fn diagnoses(&self) -> &[Diagnosis] {
        &self.diagnoses
    }

    pub fn diagnosis_count(&self) -> usize {
        self.diagnoses.len()
    }

    pub fn persisted_diagnoses(&self) -> Result<Vec<Diagnosis>> {
        self.event_store.read_diagnoses()
    }

    // ============================================================
    // OPPORTUNITIES
    // ============================================================

    pub fn opportunity_store(&self) -> &OpportunityStore {
        &self.opportunity_store
    }

    // ============================================================
    // DELIVERIES
    // ============================================================

    pub fn delivery_store(&self) -> &DeliveryStore {
        &self.delivery_store
    }

   pub fn action_store(&self) -> &ActionStore {
       &self.action_store
    }
  
   pub fn recognition_store(&self) -> &RecognitionStore {
      &self.recognition_store
   }
   
   pub fn recognition_engagement_store(
    &self,
) -> &RecognitionEngagementStore {
    &self.recognition_engagement_store
}
  pub fn create_recognition(
    &self,
    recognition: &crate::core::Recognition,
) -> anyhow::Result<bool> {
    if self
        .recognition_store
        .find_by_event_id(&recognition.event_id)?
        .is_some()
    {
        return Ok(false);
    }

    self.recognition_store.append(recognition)?;

    Ok(true)
}

pub fn record_recognition_engagement(
    &self,
    engagement: &crate::core::RecognitionEngagement,
) -> anyhow::Result<()> {
    self.recognition_engagement_store
        .append(engagement)?;

    Ok(())
}

pub fn record_recognition_engagements(
    &self,
    engagements: &[crate::core::RecognitionEngagement],
) -> anyhow::Result<usize> {
    let mut recorded = 0;

    for engagement in engagements {
        self.recognition_engagement_store
            .append(engagement)?;

        recorded += 1;
    }

    Ok(recorded)
}

}



 