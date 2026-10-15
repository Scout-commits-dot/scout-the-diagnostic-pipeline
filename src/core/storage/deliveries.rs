use crate::core::DeliveryAttempt;

use anyhow::{Context, Result};
use std::fs::{self, OpenOptions};
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};

const DELIVERIES_DIR: &str = "deliveries";
const DELIVERIES_FILE: &str = "deliveries.jsonl";

pub struct DeliveryStore {
    deliveries_file: PathBuf,
}

impl DeliveryStore {
    pub fn open(data_dir: impl AsRef<Path>) -> Result<Self> {
        let data_dir = data_dir.as_ref();

        let directory = data_dir.join(DELIVERIES_DIR);
        let file = directory.join(DELIVERIES_FILE);

        fs::create_dir_all(&directory).with_context(|| {
            format!(
                "Failed to create delivery directory: {}",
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
                        "Failed to create delivery store: {}",
                        file.display()
                    )
                })?;
        }

        Ok(Self {
            deliveries_file: file,
        })
    }

    pub fn append(&self, delivery: &DeliveryAttempt) -> Result<()> {
        let serialized =
            serde_json::to_string(delivery)
                .context("Failed to serialize delivery attempt")?;

        let mut file = OpenOptions::new()
            .create(true)
            .append(true)
            .open(&self.deliveries_file)
            .with_context(|| {
                format!(
                    "Failed to open delivery store: {}",
                    self.deliveries_file.display()
                )
            })?;

        writeln!(file, "{serialized}")
            .context("Failed to append delivery attempt")?;

        Ok(())
    }

    pub fn read_all(&self) -> Result<Vec<DeliveryAttempt>> {
        let file = OpenOptions::new()
            .read(true)
            .open(&self.deliveries_file)
            .with_context(|| {
                format!(
                    "Failed to read delivery store: {}",
                    self.deliveries_file.display()
                )
            })?;

        let reader = BufReader::new(file);
        let mut deliveries = Vec::new();

        for (line_number, line) in reader.lines().enumerate() {
            let line = line.with_context(|| {
                format!(
                    "Failed to read delivery line {}",
                    line_number + 1
                )
            })?;

            if line.trim().is_empty() {
                continue;
            }

            let delivery: DeliveryAttempt =
                serde_json::from_str(&line).with_context(|| {
                    format!(
                        "Failed to parse delivery at line {}",
                        line_number + 1
                    )
                })?;

            deliveries.push(delivery);
        }

        Ok(deliveries)
    }

    pub fn find_by_id(
        &self,
        id: &str,
    ) -> Result<Option<DeliveryAttempt>> {
        Ok(self
            .read_all()?
            .into_iter()
            .find(|delivery| delivery.id == id))
    }

    pub fn exists_for_opportunity(
        &self,
        opportunity_id: &str,
    ) -> Result<bool> {
        Ok(self
            .read_all()?
            .iter()
            .any(|delivery| {
                delivery.opportunity_id == opportunity_id
            }))
    }

    pub fn count(&self) -> Result<usize> {
        Ok(self.read_all()?.len())
    }
}