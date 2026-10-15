use crate::core::{
    DiagnosticEvidence,
    DiagnosticHypothesis,
    DiagnosticRecommendation,
    DiagnosticTarget,
    Diagnosis,
    EngineOutput,
    EventType,
    ScoutEngine,
    ScoutEvent,
    ScoutRuntime,
};

use crate::errors::ScoutResult;

pub struct DiagnosticEngine;

impl ScoutEngine for DiagnosticEngine {
    fn name(&self) -> &'static str {
        "diagnose"
    }

    fn description(&self) -> &'static str {
        "Convert persisted SCOUT events into traceable diagnoses"
    }

    fn run(&self, runtime: &mut ScoutRuntime) -> ScoutResult<EngineOutput> {
        let events = runtime.event_store().read_all()?;

        println!("SCOUT DIAGNOSIS");
        println!("------------------------------");
        println!();

        if events.is_empty() {
            println!("No persisted events available.");
            println!();
            println!("Run:");
            println!("  scout intercept");

            return Ok(EngineOutput::success(
                self.name(),
                "No events available for diagnosis.",
                0,
            ));
        }

        let mut diagnoses_created = 0;
        let mut already_diagnosed = 0;
        let mut unsupported_events = 0;

        for event in &events {
            // ====================================================
            // IDEMPOTENCY CHECK
            // ====================================================

            if runtime
                .event_store()
                .find_diagnosis_by_event_id(&event.id)?
                .is_some()
            {
                already_diagnosed += 1;
                continue;
            }

            // ====================================================
            // DIAGNOSE EVENT
            // ====================================================

            let diagnosis = match diagnose_event(event) {
                Some(diagnosis) => diagnosis,

                None => {
                    unsupported_events += 1;
                    continue;
                }
            };

            runtime.add_diagnosis(diagnosis.clone())?;

            println!("DIAGNOSIS {}", diagnosis.id);
            println!("Event:       {}", diagnosis.event_id);
            println!("Target:      {}", diagnosis.target.as_str());
            println!("Title:       {}", diagnosis.title);
            println!("Observation: {}", diagnosis.observation);
            println!(
                "Hypothesis:  {}",
                diagnosis.hypothesis.description
            );
            println!(
                "Recommendation: {}",
                diagnosis.recommendation.action
            );
            println!(
                "Confidence: {:.0}%",
                diagnosis.confidence * 100.0
            );
            println!();

            diagnoses_created += 1;
        }

        println!("Events examined:       {}", events.len());
        println!("New diagnoses created: {}", diagnoses_created);
        println!("Already diagnosed:     {}", already_diagnosed);
        println!("Unsupported events:    {}", unsupported_events);

        Ok(EngineOutput::success(
            self.name(),
            format!(
                "SCOUT created {} new diagnoses; {} events were already diagnosed.",
                diagnoses_created,
                already_diagnosed
            ),
            diagnoses_created,
        ))
    }
}

