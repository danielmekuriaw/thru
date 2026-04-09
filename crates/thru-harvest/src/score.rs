//! Cue-word scoring: classify segments by type and confidence.

use thru_core::context_type::ContextType;

use crate::segment::{Segment, SegmentKind};

/// Cue-word lists for each candidate kind.
const DECISION_CUES: &[&str] = &[
    "we should",
    "recommended",
    "best approach",
    "prefer",
    "i would use",
    "the safer option",
    "lets go with",
    "decided to",
    "chosen approach",
    "i recommend",
];

const CONSTRAINT_CUES: &[&str] = &[
    "must",
    "cannot",
    "avoid",
    "do not",
    "without",
    "needs to remain",
    "should not",
    "don't",
    "never",
    "required to",
];

const QUESTION_CUES: &[&str] = &[
    "unclear whether",
    "should we",
    "open question",
    "worth considering",
    "depends on",
    "not sure if",
    "need to decide",
];

const NEXT_STEP_CUES: &[&str] = &[
    "next step",
    "then we",
    "implement",
    "add tests",
    "follow up",
    "todo",
    "after that",
    "need to add",
    "should add",
    "write tests",
];

const RISK_CUES: &[&str] = &[
    "risk",
    "could break",
    "may fail",
    "watch out",
    "regression",
    "danger",
    "careful",
    "caveat",
    "downside",
    "warning",
];

const GOAL_CUES: &[&str] = &[
    "goal is",
    "objective",
    "aim to",
    "the goal",
    "we want to",
    "target is",
    "purpose is",
];

const NEGATIVE_PHRASES: &[&str] = &[
    "for example",
    "here is",
    "here are",
    "consider the following",
    "this might help",
    "for instance",
    "you can also",
];

/// Score a set of segments. Returns (text, kind, confidence) for each match.
pub fn score_segments(segments: &[Segment]) -> Vec<(String, ContextType, f64)> {
    let mut results = Vec::new();

    for seg in segments {
        if seg.kind == SegmentKind::CodeBlock {
            continue;
        }

        if seg.text.len() < 8 || seg.text.len() > 500 {
            continue;
        }

        let lower = seg.text.to_lowercase();
        if should_filter_segment(&lower) {
            continue;
        }

        let mut best_kind = None;
        let mut best_score: f64 = 0.0;

        for (cues, kind) in [
            (DECISION_CUES, ContextType::decision()),
            (CONSTRAINT_CUES, ContextType::constraint()),
            (QUESTION_CUES, ContextType::question()),
            (NEXT_STEP_CUES, ContextType::next_step()),
            (RISK_CUES, ContextType::risk()),
            (GOAL_CUES, ContextType::goal()),
        ] {
            let mut score = compute_score(&lower, cues, seg.kind);
            score += section_hint_bonus(&lower, kind.as_str());
            score = score.clamp(0.0, 1.0);
            if score > best_score {
                best_score = score;
                best_kind = Some(kind);
            }
        }

        if lower.ends_with('?') && best_score < 0.5 {
            best_kind = Some(ContextType::question());
            best_score = 0.55;
        }

        if let Some(kind) = best_kind {
            if best_score >= 0.3 {
                results.push((seg.text.clone(), kind, best_score));
            }
        }
    }

    results
}

fn compute_score(lower: &str, cues: &[&str], seg_kind: SegmentKind) -> f64 {
    let mut hits = 0;
    for cue in cues {
        if lower.contains(cue) {
            hits += 1;
        }
    }
    if hits == 0 {
        return 0.0;
    }

    let base: f64 = match hits {
        1 => 0.45,
        2 => 0.65,
        _ => 0.80,
    };

    let kind_bonus: f64 = match seg_kind {
        SegmentKind::Bullet | SegmentKind::NumberedItem => 0.15,
        SegmentKind::Heading => 0.10,
        SegmentKind::Paragraph => 0.0,
        SegmentKind::CodeBlock => -1.0,
    };

    (base + kind_bonus).clamp(0.0, 1.0)
}

fn should_filter_segment(lower: &str) -> bool {
    let token_count = lower.split_whitespace().count();
    if token_count < 4 {
        return true;
    }
    NEGATIVE_PHRASES.iter().any(|p| lower.contains(p))
}

fn section_hint_bonus(lower: &str, kind: &str) -> f64 {
    let hints: &[&str] = match kind {
        "decision" => &["decision:", "recommendation:", "we decided", "i recommend"],
        "constraint" => &["constraint:", "must", "cannot", "should not"],
        "question" => &["question:", "open question:", "should we"],
        "next_step" => &["next step:", "todo:", "action item:"],
        "risk" => &["risk:", "warning:", "caveat:"],
        "goal" => &["goal:", "objective:"],
        _ => &[],
    };
    if hints.iter().any(|h| lower.starts_with(h) || lower.contains(h)) {
        0.08
    } else {
        0.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::segment::segment;

    #[test]
    fn test_decision_detection() {
        let text = "I recommend using PKCE for public clients. This is the best approach for mobile apps.";
        let segs = segment(text);
        let scored = score_segments(&segs);
        assert!(!scored.is_empty());
        assert_eq!(scored[0].1, ContextType::decision());
        assert!(scored[0].2 >= 0.4);
    }

    #[test]
    fn test_question_detection() {
        let text = "- Should we rotate refresh tokens on every renewal?";
        let segs = segment(text);
        let scored = score_segments(&segs);
        assert!(!scored.is_empty());
        assert_eq!(scored[0].1, ContextType::question());
    }

    #[test]
    fn test_risk_detection() {
        let text = "- Watch out: this could break mobile session recovery";
        let segs = segment(text);
        let scored = score_segments(&segs);
        assert!(!scored.is_empty());
        assert_eq!(scored[0].1, ContextType::risk());
    }

    #[test]
    fn test_negative_phrase_filtered() {
        let text = "For example, here is one possible approach you can also consider.";
        let segs = segment(text);
        let scored = score_segments(&segs);
        assert!(scored.is_empty());
    }
}
