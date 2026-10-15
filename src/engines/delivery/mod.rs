use crate::core::{
    DeliveryAttempt,
    DeliverySurface,
    DeliveryStatus,
    EngineOutput,
    OpportunityStatus,
    ScoutEngine,
    ScoutRuntime,
};

use crate::errors::ScoutResult;

pub struct DeliveryEngine;

impl ScoutEngine for DeliveryEngine {
    fn name(&self) -> &'static str {
        "delivery"
    }

    fn description(&self) -> &'static str {
        "Plan and record legitimate delivery actions for SCOUT opportunities"
    }

    fn run(&self, runtime: &mut ScoutRuntime) -> ScoutResult<EngineOutput> {
        let opportunities = runtime.opportunity_store().read_all()?;

        println!("SCOUT DELIVERY");
        println!("------------------------------");
        println!();

        if opportunities.is_empty() {
            println!("No opportunities available.");
            println!();
            println!("Run:");
            println!("  scout opportunity");

            return Ok(EngineOutput::success(
                self.name(),
                "No opportunities available for delivery.",
                0,
            ));
        }

        let mut created = 0;
        let mut already_attempted = 0;
        let mut blocked = 0;
        let mut not_available = 0;

        for opportunity in opportunities {
            // ====================================================
            // IDEMPOTENCY
            // ====================================================

            if runtime
                .delivery_store()
                .exists_for_opportunity(&opportunity.id)?
            {
                already_attempted += 1;
                continue;
            }

            // ====================================================
            // DETERMINE DELIVERY
            // ====================================================

            let mut delivery = DeliveryAttempt::new(
                opportunity.id.clone(),
                opportunity.delivery_surface,
            );

            if let Some(platform) = &opportunity.platform {
                delivery = delivery.with_platform(platform.clone());
            }

            let destination = opportunity
                .resource
                .clone()
                .or_else(|| opportunity.organization.clone());

            if let Some(destination) = destination {
                delivery = delivery.with_destination(destination);
            }

            let message = build_delivery_message(&opportunity);

            delivery = delivery.with_message(message);

            // ====================================================
            // DELIVERY POLICY
            // ====================================================

            match opportunity.delivery_surface {
                DeliverySurface::UserTriggered => {
                    delivery = delivery.mark_sent();

                    println!("ACTION {}", delivery.id);
                    println!("Opportunity: {}", opportunity.id);
                    println!("Surface:     user_triggered");
                    println!("Status:      sent");
                    println!("Message:     {}", delivery.message.as_deref().unwrap_or(""));
                    println!();

                    created += 1;
                }

                DeliverySurface::DiagnosticPage => {
                    delivery = delivery.mark_sent();

                    println!("ACTION {}", delivery.id);
                    println!("Opportunity: {}", opportunity.id);
                    println!("Surface:     diagnostic_page");
                    println!("Status:      sent");
                    println!("Message:     {}", delivery.message.as_deref().unwrap_or(""));
                    println!();

                    created += 1;
                }

                DeliverySurface::LocalNotification => {
                    delivery = delivery.mark_sent();

                    println!("ACTION {}", delivery.id);
                    println!("Opportunity: {}", opportunity.id);
                    println!("Surface:     local_notification");
                    println!("Status:      sent");
                    println!("Message:     {}", delivery.message.as_deref().unwrap_or(""));
                    println!();

                    created += 1;
                }

                DeliverySurface::PlatformApi
                | DeliverySurface::PublicComment
                | DeliverySurface::PrivateMessage => {
                    delivery = delivery.mark_blocked(
                        "No verified platform delivery connector is available yet.",
                    );

                    blocked += 1;

                    println!("ACTION {}", delivery.id);
                    println!("Opportunity: {}", opportunity.id);
                    println!(
                        "Surface:     {}",
                        opportunity.delivery_surface.as_str()
                    );
                    println!("Status:      blocked");
                    println!(
                        "Reason:      {}",
                        delivery.error.as_deref().unwrap_or("")
                    );
                    println!();
                }

                DeliverySurface::Undetermined => {
                    delivery.status = DeliveryStatus::NotAvailable;
                    delivery.error = Some(
                        "No legitimate delivery surface has been determined."
                            .to_string(),
                    );

                    not_available += 1;

                    println!("ACTION {}", delivery.id);
                    println!("Opportunity: {}", opportunity.id);
                    println!("Surface:     undetermined");
                    println!("Status:      not_available");
                    println!();
                }

                DeliverySurface::None => {
                    delivery.status = DeliveryStatus::NotAvailable;
                    delivery.error = Some(
                        "No legitimate delivery surface is available."
                            .to_string(),
                    );

                    not_available += 1;

                    println!("ACTION {}", delivery.id);
                    println!("Opportunity: {}", opportunity.id);
                    println!("Surface:     none");
                    println!("Status:      not_available");
                    println!();
                }
            }

            runtime.delivery_store().append(&delivery)?;
            created += match delivery.status {
                DeliveryStatus::Blocked
                | DeliveryStatus::NotAvailable => 0,
                _ => 0,
            };
        }

        println!("SCOUT DELIVERY SUMMARY");
        println!("------------------------------");
        println!("New delivery records: {}", created);
        println!("Already attempted:    {}", already_attempted);
        println!("Blocked:              {}", blocked);
        println!("Not available:        {}", not_available);

        Ok(EngineOutput::success(
            self.name(),
            format!(
                "SCOUT processed delivery for {} opportunities; {} were blocked.",
                created, blocked
            ),
            created,
        ))
    }
}

fn build_delivery_message(
    opportunity: &crate::core::Opportunity,
) -> String {
    format!(
        "SCOUT detected: {}. Problem: {}. Recommended action: {}",
        opportunity.title,
        opportunity.problem,
        opportunity.recommended_action
    )
}