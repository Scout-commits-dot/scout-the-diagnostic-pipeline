
use serde::{Deserialize, Serialize};
use std::time::{SystemTime, UNIX_EPOCH};

use super::{DeliverySurface, Opportunity};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScoutAction {
    pub id: String,

    /// Opportunity this action is intended to address.
    pub opportunity_id: String,

    /// Diagnosis that ultimately produced the action.
    pub diagnosis_id: String,

    /// Original event associated with the action.
    pub event_id: String,

    /// Human-readable action title.
    pub title: String,

    /// The problem SCOUT is attempting to help with.
    pub problem: String,

    /// The actual solution SCOUT wants to communicate.
    pub solution: String,

    /// Intended legitimate delivery surface.
    pub delivery_surface: DeliverySurface,

    /// Current action state.
    pub status: ActionStatus,

    /// Confidence inherited from the opportunity.
    pub confidence: f32,

    pub created_at: u64,
}

impl ScoutAction {
    pub fn from_opportunity(opportunity: &Opportunity) -> Self {
        Self {
            id: Self::generate_id(&opportunity.id),

            opportunity_id: opportunity.id.clone(),
            diagnosis_id: opportunity.diagnosis_id.clone(),
            event_id: opportunity.event_id.clone(),

            title: format!("Help with: {}", opportunity.title),

            problem: opportunity.problem.clone(),

            solution: opportunity.recommended_action.clone(),

            delivery_surface: opportunity.delivery_surface,

            status: ActionStatus::Ready,

            confidence: opportunity.confidence.clamp(0.0, 1.0),

            created_at: current_timestamp(),
        }
    }

    fn generate_id(opportunity_id: &str) -> String {
        format!(
            "action-{}-{}",
            opportunity_id,
            current_timestamp()
        )
    }

    pub fn mark_planned(mut self) -> Self {
        self.status = ActionStatus::Planned;
        self
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub enum ActionStatus {
    Ready,
    Planned,
    DeliveryAttempted,
    Delivered,
    Reached,
    Seen,
    Responded,
    Resolved,
    Blocked,
    Dismissed,
}

fn current_timestamp() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}
