
use crate::core::{
    EngineOutput,
    ScoutAction,
    ScoutEngine,
    ScoutRuntime,
};

use crate::errors::ScoutResult;

pub struct ActionEngine;

impl ScoutEngine for ActionEngine {
    fn name(&self) -> &'static str {
        "action"
    }

    fn description(&self) -> &'static str {
        "Convert SCOUT opportunities into concrete, traceable solution actions"
    }

    fn run(&self, runtime: &mut ScoutRuntime) -> ScoutResult<EngineOutput> {
        let opportunities = runtime.opportunity_store().read_all()?;

        println!("SCOUT ACTION");
        println!("------------------------------");
        println!();

        if opportunities.is_empty() {
            println!("No opportunities available.");
            println!();
            println!("Run:");
            println!("  scout opportunity");

            return Ok(EngineOutput::success(
                self.name(),
                "No opportunities available for action planning.",
                0,
            ));
        }

        let mut created = 0;
        let mut already_exists = 0;

        for opportunity in &opportunities {
            // ====================================================
            // IDEMPOTENCY
            // ====================================================

            if runtime
                .action_store()
                .exists_for_opportunity(&opportunity.id)?
            {
                already_exists += 1;
                continue;
            }

            // ====================================================
            // CREATE ACTION
            // ====================================================

            let action =
                ScoutAction::from_opportunity(opportunity)
                    .mark_planned();

            runtime
                .action_store()
                .append(&action)?;

            println!("ACTION {}", action.id);
            println!("Opportunity: {}", action.opportunity_id);
            println!("Diagnosis:   {}", action.diagnosis_id);
            println!("Event:       {}", action.event_id);
            println!("Title:       {}", action.title);
            println!("Problem:     {}", action.problem);
            println!("Solution:    {}", action.solution);
            println!(
                "Surface:     {}",
                action.delivery_surface.as_str()
            );
            println!(
                "Confidence:  {:.0}%",
                action.confidence * 100.0
            );
            println!("Status:      planned");
            println!();

            created += 1;
        }

        println!("SCOUT ACTION SUMMARY");
        println!("------------------------------");
        println!("Opportunities examined: {}", opportunities.len());
        println!("New actions created:    {}", created);
        println!("Already existed:        {}", already_exists);

        Ok(EngineOutput::success(
            self.name(),
            format!(
                "SCOUT created {} new actions; {} already existed.",
                created,
                already_exists
            ),
            created,
        ))
    }
}
