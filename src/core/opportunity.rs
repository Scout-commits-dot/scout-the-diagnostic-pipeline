
use serde::{Deserialize, Serialize};
use std::time::{SystemTime, UNIX_EPOCH};

use super::{Diagnosis, ScoutEvent};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Opportunity {
    pub id: String,

    /// Diagnosis that created this opportunity.
    pub diagnosis_id: String,

    /// Original event that produced the diagnosis.
    pub event_id: String,

    /// What SCOUT believes is worth helping with.
    pub title: String,

    pub problem: String,
    pub recommended_action: String,

    /// Who/what the opportunity relates to.
    pub organization: Option<String>,
    pub platform: Option<String>,
    pub resource: Option<String>,

    /// Preferred legitimate delivery surface.
    pub delivery_surface: DeliverySurface,

    /// Current opportunity state.
    pub status: OpportunityStatus,

    /// Confidence inherited from diagnosis.
    pub confidence: f32,

    pub created_at: u64,
}

impl Opportunity {
    pub fn from_diagnosis(diagnosis: &Diagnosis, event: &ScoutEvent) -> Self {
        Self {
            id: Self::generate_id(&diagnosis.id),

            diagnosis_id: diagnosis.id.clone(),
            event_id: event.id.clone(),

            title: diagnosis.title.clone(),
            problem: diagnosis.observation.clone(),
            recommended_action: diagnosis.recommendation.action.clone(),

            organization: event.organization.clone(),
            platform: event.platform.clone(),
            resource: event.resource.clone(),

            delivery_surface: DeliverySurface::Undetermined,
            status: OpportunityStatus::New,

            confidence: diagnosis.confidence.clamp(0.0, 1.0),

            created_at: current_timestamp(),
        }
    }

    fn generate_id(diagnosis_id: &str) -> String {
        format!("opp-{}-{}", diagnosis_id, current_timestamp())
    }

    pub fn with_delivery_surface(mut self, surface: DeliverySurface) -> Self {
        self.delivery_surface = surface;
        self
    }

    pub fn mark_ready(mut self) -> Self {
        self.status = OpportunityStatus::Ready;
        self
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub enum OpportunityStatus {
    New,
    Ready,
    DeliveryAttempted,
    Reached,
    Seen,
    Responded,
    Resolved,
    Dismissed,
    Blocked,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub enum DeliverySurface {
    /// No delivery surface has been selected yet.
    Undetermined,

    /// Public response/comment where the platform permits it.
    PublicComment,

    /// Private message where the platform/user relationship permits it.
    PrivateMessage,

    /// A user-triggered SCOUT action.
    UserTriggered,

    /// A SCOUT-hosted diagnostic/fix page.
    DiagnosticPage,

    /// A platform-supported integration/API.
    PlatformApi,

    /// Local/browser notification to the SCOUT user.
    LocalNotification,

    /// No legitimate delivery surface is currently available.
    None,
}

impl DeliverySurface {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Undetermined => "undetermined",
            Self::PublicComment => "public_comment",
            Self::PrivateMessage => "private_message",
            Self::UserTriggered => "user_triggered",
            Self::DiagnosticPage => "diagnostic_page",
            Self::PlatformApi => "platform_api",
            Self::LocalNotification => "local_notification",
            Self::None => "none",
        }
    }
}

fn current_timestamp() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}

