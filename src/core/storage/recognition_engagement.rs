use crate::core::RecognitionEngagement;

use anyhow::{Context, Result};

use std::collections::HashSet;
use std::fs::{self, OpenOptions};
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};

const ENGAGEMENTS_DIR: &str = "recognition_engagements";
const ENGAGEMENTS_FILE: &str = "recognition_engagements.jsonl";

pub struct RecognitionEngagementStore {
    engagements_dir: PathBuf,
    engagements_file: PathBuf,
}

impl RecognitionEngagementStore {
    pub fn open(data_dir: impl AsRef<Path>) -> Result<Self> {
        let data_dir = data_dir.as_ref();

        let engagements_dir = data_dir.join(ENGAGEMENTS_DIR);
        let engagements_file = engagements_dir.join(ENGAGEMENTS_FILE);

        fs::create_dir_all(&engagements_dir).with_context(|| {
            format!(
                "Failed to create recognition engagement directory: {}",
                engagements_dir.display()
            )
        })?;

        if !engagements_file.exists() {
            OpenOptions::new()
                .create(true)
                .write(true)
                .open(&engagements_file)
                .with_context(|| {
                    format!(
                        "Failed to create recognition engagement store: {}",
                        engagements_file.display()
                    )
                })?;
        }

        Ok(Self {
            engagements_dir,
            engagements_file,
        })
    }

    pub fn append(
        &self,
        engagement: &RecognitionEngagement,
    ) -> Result<()> {
        let serialized =
            serde_json::to_string(engagement)
                .context("Failed to serialize RecognitionEngagement")?;

        let mut file = OpenOptions::new()
            .create(true)
            .append(true)
            .open(&self.engagements_file)
            .with_context(|| {
                format!(
                    "Failed to open recognition engagement store: {}",
                    self.engagements_file.display()
                )
            })?;

        writeln!(file, "{serialized}")
            .context("Failed to append recognition engagement")?;

        Ok(())
    }

    pub fn read_all(&self) -> Result<Vec<RecognitionEngagement>> {
        let file = OpenOptions::new()
            .read(true)
            .open(&self.engagements_file)
            .with_context(|| {
                format!(
                    "Failed to read recognition engagement store: {}",
                    self.engagements_file.display()
                )
            })?;

        let reader = BufReader::new(file);
        let mut engagements = Vec::new();

        for (line_number, line) in reader.lines().enumerate() {
            let line = line.with_context(|| {
                format!(
                    "Failed to read recognition engagement line {}",
                    line_number + 1
                )
            })?;

            if line.trim().is_empty() {
                continue;
            }

            let engagement: RecognitionEngagement =
                serde_json::from_str(&line).with_context(|| {
                    format!(
                        "Failed to parse recognition engagement at line {}",
                        line_number + 1
                    )
                })?;

            engagements.push(engagement);
        }

        Ok(engagements)
    }

    pub fn count(&self) -> Result<usize> {
        Ok(self.read_all()?.len())
    }

    pub fn for_recognition(
        &self,
        recognition_id: &str,
    ) -> Result<Vec<RecognitionEngagement>> {
        Ok(self
            .read_all()?
            .into_iter()
            .filter(|engagement| {
                engagement.recognition_id == recognition_id
            })
            .collect())
    }

    pub fn for_event(
        &self,
        event_id: &str,
    ) -> Result<Vec<RecognitionEngagement>> {
        Ok(self
            .read_all()?
            .into_iter()
            .filter(|engagement| {
                engagement.event_id == event_id
            })
            .collect())
    }

    pub fn distinct_actor_count(&self) -> Result<usize> {
        let engagements = self.read_all()?;

        let mut actors = HashSet::new();

        for engagement in engagements {
            if let Some(username) = engagement.actor_username {
                let username = username.trim();

                if !username.is_empty() {
                    actors.insert(username.to_lowercase());
                }
            }
        }

        Ok(actors.len())
    }

    pub fn original_reporter_engagement_count(&self) -> Result<usize> {
        Ok(self
            .read_all()?
            .iter()
            .filter(|engagement| {
                matches!(
                    engagement.actor_role,
                    crate::core::RecognitionActorRole::OriginalReporter
                )
            })
            .count())
    }

    pub fn other_participant_engagement_count(&self) -> Result<usize> {
        Ok(self
            .read_all()?
            .iter()
            .filter(|engagement| {
                matches!(
                    engagement.actor_role,
                    crate::core::RecognitionActorRole::OtherParticipant
                )
            })
            .count())
    }

    pub fn engagements_dir(&self) -> &Path {
        &self.engagements_dir
    }

    pub fn engagements_file(&self) -> &Path {
        &self.engagements_file
    }
}