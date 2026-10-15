use crate::core::{EngineOutput, EventSource, EventType, ScoutEngine, ScoutRuntime, Severity};

use crate::errors::ScoutResult;

pub struct LedgerEngine;

impl ScoutEngine for LedgerEngine {
    fn name(&self) -> &'static str {
        "ledger"
    }

    fn description(&self) -> &'static str {
        "Persistent SCOUT event history and ledger"
    }

    fn run(&self, runtime: &mut ScoutRuntime) -> ScoutResult<EngineOutput> {
        let events = runtime.event_store().read_all()?;

        println!("SCOUT LEDGER");
        println!("------------------------------");

        if events.is_empty() {
            println!("Total events: 0");
            println!();
            println!("No persisted SCOUT events are available.");
            println!();

            return Ok(EngineOutput::success(
                self.name(),
                "SCOUT ledger contains no persisted events.",
                0,
            ));
        }

        println!("Total events: {}", events.len());
        println!();

        println!(
            "{:<5} {:<34} {:<25} {:<20} {}",
            "#", "ID", "TYPE", "SOURCE", "SEVERITY"
        );

        println!("{}", "-".repeat(100));

        for (index, event) in events.iter().enumerate() {
            println!(
                "{:<5} {:<34} {:<25} {:<20} {}",
                index + 1,
                truncate_id(&event.id, 34),
                event_type_label(event.event_type),
                event_source_label(event.source),
                severity_label(event.severity),
            );
        }

        println!();

        Ok(EngineOutput::success(
            self.name(),
            &format!("Ledger contains {} persisted events.", events.len()),
            events.len(),
        ))
    }
}

fn event_type_label(event_type: EventType) -> &'static str {
    match event_type {
        EventType::Incident => "Incident",
        EventType::IntegrationFailure => "IntegrationFailure",
        EventType::RepositoryIssue => "RepositoryIssue",
        EventType::ServiceDegradation => "ServiceDegradation",
        EventType::Outage => "Outage",
        EventType::DeveloperQuestion => "DeveloperQuestion",
        EventType::SecurityAdvisory => "SecurityAdvisory",
        EventType::DocumentationChange => "DocumentationChange",
        EventType::ApiChange => "ApiChange",

        // Marketing / business signals.
        EventType::ConversionDrop => "ConversionDrop",
        EventType::ConversionTrackingFailure => "ConversionTrackingFailure",
        EventType::FunnelDrop => "FunnelDrop",
        EventType::AttributionFailure => "AttributionFailure",
        EventType::CampaignAnomaly => "CampaignAnomaly",
        EventType::SignupAnomaly => "SignupAnomaly",

        EventType::Unknown => "Unknown",
    }
}

fn event_source_label(source: EventSource) -> &'static str {
    match source {
        EventSource::StatusPage => "StatusPage",
        EventSource::PublicForum => "PublicForum",
        EventSource::Repository => "Repository",
        EventSource::Documentation => "Documentation",
        EventSource::PublicApi => "PublicApi",
        EventSource::News => "News",
        EventSource::UserInput => "UserInput",

        // Developer sources.
        EventSource::ApplicationLog => "ApplicationLog",
        EventSource::Deployment => "Deployment",
        EventSource::Webhook => "Webhook",
        EventSource::ApiMonitor => "ApiMonitor",

        // Business / marketing sources.
        EventSource::Analytics => "Analytics",
        EventSource::CRM => "CRM",
        EventSource::CampaignPlatform => "CampaignPlatform",

        EventSource::Unknown => "Unknown",
    }
}

fn severity_label(severity: Severity) -> &'static str {
    match severity {
        Severity::Critical => "Critical",
        Severity::High => "High",
        Severity::Medium => "Medium",
        Severity::Low => "Low",
        Severity::Unknown => "Unknown",
    }
}

fn truncate_id(id: &str, max_length: usize) -> String {
    if id.len() <= max_length {
        return id.to_string();
    }

    if max_length <= 3 {
        return id[..max_length].to_string();
    }

    format!("{}...", &id[..max_length - 3])
}
