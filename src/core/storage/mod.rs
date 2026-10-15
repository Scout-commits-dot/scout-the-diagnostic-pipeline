pub mod actions;
pub mod deliveries;
pub mod opportunities;
pub mod recognition;
pub mod recognition_engagement;

pub use actions::ActionStore;
pub use deliveries::DeliveryStore;
pub use opportunities::OpportunityStore;
pub use recognition::RecognitionStore;
pub use recognition_engagement::RecognitionEngagementStore;

use crate::core::{Diagnosis, ScoutEvent};

use anyhow::{Context, Result};

use std::fs::{self, OpenOptions};
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};

const EVENTS_DIR: &str = "events";
const EVENTS_FILE: &str = "events.jsonl";

const DIAGNOSES_DIR: &str = "diagnoses";
const DIAGNOSES_FILE: &str = "diagnoses.jsonl";

pub struct EventStore {
    events_dir: PathBuf,
    events_file: PathBuf,

    diagnoses_dir: PathBuf,
    diagnoses_file: PathBuf,
}

impl EventStore {
    /// Open the SCOUT event and diagnosis store.
    pub fn open(data_dir: impl AsRef<Path>) -> Result<Self> {
        let data_dir = data_dir.as_ref();

        let events_dir = data_dir.join(EVENTS_DIR);
        let events_file = events_dir.join(EVENTS_FILE);

        let diagnoses_dir = data_dir.join(DIAGNOSES_DIR);
        let diagnoses_file = diagnoses_dir.join(DIAGNOSES_FILE);

        fs::create_dir_all(&events_dir).with_context(|| {
            format!(
                "Failed to create event directory: {}",
                events_dir.display()
            )
        })?;

        fs::create_dir_all(&diagnoses_dir).with_context(|| {
            format!(
                "Failed to create diagnosis directory: {}",
                diagnoses_dir.display()
            )
        })?;

        if !events_file.exists() {
            OpenOptions::new()
                .create(true)
                .write(true)
                .open(&events_file)
                .with_context(|| {
                    format!(
                        "Failed to create event store: {}",
                        events_file.display()
                    )
                })?;
        }

        if !diagnoses_file.exists() {
            OpenOptions::new()
                .create(true)
                .write(true)
                .open(&diagnoses_file)
                .with_context(|| {
                    format!(
                        "Failed to create diagnosis store: {}",
                        diagnoses_file.display()
                    )
                })?;
        }

        Ok(Self {
            events_dir,
            events_file,
            diagnoses_dir,
            diagnoses_file,
        })
    }

    // ============================================================
    // EVENTS
    // ============================================================

    /// Append one event to the event stream.
    pub fn append(&self, event: &ScoutEvent) -> Result<()> {
        let serialized =
            serde_json::to_string(event).context("Failed to serialize ScoutEvent")?;

        let mut file = OpenOptions::new()
            .create(true)
            .append(true)
            .open(&self.events_file)
            .with_context(|| {
                format!(
                    "Failed to open event store: {}",
                    self.events_file.display()
                )
            })?;

        writeln!(file, "{serialized}")
            .context("Failed to append event to event store")?;

        Ok(())
    }

    /// Read every stored event.
    pub fn read_all(&self) -> Result<Vec<ScoutEvent>> {
        let file = OpenOptions::new()
            .read(true)
            .open(&self.events_file)
            .with_context(|| {
                format!(
                    "Failed to read event store: {}",
                    self.events_file.display()
                )
            })?;

        let reader = BufReader::new(file);
        let mut events = Vec::new();

        for (line_number, line) in reader.lines().enumerate() {
            let line =
                line.with_context(|| format!("Failed to read event line {}", line_number + 1))?;

            if line.trim().is_empty() {
                continue;
            }

            let event: ScoutEvent = serde_json::from_str(&line).with_context(|| {
                format!("Failed to parse event at line {}", line_number + 1)
            })?;

            events.push(event);
        }

        Ok(events)
    }

    /// Return the total number of stored events.
    pub fn count(&self) -> Result<usize> {
        Ok(self.read_all()?.len())
    }

    /// Find an event by its unique ID.
    pub fn find_by_id(&self, id: &str) -> Result<Option<ScoutEvent>> {
        let events = self.read_all()?;

        Ok(events.into_iter().find(|event| event.id == id))
    }

     pub fn find_by_source_url(
         &self,
         source_url: &str,
     ) -> Result<Option<ScoutEvent>> {
          let events = self.read_all()?;

          Ok(events
             .into_iter()
             .find(|event| event.source_url.as_deref() == Some(source_url)))
    }

    // ============================================================
    // DIAGNOSES
    // ============================================================

    /// Append one diagnosis to the diagnosis stream.
    pub fn append_diagnosis(&self, diagnosis: &Diagnosis) -> Result<()> {
        let serialized =
            serde_json::to_string(diagnosis).context("Failed to serialize Diagnosis")?;

        let mut file = OpenOptions::new()
            .create(true)
            .append(true)
            .open(&self.diagnoses_file)
            .with_context(|| {
                format!(
                    "Failed to open diagnosis store: {}",
                    self.diagnoses_file.display()
                )
            })?;

        writeln!(file, "{serialized}")
            .context("Failed to append diagnosis to diagnosis store")?;

        Ok(())
    }

    /// Read every stored diagnosis.
    pub fn read_diagnoses(&self) -> Result<Vec<Diagnosis>> {
        let file = OpenOptions::new()
            .read(true)
            .open(&self.diagnoses_file)
            .with_context(|| {
                format!(
                    "Failed to read diagnosis store: {}",
                    self.diagnoses_file.display()
                )
            })?;

        let reader = BufReader::new(file);
        let mut diagnoses = Vec::new();

        for (line_number, line) in reader.lines().enumerate() {
            let line = line.with_context(|| {
                format!("Failed to read diagnosis line {}", line_number + 1)
            })?;

            if line.trim().is_empty() {
                continue;
            }

            let diagnosis: Diagnosis = serde_json::from_str(&line).with_context(|| {
                format!(
                    "Failed to parse diagnosis at line {}",
                    line_number + 1
                )
            })?;

            diagnoses.push(diagnosis);
        }

        Ok(diagnoses)
    }

    /// Find a diagnosis generated from a specific event.
    ///
    /// This is the key idempotency check.
    pub fn find_diagnosis_by_event_id(
        &self,
        event_id: &str,
    ) -> Result<Option<Diagnosis>> {
        let diagnoses = self.read_diagnoses()?;

        Ok(diagnoses
            .into_iter()
            .find(|diagnosis| diagnosis.event_id == event_id))
    }

    /// Return the total number of stored diagnoses.
    pub fn diagnosis_count(&self) -> Result<usize> {
        Ok(self.read_diagnoses()?.len())
    }

    // ============================================================
    // PATHS
    // ============================================================

    pub fn events_file(&self) -> &Path {
        &self.events_file
    }

    pub fn events_dir(&self) -> &Path {
        &self.events_dir
    }

    pub fn diagnoses_file(&self) -> &Path {
        &self.diagnoses_file
    }

    pub fn diagnoses_dir(&self) -> &Path {
        &self.diagnoses_dir
    }
}