use crate::core::Opportunity;

use anyhow::{Context, Result};
use std::fs::{self, OpenOptions};
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};

const OPPORTUNITIES_DIR: &str = "opportunities";
const OPPORTUNITIES_FILE: &str = "opportunities.jsonl";

pub struct OpportunityStore {
    opportunities_file: PathBuf,
}

impl OpportunityStore {
    pub fn open(data_dir: impl AsRef<Path>) -> Result<Self> {
        let data_dir = data_dir.as_ref();

        let directory = data_dir.join(OPPORTUNITIES_DIR);
        let file = directory.join(OPPORTUNITIES_FILE);

        fs::create_dir_all(&directory).with_context(|| {
            format!(
                "Failed to create opportunity directory: {}",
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
                        "Failed to create opportunity store: {}",
                        file.display()
                    )
                })?;
        }

        Ok(Self {
            opportunities_file: file,
        })
    }

    pub fn append(&self, opportunity: &Opportunity) -> Result<()> {
        let serialized =
            serde_json::to_string(opportunity)
                .context("Failed to serialize opportunity")?;

        let mut file = OpenOptions::new()
            .create(true)
            .append(true)
            .open(&self.opportunities_file)
            .with_context(|| {
                format!(
                    "Failed to open opportunity store: {}",
                    self.opportunities_file.display()
                )
            })?;

        writeln!(file, "{serialized}")
            .context("Failed to append opportunity")?;

        Ok(())
    }

    pub fn read_all(&self) -> Result<Vec<Opportunity>> {
        let file = OpenOptions::new()
            .read(true)
            .open(&self.opportunities_file)
            .with_context(|| {
                format!(
                    "Failed to read opportunity store: {}",
                    self.opportunities_file.display()
                )
            })?;

        let reader = BufReader::new(file);
        let mut opportunities = Vec::new();

        for (line_number, line) in reader.lines().enumerate() {
            let line = line.with_context(|| {
                format!(
                    "Failed to read opportunity line {}",
                    line_number + 1
                )
            })?;

            if line.trim().is_empty() {
                continue;
            }

            let opportunity: Opportunity =
                serde_json::from_str(&line).with_context(|| {
                    format!(
                        "Failed to parse opportunity at line {}",
                        line_number + 1
                    )
                })?;

            opportunities.push(opportunity);
        }

        Ok(opportunities)
    }

    pub fn find_by_id(&self, id: &str) -> Result<Option<Opportunity>> {
        Ok(self
            .read_all()?
            .into_iter()
            .find(|opportunity| opportunity.id == id))
    }

    pub fn exists_for_diagnosis(&self, diagnosis_id: &str) -> Result<bool> {
        Ok(self
            .read_all()?
            .iter()
            .any(|opportunity| opportunity.diagnosis_id == diagnosis_id))
    }

    pub fn count(&self) -> Result<usize> {
        Ok(self.read_all()?.len())
    }
}