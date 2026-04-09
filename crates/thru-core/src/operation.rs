//! Operation log: append-only record of state changes.

use serde::{Deserialize, Serialize};

/// A single operation in the append-only task log.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Operation {
    pub id: String,
    pub timestamp: String,
    pub kind: OpKind,
    /// Operation-specific payload.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub data: Option<serde_json::Value>,
}

/// The kind of operation recorded.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum OpKind {
    TaskCreated,
    GoalAdded,
    ConstraintAdded,
    DecisionRecorded,
    QuestionOpened,
    QuestionResolved,
    NextStepAdded,
    RiskAdded,
    StateEdited,
    ItemRemoved,
    ResponseIngested,
    CandidateHarvested,
    CandidatePromoted,
    CandidateRejected,
    CandidateExpired,
    StateRendered,
    RepoAnchorAdded,
}
