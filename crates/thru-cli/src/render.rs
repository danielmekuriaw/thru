//! Task frame rendering: produces compact model prompts from canonical state.

use std::str::FromStr;

use thru_core::state::TaskState;
use thru_store::EngineConfig;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RenderStyle {
    Compact,
    Coding,
    Research,
    Planning,
}

impl FromStr for RenderStyle {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.trim().to_ascii_lowercase().as_str() {
            "compact" => Ok(Self::Compact),
            "coding" => Ok(Self::Coding),
            "research" => Ok(Self::Research),
            "planning" => Ok(Self::Planning),
            other => Err(format!("unknown render style: {}", other)),
        }
    }
}

pub fn resolve_style(
    explicit_style: Option<&str>,
    engine: &EngineConfig,
) -> Result<RenderStyle, String> {
    if let Some(style) = explicit_style {
        return style.parse();
    }
    if let Some(style) = engine.render.style.as_deref() {
        return style.parse();
    }
    if let Some(profile) = engine.profile.as_deref() {
        return profile_to_style(profile);
    }
    Ok(RenderStyle::Compact)
}

/// Render a task state into a compact text frame for model context.
pub fn render_frame(state: &TaskState) -> String {
    render_frame_for_style(state, RenderStyle::Compact)
}

pub fn render_frame_for_style(state: &TaskState, style: RenderStyle) -> String {
    match style {
        RenderStyle::Compact | RenderStyle::Coding => render_compact(state, true),
        RenderStyle::Research => render_research(state),
        RenderStyle::Planning => render_planning(state),
    }
}

pub fn render_minimal_frame(state: &TaskState) -> String {
    let mut out = String::new();
    out.push_str(&format!("Task: {}\n\n", state.task));

    if let Some(goal) = state.goals.first() {
        out.push_str(&format!("Goal: {}\n", goal.text));
    }
    if !state.constraints.is_empty() {
        out.push_str("Constraints:\n");
        for c in state.constraints.iter().take(3) {
            out.push_str(&format!("- {}\n", c.text));
        }
    }
    if let Some(decision) = state.decisions.first() {
        out.push_str(&format!("Decision: {}\n", decision.text));
    }
    if let Some(next) = state.next_steps.first() {
        out.push_str(&format!("Next: {}\n", next.text));
    }
    out
}

fn render_compact(state: &TaskState, include_task_heading: bool) -> String {
    let mut out = String::new();
    if include_task_heading {
        out.push_str(&format!("Task\n{}\n\n", state.task));
    }

    out.push_str("Current objective\n");
    if let Some(g) = state.goals.first() {
        out.push_str(&format!("{}\n", g.text));
    } else {
        out.push_str("(none)\n");
    }
    out.push('\n');

    out.push_str("What is already decided\n");
    if state.decisions.is_empty() {
        out.push_str("- (nothing yet)\n");
    } else {
        for d in &state.decisions {
            out.push_str(&format!("- {}\n", d.text));
        }
    }
    out.push('\n');

    out.push_str("Main risks / constraints\n");
    if state.risks.is_empty() && state.constraints.is_empty() {
        out.push_str("- (none)\n");
    } else {
        for r in &state.risks {
            out.push_str(&format!("- {}\n", r.text));
        }
        for c in &state.constraints {
            out.push_str(&format!("- {}\n", c.text));
        }
    }
    out.push('\n');

    if !state.open_questions.is_empty() {
        out.push_str("Open questions\n");
        for q in &state.open_questions {
            out.push_str(&format!("- {}\n", q.text));
        }
        out.push('\n');
    }

    out.push_str("What to do next\n");
    if state.next_steps.is_empty() {
        out.push_str("- (nothing yet)\n");
    } else {
        for n in &state.next_steps {
            out.push_str(&format!("- {}\n", n.text));
        }
    }
    out.push('\n');

    for (kind, items) in &state.custom_items {
        if items.is_empty() {
            continue;
        }
        let heading = kind.replace('_', " ");
        out.push_str(&format!("{}\n", capitalize(&heading)));
        for item in items {
            out.push_str(&format!("- {}\n", item.text));
        }
        out.push('\n');
    }

    if !state.repo_anchors.is_empty() {
        out.push_str("Relevant files / anchors\n");
        for a in &state.repo_anchors {
            out.push_str(&format!("- `{}`\n", a));
        }
        out.push('\n');
    }

    out
}

