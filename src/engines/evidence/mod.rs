use crate::core::{EventSource, EventType, ScoutEngine, ScoutRuntime, Severity};
use crate::errors::ScoutResult;

pub struct EvidenceEngine;

impl ScoutEngine for EvidenceEngine {
    fn name(&self) -> &'static str {
        "evidence"
    }

    fn description(&self) -> &'static str {
        "Traceable provenance for persisted SCOUT intelligence"
    }

    fn run(&self, runtime: &mut ScoutRuntime) -> ScoutResult<crate::core::EngineOutput> {
        let events = runtime.event_store().read_all()?;

        println!("SCOUT EVIDENCE");
        println!("------------------------------");
        println!();

        if events.is_empty() {
            println!("No persisted evidence is available.");
            println!();
            println!("Run an intelligence engine such as:");
            println!("  scout intercept");
            println!();

            return Ok(crate::core::EngineOutput::success(
                self.name(),
                "No persisted evidence available.",
                0,
            ));
        }

        println!("Persisted evidence records: {}", events.len());
        println!();

        for (index, event) in events.iter().enumerate() {
            println!("EVENT {}", index + 1);
            println!("────────────────────────────────");

            println!("ID:");
            println!("  {}", event.id);

            println!("Type:");
            println!("  {}", event_type_label(event.event_type));

            println!("Source:");
            println!("  {}", event_source_label(event.source));

            println!("Title:");
            println!("  {}", event.title);

            if let Some(platform) = &event.platform {
                println!("Platform:");
                println!("  {}", platform);
            }

            if let Some(channel) = &event.channel {
                println!("Channel:");
                println!("  {}", channel);
            }

            if let Some(resource) = &event.resource {
                println!("Resource:");
                println!("  {}", resource);
            }

            if let Some(resource_type) = &event.resource_type {
                println!("Resource type:");
                println!("  {}", resource_type);
            }

            if let Some(signal) = &event.signal {
                println!("Signal:");
                println!("  {}", signal);
            }

            if let Some(organization) = &event.organization {
                println!("Organization:");
                println!("  {}", organization);
            }

            if let Some(service) = &event.service {
                println!("Service:");
                println!("  {}", service);
            }

            if let Some(technology) = &event.technology {
                println!("Technology:");
                println!("  {}", technology);
            }

            if let Some(source_url) = &event.source_url {
                println!("Evidence URL:");
                println!("  {}", source_url);
            }

            if let Some(status) = event.http_status {
                println!("HTTP status:");
                println!("  {}", status);
            }

            if let Some(error_code) = &event.error_code {
                println!("Error code:");
                println!("  {}", error_code);
            }

            if let Some(endpoint) = &event.endpoint {
                println!("Endpoint:");
                println!("  {}", endpoint);
            }

            if let Some(metric) = &event.metric {
                println!("Metric:");
                println!("  {}", metric);

                if let Some(value) = event.metric_value {
                    println!("Metric value:");
                    println!("  {}", value);
                }

                if let Some(expected) = event.expected_value {
                    println!("Expected value:");
                    println!("  {}", expected);
                }
            }

            println!("Observed at:");
            println!("  {}", event.observed_at);

            println!("Severity:");
            println!("  {}", severity_label(event.severity));

            println!("Confidence:");
            println!("  {:.0}%", event.confidence * 100.0);

            println!();
        }

        Ok(crate::core::EngineOutput::success(
            self.name(),
            "SCOUT evidence inspection completed.",
            0,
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

        EventSource::ApplicationLog => "ApplicationLog",
        EventSource::Deployment => "Deployment",
        EventSource::Webhook => "Webhook",
        EventSource::ApiMonitor => "ApiMonitor",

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
