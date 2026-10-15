use std::collections::HashSet;

use crate::core::{EngineOutput, EventSource, EventType, ScoutEngine, ScoutRuntime, Severity};

use crate::errors::ScoutResult;

pub struct AuditEngine;

impl ScoutEngine for AuditEngine {
    fn name(&self) -> &'static str {
        "audit"
    }

    fn description(&self) -> &'static str {
        "Diagnostic analysis of persisted SCOUT intelligence"
    }

    fn run(&self, runtime: &mut ScoutRuntime) -> ScoutResult<EngineOutput> {
        let events = runtime.event_store().read_all()?;

        println!("SCOUT DIAGNOSIS");
        println!("════════════════════════════════════════");
        println!();

        /*
         * ============================================================
         * EMPTY LEDGER
         * ============================================================
         */

        if events.is_empty() {
            println!("Target:");
            println!("  system");
            println!();

            println!("Observation:");
            println!("  No persisted intelligence is available for diagnosis.");
            println!();

            println!("Recommended action:");
            println!("  Run an intelligence engine such as `scout intercept` first.");
            println!();

            println!("Priority:");
            println!("  Low");

            return Ok(EngineOutput::success(
                self.name(),
                "No persisted events available for diagnosis.",
                0,
            ));
        }

        /*
         * ============================================================
         * BASIC EVENT METRICS
         * ============================================================
         */

        let total_events = events.len();

        const CORRELATION_WINDOW_SECONDS: u64 = 5 * 60;

        let incident_count = events
            .iter()
            .filter(|event| {
                matches!(
                    event.event_type,
                    EventType::Incident
                        | EventType::IntegrationFailure
                        | EventType::RepositoryIssue
                        | EventType::ServiceDegradation
                        | EventType::Outage
                )
            })
            .count();

        let high_severity = events
            .iter()
            .filter(|event| matches!(event.severity, Severity::Critical | Severity::High))
            .count();

        let critical_count = events
            .iter()
            .filter(|event| matches!(event.severity, Severity::Critical))
            .count();

        let low_confidence = events
            .iter()
            .filter(|event| event.confidence < 0.70)
            .count();

        let unique_sources = events
            .iter()
            .map(|event| format!("{:?}", event.source))
            .collect::<HashSet<_>>()
            .len();

        /*
         * ============================================================
         * TEMPORAL CORRELATION
         *
         * Determines whether any two persisted events occurred
         * within the diagnostic correlation window.
         * ============================================================
         */

        let mut temporal_correlation = false;

        for i in 0..events.len() {
            for j in (i + 1)..events.len() {
                let first = &events[i];
                let second = &events[j];

                let time_difference = first.observed_at.abs_diff(second.observed_at);

                if time_difference <= CORRELATION_WINDOW_SECONDS {
                    temporal_correlation = true;
                    break;
                }
            }

            if temporal_correlation {
                break;
            }
        }

        /*
         * ============================================================
         * API / INTEGRATION CORRELATION
         *
         * IMPORTANT:
         * An event must NEVER correlate with itself.
         *
         * We therefore store the actual indexes of two distinct
         * persisted events.
         * ============================================================
         */

        let mut api_integration_correlation: Option<(usize, usize)> = None;

        for (integration_index, integration_event) in events.iter().enumerate() {
            if !matches!(integration_event.event_type, EventType::IntegrationFailure) {
                continue;
            }

            for (api_index, api_event) in events.iter().enumerate() {
                /*
                 * Never correlate an event with itself.
                 */
                if integration_index == api_index {
                    continue;
                }

                if !matches!(api_event.source, EventSource::PublicApi) {
                    continue;
                }

                let time_difference = integration_event
                    .observed_at
                    .abs_diff(api_event.observed_at);

                if time_difference <= CORRELATION_WINDOW_SECONDS {
                    api_integration_correlation = Some((integration_index, api_index));

                    break;
                }
            }

            if api_integration_correlation.is_some() {
                break;
            }
        }

        /*
         * ============================================================
         * EVENT-TYPE SIGNAL DETECTION
         * ============================================================
         */

        let integration_failures = events
            .iter()
            .filter(|event| matches!(event.event_type, EventType::IntegrationFailure))
            .count();

        let api_changes = events
            .iter()
            .filter(|event| matches!(event.event_type, EventType::ApiChange))
            .count();

        let conversion_drops = events
            .iter()
            .filter(|event| matches!(event.event_type, EventType::ConversionDrop))
            .count();

        let conversion_tracking_failures = events
            .iter()
            .filter(|event| matches!(event.event_type, EventType::ConversionTrackingFailure))
            .count();

        let funnel_drops = events
            .iter()
            .filter(|event| matches!(event.event_type, EventType::FunnelDrop))
            .count();

        let attribution_failures = events
            .iter()
            .filter(|event| matches!(event.event_type, EventType::AttributionFailure))
            .count();

        let campaign_anomalies = events
            .iter()
            .filter(|event| matches!(event.event_type, EventType::CampaignAnomaly))
            .count();

        let signup_anomalies = events
            .iter()
            .filter(|event| matches!(event.event_type, EventType::SignupAnomaly))
            .count();

        let service_degradations = events
            .iter()
            .filter(|event| matches!(event.event_type, EventType::ServiceDegradation))
            .count();

        /*
         * ============================================================
         * EVENT-SOURCE SIGNAL DETECTION
         * ============================================================
         */

        let deployment_signals = events
            .iter()
            .filter(|event| matches!(event.source, EventSource::Deployment))
            .count();

        let public_api_signals = events
            .iter()
            .filter(|event| matches!(event.source, EventSource::PublicApi))
            .count();

        let analytics_signals = events
            .iter()
            .filter(|event| matches!(event.source, EventSource::Analytics))
            .count();

        let campaign_platform_signals = events
            .iter()
            .filter(|event| matches!(event.source, EventSource::CampaignPlatform))
            .count();

        /*
         * ============================================================
         * DIAGNOSTIC CLASSIFICATION
         *
         * Order matters.
         *
         * Specific correlated patterns are evaluated before generic
         * operational activity.
         * ============================================================
         */

        let mut target = "system / incident intelligence";
        let mut observation = String::new();
        let mut hypothesis = String::new();
        let mut recommendation = String::new();
        let mut priority = "Low";
        let mut confidence = 0.84;

        /*
         * ------------------------------------------------------------
         * 1. API / INTEGRATION REGRESSION
         * ------------------------------------------------------------
         */

        if integration_failures > 0
            && (public_api_signals > 0 || api_changes > 0)
            && temporal_correlation
        {
            target = "integration / API reliability";

            observation = format!(
                "{} integration failure(s) and {} Public API signal(s) \
                 occurred within a five-minute diagnostic window.",
                integration_failures, public_api_signals
            );

            hypothesis = "A correlated integration or API reliability regression may be \
                 affecting downstream systems and reported outcomes."
                .to_string();

            recommendation = "Inspect API integrations, event delivery, authentication, \
                 webhooks, and downstream measurement before changing operational \
                 or acquisition strategy."
                .to_string();

            priority = if critical_count > 0 {
                "Critical"
            } else {
                "High"
            };

            confidence = 0.93;
        }
        /*
         * ------------------------------------------------------------
         * 2. CONVERSION MEASUREMENT REGRESSION
         * ------------------------------------------------------------
         */
        else if conversion_tracking_failures > 0
            || (conversion_drops > 0 && analytics_signals > 0)
        {
            target = "conversion / measurement";

            observation = format!(
                "{} conversion-drop signal(s), {} tracking-failure signal(s), \
                 and {} analytics signal(s) are present.",
                conversion_drops, conversion_tracking_failures, analytics_signals
            );

            hypothesis = "A conversion measurement or instrumentation regression may be \
                 distorting reported conversion performance."
                .to_string();

            recommendation = "Verify conversion events, analytics instrumentation, tracking \
                 tags, server-side events, and attribution before changing campaign \
                 or acquisition strategy."
                .to_string();

            priority = if high_severity > 0 { "High" } else { "Medium" };

            confidence = 0.91;
        }
        /*
         * ------------------------------------------------------------
         * 3. FUNNEL REGRESSION
         * ------------------------------------------------------------
         */
        else if funnel_drops > 0 && (conversion_drops > 0 || signup_anomalies > 0) {
            target = "signup funnel / conversion";

            observation = format!(
                "{} funnel-drop signal(s), {} conversion-drop signal(s), \
                 and {} signup anomaly signal(s) are present.",
                funnel_drops, conversion_drops, signup_anomalies
            );

            hypothesis = "A regression may exist at one or more stages of the signup or \
                 conversion funnel."
                .to_string();

            recommendation = "Trace the funnel stage-by-stage from landing page through signup \
                 and conversion, then identify the first stage where expected \
                 progression breaks."
                .to_string();

            priority = if high_severity > 0 { "High" } else { "Medium" };

            confidence = 0.90;
        }
        /*
         * ------------------------------------------------------------
         * 4. ATTRIBUTION / CAMPAIGN CORRELATION
         * ------------------------------------------------------------
         */
        else if attribution_failures > 0
            || (campaign_anomalies > 0 && campaign_platform_signals > 0)
        {
            target = "campaign / attribution";

            observation = format!(
                "{} attribution failure(s), {} campaign anomaly signal(s), \
                 and {} campaign-platform signal(s) are present.",
                attribution_failures, campaign_anomalies, campaign_platform_signals
            );

            hypothesis = "Campaign performance may be distorted by attribution or campaign \
                 measurement problems rather than an actual demand change."
                .to_string();

            recommendation = "Validate attribution windows, tracking parameters, campaign \
                 integrations, conversion imports, and source-of-truth metrics \
                 before reallocating campaign spend."
                .to_string();

            priority = if high_severity > 0 { "High" } else { "Medium" };

            confidence = 0.89;
        }
        /*
         * ------------------------------------------------------------
         * 5. DEPLOYMENT / SERVICE REGRESSION
         * ------------------------------------------------------------
         */
        else if deployment_signals > 0 && service_degradations > 0 {
            target = "deployment / service reliability";

            observation = format!(
                "{} deployment signal(s) and {} service-degradation signal(s) \
                 are present.",
                deployment_signals, service_degradations
            );

            hypothesis = "A recent deployment may be associated with a downstream service \
                 degradation."
                .to_string();

            recommendation = "Compare deployment timing against error rates, latency, failed \
                 requests, conversion events, and affected endpoints before \
                 changing product or marketing strategy."
                .to_string();

            priority = if critical_count > 0 {
                "Critical"
            } else {
                "High"
            };

            confidence = 0.92;
        }
        /*
         * ------------------------------------------------------------
         * 6. GENERIC HIGH-SEVERITY INCIDENT
         * ------------------------------------------------------------
         */
        else if high_severity > 0 {
            target = "system / incident intelligence";

            observation = format!(
                "{} persisted operational signal(s) have been observed, \
                 including {} High/Critical event(s).",
                incident_count, high_severity
            );

            hypothesis = "High-priority operational signals require immediate diagnostic \
                 review before downstream business or marketing decisions are made."
                .to_string();

            recommendation = "Inspect High/Critical events individually, identify affected \
                 services or integrations, and verify whether business metrics \
                 were affected before changing operational strategy."
                .to_string();

            priority = if critical_count > 0 {
                "Critical"
            } else {
                "High"
            };

            confidence = 0.90;
        }
        /*
         * ------------------------------------------------------------
         * 7. LOW-CONFIDENCE SIGNALS
         * ------------------------------------------------------------
         */
        else if low_confidence > 0 {
            target = "signal validation";

            observation = format!(
                "{} persisted event(s) are available, including {} \
                 low-confidence signal(s).",
                total_events, low_confidence
            );

            hypothesis = "Some observed signals may represent incomplete or weak evidence \
                 and require validation before a reliable diagnosis can be made."
                .to_string();

            recommendation = "Validate low-confidence signals against their original sources \
                 and enrich the event record before taking corrective action."
                .to_string();

            priority = "Medium";
            confidence = 0.72;
        }
        /*
         * ------------------------------------------------------------
         * 8. GENERAL OBSERVATION
         * ------------------------------------------------------------
         */
        else {
            observation = format!(
                "{} persisted signal(s) have been observed across {} event \
                 source(s), without a confirmed high-severity regression.",
                total_events, unique_sources
            );

            hypothesis = "Persisted intelligence currently indicates activity without \
                 sufficient evidence of a confirmed operational or marketing \
                 regression."
                .to_string();

            recommendation = "Continue collecting signals and inspect recurring patterns \
                 before taking corrective action."
                .to_string();

            priority = "Low";
            confidence = 0.84;
        }

        /*
         * ============================================================
         * OUTPUT
         * ============================================================
         */

        println!("Target:");
        println!("  {}", target);
        println!();

        println!("Observation:");
        println!("  {}", observation);
        println!();

        println!("Hypothesis:");
        println!("  {}", hypothesis);
        println!();

        println!("Confidence:");
        println!("  {:.0}%", confidence * 100.0);
        println!();

        /*
         * ============================================================
         * EVIDENCE
         * ============================================================
         */

        println!("Evidence:");

        println!(
            "  1. {} persisted event(s) are available in the SCOUT ledger.",
            total_events
        );
        println!("     Source: SCOUT Ledger | Confidence: 100%");

        println!(
            "  2. {} distinct event source(s) are represented.",
            unique_sources
        );
        println!("     Source: SCOUT Event Store | Confidence: 95%");

        println!("  3. {} High/Critical event(s) are present.", high_severity);
        println!("     Source: SCOUT Severity Model | Confidence: 92%");

        let mut evidence_number = 4;

        if integration_failures > 0 {
            println!(
                "  {}. {} IntegrationFailure event(s) detected.",
                evidence_number, integration_failures
            );
            println!("     Source: SCOUT Event Correlation | Confidence: 94%");

            evidence_number += 1;
        }

        if conversion_tracking_failures > 0 {
            println!(
                "  {}. {} ConversionTrackingFailure event(s) detected.",
                evidence_number, conversion_tracking_failures
            );
            println!("     Source: SCOUT Measurement Correlation | Confidence: 94%");

            evidence_number += 1;
        }

        if funnel_drops > 0 {
            println!(
                "  {}. {} FunnelDrop event(s) detected.",
                evidence_number, funnel_drops
            );
            println!("     Source: SCOUT Funnel Correlation | Confidence: 91%");

            evidence_number += 1;
        }

        if attribution_failures > 0 {
            println!(
                "  {}. {} AttributionFailure event(s) detected.",
                evidence_number, attribution_failures
            );
            println!("     Source: SCOUT Attribution Correlation | Confidence: 91%");

            evidence_number += 1;
        }

        if deployment_signals > 0 && service_degradations > 0 {
            println!(
                "  {}. Deployment and ServiceDegradation signals are both present.",
                evidence_number
            );
            println!("     Source: SCOUT Deployment Correlation | Confidence: 92%");

            evidence_number += 1;
        }

        /*
         * ============================================================
         * CORRELATED PROVENANCE
         * ============================================================
         */

        if let Some((integration_index, api_index)) = api_integration_correlation {
            let integration_event = &events[integration_index];
            let api_event = &events[api_index];

            println!(
                "  {}. IntegrationFailure and Public API events occurred \
                 within a five-minute diagnostic window.",
                evidence_number
            );

            println!("     Source: SCOUT Temporal Correlation | Confidence: 89%");

            println!();

            println!("     Correlated provenance:");

            println!("       Integration event:");
            println!("         Event ID: {}", integration_event.id);
            println!("         Type: {:?}", integration_event.event_type);
            println!("         Source: {:?}", integration_event.source);

            if let Some(platform) = &integration_event.platform {
                println!("         Platform: {}", platform);
            }

            if let Some(channel) = &integration_event.channel {
                println!("         Channel: {}", channel);
            }

            if let Some(resource) = &integration_event.resource {
                println!("         Resource: {}", resource);
            }

            if let Some(resource_type) = &integration_event.resource_type {
                println!("         Resource type: {}", resource_type);
            }

            if let Some(signal) = &integration_event.signal {
                println!("         Signal: {}", signal);
            }

            println!();

            println!("       Public API event:");
            println!("         Event ID: {}", api_event.id);
            println!("         Type: {:?}", api_event.event_type);
            println!("         Source: {:?}", api_event.source);

            if let Some(platform) = &api_event.platform {
                println!("         Platform: {}", platform);
            }

            if let Some(channel) = &api_event.channel {
                println!("         Channel: {}", channel);
            }

            if let Some(resource) = &api_event.resource {
                println!("         Resource: {}", resource);
            }

            if let Some(resource_type) = &api_event.resource_type {
                println!("         Resource type: {}", resource_type);
            }

            if let Some(signal) = &api_event.signal {
                println!("         Signal: {}", signal);
            }
        }

        println!();

        /*
         * ============================================================
         * RECOMMENDED ACTION
         * ============================================================
         */

        println!("Recommended action:");
        println!("  {}", recommendation);
        println!();

        println!("Priority:");
        println!("  {}", priority);

        Ok(EngineOutput::success(
            self.name(),
            "SCOUT Audit diagnosis generated from correlated persisted intelligence.",
            0,
        ))
    }
}
