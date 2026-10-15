use serde::{Deserialize, Serialize};
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScoutEvent {
    pub id: String,

    // What happened?
    pub event_type: EventType,

    // Where did the signal originate?
    pub source: EventSource,

    // Human-readable event title.
    pub title: String,

    // Provenance / discovery context.
    pub platform: Option<String>,
    pub channel: Option<String>,
    pub resource: Option<String>,
    pub resource_type: Option<String>,
    pub signal: Option<String>,

    // Human identity from the source platform.
    #[serde(default)]
    pub author_username: Option<String>,

    #[serde(default)]
    pub author_url: Option<String>,

    // Business context.
    pub organization: Option<String>,
    pub service: Option<String>,
    pub technology: Option<String>,

    // Diagnostic context.
    pub severity: Severity,
    pub source_url: Option<String>,

    // Technical details.
    pub http_status: Option<u16>,
    pub error_code: Option<String>,
    pub endpoint: Option<String>,

    // Business/marketing context.
    pub metric: Option<String>,
    pub metric_value: Option<f64>,
    pub expected_value: Option<f64>,

    // Timing.
    pub observed_at: u64,

    // How strongly SCOUT believes this signal.
    pub confidence: f32,
}

impl ScoutEvent {
    pub fn new(
        id: impl Into<String>,
        event_type: EventType,
        source: EventSource,
        title: impl Into<String>,
    ) -> Self {
        Self {
            id: id.into(),
            event_type,
            source,
            title: title.into(),

            platform: None,
            channel: None,
            resource: None,
            resource_type: None,
            signal: None,
            author_username: None,
            author_url: None,

            organization: None,
            service: None,
            technology: None,

            severity: Severity::Unknown,
            source_url: None,

            http_status: None,
            error_code: None,
            endpoint: None,

            metric: None,
            metric_value: None,
            expected_value: None,

            observed_at: current_timestamp(),

            confidence: 0.0,
        }
    }

    pub fn generate_id() -> String {
        let timestamp = current_timestamp();

        let unique_part = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .subsec_nanos();

        format!("evt-{timestamp}-{unique_part:08x}")
    }

    pub fn with_organization(mut self, organization: impl Into<String>) -> Self {
        self.organization = Some(organization.into());
        self
    }

    pub fn with_platform(mut self, platform: impl Into<String>) -> Self {
        self.platform = Some(platform.into());
        self
    }

    pub fn with_channel(mut self, channel: impl Into<String>) -> Self {
        self.channel = Some(channel.into());
        self
    }

    pub fn with_resource(mut self, resource: impl Into<String>) -> Self {
        self.resource = Some(resource.into());
        self
    }

    pub fn with_resource_type(mut self, resource_type: impl Into<String>) -> Self {
        self.resource_type = Some(resource_type.into());
        self
    }

    pub fn with_signal(mut self, signal: impl Into<String>) -> Self {
        self.signal = Some(signal.into());
        self
    }

    pub fn with_author_username(mut self, username: impl Into<String>) -> Self {
    self.author_username = Some(username.into());
    self
    }

    pub fn with_author_url(mut self, url: impl Into<String>) -> Self {
    self.author_url = Some(url.into());
    self
   }

    pub fn with_service(mut self, service: impl Into<String>) -> Self {
        self.service = Some(service.into());
        self
    }

    pub fn with_technology(mut self, technology: impl Into<String>) -> Self {
        self.technology = Some(technology.into());
        self
    }

    pub fn with_severity(mut self, severity: Severity) -> Self {
        self.severity = severity;
        self
    }

    pub fn with_source_url(mut self, source_url: impl Into<String>) -> Self {
        self.source_url = Some(source_url.into());
        self
    }

    pub fn with_http_status(mut self, status: u16) -> Self {
        self.http_status = Some(status);
        self
    }

    pub fn with_error_code(mut self, error_code: impl Into<String>) -> Self {
        self.error_code = Some(error_code.into());
        self
    }

    pub fn with_endpoint(mut self, endpoint: impl Into<String>) -> Self {
        self.endpoint = Some(endpoint.into());
        self
    }

    pub fn with_metric(mut self, metric: impl Into<String>, value: f64, expected: f64) -> Self {
        self.metric = Some(metric.into());
        self.metric_value = Some(value);
        self.expected_value = Some(expected);
        self
    }

    pub fn with_confidence(mut self, confidence: f32) -> Self {
        self.confidence = confidence.clamp(0.0, 1.0);
        self
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub enum EventType {
    Incident,
    IntegrationFailure,
    RepositoryIssue,
    ServiceDegradation,
    Outage,
    DeveloperQuestion,
    SecurityAdvisory,
    DocumentationChange,
    ApiChange,

    // Marketing/business signals.
    ConversionDrop,
    ConversionTrackingFailure,
    FunnelDrop,
    AttributionFailure,
    CampaignAnomaly,
    SignupAnomaly,

    Unknown,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub enum EventSource {
    StatusPage,
    PublicForum,
    Repository,
    Documentation,
    PublicApi,
    News,
    UserInput,

    // Developer sources.
    ApplicationLog,
    Deployment,
    Webhook,
    ApiMonitor,

    // Business sources.
    Analytics,
    CRM,
    CampaignPlatform,

    Unknown,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub enum Severity {
    Critical,
    High,
    Medium,
    Low,
    Unknown,
}

fn current_timestamp() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}
