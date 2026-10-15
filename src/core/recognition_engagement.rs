use serde::{Deserialize, Serialize};
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RecognitionEngagement {
    pub id: String,

    /// Recognition record this engagement belongs to.
    pub recognition_id: String,

    /// Original SCOUT event.
    pub event_id: String,

    /// External GitHub comment/reaction identifier when available.
    pub external_id: Option<String>,

    /// User who performed the observable interaction.
    pub actor_username: Option<String>,

    /// Public profile URL of the actor.
    pub actor_url: Option<String>,

    /// Whether this was the original developer or another participant.
    pub actor_role: RecognitionActorRole,

    /// Type of observable engagement.
    pub engagement_type: RecognitionEngagementType,

    /// URL where the engagement was observed.
    pub evidence_url: Option<String>,

    /// When SCOUT observed the engagement.
    pub observed_at: u64,

    pub created_at: u64,
}

impl RecognitionEngagement {
    pub fn new(
        recognition_id: String,
        event_id: String,
        engagement_type: RecognitionEngagementType,
    ) -> Self {
        let timestamp = current_timestamp();

        Self {
            id: format!("engagement-{}", timestamp),

            recognition_id,
            event_id,

            external_id: None,

            actor_username: None,
            actor_url: None,

            actor_role: RecognitionActorRole::Unknown,

            engagement_type,

            evidence_url: None,

            observed_at: timestamp,
            created_at: timestamp,
        }
    }

    pub fn with_actor(
        mut self,
        username: impl Into<String>,
        url: Option<String>,
        role: RecognitionActorRole,
    ) -> Self {
        self.actor_username = Some(username.into());
        self.actor_url = url;
        self.actor_role = role;
        self
    }

    pub fn with_external_id(
        mut self,
        external_id: impl Into<String>,
    ) -> Self {
        self.external_id = Some(external_id.into());
        self
    }

    pub fn with_evidence_url(
        mut self,
        url: impl Into<String>,
    ) -> Self {
        self.evidence_url = Some(url.into());
        self
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub enum RecognitionActorRole {
    OriginalReporter,
    OtherParticipant,
    Unknown,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub enum RecognitionEngagementType {
    Reply,
    Reaction,
    Mention,
}

fn current_timestamp() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}