fn render_research(state: &TaskState) -> String {
    let mut out = String::new();
    out.push_str(&format!("# Research Task: {}\n\n", state.task));

    if !state.goals.is_empty() {
        out.push_str("## Objectives\n");
        for g in &state.goals {
            out.push_str(&format!("- {}\n", g.text));
        }
        out.push('\n');
    }

    if !state.open_questions.is_empty() {
        out.push_str("## Open Questions\n");
        for q in &state.open_questions {
            out.push_str(&format!("- {}\n", q.text));
        }
        out.push('\n');
    }

    if !state.decisions.is_empty() {
        out.push_str("## Current Conclusions\n");
        for d in &state.decisions {
            out.push_str(&format!("- {}\n", d.text));
        }
        out.push('\n');
    }

    if !state.risks.is_empty() {
        out.push_str("## Caveats / Risks\n");
        for r in &state.risks {
            out.push_str(&format!("- {}\n", r.text));
        }
        out.push('\n');
    }

    if !state.next_steps.is_empty() {
        out.push_str("## Next Investigation Steps\n");
        for n in &state.next_steps {
            out.push_str(&format!("- {}\n", n.text));
        }
        out.push('\n');
    }

    append_custom_and_anchors(state, &mut out);
    out
}

fn render_planning(state: &TaskState) -> String {
    let mut out = String::new();
    out.push_str(&format!("# Plan: {}\n\n", state.task));

    if !state.constraints.is_empty() {
        out.push_str("## Constraints\n");
        for c in &state.constraints {
            out.push_str(&format!("- {}\n", c.text));
        }
        out.push('\n');
    }

    if !state.next_steps.is_empty() {
        out.push_str("## Action Plan\n");
        for (idx, n) in state.next_steps.iter().enumerate() {
            out.push_str(&format!("{}. {}\n", idx + 1, n.text));
        }
        out.push('\n');
    }

    if !state.open_questions.is_empty() {
        out.push_str("## Decisions Needed\n");
        for q in &state.open_questions {
            out.push_str(&format!("- {}\n", q.text));
        }
        out.push('\n');
    }

    if !state.risks.is_empty() {
        out.push_str("## Risks to Track\n");
        for r in &state.risks {
            out.push_str(&format!("- {}\n", r.text));
        }
        out.push('\n');
    }

    append_custom_and_anchors(state, &mut out);
    out
}

fn append_custom_and_anchors(state: &TaskState, out: &mut String) {
    for (kind, items) in &state.custom_items {
        if items.is_empty() {
            continue;
        }
        let heading = kind.replace('_', " ");
        out.push_str(&format!("## {}\n", capitalize(&heading)));
        for item in items {
            out.push_str(&format!("- {}\n", item.text));
        }
        out.push('\n');
    }

    if !state.repo_anchors.is_empty() {
        out.push_str("## Relevant Anchors\n");
        for a in &state.repo_anchors {
            out.push_str(&format!("- `{}`\n", a));
        }
        out.push('\n');
    }
}

fn profile_to_style(profile: &str) -> Result<RenderStyle, String> {
    match profile.trim().to_ascii_lowercase().as_str() {
        "coding" => Ok(RenderStyle::Coding),
        "research" => Ok(RenderStyle::Research),
        "planning" => Ok(RenderStyle::Planning),
        _ => Ok(RenderStyle::Compact),
    }
}

fn capitalize(value: &str) -> String {
    let mut chars = value.chars();
    match chars.next() {
        Some(first) => format!("{}{}", first.to_ascii_uppercase(), chars.as_str()),
        None => String::new(),
    }
}
