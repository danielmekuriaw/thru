//! Pluggable harvest pipeline interfaces and default implementations.

use thru_core::candidate::{Candidate, CandidateStatus};
use thru_core::context_type::ContextType;
use thru_core::id::gen_id;

use crate::score;
use crate::segment::{self, Segment};

/// A classified segment before it becomes a persisted candidate.
#[derive(Debug, Clone)]
pub struct ScoredCandidate {
    pub text: String,
    pub kind: ContextType,
    pub confidence: f64,
}

/// Splits response text into processable segments.
pub trait Segmenter {
    fn segment(&self, response_text: &str) -> Vec<Segment>;
}

/// Assigns candidate types and confidence to response segments.
pub trait Classifier {
    fn classify(&self, segments: &[Segment]) -> Vec<ScoredCandidate>;
}

/// Resolves anchor references from the response.
pub trait AnchorProvider {
    fn resolve_anchors(&self, response_text: &str) -> Vec<String>;
}

/// Default segmenter using markdown-ish structural rules.
#[derive(Debug, Default)]
pub struct DefaultSegmenter;

impl Segmenter for DefaultSegmenter {
    fn segment(&self, response_text: &str) -> Vec<Segment> {
        segment::segment(response_text)
    }
}

/// Default classifier using cue-word scoring rules.
#[derive(Debug, Default)]
pub struct DefaultClassifier;

impl Classifier for DefaultClassifier {
    fn classify(&self, segments: &[Segment]) -> Vec<ScoredCandidate> {
        score::score_segments(segments)
            .into_iter()
            .map(|(text, kind, confidence)| ScoredCandidate {
                text,
                kind,
                confidence,
            })
            .collect()
    }
}

/// Default anchor provider based on path-like token extraction.
#[derive(Debug, Default)]
pub struct DefaultAnchorProvider;

impl AnchorProvider for DefaultAnchorProvider {
    fn resolve_anchors(&self, response_text: &str) -> Vec<String> {
        extract_file_paths(response_text)
    }
}

/// Harvest pipeline composed from pluggable stage implementations.
pub struct HarvestPipeline<S, C, A>
where
    S: Segmenter,
    C: Classifier,
    A: AnchorProvider,
{
    segmenter: S,
    classifier: C,
    anchor_provider: A,
    min_confidence: f64,
}

impl<S, C, A> HarvestPipeline<S, C, A>
where
    S: Segmenter,
    C: Classifier,
    A: AnchorProvider,
{
    pub fn new(segmenter: S, classifier: C, anchor_provider: A) -> Self {
        Self {
            segmenter,
            classifier,
            anchor_provider,
            min_confidence: 0.3,
        }
    }

    pub fn with_min_confidence(mut self, threshold: f64) -> Self {
        self.min_confidence = threshold.clamp(0.0, 1.0);
        self
    }

    pub fn harvest(&self, response_text: &str, response_id: &str) -> Vec<Candidate> {
        let segments = self.segmenter.segment(response_text);
        let scored = self.classifier.classify(&segments);
        let anchors = self.anchor_provider.resolve_anchors(response_text);
        let now = chrono::Utc::now().to_rfc3339();

        scored
            .into_iter()
            .filter(|s| s.confidence >= self.min_confidence)
            .map(|s| Candidate {
                id: gen_id("cand"),
                kind: s.kind,
                text: s.text,
                confidence: s.confidence,
                source_response_id: response_id.to_string(),
                source_span: None,
                repo_anchors: anchors.clone(),
                status: CandidateStatus::New,
                created_at: now.clone(),
            })
            .collect()
    }
}

impl Default for HarvestPipeline<DefaultSegmenter, DefaultClassifier, DefaultAnchorProvider> {
    fn default() -> Self {
        Self::new(
            DefaultSegmenter,
            DefaultClassifier,
            DefaultAnchorProvider,
        )
    }
}

fn extract_file_paths(text: &str) -> Vec<String> {
    let mut paths = Vec::new();
    for word in text.split_whitespace() {
        let clean = word.trim_matches(|c: char| c == '`' || c == '\'' || c == '"' || c == ',');
        if (clean.contains('/') || clean.contains('.'))
            && !clean.starts_with("http")
            && !clean.contains("://")
            && clean.len() > 3
            && clean.len() < 200
            && clean.contains('.')
            && clean.chars().any(|c| c == '/')
        {
            paths.push(clean.to_string());
        }
    }
    paths.sort();
    paths.dedup();
    paths
}
