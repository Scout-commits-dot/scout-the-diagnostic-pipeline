use crate::core::{EngineOutput, ScoutEngine, ScoutRuntime};

use crate::errors::ScoutResult;

pub struct InspectEngine;

impl ScoutEngine for InspectEngine {
    fn name(&self) -> &'static str {
        "inspect"
    }

    fn description(&self) -> &'static str {
        "Inspect a persisted SCOUT event"
    }

    fn run(&self, runtime: &mut ScoutRuntime) -> ScoutResult<EngineOutput> {
        self.run_with_id(runtime, None)
    }
}

impl InspectEngine {
    pub fn run_with_id(
        &self,
        runtime: &mut ScoutRuntime,
        id: Option<String>,
    ) -> ScoutResult<EngineOutput> {
        let events = runtime.event_store().read_all()?;

        if events.is_empty() {
            println!("SCOUT INSPECT");
            println!("------------------------------");
            println!("No events available.");

            return Ok(EngineOutput::success(
                self.name(),
                "No events available.",
                0,
            ));
        }

        let event = match id {
            Some(id) => match runtime.event_store().find_by_id(&id)? {
                Some(event) => event,
                None => {
                    anyhow::bail!("Event not found: {}", id);
                }
            },

            None => events
                .last()
                .expect("events was verified to be non-empty")
                .clone(),
        };

        println!("SCOUT INSPECT");
        println!("------------------------------");

        println!("ID:           {}", event.id);
        println!("Type:         {:?}", event.event_type);
        println!("Source:       {:?}", event.source);
        println!("Title:        {}", event.title);
        println!("Organization: {}", optional_value(&event.organization));
        println!("Service:      {}", optional_value(&event.service));
        println!("Technology:   {}", optional_value(&event.technology));
        println!("Severity:     {:?}", event.severity);
        println!("Source URL:   {}", optional_value(&event.source_url));
        println!("Observed At:  {}", event.observed_at);
        println!("Confidence:   {:.2}", event.confidence);

        Ok(EngineOutput::success(
            self.name(),
            format!("Inspected event {}.", event.id),
            1,
        ))
    }
}

fn optional_value(value: &Option<String>) -> &str {
    value.as_deref().unwrap_or("None")
}
