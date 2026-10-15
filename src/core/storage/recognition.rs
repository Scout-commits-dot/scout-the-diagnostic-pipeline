use crate::core::Recognition;

use anyhow::{Context, Result};

use std::collections::HashSet;
use std::fs::{self, OpenOptions};
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};

const RECOGNITIONS_DIR: &str = "recognitions";
const RECOGNITIONS_FILE: &str = "recognitions.jsonl";

pub struct RecognitionStore {
    recognitions_dir: PathBuf,
    recognitions_file: PathBuf,
}

impl RecognitionStore {
    pub fn open(data_dir: impl AsRef<Path>) -> Result<Self> {
        let data_dir = data_dir.as_ref();

        let recognitions_dir = data_dir.join(RECOGNITIONS_DIR);
        let recognitions_file = recognitions_dir.join(RECOGNITIONS_FILE);

        fs::create_dir_all(&recognitions_dir).with_context(|| {
            format!(
                "Failed to create recognition directory: {}",
                recognitions_dir.display()
            )
        })?;

        if !recognitions_file.exists() {
            OpenOptions::new()
                .create(true)
                .write(true)
                .open(&recognitions_file)
                .with_context(|| {
                    format!(
                        "Failed to create recognition store: {}",
                        recognitions_file.display()
                    )
                })?;
        }

        Ok(Self {
            recognitions_dir,
            recognitions_file,
        })
    }

    pub fn find_by_event_id(&self, event_id: &str) -> Result<Option<Recognition>> {
    let recognitions = self.read_all()?;

    Ok(recognitions
        .into_iter()
        .find(|recognition| recognition.event_id == event_id))
}



    /// Append one recognition record.
    pub fn append(&self, recognition: &Recognition) -> Result<()> {
        let serialized =
            serde_json::to_string(recognition)
                .context("Failed to serialize Recognition")?;

        let mut file = OpenOptions::new()
            .create(true)
            .append(true)
            .open(&self.recognitions_file)
            .with_context(|| {
                format!(
                    "Failed to open recognition store: {}",
                    self.recognitions_file.display()
                )
            })?;

        writeln!(file, "{serialized}")
            .context("Failed to append recognition to recognition store")?;

        Ok(())
    }

    /// Read every stored recognition record.
    pub fn read_all(&self) -> Result<Vec<Recognition>> {
        let file = OpenOptions::new()
            .read(true)
            .open(&self.recognitions_file)
            .with_context(|| {
                format!(
                    "Failed to read recognition store: {}",
                    self.recognitions_file.display()
                )
            })?;

        let reader = BufReader::new(file);
        let mut recognitions = Vec::new();

        for (line_number, line) in reader.lines().enumerate() {
            let line = line.with_context(|| {
                format!(
                    "Failed to read recognition line {}",
                    line_number + 1
                )
            })?;

            if line.trim().is_empty() {
                continue;
            }

            let recognition: Recognition =
                serde_json::from_str(&line).with_context(|| {
                    format!(
                        "Failed to parse recognition at line {}",
                        line_number + 1
                    )
                })?;

            recognitions.push(recognition);
        }

        Ok(recognitions)
    }

    /// Total number of recognition records.
    pub fn count(&self) -> Result<usize> {
        Ok(self.read_all()?.len())
    }

    /// Number of recognition opportunities.
    pub fn opportunity_count(&self) -> Result<usize> {
        Ok(self
            .read_all()?
            .iter()
            .filter(|recognition| {
                matches!(
                    recognition.status,
                    crate::core::RecognitionStatus::Opportunity
                )
            })
            .count())
    }

    /// Number of recognition interactions attempted.
    pub fn interaction_count(&self) -> Result<usize> {
        Ok(self
            .read_all()?
            .iter()
            .filter(|recognition| {
                matches!(
                    recognition.status,
                    crate::core::RecognitionStatus::InteractionAttempted
                        | crate::core::RecognitionStatus::Recognized
                )
            })
            .count())
    }

    /// Number of distinct developers for whom SCOUT has evidence
    /// of recognition.
    pub fn recognized_developer_count(&self) -> Result<usize> {
        let recognitions = self.read_all()?;

        let mut developers = HashSet::new();

        for recognition in recognitions {
            if recognition.recognized {
                if let Some(username) = recognition.developer_username {
                    let username = username.trim();

                    if !username.is_empty() {
                        developers.insert(username.to_lowercase());
                    }
                }
            }
        }

        Ok(developers.len())
    }

    /// Return all recognitions where recognition has been established.
    pub fn recognized(&self) -> Result<Vec<Recognition>> {
        Ok(self
            .read_all()?
            .into_iter()
            .filter(|recognition| recognition.recognized)
            .collect())
    }

    pub fn recognitions_file(&self) -> &Path {
        &self.recognitions_file
    }

    pub fn recognitions_dir(&self) -> &Path {
        &self.recognitions_dir
    }
}