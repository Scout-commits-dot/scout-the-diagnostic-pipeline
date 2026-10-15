use serde::{Deserialize, Serialize};
use std::time::{SystemTime, UNIX_EPOCH};

use super::DeliverySurface;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeliveryAttempt {
    pub id: String,

    pub opportunity_id: String,

    pub platform: Option<String>,

    pub surface: DeliverySurface,

    pub status: DeliveryStatus,

    pub destination: Option<String>,

    pub message: Option<String>,

    /// Platform/API error if delivery was rejected.
    pub error: Option<String>,

    /// Whether SCOUT has evidence that the destination received it.
    pub reached: bool,

    /// Whether SCOUT has evidence that the recipient saw it.
    pub seen: bool,

    /// Whether the recipient responded.
    pub responded: bool,

    /// Optional external/platform reference.
    pub external_id: Option<String>,

    pub attempted_at: u64,
}

impl DeliveryAttempt {
    pub fn new(
        opportunity_id: impl Into<String>,
        surface: DeliverySurface,
    ) -> Self {
        Self {
            id: Self::generate_id(),
            opportunity_id: opportunity_id.into(),

            platform: None,
            surface,

            status: DeliveryStatus::Pending,

            destination: None,
            message: None,
            error: None,

            reached: false,
            seen: false,
            responded: false,

            external_id: None,

            attempted_at: current_timestamp(),
        }
    }

    fn generate_id() -> String {
        format!("delivery-{}", current_timestamp())
    }

    pub fn with_platform(mut self, platform: impl Into<String>) -> Self {
        self.platform = Some(platform.into());
        self
    }

    pub fn with_destination(mut self, destination: impl Into<String>) -> Self {
        self.destination = Some(destination.into());
        self
    }

    pub fn with_message(mut self, message: impl Into<String>) -> Self {
        self.message = Some(message.into());
        self
    }

    pub fn mark_sent(mut self) -> Self {
        self.status = DeliveryStatus::Sent;
        self
    }

    pub fn mark_reached(mut self) -> Self {
        self.status = DeliveryStatus::Reached;
        self.reached = true;
        self
    }

    pub fn mark_seen(mut self) -> Self {
        self.status = DeliveryStatus::Seen;
        self.reached = true;
        self.seen = true;
        self
    }

    pub fn mark_responded(mut self) -> Self {
        self.status = DeliveryStatus::Responded;
        self.reached = true;
        self.seen = true;
        self.responded = true;
        self
    }

    pub fn mark_blocked(mut self, error: impl Into<String>) -> Self {
        self.status = DeliveryStatus::Blocked;
        self.error = Some(error.into());
        self
    }

    pub fn mark_failed(mut self, error: impl Into<String>) -> Self {
        self.status = DeliveryStatus::Failed;
        self.error = Some(error.into());
        self
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub enum DeliveryStatus {
    Pending,
    Sent,
    Reached,
    Seen,
    Responded,
    Failed,
    Blocked,
    NotAvailable,
}

fn current_timestamp() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}