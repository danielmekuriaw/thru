//! Candidate memory: harvested items awaiting promotion to canonical state.

use serde::{Deserialize, Serialize};

use crate::context_type::ContextType;

/// A candidate memory item extracted from a model response.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Candidate {
    pub id: String,
    pub kind: ContextType,
    pub text: String,
    /// Confidence score from 0.0 to 1.0.
    pub confidence: f64,
    /// Which response this was extracted from.
    pub source_response_id: String,
    /// Byte offset span in the source response, if available.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source_span: Option<(usize, usize)>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub repo_anchors: Vec<String>,
    pub status: CandidateStatus,
    pub created_at: String,
}

/// Lifecycle status of a candidate.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CandidateStatus {
    New,
    Reinforced,
    Promoted,
    Rejected,
    Expired,
}
