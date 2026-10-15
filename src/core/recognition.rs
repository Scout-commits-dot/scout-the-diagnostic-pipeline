use serde::{Deserialize, Serialize};
use std::time::{SystemTime, UNIX_EPOCH};

/// Records an attempt by SCOUT to become recognizable to a developer,
/// and the evidence that may later establish recognition.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Recognition {
    pub id: String,

    /// Original SCOUT event that led to this recognition opportunity.
    pub event_id: String,

    /// Optional opportunity associated with the recognition.
    pub opportunity_id: Option<String>,

    /// Platform where recognition is taking place.
    pub platform: Option<String>,

    /// Developer SCOUT is interacting with.
    pub developer_username: Option<String>,

    /// Public profile URL of the developer.
    pub developer_url: Option<String>,

    /// SCOUT identity used for the interaction.
    pub scout_username: Option<String>,

    /// What kind of recognition interaction occurred.
    pub interaction_type: RecognitionInteractionType,

    /// Current recognition state.
    pub status: RecognitionStatus,

    /// Whether there is actual evidence that the developer recognized SCOUT.
    pub recognized: bool,

    /// When recognition was established, if it has been established.
    pub recognized_at: Option<u64>,

    /// Evidence supporting the recognition state.
    pub evidence: Option<String>,

    pub created_at: u64,
}

impl Recognition {
    pub fn new(event_id: String) -> Self {
        let timestamp = current_timestamp();

        Self {
            id: format!("recognition-{}-{}", event_id, timestamp),

            event_id,
            opportunity_id: None,

            platform: None,

            developer_username: None,
            developer_url: None,

            scout_username: None,

            interaction_type: RecognitionInteractionType::None,

            status: RecognitionStatus::Opportunity,

            recognized: false,
            recognized_at: None,
            evidence: None,

            created_at: timestamp,
        }
    }

    pub fn mark_interaction_attempted(
        mut self,
        interaction_type: RecognitionInteractionType,
    ) -> Self {
        self.interaction_type = interaction_type;
        self.status = RecognitionStatus::InteractionAttempted;
        self
    }

    pub fn mark_recognized(
        mut self,
        evidence: impl Into<String>,
    ) -> Self {
        let timestamp = current_timestamp();

        self.status = RecognitionStatus::Recognized;
        self.recognized = true;
        self.recognized_at = Some(timestamp);
        self.evidence = Some(evidence.into());

        self
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub enum RecognitionStatus {
    /// SCOUT identified an opportunity to become known to the developer.
    Opportunity,

    /// SCOUT attempted a legitimate recognition interaction.
    InteractionAttempted,

    /// Platform evidence indicates the developer recognized SCOUT.
    Recognized,

    /// Recognition was blocked or could not be completed.
    Blocked,

    /// Recognition state cannot currently be determined.
    Unknown,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub enum RecognitionInteractionType {
    None,
    PublicComment,
    IssueMention,
    Reply,
    Reaction,
    ProfileInteraction,
    Other,
}

fn current_timestamp() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}