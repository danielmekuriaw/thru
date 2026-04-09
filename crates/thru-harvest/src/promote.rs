//! Promotion engine: decides when candidates become canonical state.

use thru_core::candidate::{Candidate, CandidateStatus};
use thru_core::context_type::ContextType;
use thru_core::id::gen_id;
use thru_core::state::{StateItem, TaskState};

/// Pluggable promotion policy interface.
pub trait PromotionPolicy {
    fn promote(
        &self,
        candidates: &mut [Candidate],
        state: &mut TaskState,
        total_responses: usize,
    ) -> PromotionResult;
}

/// Default threshold + reinforcement based promotion policy.
#[derive(Debug, Default, Clone, Copy)]
pub struct DefaultPromotionPolicy;

impl PromotionPolicy for DefaultPromotionPolicy {
    fn promote(
        &self,
        candidates: &mut [Candidate],
        state: &mut TaskState,
        total_responses: usize,
    ) -> PromotionResult {
        run_promotion(candidates, state, total_responses)
    }
}

/// Promotion thresholds per candidate kind.
fn auto_promote_threshold(kind: &ContextType) -> f64 {
    match kind.as_str() {
        "decision" => 0.90,
        "constraint" | "risk" => 0.85,
        "goal" | "question" | "next_step" => 0.88,
        _ => 0.92,
    }
}

/// Result of running the promotion engine.
#[derive(Debug, Default)]
pub struct PromotionResult {
    /// Candidates that were promoted.
    pub promoted: Vec<Candidate>,
    /// Candidates that were expired.
    pub expired: Vec<String>,
}

/// Run promotion on a list of candidates against current state.
/// Mutates candidates in-place (status changes) and returns what was promoted.
pub fn run_promotion(
    candidates: &mut [Candidate],
    state: &mut TaskState,
    total_responses: usize,
) -> PromotionResult {
    let mut result = PromotionResult::default();

    for candidate in candidates.iter_mut() {
        if candidate.status != CandidateStatus::New
            && candidate.status != CandidateStatus::Reinforced
        {
            continue;
        }

        if already_in_state(state, &candidate.text) {
            candidate.status = CandidateStatus::Promoted;
            continue;
        }

        let threshold = auto_promote_threshold(&candidate.kind);

        if candidate.confidence >= threshold {
            promote_candidate(candidate, state);
            result.promoted.push(candidate.clone());
            continue;
        }

        if total_responses > 10 && candidate.confidence < 0.4 {
            candidate.status = CandidateStatus::Expired;
            result.expired.push(candidate.id.clone());
        }
    }

    result
}

/// Check for reinforcement: if a new candidate is textually similar to an existing one,
/// boost the existing one's confidence.
pub fn reinforce(existing: &mut [Candidate], new_candidate: &Candidate) -> bool {
    let new_norm = normalize_for_compare(&new_candidate.text);
    for c in existing.iter_mut() {
        if c.status != CandidateStatus::New && c.status != CandidateStatus::Reinforced {
            continue;
        }
        if c.kind != new_candidate.kind {
            continue;
        }
        let existing_norm = normalize_for_compare(&c.text);
        if text_similar(&existing_norm, &new_norm) {
            c.confidence = (c.confidence + 0.2).clamp(0.0, 1.0);
            c.status = CandidateStatus::Reinforced;
            return true;
        }
    }
    false
}

fn text_similar(a: &str, b: &str) -> bool {
    if a == b {
        return true;
    }
    let a_words: Vec<&str> = a.split_whitespace().collect();
    let b_words: Vec<&str> = b.split_whitespace().collect();
    if a_words.is_empty() || b_words.is_empty() {
        return false;
    }
    let common = a_words.iter().filter(|w| b_words.contains(w)).count();
    let max_len = a_words.len().max(b_words.len());
    (common as f64 / max_len as f64) > 0.6
}

fn already_in_state(state: &TaskState, text: &str) -> bool {
    let normalized = normalize_for_compare(text);
    for (_, items) in state.all_items() {
        for item in items {
            if normalize_for_compare(&item.text) == normalized {
                return true;
            }
        }
    }
    false
}

