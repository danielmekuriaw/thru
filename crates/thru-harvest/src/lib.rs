//! thru-harvest: passive response harvesting and candidate extraction.
//!
//! Segments model responses, scores segments with cue-word rules,
//! and produces typed candidate memory items.

pub mod extensions;
pub mod promote;
pub mod pipeline;
pub mod segment;
pub mod score;

pub use extensions::{
    AnchorProviderRef, ClassifierRef, ExtensionRegistry, PromotionPolicyRef, SegmenterRef,
};

use thru_core::candidate::Candidate;

use crate::pipeline::{
    DefaultAnchorProvider, DefaultClassifier, DefaultSegmenter, HarvestPipeline,
};

/// Run the full harvest pipeline on a response. Returns candidate items.
pub fn harvest(response_text: &str, response_id: &str) -> Vec<Candidate> {
    harvest_with_min_confidence(response_text, response_id, 0.3)
}

/// Run harvest with configurable minimum confidence threshold.
pub fn harvest_with_min_confidence(
    response_text: &str,
    response_id: &str,
    min_confidence: f64,
) -> Vec<Candidate> {
    HarvestPipeline::<DefaultSegmenter, DefaultClassifier, DefaultAnchorProvider>::default()
        .with_min_confidence(min_confidence)
        .harvest(response_text, response_id)
}
