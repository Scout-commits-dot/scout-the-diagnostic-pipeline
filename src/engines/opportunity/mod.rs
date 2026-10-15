
use crate::core::{
    DeliverySurface,
    EngineOutput,
    Opportunity,
    ScoutEngine,
    ScoutRuntime,
};

use crate::errors::ScoutResult;

pub struct OpportunityEngine;

impl ScoutEngine for OpportunityEngine {
    fn name(&self) -> &'static str {
        "opportunity"
    }

    fn description(&self) -> &'static str {
        "Convert actionable SCOUT diagnoses into deduplicated opportunities"
    }

    fn run(&self, runtime: &mut ScoutRuntime) -> ScoutResult<EngineOutput> {
        /*
         * Diagnoses are the source of truth.
         *
         * Opportunities are created only from persisted diagnoses.
         * Each diagnosis can produce at most one opportunity.
         */

        let diagnoses = runtime.diagnoses();
        let events = runtime.persisted_events()?;

        let mut created = 0;
        let mut already_exists = 0;
        let mut missing_event = 0;

        for diagnosis in diagnoses {
            // ====================================================
            // IDEMPOTENCY CHECK
            // ====================================================

            if runtime
                .opportunity_store()
                .exists_for_diagnosis(&diagnosis.id)?
            {
                already_exists += 1;
                continue;
            }

            // ====================================================
            // FIND ORIGINAL EVENT
            // ====================================================

            let event = match events
                .iter()
                .find(|event| event.id == diagnosis.event_id)
            {
                Some(event) => event,
                None => {
                    missing_event += 1;
                    continue;
                }
            };

            // ====================================================
            // DETERMINE DELIVERY SURFACE
            // ====================================================

            let surface = determine_delivery_surface(event);

            // ====================================================
            // CREATE OPPORTUNITY
            // ====================================================

            let opportunity = Opportunity::from_diagnosis(diagnosis, event)
                .with_delivery_surface(surface)
                .mark_ready();

            runtime
                .opportunity_store()
                .append(&opportunity)?;

            println!("OPPORTUNITY {}", opportunity.id);
            println!("Diagnosis:  {}", opportunity.diagnosis_id);
            println!("Event:      {}", opportunity.event_id);
            println!("Title:      {}", opportunity.title);
            println!("Problem:    {}", opportunity.problem);
            println!(
                "Action:     {}",
                opportunity.recommended_action
            );
            println!(
                "Platform:   {:?}",
                opportunity.platform
            );
            println!(
                "Surface:    {}",
                opportunity.delivery_surface.as_str()
            );
            println!(
                "Confidence: {:.0}%",
                opportunity.confidence * 100.0
            );
            println!();

            created += 1;
        }

        println!("SCOUT OPPORTUNITIES");
        println!("------------------------------");
        println!();
        println!("Diagnoses examined: {}", diagnoses.len());
        println!("New opportunities:  {}", created);
        println!("Already existed:    {}", already_exists);
        println!("Missing events:     {}", missing_event);

        Ok(EngineOutput::success(
            self.name(),
            format!(
                "SCOUT created {} new opportunities; {} already existed.",
                created,
                already_exists
            ),
            created,
        ))
    }
}

fn determine_delivery_surface(
    event: &crate::core::ScoutEvent,
) -> DeliverySurface {
    /*
     * Conservative delivery policy.
     *
     * SCOUT does NOT assume it can comment, DM, or use
     * a platform API.
     *
     * Actual connector permissions will determine whether
     * a surface is truly available.
     */

    match event.source {
        crate::core::EventSource::PublicForum => {
            DeliverySurface::Undetermined
        }

        crate::core::EventSource::UserInput => {
            DeliverySurface::UserTriggered
        }

        crate::core::EventSource::CampaignPlatform
        | crate::core::EventSource::Analytics
        | crate::core::EventSource::CRM => {
            DeliverySurface::PlatformApi
        }

        _ => DeliverySurface::DiagnosticPage,
    }
}