fn normalize_for_compare(input: &str) -> String {
    const FILLER_WORDS: &[&str] = &[
        "a", "an", "the", "this", "that", "it", "to", "for", "of", "on", "in", "and", "or",
        "is", "are", "be", "as", "with", "by", "we", "should", "could", "would", "maybe",
        "please",
    ];
    const LEADING_VERBS: &[&str] = &[
        "use",
        "add",
        "implement",
        "consider",
        "apply",
        "create",
        "write",
        "update",
    ];

    let cleaned: String = input
        .to_ascii_lowercase()
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() || c.is_ascii_whitespace() { c } else { ' ' })
        .collect();

    let mut tokens: Vec<String> = cleaned
        .split_whitespace()
        .filter(|t| !FILLER_WORDS.contains(t))
        .map(stem_token)
        .collect();

    if let Some(first) = tokens.first() {
        if LEADING_VERBS.contains(&first.as_str()) {
            tokens.remove(0);
        }
    }

    tokens.join(" ")
}

fn stem_token(token: &str) -> String {
    let mut t = token.to_string();
    for suffix in ["ing", "ed", "es", "s"] {
        if t.len() > suffix.len() + 2 && t.ends_with(suffix) {
            t.truncate(t.len() - suffix.len());
            break;
        }
    }
    t
}

fn promote_candidate(candidate: &mut Candidate, state: &mut TaskState) {
    candidate.status = CandidateStatus::Promoted;
    let now = chrono::Utc::now().to_rfc3339();
    let item = StateItem {
        id: gen_id("si"),
        text: candidate.text.clone(),
        sources: vec![candidate.source_response_id.clone()],
        repo_anchors: candidate.repo_anchors.clone(),
        promoted_at: now,
    };
    if let Some(items) = state.items_mut(candidate.kind.as_str()) {
        items.push(item);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn make_candidate(text: &str, kind: ContextType, confidence: f64) -> Candidate {
        Candidate {
            id: "test".to_string(),
            kind,
            text: text.to_string(),
            confidence,
            source_response_id: "resp_1".to_string(),
            source_span: None,
            repo_anchors: Vec::new(),
            status: CandidateStatus::New,
            created_at: "2026-01-01T00:00:00Z".to_string(),
        }
    }

    #[test]
    fn test_high_confidence_promotes() {
        let mut state = TaskState::new("test");
        let mut candidates = vec![make_candidate(
            "Use PKCE for public clients",
            ContextType::decision(),
            0.95,
        )];
        let result = run_promotion(&mut candidates, &mut state, 1);
        assert_eq!(result.promoted.len(), 1);
        assert_eq!(state.decisions.len(), 1);
    }

    #[test]
    fn test_low_confidence_not_promoted() {
        let mut state = TaskState::new("test");
        let mut candidates = vec![make_candidate(
            "Maybe use feature flags",
            ContextType::decision(),
            0.5,
        )];
        let result = run_promotion(&mut candidates, &mut state, 1);
        assert!(result.promoted.is_empty());
        assert!(state.decisions.is_empty());
    }

    #[test]
    fn test_reinforcement_boosts_confidence() {
        let mut existing = vec![make_candidate(
            "Use feature flags for rollout",
            ContextType::decision(),
            0.6,
        )];
        let new = make_candidate(
            "use feature flags for the rollout",
            ContextType::decision(),
            0.5,
        );
        let reinforced = reinforce(&mut existing, &new);
        assert!(reinforced);
        assert!(existing[0].confidence > 0.6);
        assert_eq!(existing[0].status, CandidateStatus::Reinforced);
    }

    #[test]
    fn test_normalized_similarity_reinforces() {
        let mut existing = vec![make_candidate(
            "Use a feature flag rollout for refresh token rotation",
            ContextType::decision(),
            0.6,
        )];
        let new = make_candidate(
            "Rollout behind feature flags for rotating refresh tokens",
            ContextType::decision(),
            0.5,
        );
        assert!(reinforce(&mut existing, &new));
    }
}
