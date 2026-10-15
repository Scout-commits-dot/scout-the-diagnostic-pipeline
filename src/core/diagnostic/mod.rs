pub mod engine;
pub mod report;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum DiagnosticTarget {
    Campaign,
    LandingPage,
    SignupFunnel,
    Conversion,
    Seo,
    Content,
    Api,
    Integration,
    Sdk,
    Competitor,
    Product,
    Unknown,
}

impl DiagnosticTarget {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Campaign => "campaign",
            Self::LandingPage => "landing_page",
            Self::SignupFunnel => "signup_funnel",
            Self::Conversion => "conversion",
            Self::Seo => "seo",
            Self::Content => "content",
            Self::Api => "api",
            Self::Integration => "integration",
            Self::Sdk => "sdk",
            Self::Competitor => "competitor",
            Self::Product => "product",
            Self::Unknown => "unknown",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DiagnosticEvidence {
    pub description: String,
    pub source: String,
    pub confidence: f32,
}

impl DiagnosticEvidence {
    pub fn new(
        description: impl Into<String>,
        source: impl Into<String>,
        confidence: f32,
    ) -> Self {
        Self {
            description: description.into(),
            source: source.into(),
            confidence: confidence.clamp(0.0, 1.0),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DiagnosticHypothesis {
    pub description: String,
    pub confidence: f32,
}

impl DiagnosticHypothesis {
    pub fn new(description: impl Into<String>, confidence: f32) -> Self {
        Self {
            description: description.into(),
            confidence: confidence.clamp(0.0, 1.0),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DiagnosticRecommendation {
    pub action: String,
    pub priority: String,
}

impl DiagnosticRecommendation {
    pub fn new(action: impl Into<String>, priority: impl Into<String>) -> Self {
        Self {
            action: action.into(),
            priority: priority.into(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Diagnosis {
    /// Unique diagnosis identifier.
    pub id: String,

    /// The SCOUT event that produced this diagnosis.
    pub event_id: String,

    pub target: DiagnosticTarget,
    pub title: String,
    pub observation: String,
    pub hypothesis: DiagnosticHypothesis,
    pub evidence: Vec<DiagnosticEvidence>,
    pub recommendation: DiagnosticRecommendation,
    pub confidence: f32,
}

impl Diagnosis {
    pub fn new(
        id: impl Into<String>,
        event_id: impl Into<String>,
        target: DiagnosticTarget,
        title: impl Into<String>,
        observation: impl Into<String>,
        hypothesis: DiagnosticHypothesis,
        recommendation: DiagnosticRecommendation,
        confidence: f32,
    ) -> Self {
        Self {
            id: id.into(),
            event_id: event_id.into(),
            target,
            title: title.into(),
            observation: observation.into(),
            hypothesis,
            evidence: Vec::new(),
            recommendation,
            confidence: confidence.clamp(0.0, 1.0),
        }
    }

    pub fn add_evidence(mut self, evidence: DiagnosticEvidence) -> Self {
        self.evidence.push(evidence);
        self
    }
}