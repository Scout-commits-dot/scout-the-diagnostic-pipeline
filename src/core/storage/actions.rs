
use crate::core::ScoutAction;

use anyhow::{Context, Result};
use std::fs::{self, OpenOptions};
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};

const ACTIONS_DIR: &str = "actions";
const ACTIONS_FILE: &str = "actions.jsonl";

pub struct ActionStore {
    actions_file: PathBuf,
}

impl ActionStore {
    pub fn open(data_dir: impl AsRef<Path>) -> Result<Self> {
        let data_dir = data_dir.as_ref();

        let directory = data_dir.join(ACTIONS_DIR);
        let file = directory.join(ACTIONS_FILE);

        fs::create_dir_all(&directory).with_context(|| {
            format!(
                "Failed to create action directory: {}",
                directory.display()
            )
        })?;

        if !file.exists() {
            OpenOptions::new()
                .create(true)
                .write(true)
                .open(&file)
                .with_context(|| {
                    format!(
                        "Failed to create action store: {}",
                        file.display()
                    )
                })?;
        }

        Ok(Self {
            actions_file: file,
        })
    }

    pub fn append(&self, action: &ScoutAction) -> Result<()> {
        let serialized =
            serde_json::to_string(action)
                .context("Failed to serialize SCOUT action")?;

        let mut file = OpenOptions::new()
            .create(true)
            .append(true)
            .open(&self.actions_file)
            .with_context(|| {
                format!(
                    "Failed to open action store: {}",
                    self.actions_file.display()
                )
            })?;

        writeln!(file, "{serialized}")
            .context("Failed to append SCOUT action")?;

        Ok(())
    }

    pub fn read_all(&self) -> Result<Vec<ScoutAction>> {
        let file = OpenOptions::new()
            .read(true)
            .open(&self.actions_file)
            .with_context(|| {
                format!(
                    "Failed to read action store: {}",
                    self.actions_file.display()
                )
            })?;

        let reader = BufReader::new(file);
        let mut actions = Vec::new();

        for (line_number, line) in reader.lines().enumerate() {
            let line = line.with_context(|| {
                format!(
                    "Failed to read action line {}",
                    line_number + 1
                )
            })?;

            if line.trim().is_empty() {
                continue;
            }

            let action: ScoutAction =
                serde_json::from_str(&line).with_context(|| {
                    format!(
                        "Failed to parse action at line {}",
                        line_number + 1
                    )
                })?;

            actions.push(action);
        }

        Ok(actions)
    }

    pub fn find_by_id(&self, id: &str) -> Result<Option<ScoutAction>> {
        Ok(self
            .read_all()?
            .into_iter()
            .find(|action| action.id == id))
    }

    pub fn exists_for_opportunity(
        &self,
        opportunity_id: &str,
    ) -> Result<bool> {
        Ok(self
            .read_all()?
            .iter()
            .any(|action| action.opportunity_id == opportunity_id))
    }

    pub fn count(&self) -> Result<usize> {
        Ok(self.read_all()?.len())
    }
}