pub fn diagnose_event(event: &ScoutEvent) -> Option<Diagnosis> {
    let id = format!("diag-{}", event.id);

    match event.event_type {
        EventType::ConversionDrop => Some(
            Diagnosis::new(
                id,
                event.id.clone(),
                DiagnosticTarget::Conversion,
                "Conversion performance is below expected baseline",
                format!(
                    "Observed conversion metric is below the expected value for {}.",
                    event
                        .resource
                        .as_deref()
                        .unwrap_or("the affected resource")
                ),
                DiagnosticHypothesis::new(
                    "The conversion path may be experiencing a performance or measurement problem.",
                    event.confidence,
                ),
                DiagnosticRecommendation::new(
                    "Inspect conversion tracking, landing-page behavior, and downstream funnel completion.",
                    "high",
                ),
                event.confidence,
            )
            .add_evidence(DiagnosticEvidence::new(
                event.title.clone(),
                event
                    .source_url
                    .clone()
                    .unwrap_or_else(|| format!("{:?}", event.source)),
                event.confidence,
            )),
        ),

        EventType::SignupAnomaly => Some(
            Diagnosis::new(
                id,
                event.id.clone(),
                DiagnosticTarget::SignupFunnel,
                "Signup activity is not translating into expected conversions",
                format!(
                    "Observed signup-to-conversion performance is below the expected baseline for {}.",
                    event
                        .resource
                        .as_deref()
                        .unwrap_or("the signup flow")
                ),
                DiagnosticHypothesis::new(
                    "A downstream signup or conversion step may be losing otherwise valid users.",
                    event.confidence,
                ),
                DiagnosticRecommendation::new(
                    "Inspect the signup-to-conversion path, validation steps, tracking events, and downstream handoff.",
                    "high",
                ),
                event.confidence,
            )
            .add_evidence(DiagnosticEvidence::new(
                event.title.clone(),
                event
                    .source_url
                    .clone()
                    .unwrap_or_else(|| format!("{:?}", event.source)),
                event.confidence,
            )),
        ),

        EventType::IntegrationFailure => Some(
            Diagnosis::new(
                id,
                event.id.clone(),
                DiagnosticTarget::Integration,
                "Integration failure may be affecting measurement",
                format!(
                    "An integration signal was observed with HTTP status {:?} and error code {}.",
                    event.http_status,
                    event.error_code.as_deref().unwrap_or("unknown")
                ),
                DiagnosticHypothesis::new(
                    "A regression in the external measurement integration may be preventing expected conversion data from being recorded.",
                    event.confidence,
                ),
                DiagnosticRecommendation::new(
                    "Inspect the affected API endpoint, authentication/configuration, request payload, and recent integration changes.",
                    "high",
                ),
                event.confidence,
            )
            .add_evidence(DiagnosticEvidence::new(
                event.title.clone(),
                event
                    .source_url
                    .clone()
                    .unwrap_or_else(|| format!("{:?}", event.source)),
                event.confidence,
            )),
        ),

        EventType::FunnelDrop => Some(
            Diagnosis::new(
                id,
                event.id.clone(),
                DiagnosticTarget::SignupFunnel,
                "Funnel completion is below expected performance",
                format!(
                    "Observed funnel completion is below the expected baseline for {}.",
                    event
                        .resource
                        .as_deref()
                        .unwrap_or("the conversion funnel")
                ),
                DiagnosticHypothesis::new(
                    "One or more downstream funnel stages may be introducing excessive abandonment.",
                    event.confidence,
                ),
                DiagnosticRecommendation::new(
                    "Inspect each funnel stage for increased abandonment, broken transitions, tracking gaps, or performance regressions.",
                    "medium",
                ),
                event.confidence,
            )
            .add_evidence(DiagnosticEvidence::new(
                event.title.clone(),
                event
                    .source_url
                    .clone()
                    .unwrap_or_else(|| format!("{:?}", event.source)),
                event.confidence,
            )),
        ),

        EventType::AttributionFailure => Some(
            Diagnosis::new(
                id,
                event.id.clone(),
                DiagnosticTarget::Campaign,
                "Attribution data may be under-reporting successful actions",
                format!(
                    "An attribution anomaly was detected in {}.",
                    event
                        .resource
                        .as_deref()
                        .unwrap_or("the attribution pipeline")
                ),
                DiagnosticHypothesis::new(
                    "Attribution or event instrumentation may be losing valid conversion signals.",
                    event.confidence,
                ),
                DiagnosticRecommendation::new(
                    "Compare source events against recorded conversions and inspect attribution instrumentation and event delivery.",
                    "medium",
                ),
                event.confidence,
            )
            .add_evidence(DiagnosticEvidence::new(
                event.title.clone(),
                event
                    .source_url
                    .clone()
                    .unwrap_or_else(|| format!("{:?}", event.source)),
                event.confidence,
            )),
        ),

          EventType::RepositoryIssue => Some(
    Diagnosis::new(
        id,
        event.id.clone(),
        DiagnosticTarget::Product,
        "User-reported repository issue",
        event.signal.clone().unwrap_or_else(|| {
            "A GitHub repository issue was reported by the source user.".to_string()
        }),
        DiagnosticHypothesis::new(
            "The reported issue requires repository-level technical investigation and reproduction.",
            event.confidence,
        ),
        DiagnosticRecommendation::new(
            "Review the reported problem, reproduce it when possible, and determine an appropriate technical resolution.",
            "medium",
        ),
        event.confidence,
    )
    .add_evidence(DiagnosticEvidence::new(
        "The problem was reported directly in a GitHub repository issue.",
        event.source_url.clone().unwrap_or_else(|| {
            "unknown".to_string()
        }),
        event.confidence,
    ))
),

        _ => None,
    }
}