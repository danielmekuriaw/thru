//! CLI command implementations.

use anyhow::{bail, Context, Result};
use serde::Serialize;
use std::collections::BTreeSet;
use std::env;
use std::fs;
use std::io::{self, Read};
use std::path::PathBuf;
use std::process::Command as ProcessCommand;
use std::time::Instant;

use thru_core::candidate::CandidateStatus;
use thru_core::id::{gen_id, sha256_hex};
use thru_core::operation::{OpKind, Operation};
use thru_core::response::ResponseRecord;
use thru_core::state::{StateItem, TaskState};
use thru_harvest::promote::{self, DefaultPromotionPolicy, PromotionPolicy};
use thru_store::{HandoffMarker, TaskMeta, Workspace};

use crate::render::{render_frame, render_frame_for_style, render_minimal_frame, resolve_style};

const DIFF_JSON_SCHEMA_VERSION: &str = "1.0";
const QA_REPORT_SCHEMA_VERSION: &str = "1.0";
const REASONING_JSON_SCHEMA_VERSION: &str = "1.0";
const UPDATES_JSON_SCHEMA_VERSION: &str = "1.0";
const CONTINUE_JSON_SCHEMA_VERSION: &str = "1.0";
const STATE_SCHEMA_VERSION: u32 = 1;

#[derive(Debug)]
pub struct SchemaMismatchError {
    pub requested: String,
    pub supported: String,
}

impl std::fmt::Display for SchemaMismatchError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "unsupported diff JSON schema_version '{}'; supported: '{}'",
            self.requested, self.supported
        )
    }
}

impl std::error::Error for SchemaMismatchError {}

#[derive(Debug)]
pub struct ReasoningSchemaMismatchError {
    pub requested: String,
    pub supported: String,
}

impl std::fmt::Display for ReasoningSchemaMismatchError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "unsupported reasoning JSON schema_version '{}'; supported: '{}'",
            self.requested, self.supported
        )
    }
}

impl std::error::Error for ReasoningSchemaMismatchError {}

#[derive(Debug)]
pub struct UpdatesSchemaMismatchError {
    pub requested: String,
    pub supported: String,
}

impl std::fmt::Display for UpdatesSchemaMismatchError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "unsupported updates JSON schema_version '{}'; supported: '{}'",
            self.requested, self.supported
        )
    }
}

impl std::error::Error for UpdatesSchemaMismatchError {}

#[derive(Debug)]
pub struct ContinueSchemaMismatchError {
    pub requested: String,
    pub supported: String,
}

impl std::fmt::Display for ContinueSchemaMismatchError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "unsupported continue JSON schema_version '{}'; supported: '{}'",
            self.requested, self.supported
        )
    }
}

impl std::error::Error for ContinueSchemaMismatchError {}

fn workspace() -> Result<Workspace> {
    let cwd = env::current_dir().context("cannot determine current directory")?;
    Workspace::find(&cwd).context(
        "no .thru/ workspace found. Run `thru init <task>` to create one.",
    )
}

fn active_task(ws: &Workspace) -> Result<String> {
    ws.active_task()
        .context("no active task. Run `thru switch <task>` to select one.")
}

pub fn demo(scenario: &str) -> Result<()> {
    let cwd = env::current_dir().context("cannot determine current directory")?;
    let ws = match Workspace::find(&cwd) {
        Ok(w) => w,
        Err(_) => Workspace::init(&cwd).context("failed to initialize workspace")?,
    };

    let task = match scenario {
        "oauth-flow" => "oauth-flow",
        _ => scenario,
    };

    if ws.task_path(task).exists() {
        bail!("task '{}' already exists; use `thru switch {}` to explore it", task, task);
    }

    ws.create_task_with_profile(task, "coding")
        .context(format!("failed to create demo task '{}'", task))?;
    ws.set_active_task(task)?;

    match scenario {
        "oauth-flow" => {
            let mut state = ws.read_state(task)?;
            state.goals.push(StateItem {
                id: gen_id("si"),
                text: "Implement OAuth PKCE flow for public clients".to_string(),
                sources: Vec::new(),
                repo_anchors: Vec::new(),
                promoted_at: chrono::Utc::now().to_rfc3339(),
            });
            state.decisions.push(StateItem {
                id: gen_id("si"),
                text: "Use PKCE for public OAuth clients".to_string(),
                sources: Vec::new(),
                repo_anchors: vec!["src/auth/pkce.ts".to_string()],
                promoted_at: chrono::Utc::now().to_rfc3339(),
            });
            state.risks.push(StateItem {
                id: gen_id("si"),
                text: "Mobile session recovery may regress".to_string(),
                sources: Vec::new(),
                repo_anchors: Vec::new(),
                promoted_at: chrono::Utc::now().to_rfc3339(),
            });
            state.next_steps.push(StateItem {
                id: gen_id("si"),
                text: "Add integration tests for refresh token renewal path".to_string(),
                sources: Vec::new(),
                repo_anchors: Vec::new(),
                promoted_at: chrono::Utc::now().to_rfc3339(),
            });
            state.open_questions.push(StateItem {
                id: gen_id("si"),
                text: "Should refresh tokens rotate on every renewal?".to_string(),
                sources: Vec::new(),
                repo_anchors: Vec::new(),
                promoted_at: chrono::Utc::now().to_rfc3339(),
            });
            state.repo_anchors = vec!["src/auth/pkce.ts".to_string(), "src/auth/refresh.ts".to_string()];
            ws.write_state(task, &state)?;

            let resp1 = "I recommend using PKCE for public clients. Decision: Use feature-flag rollout for refresh token rotation. Risk: Mobile session recovery may regress. Next step: Add integration tests for renewal path.";
            let _ = ingest_response_text(&ws, task, "claude", resp1, false)?;

            let _lock = ws.acquire_lock()?;
            let _ = ws.save_snapshot(task, &ws.read_state(task)?)?;
            if let Some(path) = ws.list_snapshots(task)?.last() {
                ws.write_handoff_marker(task, &HandoffMarker {
                    timestamp: chrono::Utc::now().to_rfc3339(),
                    task: task.to_string(),
                    snapshot_path: path.display().to_string(),
                    target: "generic".to_string(),
                })?;
            }
        }
        _ => {
            let mut state = ws.read_state(task)?;
            state.goals.push(StateItem {
                id: gen_id("si"),
                text: format!("Sample goal for {}", scenario),
                sources: Vec::new(),
                repo_anchors: Vec::new(),
                promoted_at: chrono::Utc::now().to_rfc3339(),
            });
            ws.write_state(task, &state)?;
        }
    }

    println!("Created demo task: {}", task);
    println!();
    println!("Explore the four levers:");
    println!("  thru updates       — recent reasoning changes");
    println!("  thru reasoning     — solution logic (goal → decisions → risks/actions)");
    println!("  thru handoff       — full context for next model");
    println!("  thru handoff --delta — what changed since last handoff");
    Ok(())
}

pub fn init(task: &str, profile: Option<&str>) -> Result<()> {
    let cwd = env::current_dir()?;
    let ws = match Workspace::find(&cwd) {
        Ok(ws) => ws,
        Err(_) => Workspace::init(&cwd).context("failed to initialize workspace")?,
    };

    let profile_name = profile.unwrap_or("coding");
    let _lock = ws.acquire_lock()?;
    ws.create_task_with_profile(task, profile_name)
        .context(format!("failed to create task '{}'", task))?;
    ws.set_active_task(task)?;

    let op = Operation {
        id: gen_id("op"),
        timestamp: chrono::Utc::now().to_rfc3339(),
        kind: OpKind::TaskCreated,
        data: Some(serde_json::json!({ "task": task, "profile": profile_name })),
    };
    ws.append_op(task, &op)?;

    println!("Initialized task: {}", task);
    println!("Profile: {}", profile_name);
    println!("Workspace: .thru/tasks/{}/", task);
    if let Ok(meta) = ws.read_task_meta(task) {
        if meta.git_detected == Some(true) {
            println!("Git repo detected: yes");
            if profile_name == "coding" {
                println!("Repo-aware anchors enabled for coding handoffs.");
            }
        }
    }
    Ok(())
}

pub fn state(as_json: bool) -> Result<()> {
    let ws = workspace()?;
    let task = active_task(&ws)?;
    let state = ws.read_state(&task)?;

    if as_json {
        println!("{}", serde_json::to_string_pretty(&state)?);
        return Ok(());
    }

    if state.is_empty() {
        println!("Task '{}' has no state yet.", task);
        println!("Use `thru add goal \"...\"` or `thru ingest <file|stdin>` to build state.");
        return Ok(());
    }

    print!("{}", render_frame(&state));
    Ok(())
}

pub fn tasks() -> Result<()> {
    let ws = workspace()?;
    let tasks = ws.list_tasks()?;
    let active = ws.active_task().ok();

    if tasks.is_empty() {
        println!("No tasks. Run `thru init <task>` to create one.");
        return Ok(());
    }

    for t in &tasks {
        let marker = if active.as_deref() == Some(t) { " *" } else { "" };
        println!("  {}{}", t, marker);
    }
    Ok(())
}

pub fn switch(task: &str) -> Result<()> {
    let ws = workspace()?;
    let _lock = ws.acquire_lock()?;
    ws.set_active_task(task)?;
    println!("Switched to task: {}", task);
    Ok(())
}

pub fn status() -> Result<()> {
    let ws = workspace()?;
    let task = active_task(&ws)?;
    let state = ws.read_state(&task)?;
    let candidates = ws.active_candidates(&task)?;
    let responses = ws.response_count(&task)?;
    let profile = ws
        .effective_engine_config(&task)?
        .profile
        .unwrap_or_else(|| "unknown".to_string());

    let total_items: usize = state.all_items().map(|(_, items)| items.len()).sum();
    println!("Task: {}", task);
    println!("Profile: {}", profile);
    println!("State items: {}", total_items);
    println!("Active candidates: {}", candidates.len());
    println!("Responses: {}", responses);
    Ok(())
}

pub fn stats(as_json: bool) -> Result<()> {
    let ws = workspace()?;
    let task = active_task(&ws)?;
    let state = ws.read_state(&task)?;
    let candidates = ws.read_candidates(&task)?;
    let active_candidates = candidates
        .iter()
        .filter(|c| matches!(c.status, CandidateStatus::New | CandidateStatus::Reinforced))
        .count();
    let responses = ws.response_count(&task)?;

    let goals = state.goals.len();
    let constraints = state.constraints.len();
    let decisions = state.decisions.len();
    let questions = state.open_questions.len();
    let next_steps = state.next_steps.len();
    let risks = state.risks.len();
    let custom: usize = state.custom_items.values().map(Vec::len).sum();
    let canonical_total = goals + constraints + decisions + questions + next_steps + risks + custom;

    if as_json {
        let report = serde_json::json!({
            "task": task,
            "responses": responses,
            "candidates_total": candidates.len(),
            "candidates_active": active_candidates,
            "canonical_items": canonical_total,
            "goals": goals,
            "constraints": constraints,
            "decisions": decisions,
            "questions": questions,
            "next_steps": next_steps,
            "risks": risks,
            "custom": custom,
        });
        println!("{}", serde_json::to_string_pretty(&report)?);
        return Ok(());
    }

    println!("Task stats for '{}':", task);
    println!();
    println!("responses: {}", responses);
    println!("candidates_total: {}", candidates.len());
    println!("candidates_active: {}", active_candidates);
    println!("canonical_items: {}", canonical_total);
    println!();
    println!("goals: {}", goals);
    println!("constraints: {}", constraints);
    println!("decisions: {}", decisions);
    println!("questions: {}", questions);
    println!("next_steps: {}", next_steps);
    println!("risks: {}", risks);
    println!("custom: {}", custom);
    Ok(())
}

pub fn add_item(kind: &str, text: &str) -> Result<()> {
    let ws = workspace()?;
    let _lock = ws.acquire_lock()?;
    let task = active_task(&ws)?;
    let mut state = ws.read_state(&task)?;

    let now = chrono::Utc::now().to_rfc3339();
    let item = StateItem {
        id: gen_id("si"),
        text: text.to_string(),
        sources: Vec::new(),
        repo_anchors: Vec::new(),
        promoted_at: now.clone(),
    };

    let op_kind = match kind {
        "goal" => OpKind::GoalAdded,
        "constraint" => OpKind::ConstraintAdded,
        "decision" => OpKind::DecisionRecorded,
        "question" => OpKind::QuestionOpened,
        "next_step" => OpKind::NextStepAdded,
        "risk" => OpKind::RiskAdded,
        _ => OpKind::StateEdited,
    };

    if let Some(items) = state.items_mut(kind) {
        items.push(item);
    }

    ws.write_state(&task, &state)?;

    let op = Operation {
        id: gen_id("op"),
        timestamp: now,
        kind: op_kind,
        data: Some(serde_json::json!({ "kind": kind, "text": text })),
    };
    ws.append_op(&task, &op)?;

    println!("Added {} to task '{}'.", kind.replace('_', " "), task);
    Ok(())
}

pub fn log(last: Option<usize>) -> Result<()> {
    let ws = workspace()?;
    let task = active_task(&ws)?;
    let ops = ws.read_ops(&task)?;

    if ops.is_empty() {
        println!("No operations recorded yet.");
        return Ok(());
    }

    let show: Vec<_> = match last {
        Some(n) => ops.into_iter().rev().take(n).collect::<Vec<_>>().into_iter().rev().collect(),
        None => ops,
    };

    for op in &show {
        let data_str = op
            .data
            .as_ref()
            .map(|d| serde_json::to_string(d).unwrap_or_default())
            .unwrap_or_default();
        println!("[{}] {:?} {}", &op.timestamp[..19], op.kind, data_str);
    }
    Ok(())
}

pub fn timeline(last: Option<usize>) -> Result<()> {
    let ws = workspace()?;
    let task = active_task(&ws)?;
    let ops = ws.read_ops(&task)?;

    if ops.is_empty() {
        println!("No timeline events yet.");
        return Ok(());
    }

    let show: Vec<_> = match last {
        Some(n) => ops.into_iter().rev().take(n).collect::<Vec<_>>().into_iter().rev().collect(),
        None => ops,
    };

    println!("Task timeline for '{}':", task);
    println!();
    for op in show {
        let label = op_label(&op.kind);
        println!("- [{}] {}", &op.timestamp[..19], label);
    }
    Ok(())
}

pub fn updates(last: Option<usize>, as_json: bool, schema_version: Option<&str>) -> Result<()> {
    let ws = workspace()?;
    let task = active_task(&ws)?;
    let ops = ws.read_ops(&task)?;
    if ops.is_empty() {
        if as_json {
            let empty = UpdatesReport {
                schema_version: UPDATES_JSON_SCHEMA_VERSION.to_string(),
                task,
                generated_at: chrono::Utc::now().to_rfc3339(),
                updates: Vec::new(),
            };
            println!("{}", serde_json::to_string_pretty(&empty)?);
            return Ok(());
        }
        println!("No updates yet.");
        return Ok(());
    }
    if let Some(expected) = schema_version {
        if expected != UPDATES_JSON_SCHEMA_VERSION {
            return Err(anyhow::Error::new(UpdatesSchemaMismatchError {
                requested: expected.to_string(),
                supported: UPDATES_JSON_SCHEMA_VERSION.to_string(),
            }));
        }
    }

    let count = last.unwrap_or(12);
    let recent: Vec<_> = ops
        .into_iter()
        .rev()
        .filter(|op| {
            matches!(
                op.kind,
                OpKind::ResponseIngested
                    | OpKind::CandidateHarvested
                    | OpKind::CandidatePromoted
                    | OpKind::CandidateRejected
            )
        })
        .take(count)
        .collect::<Vec<_>>()
        .into_iter()
        .rev()
        .collect();

    if recent.is_empty() {
        if as_json {
            let empty = UpdatesReport {
                schema_version: UPDATES_JSON_SCHEMA_VERSION.to_string(),
                task,
                generated_at: chrono::Utc::now().to_rfc3339(),
                updates: Vec::new(),
            };
            println!("{}", serde_json::to_string_pretty(&empty)?);
            return Ok(());
        }
        println!("No recent reasoning updates.");
        return Ok(());
    }

    let mut report_entries = Vec::new();
    for op in &recent {
        report_entries.push(op_to_update_entry(op));
    }
    if as_json {
        let report = UpdatesReport {
            schema_version: UPDATES_JSON_SCHEMA_VERSION.to_string(),
            task,
            generated_at: chrono::Utc::now().to_rfc3339(),
            updates: report_entries,
        };
        println!("{}", serde_json::to_string_pretty(&report)?);
        return Ok(());
    }

    println!("Recent memory updates for '{}':", task);
    println!();
    for op in recent {
        let ts = &op.timestamp[..19];
        match op.kind {
            OpKind::ResponseIngested => {
                let source = op
                    .data
                    .as_ref()
                    .and_then(|d| d.get("source"))
                    .and_then(|v| v.as_str())
                    .unwrap_or("unknown");
                println!("[{}] from {}: response ingested", ts, source);
            }
            OpKind::CandidateHarvested => {
                let kind = op
                    .data
                    .as_ref()
                    .and_then(|d| d.get("kind"))
                    .and_then(|v| v.as_str())
                    .unwrap_or("unknown");
                let text = op
                    .data
                    .as_ref()
                    .and_then(|d| d.get("text"))
                    .and_then(|v| v.as_str())
                    .unwrap_or("");
                println!("[{}] + {} candidate: {}", ts, kind, text);
            }
            OpKind::CandidatePromoted => {
                let kind = op
                    .data
                    .as_ref()
                    .and_then(|d| d.get("kind"))
                    .and_then(|v| v.as_str())
                    .unwrap_or("unknown");
                let text = op
                    .data
                    .as_ref()
                    .and_then(|d| d.get("text"))
                    .and_then(|v| v.as_str())
                    .unwrap_or("");
                println!("[{}] + promoted {}: {}", ts, kind, text);
            }
            OpKind::CandidateRejected => {
                let cid = op
                    .data
                    .as_ref()
                    .and_then(|d| d.get("candidate_id"))
                    .and_then(|v| v.as_str())
                    .unwrap_or("unknown");
                println!("[{}] - candidate rejected: {}", ts, cid);
            }
            _ => {}
        }
    }
    Ok(())
}

pub fn doctor() -> Result<()> {
    let ws = workspace()?;
    let task = active_task(&ws)?;

    let _ = ws.read_config().context("workspace config unreadable")?;
    let _ = ws.read_task_meta(&task).context("task metadata unreadable")?;
    let _ = ws.read_state(&task).context("state unreadable")?;
    let ops = ws.read_ops(&task).context("operation log unreadable")?;
    let candidates = ws
        .read_candidates(&task)
        .context("candidates store unreadable")?;
    let responses = ws
        .read_responses(&task)
        .context("responses store unreadable")?;
    let snapshots = ws
        .list_snapshots(&task)
        .context("snapshots store unreadable")?;

    println!("Workspace OK");
    println!("Active task: {}", task);
    println!("Ops: {}", ops.len());
    println!("Candidates: {}", candidates.len());
    println!("Responses: {}", responses.len());
    println!("Snapshots: {}", snapshots.len());
    Ok(())
}

pub fn migrate(target: Option<u32>) -> Result<()> {
    let target = target.unwrap_or(STATE_SCHEMA_VERSION);
    if target != STATE_SCHEMA_VERSION {
        bail!(
            "unsupported state schema version '{}'; supported: '{}'",
            target,
            STATE_SCHEMA_VERSION
        );
    }

    let ws = workspace()?;
    let _lock = ws.acquire_lock()?;
    let tasks = ws.list_tasks()?;
    if tasks.is_empty() {
        println!("No tasks found.");
        return Ok(());
    }

    let mut changed = 0usize;
    let mut rewritten = 0usize;
    for task in tasks {
        let mut state = ws.read_state(&task)?;
        if state.schema_version != target {
            state.schema_version = target;
            changed += 1;
        }
        // Always rewrite to normalize serialized state shape.
        ws.write_state(&task, &state)?;
        rewritten += 1;
    }

    println!("Migration complete.");
    println!("target_schema_version: {}", target);
    println!("tasks_rewritten: {}", rewritten);
    println!("tasks_changed: {}", changed);
    Ok(())
}

pub fn repair() -> Result<()> {
    let ws = workspace()?;
    let _lock = ws.acquire_lock()?;
    let task = active_task(&ws)?;
    ws.ensure_task_support_files(&task)?;

    let now = chrono::Utc::now().to_rfc3339();
    let mut repaired_meta = false;
    let mut repaired_state = false;

    let meta = match ws.read_task_meta(&task) {
        Ok(meta) => meta,
        Err(_) => {
            repaired_meta = true;
            TaskMeta {
                name: task.clone(),
                status: "active".to_string(),
                active_profile: "coding".to_string(),
                created_at: now.clone(),
                updated_at: now.clone(),
                repo_root: None,
                git_detected: None,
            }
        }
    };
    ws.write_task_meta(&task, &meta)?;

    let mut state = match ws.read_state(&task) {
        Ok(state) => state,
        Err(_) => {
            repaired_state = true;
            TaskState::new(&task)
        }
    };
    normalize_state_anchors(&mut state);
    ws.write_state(&task, &state)?;

    let mut candidates = ws.read_candidates(&task)?;
    for c in &mut candidates {
        c.repo_anchors.sort();
        c.repo_anchors.dedup();
    }
    ws.write_candidates(&task, &candidates)?;

    println!("Repair complete.");
    println!("Active task: {}", task);
    println!("meta_repaired: {}", repaired_meta);
    println!("state_repaired: {}", repaired_state);
    println!("candidates_normalized: {}", candidates.len());
    Ok(())
}

pub fn ingest(file: Option<&str>, source: &str) -> Result<()> {
    let ws = workspace()?;
    let task = active_task(&ws)?;
    let response_text = read_ingest_input(file)?;
    let _ = ingest_response_text(&ws, &task, source, &response_text, true)?;
    Ok(())
}

pub fn capture(source: &str) -> Result<()> {
    println!("Paste response below. Press Ctrl+D when done.\n");
    let ws = workspace()?;
    let task = active_task(&ws)?;
    let response_text = read_ingest_input(None)?;
    let _ = ingest_response_text(&ws, &task, source, &response_text, true)?;
    Ok(())
}

pub fn paste(source: &str) -> Result<()> {
    let output = ProcessCommand::new("pbpaste")
        .output()
        .context("failed to run pbpaste (clipboard ingestion is currently macOS-only)")?;
    if !output.status.success() {
        bail!("pbpaste failed");
    }
    let text = String::from_utf8(output.stdout).context("clipboard is not valid UTF-8 text")?;
    let ws = workspace()?;
    let task = active_task(&ws)?;
    let _ = ingest_response_text(&ws, &task, source, &text, true)?;
    Ok(())
}

pub fn quick(source: &str, target: &str, style_override: Option<&str>, minimal: bool) -> Result<()> {
    println!("--- copy this handoff prompt ---\n");
    handoff(target, style_override, minimal, false, false)?;
    println!("\n--- paste model response below; Ctrl+D to ingest ---\n");

    let ws = workspace()?;
    let task = active_task(&ws)?;
    let response_text = read_ingest_input(None)?;
    let _ = ingest_response_text(&ws, &task, source, &response_text, true)?;
    Ok(())
}

pub fn continue_summary(
    as_json: bool,
    schema_version: Option<&str>,
    delta: bool,
    against: Option<&str>,
) -> Result<()> {
    let ws = workspace()?;
    let task = active_task(&ws)?;
    if let Some(expected) = schema_version {
        if expected != CONTINUE_JSON_SCHEMA_VERSION {
            return Err(anyhow::Error::new(ContinueSchemaMismatchError {
                requested: expected.to_string(),
                supported: CONTINUE_JSON_SCHEMA_VERSION.to_string(),
            }));
        }
    }
    if as_json {
        let report = build_continue_report(&ws, &task, delta, against)?;
        println!("{}", serde_json::to_string_pretty(&report)?);
        return Ok(());
    }
    let summary = build_continue_summary(&ws, &task, delta, against)?;
    print!("{}", summary);
    Ok(())
}

fn render_reasoning_tree(report: &ReasoningReport) -> String {
    let mut out = String::new();
    let goal = report.objective.as_str();
    out.push_str("Solution logic\n\n");
    out.push_str("Objective\n");
    out.push_str(&format!("└─ Goal: {}\n\n", goal));

    if report.links.is_empty() {
        out.push_str("Supported by decisions\n");
        out.push_str("  (no decisions in canonical state yet)\n\n");
    } else {
        out.push_str("Supported by decisions\n");
        for (i, link) in report.links.iter().enumerate() {
            let is_last_link = i == report.links.len() - 1;
            let branch = if is_last_link { "└" } else { "├" };
            out.push_str(&format!("{}─ Decision: {}\n", branch, link.decision));

            let pipe = if is_last_link { " " } else { "│" };
            let mut children: Vec<(&str, String)> = Vec::new();
            for risk in &link.risks {
                children.push(("Introduces risk", risk.clone()));
            }
            for next in &link.next_steps {
                children.push(("Drives action", next.clone()));
            }
            for (j, (label, text)) in children.iter().enumerate() {
                let is_last_child = j == children.len() - 1;
                let sub_branch = if is_last_child { "└" } else { "├" };
                out.push_str(&format!("{} {}─ {}: {}\n", pipe, sub_branch, label, text));
            }
        }
        out.push('\n');
    }

    if !report.open_questions.is_empty() {
        out.push_str("Open questions\n");
        for q in &report.open_questions {
            out.push_str(&format!("- {}\n", q));
        }
    }
    out
}

pub fn reasoning(as_json: bool, schema_version: Option<&str>, delta: bool) -> Result<()> {
    let ws = workspace()?;
    let task = active_task(&ws)?;
    let state = ws.read_state(&task)?;

    if let Some(expected) = schema_version {
        if expected != REASONING_JSON_SCHEMA_VERSION {
            return Err(anyhow::Error::new(ReasoningSchemaMismatchError {
                requested: expected.to_string(),
                supported: REASONING_JSON_SCHEMA_VERSION.to_string(),
            }));
        }
    }

    if delta {
        let delta_report = build_reasoning_delta_report(&ws, &task, &state)?;
        if as_json {
            println!("{}", serde_json::to_string_pretty(&delta_report)?);
        } else {
            println!("{}", render_reasoning_delta(&delta_report));
        }
        return Ok(());
    }

    let report = build_reasoning_report(&task, &state);
    if as_json {
        println!("{}", serde_json::to_string_pretty(&report)?);
        return Ok(());
    }

    let tree = render_reasoning_tree(&report);
    println!("{}", tree);
    Ok(())
}

pub fn bench_flow() -> Result<()> {
    let metrics = run_bench_flow_metrics()?;
    println!("bench_flow");
    println!("handoff_ms: {}", metrics.handoff_ms);
    println!("ingest_ms: {}", metrics.ingest_ms);
    println!("continue_ms: {}", metrics.continue_ms);
    println!("first_value_ms: {}", metrics.first_value_ms);
    println!("handoff_token_estimate: {}", metrics.handoff_token_estimate);
    println!("pin_rate_proxy: {:.2}", metrics.pin_rate_proxy);
    println!("continue_preview_lines: {}", metrics.continue_preview_lines);
    Ok(())
}

pub fn qa_report(as_json: bool) -> Result<()> {
    let ws = workspace()?;
    let task = active_task(&ws)?;
    let state = ws.read_state(&task)?;
    let candidates = ws.read_candidates(&task)?;
    let responses = ws.read_responses(&task)?;
    let engine = ws.effective_engine_config(&task)?;
    let style = resolve_style(None, &engine).map_err(anyhow::Error::msg)?;
    let handoff = render_frame_for_style(&state, style);

    let promoted = candidates
        .iter()
        .filter(|c| c.status == CandidateStatus::Promoted)
        .count() as u64;
    let rejected = candidates
        .iter()
        .filter(|c| c.status == CandidateStatus::Rejected)
        .count() as u64;
    let active = candidates
        .iter()
        .filter(|c| matches!(c.status, CandidateStatus::New | CandidateStatus::Reinforced))
        .count() as u64;
    let pin_rate = if promoted + rejected > 0 {
        promoted as f64 / (promoted + rejected) as f64
    } else {
        0.0
    };

    let report = QaReport {
        schema_version: QA_REPORT_SCHEMA_VERSION.to_string(),
        generated_at: chrono::Utc::now().to_rfc3339(),
        task,
        diff_json_schema_version: DIFF_JSON_SCHEMA_VERSION.to_string(),
        exit_codes: ExitCodes {
            success: 0,
            runtime_error: 1,
            schema_mismatch: 2,
        },
        handoff_token_estimate_current: estimate_tokens(&handoff) as u64,
        candidate_stats: CandidateStats {
            total: candidates.len() as u64,
            active,
            promoted,
            rejected,
            pin_rate_proxy: pin_rate,
        },
        responses_count: responses.len() as u64,
        bench_flow: run_bench_flow_metrics()?,
    };

    if as_json {
        println!("{}", serde_json::to_string_pretty(&report)?);
    } else {
        println!("qa_report");
        println!("schema_version: {}", report.schema_version);
        println!("task: {}", report.task);
        println!(
            "handoff_token_estimate_current: {}",
            report.handoff_token_estimate_current
        );
        println!("responses_count: {}", report.responses_count);
        println!("candidate_total: {}", report.candidate_stats.total);
        println!("candidate_active: {}", report.candidate_stats.active);
        println!("pin_rate_proxy: {:.2}", report.candidate_stats.pin_rate_proxy);
        println!("bench_first_value_ms: {}", report.bench_flow.first_value_ms);
        println!(
            "diff_json_schema_version: {}",
            report.diff_json_schema_version
        );
    }
    Ok(())
}

fn run_bench_flow_metrics() -> Result<BenchFlowMetrics> {
    let bench_root = std::env::temp_dir().join(format!(
        "thru-bench-{}-{}",
        std::process::id(),
        chrono::Utc::now().timestamp_millis()
    ));
    fs::create_dir_all(&bench_root)?;
    let overall_start = Instant::now();

    let ws = Workspace::init(&bench_root)?;
    let task = "bench-task";
    ws.create_task_with_profile(task, "coding")?;
    ws.set_active_task(task)?;

    let mut state = ws.read_state(task)?;
    state.goals.push(StateItem {
        id: gen_id("si"),
        text: "Implement OAuth PKCE login".to_string(),
        sources: Vec::new(),
        repo_anchors: Vec::new(),
        promoted_at: chrono::Utc::now().to_rfc3339(),
    });
    ws.write_state(task, &state)?;

    let handoff_start = Instant::now();
    let engine = ws.effective_engine_config(task)?;
    let style = resolve_style(None, &engine).map_err(anyhow::Error::msg)?;
    let frame = render_frame_for_style(&state, style);
    let handoff_ms = handoff_start.elapsed().as_millis() as u64;

    let ingest_start = Instant::now();
    let _ = ingest_response_text(
        &ws,
        task,
        "bench",
        "Decision: Use PKCE for public clients.\nNext step: Implement refresh token handler.\nRisk: Mobile session recovery may regress.",
        false,
    )?;
    let ingest_ms = ingest_start.elapsed().as_millis() as u64;

    let continue_start = Instant::now();
    let summary = build_continue_summary(&ws, task, false, None)?;
    let continue_ms = continue_start.elapsed().as_millis() as u64;

    let total_ms = overall_start.elapsed().as_millis() as u64;
    let token_estimate = estimate_tokens(&frame) as u64;

    let candidates = ws.read_candidates(task)?;
    let promoted = candidates
        .iter()
        .filter(|c| c.status == CandidateStatus::Promoted)
        .count();
    let rejected = candidates
        .iter()
        .filter(|c| c.status == CandidateStatus::Rejected)
        .count();
    let pin_rate = if promoted + rejected > 0 {
        promoted as f64 / (promoted + rejected) as f64
    } else {
        0.0
    };

    let metrics = BenchFlowMetrics {
        handoff_ms,
        ingest_ms,
        continue_ms,
        first_value_ms: total_ms,
        handoff_token_estimate: token_estimate,
        pin_rate_proxy: pin_rate,
        continue_preview_lines: summary.lines().count() as u64,
    };

    let _ = fs::remove_dir_all(&bench_root);
    Ok(metrics)
}

fn build_continue_summary(ws: &Workspace, task: &str, delta: bool, against: Option<&str>) -> Result<String> {
    let report = build_continue_report(ws, task, delta, against)?;
    Ok(render_continue_report(&report))
}

fn build_continue_report(
    ws: &Workspace,
    task: &str,
    delta: bool,
    against: Option<&str>,
) -> Result<ContinueReport> {
    let state = ws.read_state(&task)?;
    let responses = ws.read_responses(&task)?;
    let active_candidates = ws.active_candidates(&task)?;
    let ops = ws.read_ops(&task)?;

    let last_response = responses.last().map(|last| {
        let first_line = last.response_text.lines().next().unwrap_or("").trim();
        let preview = if first_line.len() > 120 {
            format!("{}...", &first_line[..120])
        } else {
            first_line.to_string()
        };
        ContinueLastResponse {
            source: last.source.clone(),
            preview,
        }
    });

    let recent_updates_default: Vec<_> = ops
        .into_iter()
        .rev()
        .filter(|op| {
            matches!(
                op.kind,
                OpKind::ResponseIngested
                    | OpKind::CandidateHarvested
                    | OpKind::CandidatePromoted
                    | OpKind::CandidateRejected
            )
        })
        .take(3)
        .collect::<Vec<_>>()
        .into_iter()
        .rev()
        .collect();
    let recent_updates_default = recent_updates_default
        .iter()
        .map(op_to_update_entry)
        .collect::<Vec<_>>();

    let mut sorted = active_candidates;
    sorted.sort_by(|a, b| b.confidence.total_cmp(&a.confidence));
    let mut top_active_findings = sorted
        .iter()
        .take(3)
        .map(|c| ContinueFinding {
            kind: c.kind.as_str().to_string(),
            text: c.text.clone(),
            confidence: c.confidence,
        })
        .collect::<Vec<_>>();

    let mut currently_important = Vec::new();
    let mut next_steps = state
        .next_steps
        .iter()
        .take(3)
        .map(|s| s.text.clone())
        .collect::<Vec<_>>();
    if let Some(decision) = state.decisions.last() {
        currently_important.push(ContinueImportant {
            kind: "decision".to_string(),
            text: decision.text.clone(),
        });
    }
    if let Some(risk) = state.risks.last() {
        currently_important.push(ContinueImportant {
            kind: "risk".to_string(),
            text: risk.text.clone(),
        });
    }
    if let Some(next) = state.next_steps.last() {
        currently_important.push(ContinueImportant {
            kind: "next_step".to_string(),
            text: next.text.clone(),
        });
    }

    let mut recent_updates = recent_updates_default;
    let mut baseline_snapshot = None;
    if delta {
        let baseline_path = resolve_delta_baseline(ws, task, against)?;

        if let Some(path) = baseline_path {
            baseline_snapshot = Some(path.display().to_string());
            let baseline = ws.read_snapshot(&path)?;
            let diff = build_diff_report(task, &path, &baseline, &state);
            recent_updates = Vec::new();
            let mut important = Vec::new();
            let mut delta_next_steps = Vec::new();
            let mut delta_finding_texts: BTreeSet<String> = BTreeSet::new();
            for kd in &diff.kinds {
                for text in &kd.added {
                    recent_updates.push(UpdateEntry {
                        timestamp: chrono::Utc::now().to_rfc3339(),
                        category: format!("state_added_{}", kd.kind),
                        source: None,
                        detail: Some(text.clone()),
                    });
                    delta_finding_texts.insert(text.clone());
                    if kd.kind == "decision" || kd.kind == "risk" || kd.kind == "next_step" {
                        important.push(ContinueImportant {
                            kind: kd.kind.clone(),
                            text: text.clone(),
                        });
                    }
                    if kd.kind == "next_step" {
                        delta_next_steps.push(text.clone());
                    }
                }
                for text in &kd.removed {
                    recent_updates.push(UpdateEntry {
                        timestamp: chrono::Utc::now().to_rfc3339(),
                        category: format!("state_removed_{}", kd.kind),
                        source: None,
                        detail: Some(text.clone()),
                    });
                }
            }
            top_active_findings.retain(|f| delta_finding_texts.contains(&f.text));
            currently_important = important.into_iter().take(3).collect();
            next_steps = delta_next_steps.into_iter().take(3).collect();
        } else {
            recent_updates = vec![UpdateEntry {
                timestamp: chrono::Utc::now().to_rfc3339(),
                category: "delta_unavailable".to_string(),
                source: None,
                detail: Some("no snapshot baseline; run `thru snapshot --save`".to_string()),
            }];
            top_active_findings.clear();
            currently_important.clear();
            next_steps.clear();
        }
    }

    let objective = state.goals.first().map(|g| g.text.clone());
    let next_model_bullets = build_continue_with_bullets(&state);

    Ok(ContinueReport {
        schema_version: CONTINUE_JSON_SCHEMA_VERSION.to_string(),
        task: task.to_string(),
        generated_at: chrono::Utc::now().to_rfc3339(),
        delta_mode: delta,
        baseline_snapshot,
        objective,
        last_response,
        recent_updates,
        top_active_findings,
        currently_important,
        next_steps,
        next_model_bullets,
    })
}

fn render_continue_report(report: &ContinueReport) -> String {
    let mut out = String::new();

    // Section 1 — Current objective
    out.push_str("Current objective\n");
    if let Some(obj) = &report.objective {
        out.push_str(&format!("{}\n", obj));
    } else {
        out.push_str("(none yet; add a goal or ingest responses)\n");
    }
    out.push('\n');

    // Section 2 — What changed recently
    out.push_str("What changed recently\n");
    if report.recent_updates.is_empty() {
        out.push_str("- nothing yet\n");
    } else {
        for e in &report.recent_updates {
            let label = match e.category.as_str() {
                "response_ingested" => format!(
                    "response from {}",
                    e.source.as_deref().unwrap_or("unknown")
                ),
                "candidate_harvested" => e
                    .detail
                    .clone()
                    .unwrap_or_else(|| "new finding".to_string()),
                "candidate_promoted" => e
                    .detail
                    .clone()
                    .map(|d| format!("Promoted: {}", d))
                    .unwrap_or_else(|| "promoted".to_string()),
                "candidate_rejected" => "rejected".to_string(),
                s if s.starts_with("state_added_") => e
                    .detail
                    .clone()
                    .unwrap_or_else(|| "state change".to_string()),
                s if s.starts_with("state_removed_") => e
                    .detail
                    .clone()
                    .map(|d| format!("Removed: {}", d))
                    .unwrap_or_else(|| "removed".to_string()),
                _ => e.detail.clone().unwrap_or_else(|| "update".to_string()),
            };
            out.push_str(&format!("- {}\n", label));
        }
    }
    out.push('\n');

    // Section 3 — What is currently important
    out.push_str("What is currently important\n");
    if report.currently_important.is_empty() && report.top_active_findings.is_empty() {
        out.push_str("- nothing yet\n");
    } else {
        for item in &report.currently_important {
            out.push_str(&format!("- {}\n", item.text));
        }
        for f in &report.top_active_findings {
            if !report
                .currently_important
                .iter()
                .any(|i| i.text == f.text)
            {
                out.push_str(&format!("- {}\n", f.text));
            }
        }
    }
    out.push('\n');

    // Section 4 — What to do next
    out.push_str("What to do next\n");
    if report.next_steps.is_empty() {
        out.push_str("- (no next steps yet)\n");
    } else {
        for step in &report.next_steps {
            out.push_str(&format!("- {}\n", step));
        }
    }
    out.push('\n');

    // Section 5 — What the next model should know
    out.push_str("What the next model should know\n");
    if report.next_model_bullets.is_empty() {
        out.push_str("- (no canonical state yet; run more ingests)\n");
    } else {
        for bullet in &report.next_model_bullets {
            out.push_str(&format!("- {}\n", bullet));
        }
    }
    out.push_str("\nUse `thru handoff` to continue with another model/tool.\n");
    out
}

fn ingest_response_text(
    ws: &Workspace,
    task: &str,
    source: &str,
    response_text: &str,
    verbose: bool,
) -> Result<IngestDeltaSummary> {
    let _lock = ws.acquire_lock()?;
    let engine_config = ws.effective_engine_config(task)?;
    if response_text.trim().is_empty() {
        bail!("ingest input is empty");
    }
    let response_hash = sha256_hex(response_text.as_bytes());
    let existing_responses = ws.read_responses(task)?;
    if existing_responses
        .iter()
        .any(|r| r.response_hash.as_deref() == Some(response_hash.as_str()))
    {
        if verbose {
            println!("Looks like this response was already imported.");
            println!("No new reasoning changes detected.");
        }
        return Ok(IngestDeltaSummary::default());
    }
    let repo_anchors = collect_repo_anchors(response_text);

    let response_id = gen_id("resp");
    let now = chrono::Utc::now().to_rfc3339();
    let record = ResponseRecord {
        id: response_id.clone(),
        timestamp: now.clone(),
        source: source.to_string(),
        model: None,
        user_query: None,
        response_text: response_text.to_string(),
        response_hash: Some(response_hash),
        repo_anchors: repo_anchors.clone(),
        token_usage: None,
    };
    ws.save_response(task, &record)?;

    let op = Operation {
        id: gen_id("op"),
        timestamp: now,
        kind: OpKind::ResponseIngested,
        data: Some(serde_json::json!({
            "source": source,
            "response_id": response_id,
        })),
    };
    ws.append_op(task, &op)?;

    let min_confidence = engine_config.harvest.min_confidence.unwrap_or(0.3);
    let new_candidates =
        thru_harvest::harvest_with_min_confidence(&response_text, &response_id, min_confidence);

    // Persist anchors even when no candidates were emitted.
    {
        let mut state = ws.read_state(task)?;
        for a in &repo_anchors {
            if !state.repo_anchors.contains(a) {
                state.repo_anchors.push(a.clone());
            }
        }
        state.repo_anchors.sort();
        state.repo_anchors.dedup();
        ws.write_state(task, &state)?;
    }

    let mut summary = IngestDeltaSummary::default();

    if !new_candidates.is_empty() {
        let mut all_candidates = ws.read_candidates(task)?;

        for nc in &new_candidates {
            let mut enriched = nc.clone();
            for anchor in &repo_anchors {
                if !enriched.repo_anchors.contains(anchor) {
                    enriched.repo_anchors.push(anchor.clone());
                }
            }
            let before: Vec<ReinforceProbe> = all_candidates
                .iter()
                .map(|c| ReinforceProbe {
                    id: c.id.clone(),
                    confidence: c.confidence,
                    status: c.status,
                })
                .collect();
            if !promote::reinforce(&mut all_candidates, &enriched) {
                ws.append_candidate(task, &enriched)?;
                all_candidates.push(enriched);
                summary.new_findings.push(FindingDelta {
                    kind: nc.kind.as_str().to_string(),
                    text: nc.text.clone(),
                    confidence_before: None,
                    confidence_after: Some(nc.confidence),
                });
                ws.append_op(
                    task,
                    &Operation {
                        id: gen_id("op"),
                        timestamp: chrono::Utc::now().to_rfc3339(),
                        kind: OpKind::CandidateHarvested,
                        data: Some(serde_json::json!({
                            "candidate_id": &nc.id,
                            "kind": nc.kind.as_str(),
                            "text": &nc.text,
                            "confidence": nc.confidence,
                            "source_response_id": &nc.source_response_id,
                        })),
                    },
                )?;
            } else if let Some(delta) = detect_reinforced_delta(&before, &all_candidates) {
                summary.reinforced_findings.push(delta);
            }
        }

        ws.write_candidates(task, &all_candidates)?;

        let response_count = ws.response_count(task)?;
        let mut state = ws.read_state(task)?;
        let policy = DefaultPromotionPolicy;
        let result = policy.promote(&mut all_candidates, &mut state, response_count);
        ws.write_candidates(task, &all_candidates)?;
        ws.write_state(task, &state)?;

        for promoted in &result.promoted {
            let reason = promotion_reason(promoted, response_count);
            summary.promoted_findings.push(PromotedDelta {
                kind: promoted.kind.as_str().to_string(),
                text: promoted.text.clone(),
                reason: reason.clone(),
            });
            ws.append_op(
                task,
                &Operation {
                    id: gen_id("op"),
                    timestamp: chrono::Utc::now().to_rfc3339(),
                    kind: OpKind::CandidatePromoted,
                    data: Some(serde_json::json!({
                        "candidate_id": &promoted.id,
                        "kind": promoted.kind.as_str(),
                        "text": &promoted.text,
                        "reason": &reason,
                    })),
                },
            )?;
        }

    }
    if verbose {
        let state = ws.read_state(task)?;
        let max_findings = engine_config.harvest.max_findings_per_ingest.unwrap_or(8);
        print_ingest_delta_summary(ws, task, source, &summary, &state, max_findings);
        println!();
        println!("Ingested response from '{}' into task '{}'.", source, task);
    }

    Ok(summary)
}

/// Map confidence to human-readable class for default UX.
fn confidence_class(confidence: f64) -> &'static str {
    if confidence >= 0.85 {
        "strong"
    } else if confidence >= 0.5 {
        "tentative"
    } else {
        "weak"
    }
}

pub fn candidates(show_ids: bool) -> Result<()> {
    let ws = workspace()?;
    let task = active_task(&ws)?;
    let candidates = ws.active_candidates(&task)?;

    if candidates.is_empty() {
        println!("No active candidates.");
        return Ok(());
    }

    let mut sorted = candidates;
    sorted.sort_by(|a, b| b.confidence.total_cmp(&a.confidence));

    for c in &sorted {
        let class = confidence_class(c.confidence);
        let kind_label = capitalize_kind(c.kind.as_str());
        if show_ids {
            println!("  [{}] {} ({}): {}", c.id, class, kind_label, c.text);
        } else {
            println!("  [{}] {}: {}", class, kind_label, c.text);
        }
    }
    if !show_ids {
        println!();
        println!("Use `thru candidates --ids` to show IDs for pin/drop/explain.");
    }
    Ok(())
}

pub fn explain(id: &str) -> Result<()> {
    let ws = workspace()?;
    let task = active_task(&ws)?;
    let state = ws.read_state(&task)?;
    let candidates = ws.read_candidates(&task)?;
    let responses = ws.read_responses(&task)?;

    if let Some((kind, item)) = find_state_item(&state, id) {
        println!("State item: {}", item.text);
        println!("Kind: {}", kind);
        println!("Id: {}", item.id);
        println!("Promoted at: {}", item.promoted_at);
        if item.sources.is_empty() {
            println!("Sources: none");
        } else {
            println!("Sources:");
            for src in &item.sources {
                let label = responses
                    .iter()
                    .find(|r| &r.id == src)
                    .map(|r| r.source.as_str())
                    .unwrap_or("unknown");
                println!("- {} ({})", src, label);
            }
        }
        if !item.repo_anchors.is_empty() {
            println!("Anchors:");
            for a in &item.repo_anchors {
                println!("- {}", a);
            }
        }
        return Ok(());
    }

    if let Some(c) = candidates.iter().find(|c| c.id == id) {
        println!("Candidate: {}", c.text);
        println!("Kind: {}", c.kind);
        println!("Id: {}", c.id);
        println!("Status: {:?}", c.status);
        println!("Confidence: {:.0}%", c.confidence * 100.0);
        println!("Source response: {}", c.source_response_id);
        if let Some(r) = responses.iter().find(|r| r.id == c.source_response_id) {
            println!("Source label: {}", r.source);
        }
        if !c.repo_anchors.is_empty() {
            println!("Anchors:");
            for a in &c.repo_anchors {
                println!("- {}", a);
            }
        }
        return Ok(());
    }

    bail!("id '{}' not found in state items or candidates", id)
}

pub fn responses(last: Option<usize>) -> Result<()> {
    let ws = workspace()?;
    let task = active_task(&ws)?;
    let mut responses = ws.read_responses(&task)?;
    if responses.is_empty() {
        println!("No responses imported yet.");
        return Ok(());
    }
    if let Some(n) = last {
        let start = responses.len().saturating_sub(n);
        responses = responses.split_off(start);
    }
    for r in responses {
        let preview = r.response_text.lines().next().unwrap_or("").trim();
        let shortened = if preview.len() > 80 {
            format!("{}...", &preview[..80])
        } else {
            preview.to_string()
        };
        println!(
            "[{}] {} {}",
            &r.timestamp[..19],
            r.source,
            shortened
        );
    }
    Ok(())
}

pub fn pin(id: &str) -> Result<()> {
    let ws = workspace()?;
    let _lock = ws.acquire_lock()?;
    let task = active_task(&ws)?;
    let mut candidates = ws.read_candidates(&task)?;
    let mut state = ws.read_state(&task)?;

    let found = candidates.iter_mut().find(|c| c.id == id);
    let candidate = match found {
        Some(c) => c,
        None => bail!("candidate '{}' not found", id),
    };

    if candidate.status == CandidateStatus::Promoted {
        println!("Candidate '{}' is already promoted.", id);
        return Ok(());
    }

    candidate.status = CandidateStatus::Promoted;
    let now = chrono::Utc::now().to_rfc3339();
    let item = StateItem {
        id: gen_id("si"),
        text: candidate.text.clone(),
        sources: vec![candidate.source_response_id.clone()],
        repo_anchors: candidate.repo_anchors.clone(),
        promoted_at: now.clone(),
    };

    if let Some(items) = state.items_mut(candidate.kind.as_str()) {
        items.push(item);
    }

    ws.write_candidates(&task, &candidates)?;
    ws.write_state(&task, &state)?;

    let op = Operation {
        id: gen_id("op"),
        timestamp: now,
        kind: OpKind::CandidatePromoted,
        data: Some(serde_json::json!({ "candidate_id": id })),
    };
    ws.append_op(&task, &op)?;

    println!("Promoted candidate '{}' to canonical state.", id);
    Ok(())
}

pub fn drop_candidate(id: &str) -> Result<()> {
    let ws = workspace()?;
    let _lock = ws.acquire_lock()?;
    let task = active_task(&ws)?;
    let mut candidates = ws.read_candidates(&task)?;

    let found = candidates.iter_mut().find(|c| c.id == id);
    let candidate = match found {
        Some(c) => c,
        None => bail!("candidate '{}' not found", id),
    };

    candidate.status = CandidateStatus::Rejected;
    ws.write_candidates(&task, &candidates)?;

    let now = chrono::Utc::now().to_rfc3339();
    let op = Operation {
        id: gen_id("op"),
        timestamp: now,
        kind: OpKind::CandidateRejected,
        data: Some(serde_json::json!({ "candidate_id": id })),
    };
    ws.append_op(&task, &op)?;

    println!("Rejected candidate '{}'.", id);
    Ok(())
}

pub fn snapshot(save: bool) -> Result<()> {
    let ws = workspace()?;
    let _lock = if save { Some(ws.acquire_lock()?) } else { None };
    let task = active_task(&ws)?;
    let state = ws.read_state(&task)?;
    if save {
        let path = ws.save_snapshot(&task, &state)?;
        println!("Saved snapshot: {}", path.display());
    }
    let json = serde_json::to_string_pretty(&state)?;
    println!("{}", json);
    Ok(())
}

pub fn diff(
    last: Option<usize>,
    against: Option<&str>,
    as_json: bool,
    schema_version: Option<&str>,
) -> Result<()> {
    let ws = workspace()?;
    let task = active_task(&ws)?;
    let current = ws.read_state(&task)?;
    let baseline_path = resolve_diff_baseline(&ws, &task, last, against)?;
    let baseline = ws.read_snapshot(&baseline_path)?;

    let report = build_diff_report(&task, &baseline_path, &baseline, &current);

    if let Some(expected) = schema_version {
        if expected != DIFF_JSON_SCHEMA_VERSION {
            return Err(anyhow::Error::new(SchemaMismatchError {
                requested: expected.to_string(),
                supported: DIFF_JSON_SCHEMA_VERSION.to_string(),
            }));
        }
    }

    if as_json {
        println!("{}", serde_json::to_string_pretty(&report)?);
        return Ok(());
    }

    println!("Diff vs snapshot: {}", baseline_path.display());
    println!();

    let mut changes = 0usize;
    for kind in &report.kinds {
        if kind.added.is_empty() && kind.removed.is_empty() {
            continue;
        }
        println!("{}:", kind.kind);
        for a in &kind.added {
            println!("+ {}", a);
            changes += 1;
        }
        for r in &kind.removed {
            println!("- {}", r);
            changes += 1;
        }
        println!();
    }

    if changes == 0 {
        println!("No state changes since last snapshot.");
    }
    Ok(())
}

fn build_handoff_output(
    ws: &Workspace,
    task: &str,
    state: &TaskState,
    target: &str,
    style_override: Option<&str>,
    minimal: bool,
    delta: bool,
    as_json: bool,
) -> Result<String> {
    if delta {
        if as_json {
            let report = build_handoff_delta_json(ws, task, state)?;
            Ok(serde_json::to_string_pretty(&report)?)
        } else {
            render_delta_handoff(ws, task, state)
        }
    } else if as_json {
        let report = build_handoff_full_json(task, state);
        Ok(serde_json::to_string_pretty(&report)?)
    } else {
        let candidates = ws.active_candidates(task)?;
        let engine_config = ws.effective_engine_config(task)?;
        let style = resolve_style(style_override, &engine_config).map_err(anyhow::Error::msg)?;

        let mut frame = match target {
            "generic" | "claude" | "gpt" | "gemini" => {
                if minimal {
                    render_minimal_frame(state)
                } else {
                    render_frame_for_style(state, style)
                }
            }
            other => bail!("unknown render target: {}", other),
        };

        if !minimal {
            append_recent_findings(&mut frame, &candidates);
        } else {
            append_minimal_findings(&mut frame, &candidates);
        }

        Ok(frame)
    }
}

pub fn handoff(
    target: &str,
    style_override: Option<&str>,
    minimal: bool,
    delta: bool,
    as_json: bool,
) -> Result<()> {
    let ws = workspace()?;
    let task = active_task(&ws)?;
    let state = ws.read_state(&task)?;
    let output = build_handoff_output(&ws, &task, &state, target, style_override, minimal, delta, as_json)?;
    print!("{}", output);

    // Record handoff baseline so next `handoff --delta` uses "since last handoff"
    let _lock = ws.acquire_lock()?;
    let snapshot_path = ws.save_snapshot(&task, &state)?;
    let marker = HandoffMarker {
        timestamp: chrono::Utc::now().to_rfc3339(),
        task: task.clone(),
        snapshot_path: snapshot_path.display().to_string(),
        target: target.to_string(),
    };
    ws.write_handoff_marker(&task, &marker)?;

    Ok(())
}

/// Export portable reasoning context (alias of handoff). Use when switching tools.
pub fn export(
    target: &str,
    style_override: Option<&str>,
    minimal: bool,
    delta: bool,
    as_json: bool,
    copy: bool,
) -> Result<()> {
    let ws = workspace()?;
    let task = active_task(&ws)?;
    let state = ws.read_state(&task)?;
    let output = build_handoff_output(&ws, &task, &state, target, style_override, minimal, delta, as_json)?;

    if copy {
        let mut child = ProcessCommand::new("pbcopy")
            .stdin(std::process::Stdio::piped())
            .spawn()
            .context("failed to run pbcopy (clipboard copy is currently macOS-only)")?;
        if let Some(mut stdin) = child.stdin.take() {
            use std::io::Write;
            stdin.write_all(output.as_bytes())?;
        }
        child.wait().context("pbcopy failed")?;
        println!("Export copied to clipboard.");
    } else {
        print!("{}", output);
    }

    // Record handoff baseline
    let _lock = ws.acquire_lock()?;
    let snapshot_path = ws.save_snapshot(&task, &state)?;
    let marker = HandoffMarker {
        timestamp: chrono::Utc::now().to_rfc3339(),
        task: task.clone(),
        snapshot_path: snapshot_path.display().to_string(),
        target: target.to_string(),
    };
    ws.write_handoff_marker(&task, &marker)?;

    Ok(())
}

/// Compatibility alias. Prefer `handoff`.
pub fn render(
    target: &str,
    style_override: Option<&str>,
    minimal: bool,
    delta: bool,
    as_json: bool,
) -> Result<()> {
    handoff(target, style_override, minimal, delta, as_json)
}

/// Run evaluation fixture replay: ingest inputs, capture outputs, compare to expected.
pub fn eval_fixture(fixture_path: &str) -> Result<()> {
    let cwd = env::current_dir().context("cannot determine current directory")?;
    let fixture_dir = cwd.join(fixture_path);
    if !fixture_dir.is_dir() {
        bail!("fixture path is not a directory: {}", fixture_dir.display());
    }
    let input_dir = fixture_dir.join("input");
    let expected_dir = fixture_dir.join("expected");
    if !input_dir.is_dir() {
        bail!("fixture missing input/: {}", input_dir.display());
    }
    if !expected_dir.is_dir() {
        bail!("fixture missing expected/: {}", expected_dir.display());
    }

    let task_name = fixture_dir
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("eval-task");
    let temp = tempfile::tempdir().context("failed to create temp dir")?;
    let thru_exe = env::current_exe().context("cannot get current executable")?;

    // Init workspace and task
    let output = ProcessCommand::new(&thru_exe)
        .current_dir(temp.path())
        .args(["init", task_name, "--profile", "coding"])
        .output()
        .context("failed to run thru init")?;
    if !output.status.success() {
        bail!(
            "thru init failed: {}",
            String::from_utf8_lossy(&output.stderr)
        );
    }

    // Add goal if fixture provides one
    let goal_file = fixture_dir.join("goal.txt");
    if goal_file.is_file() {
        if let Ok(goal) = fs::read_to_string(&goal_file) {
            let goal = goal.lines().next().unwrap_or("").trim();
            if !goal.is_empty() {
                let _ = ProcessCommand::new(&thru_exe)
                    .current_dir(temp.path())
                    .args(["add", "goal", goal])
                    .output();
            }
        }
    }

    // Ingest each input file in order
    let mut input_files: Vec<_> = fs::read_dir(&input_dir)?
        .filter_map(|e| e.ok())
        .filter(|e| e.path().extension().map_or(false, |ext| ext == "txt"))
        .collect();
    input_files.sort_by(|a, b| a.path().cmp(&b.path()));

    let mut ingest_count = 0;
    for (i, entry) in input_files.iter().enumerate() {
        let path = entry.path();
        let source = format!("response_{:02}", i + 1);
        let output = ProcessCommand::new(&thru_exe)
            .current_dir(temp.path())
            .args(["ingest", path.to_str().unwrap(), "--source", &source])
            .output()
            .context("failed to run thru ingest")?;
        if output.status.success() {
            ingest_count += 1;
        }
    }

    // Establish handoff baseline
    let _ = ProcessCommand::new(&thru_exe)
        .current_dir(temp.path())
        .args(["handoff"])
        .output()?;

    // Capture outputs
    let handoff_delta = ProcessCommand::new(&thru_exe)
        .current_dir(temp.path())
        .args(["handoff", "--delta"])
        .output()
        .context("failed to run thru handoff --delta")?;
    let handoff_delta_stdout = String::from_utf8_lossy(&handoff_delta.stdout);

    let updates = ProcessCommand::new(&thru_exe)
        .current_dir(temp.path())
        .args(["updates"])
        .output()
        .context("failed to run thru updates")?;
    let updates_stdout = String::from_utf8_lossy(&updates.stdout);

    let reasoning = ProcessCommand::new(&thru_exe)
        .current_dir(temp.path())
        .args(["reasoning"])
        .output()
        .context("failed to run thru reasoning")?;
    let reasoning_stdout = String::from_utf8_lossy(&reasoning.stdout);

    // Compare against expected (key phrase containment)
    let mut passed = 0;
    let mut failed = 0;

    if let Ok(text) = fs::read_to_string(expected_dir.join("expected_handoff_delta.txt")) {
        let phrases: Vec<&str> = text
            .lines()
            .filter(|l| !l.is_empty() && !l.starts_with('#'))
            .flat_map(|l| l.split("OR").map(str::trim))
            .filter(|s| !s.is_empty())
            .collect();
        let mut found = 0;
        for p in &phrases {
            if handoff_delta_stdout.to_lowercase().contains(&p.to_lowercase()) {
                found += 1;
                break;
            }
        }
        if !phrases.is_empty() && found > 0 || phrases.is_empty() {
            passed += 1;
        } else if !phrases.is_empty() {
            failed += 1;
            eprintln!("  handoff_delta: missing expected phrase (any of): {:?}", phrases);
        }
    }

    if let Ok(text) = fs::read_to_string(expected_dir.join("expected_updates.txt")) {
        let phrases: Vec<&str> = text
            .lines()
            .filter(|l| !l.is_empty() && !l.starts_with('#'))
            .flat_map(|l| l.split("OR").map(str::trim))
            .filter(|s| !s.is_empty())
            .collect();
        let mut found = 0;
        for p in &phrases {
            if updates_stdout.to_lowercase().contains(&p.to_lowercase()) {
                found += 1;
            }
        }
        let min_required = if phrases.len() <= 2 {
            1
        } else {
            (phrases.len() / 2) + 1
        };
        if phrases.is_empty() || found >= min_required {
            passed += 1;
        } else {
            failed += 1;
            eprintln!("  updates: found {}/{} expected phrases", found, phrases.len());
        }
    }

    if let Ok(text) = fs::read_to_string(expected_dir.join("expected_reasoning.json")) {
        if let Ok(exp) = serde_json::from_str::<serde_json::Value>(&text) {
            if exp.get("skip").and_then(|v| v.as_bool()).unwrap_or(false) {
                passed += 1;
            } else {
                let obj_contains = exp.get("objective_contains").and_then(|v| v.as_str());
                let decisions = exp.get("decisions_contain").and_then(|v| v.as_array());
                let reasoning_lower = reasoning_stdout.to_lowercase();
                let mut ok = true;
                if let Some(s) = obj_contains {
                    if s != "none" && !reasoning_lower.contains(&s.to_lowercase()) {
                        ok = false;
                    }
                }
                if let Some(arr) = decisions {
                    let mut any_found = false;
                    for v in arr {
                        if let Some(s) = v.as_str() {
                            if reasoning_lower.contains(&s.to_lowercase()) {
                                any_found = true;
                                break;
                            }
                        }
                    }
                    if !arr.is_empty() && !any_found {
                        ok = false;
                    }
                }
                if ok {
                    passed += 1;
                } else {
                    failed += 1;
                    eprintln!("  reasoning: missing expected content");
                }
            }
        }
    }

    // Report
    println!("eval-fixture: {}", fixture_path);
    println!("  ingested: {} responses", ingest_count);
    println!("  checks: {} passed, {} failed", passed, failed);
    if failed > 0 {
        bail!("fixture evaluation had {} failed check(s)", failed);
    }
    Ok(())
}

fn read_ingest_input(file: Option<&str>) -> Result<String> {
    match file {
        Some(path) => fs::read_to_string(path).with_context(|| format!("failed reading '{}'", path)),
        None => {
            let mut input = String::new();
            io::stdin()
                .read_to_string(&mut input)
                .context("failed reading stdin")?;
            Ok(input)
        }
    }
}

fn op_label(kind: &OpKind) -> &'static str {
    match kind {
        OpKind::TaskCreated => "task created",
        OpKind::GoalAdded => "goal added",
        OpKind::ConstraintAdded => "constraint added",
        OpKind::DecisionRecorded => "decision recorded",
        OpKind::QuestionOpened => "question opened",
        OpKind::QuestionResolved => "question resolved",
        OpKind::NextStepAdded => "next step added",
        OpKind::RiskAdded => "risk added",
        OpKind::StateEdited => "state edited",
        OpKind::ItemRemoved => "item removed",
        OpKind::ResponseIngested => "response ingested",
        OpKind::CandidateHarvested => "candidate harvested",
        OpKind::CandidatePromoted => "candidate promoted",
        OpKind::CandidateRejected => "candidate rejected",
        OpKind::CandidateExpired => "candidate expired",
        OpKind::StateRendered => "state rendered",
        OpKind::RepoAnchorAdded => "repo anchor added",
    }
}

fn estimate_tokens(text: &str) -> usize {
    let chars = text.chars().count();
    ((chars as f64) / 4.0).ceil() as usize
}

fn find_state_item<'a>(
    state: &'a thru_core::state::TaskState,
    id: &str,
) -> Option<(&'a str, &'a StateItem)> {
    for (kind, items) in state.all_items() {
        if let Some(item) = items.iter().find(|i| i.id == id) {
            return Some((kind, item));
        }
    }
    None
}

fn append_recent_findings(frame: &mut String, candidates: &[thru_core::candidate::Candidate]) {
    if candidates.is_empty() {
        return;
    }

    let mut sorted = candidates.to_vec();
    sorted.sort_by(|a, b| b.confidence.total_cmp(&a.confidence));

    frame.push_str("What changed recently\n");
    for c in sorted.iter().take(4) {
        let class = confidence_class(c.confidence);
        frame.push_str(&format!(
            "- {}: {} ({})\n",
            c.kind,
            c.text,
            class
        ));
    }
    frame.push('\n');

    let mut anchors: BTreeSet<String> = BTreeSet::new();
    for c in sorted.iter().take(6) {
        for a in &c.repo_anchors {
            anchors.insert(a.clone());
        }
    }
    if !anchors.is_empty() {
        frame.push_str("## Relevant Anchors\n");
        for a in anchors.iter().take(8) {
            frame.push_str(&format!("- `{}`\n", a));
        }
        frame.push('\n');
    }
}

fn append_minimal_findings(frame: &mut String, candidates: &[thru_core::candidate::Candidate]) {
    if candidates.is_empty() {
        return;
    }
    let mut sorted = candidates.to_vec();
    sorted.sort_by(|a, b| b.confidence.total_cmp(&a.confidence));
    if let Some(top) = sorted.first() {
        let class = confidence_class(top.confidence);
        frame.push_str(&format!(
            "\nRecent finding: {} ({})\n",
            top.text,
            class
        ));
    }
}

fn normalize_state_anchors(state: &mut TaskState) {
    state.repo_anchors.sort();
    state.repo_anchors.dedup();

    normalize_item_anchor_set(&mut state.goals);
    normalize_item_anchor_set(&mut state.constraints);
    normalize_item_anchor_set(&mut state.decisions);
    normalize_item_anchor_set(&mut state.open_questions);
    normalize_item_anchor_set(&mut state.next_steps);
    normalize_item_anchor_set(&mut state.risks);
    for items in state.custom_items.values_mut() {
        normalize_item_anchor_set(items);
    }
}

fn normalize_item_anchor_set(items: &mut [StateItem]) {
    for item in items {
        item.repo_anchors.sort();
        item.repo_anchors.dedup();
    }
}

fn linked_items(seed: &str, items: &[StateItem]) -> Vec<String> {
    let mut linked = Vec::new();
    for item in items {
        if text_overlap_ratio(seed, &item.text) >= 0.25 {
            linked.push(item.text.clone());
        }
    }
    if linked.is_empty() {
        for item in items.iter().take(2) {
            linked.push(item.text.clone());
        }
    }
    linked
}

fn detect_reinforced_delta(before: &[ReinforceProbe], after: &[thru_core::candidate::Candidate]) -> Option<FindingDelta> {
    for c in after {
        if c.status != CandidateStatus::Reinforced {
            continue;
        }
        if let Some(prev) = before.iter().find(|p| p.id == c.id) {
            if c.confidence > prev.confidence || prev.status != c.status {
                return Some(FindingDelta {
                    kind: c.kind.as_str().to_string(),
                    text: c.text.clone(),
                    confidence_before: Some(prev.confidence),
                    confidence_after: Some(c.confidence),
                });
            }
        }
    }
    None
}

fn promotion_reason(candidate: &thru_core::candidate::Candidate, response_count: usize) -> String {
    let threshold = match candidate.kind.as_str() {
        "decision" => 0.90,
        "constraint" | "risk" => 0.85,
        "goal" | "question" | "next_step" => 0.88,
        _ => 0.92,
    };
    if candidate.confidence >= threshold {
        format!(
            "confidence {:.2} crossed {:.2} threshold after {} response(s)",
            candidate.confidence, threshold, response_count
        )
    } else {
        format!("promoted by policy after {} response(s)", response_count)
    }
}

fn print_ingest_delta_summary(
    _ws: &Workspace,
    _task: &str,
    source: &str,
    summary: &IngestDeltaSummary,
    state: &TaskState,
    max_findings: usize,
) {
    println!("Reasoning extracted from {} — no manual note-taking needed", source);
    println!();

    // Section 1 — What we learned (New reasoning)
    println!("New reasoning");
    if summary.new_findings.is_empty() {
        println!("+ none");
    } else {
        for f in summary.new_findings.iter().take(max_findings) {
            let kind_label = capitalize_kind(&f.kind);
            println!("+ {}: {}", kind_label, f.text);
        }
    }
    println!();

    // Section 2 — What got stronger (Reinforced)
    println!("Reinforced");
    if summary.reinforced_findings.is_empty() {
        println!("~ none");
    } else {
        for f in summary.reinforced_findings.iter().take(max_findings) {
            let kind_label = capitalize_kind(&f.kind);
            let conf_before = f.confidence_before.map(|c| format!("{:.2}", c)).unwrap_or_else(|| "?".to_string());
            let conf_after = f.confidence_after.map(|c| format!("{:.2}", c)).unwrap_or_else(|| "?".to_string());
            println!("~ {}: {}", kind_label, f.text);
            println!("  confidence {} → {}", conf_before, conf_after);
        }
    }
    println!();

    // Section 3 — What is now canonical (Promoted to shared task memory)
    println!("Promoted to shared task memory");
    if summary.promoted_findings.is_empty() {
        println!("+ none");
    } else {
        for p in summary.promoted_findings.iter().take(max_findings) {
            let kind_label = capitalize_kind(&p.kind);
            println!("+ {}: {}", kind_label, p.text);
        }
    }
    println!();

    // Section 4 — What the next tool should know (Continue with)
    println!("Continue with");
    let continue_with = build_continue_with_bullets(state);
    if continue_with.is_empty() {
        println!("- (no canonical state yet; run more ingests)");
    } else {
        for bullet in &continue_with {
            println!("- {}", bullet);
        }
    }
}

fn capitalize_kind(kind: &str) -> String {
    match kind {
        "decision" => "Decision".to_string(),
        "risk" => "Risk".to_string(),
        "next_step" => "Next step".to_string(),
        "goal" => "Goal".to_string(),
        "constraint" => "Constraint".to_string(),
        "question" => "Question".to_string(),
        other => {
            let s = other.replace('_', " ");
            let mut chars = s.chars();
            match chars.next() {
                Some(first) => format!("{}{}", first.to_ascii_uppercase(), chars.as_str()),
                None => String::new(),
            }
        }
    }
}

fn build_continue_with_bullets(state: &TaskState) -> Vec<String> {
    let mut bullets = Vec::new();
    for d in state.decisions.iter().take(2) {
        bullets.push(d.text.clone());
    }
    for r in state.risks.iter().take(2) {
        bullets.push(format!("Main risk: {}", r.text));
    }
    for n in state.next_steps.iter().take(2) {
        bullets.push(format!("Next action: {}", n.text));
    }
    if bullets.is_empty() {
        if let Some(g) = state.goals.first() {
            bullets.push(g.text.clone());
        }
    }
    bullets.into_iter().take(5).collect()
}

fn op_to_update_entry(op: &Operation) -> UpdateEntry {
    let mut detail = None;
    let mut source = None;
    let category = match op.kind {
        OpKind::ResponseIngested => {
            source = op
                .data
                .as_ref()
                .and_then(|d| d.get("source"))
                .and_then(|v| v.as_str())
                .map(ToString::to_string);
            "response_ingested"
        }
        OpKind::CandidateHarvested => {
            detail = op
                .data
                .as_ref()
                .and_then(|d| d.get("text"))
                .and_then(|v| v.as_str())
                .map(ToString::to_string);
            "candidate_harvested"
        }
        OpKind::CandidatePromoted => {
            detail = op
                .data
                .as_ref()
                .and_then(|d| d.get("text"))
                .and_then(|v| v.as_str())
                .map(ToString::to_string);
            "candidate_promoted"
        }
        OpKind::CandidateRejected => {
            detail = op
                .data
                .as_ref()
                .and_then(|d| d.get("candidate_id"))
                .and_then(|v| v.as_str())
                .map(ToString::to_string);
            "candidate_rejected"
        }
        _ => "other",
    };
    UpdateEntry {
        timestamp: op.timestamp.clone(),
        category: category.to_string(),
        source,
        detail,
    }
}

fn build_reasoning_report(task: &str, state: &TaskState) -> ReasoningReport {
    let objective = state
        .goals
        .first()
        .map(|g| g.text.clone())
        .unwrap_or_else(|| "none".to_string());
    let links: Vec<ReasoningLink> = state
        .decisions
        .iter()
        .take(5)
        .map(|decision| ReasoningLink {
            decision: decision.text.clone(),
            risks: linked_items(&decision.text, &state.risks)
                .into_iter()
                .take(2)
                .collect(),
            next_steps: linked_items(&decision.text, &state.next_steps)
                .into_iter()
                .take(2)
                .collect(),
        })
        .collect();
    let open_questions: Vec<String> = state
        .open_questions
        .iter()
        .take(3)
        .map(|q| q.text.clone())
        .collect();
    let graph = build_reasoning_graph(&objective, &links, &open_questions);

    ReasoningReport {
        schema_version: REASONING_JSON_SCHEMA_VERSION.to_string(),
        task: task.to_string(),
        objective,
        links,
        open_questions,
        graph,
    }
}

fn build_reasoning_delta_report(
    ws: &Workspace,
    task: &str,
    current: &TaskState,
) -> Result<ReasoningDeltaReport> {
    let baseline_path = resolve_delta_baseline(ws, task, None)?;
    let baseline_snapshot_str = baseline_path.as_ref().map(|p| p.display().to_string());
    let (new_decisions, new_risks, new_actions, new_questions, new_relations) =
        if let Some(ref path) = baseline_path {
            let baseline = ws.read_snapshot(path)?;
            let diff = build_diff_report(task, path, &baseline, current);
            let mut new_decisions = Vec::new();
            let mut new_risks = Vec::new();
            let mut new_actions = Vec::new();
            let mut new_questions = Vec::new();
            let mut new_relations = Vec::new();
            for kd in &diff.kinds {
                for text in &kd.added {
                    match kd.kind.as_str() {
                        "decision" => new_decisions.push(text.clone()),
                        "risk" => new_risks.push(text.clone()),
                        "next_step" => new_actions.push(text.clone()),
                        "question" => new_questions.push(text.clone()),
                        _ => {}
                    }
                }
            }
            let objective = current
                .goals
                .first()
                .map(|g| g.text.as_str())
                .unwrap_or("none");
            for d in &new_decisions {
                new_relations.push(ReasoningDeltaRelation {
                    from_kind: "goal".to_string(),
                    from_text: objective.to_string(),
                    relation: "supports".to_string(),
                    to_text: d.clone(),
                });
            }
            let decision_text = new_decisions
                .last()
                .cloned()
                .or_else(|| current.decisions.last().map(|d| d.text.clone()));
            for r in &new_risks {
                if let Some(ref dec) = decision_text {
                    new_relations.push(ReasoningDeltaRelation {
                        from_kind: "decision".to_string(),
                        from_text: dec.clone(),
                        relation: "introduces_risk".to_string(),
                        to_text: r.clone(),
                    });
                }
            }
            for a in &new_actions {
                if let Some(ref dec) = decision_text {
                    new_relations.push(ReasoningDeltaRelation {
                        from_kind: "decision".to_string(),
                        from_text: dec.clone(),
                        relation: "drives_action".to_string(),
                        to_text: a.clone(),
                    });
                }
            }
            (
                new_decisions,
                new_risks,
                new_actions,
                new_questions,
                new_relations,
            )
        } else {
            (
                Vec::new(),
                Vec::new(),
                Vec::new(),
                Vec::new(),
                Vec::new(),
            )
        };

    Ok(ReasoningDeltaReport {
        schema_version: REASONING_JSON_SCHEMA_VERSION.to_string(),
        task: task.to_string(),
        generated_at: chrono::Utc::now().to_rfc3339(),
        baseline_snapshot: baseline_snapshot_str,
        new_decisions,
        new_risks,
        new_actions,
        new_questions,
        new_relations,
    })
}

fn render_reasoning_delta(report: &ReasoningDeltaReport) -> String {
    let mut out = String::new();
    out.push_str("Reasoning changes since last handoff\n\n");
    if report.baseline_snapshot.is_none() {
        out.push_str("No handoff baseline found. Run `thru handoff` or `thru snapshot --save` first.\n");
        return out;
    }
    let has_any = !report.new_decisions.is_empty()
        || !report.new_risks.is_empty()
        || !report.new_actions.is_empty()
        || !report.new_questions.is_empty();
    if !has_any {
        out.push_str("No reasoning changes since last handoff.\n");
        return out;
    }
    for d in &report.new_decisions {
        out.push_str(&format!("+ Decision: {}\n", d));
    }
    for r in &report.new_risks {
        out.push_str(&format!("+ Risk: {}\n", r));
    }
    for a in &report.new_actions {
        out.push_str(&format!("+ Action: {}\n", a));
    }
    for q in &report.new_questions {
        out.push_str(&format!("+ Question: {}\n", q));
    }
    if !report.new_relations.is_empty() {
        out.push_str("\nNew relations\n");
        for rel in &report.new_relations {
            out.push_str(&format!(
                "+ {} -> {} -> {}\n",
                rel.from_text, rel.relation, rel.to_text
            ));
        }
    }
    out
}

fn build_reasoning_graph(
    objective: &str,
    links: &[ReasoningLink],
    open_questions: &[String],
) -> ReasoningGraph {
    let mut nodes = Vec::new();
    let mut edges = Vec::new();
    nodes.push(GraphNode {
        id: "goal:0".to_string(),
        kind: "goal".to_string(),
        text: objective.to_string(),
    });

    for (d_idx, link) in links.iter().enumerate() {
        let did = format!("decision:{}", d_idx);
        nodes.push(GraphNode {
            id: did.clone(),
            kind: "decision".to_string(),
            text: link.decision.clone(),
        });
        edges.push(GraphEdge {
            from: "goal:0".to_string(),
            to: did.clone(),
            relation: "supports".to_string(),
        });
        if text_overlap_ratio(objective, &link.decision) >= 0.2 {
            edges.push(GraphEdge {
                from: did.clone(),
                to: "goal:0".to_string(),
                relation: "refines".to_string(),
            });
        }
        for (r_idx, risk) in link.risks.iter().enumerate() {
            let rid = format!("risk:{}:{}", d_idx, r_idx);
            nodes.push(GraphNode {
                id: rid.clone(),
                kind: "risk".to_string(),
                text: risk.clone(),
            });
            edges.push(GraphEdge {
                from: did.clone(),
                to: rid,
                relation: "introduces_risk".to_string(),
            });
        }
        for (n_idx, next) in link.next_steps.iter().enumerate() {
            let nid = format!("next_step:{}:{}", d_idx, n_idx);
            nodes.push(GraphNode {
                id: nid.clone(),
                kind: "next_step".to_string(),
                text: next.clone(),
            });
            edges.push(GraphEdge {
                from: did.clone(),
                to: nid.clone(),
                relation: "drives_action".to_string(),
            });
            if text_overlap_ratio(&link.decision, next) >= 0.2 {
                edges.push(GraphEdge {
                    from: nid,
                    to: did.clone(),
                    relation: "refines".to_string(),
                });
            }
        }
    }

    for (q_idx, q) in open_questions.iter().enumerate() {
        let qid = format!("question:{}", q_idx);
        nodes.push(GraphNode {
            id: qid.clone(),
            kind: "question".to_string(),
            text: q.clone(),
        });
        edges.push(GraphEdge {
            from: "goal:0".to_string(),
            to: qid,
            relation: "open_question".to_string(),
        });
    }

    ReasoningGraph { nodes, edges }
}

fn text_overlap_ratio(a: &str, b: &str) -> f64 {
    let a_tokens = normalized_tokens(a);
    let b_tokens = normalized_tokens(b);
    if a_tokens.is_empty() || b_tokens.is_empty() {
        return 0.0;
    }
    let common = a_tokens.iter().filter(|t| b_tokens.contains(*t)).count();
    let max_len = a_tokens.len().max(b_tokens.len());
    common as f64 / max_len as f64
}

fn normalized_tokens(input: &str) -> Vec<String> {
    const STOP: &[&str] = &[
        "a", "an", "the", "and", "or", "to", "for", "of", "in", "on", "with", "is", "are", "be",
        "we", "it", "this", "that", "use", "using",
    ];
    input
        .to_ascii_lowercase()
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c.is_ascii_whitespace() {
                c
            } else {
                ' '
            }
        })
        .collect::<String>()
        .split_whitespace()
        .filter(|t| !STOP.contains(t))
        .map(|t| t.to_string())
        .collect()
}

#[derive(Debug, Serialize)]
struct DiffReport {
    schema_version: String,
    task: String,
    baseline_snapshot: String,
    total_changes: usize,
    kinds: Vec<KindDiff>,
}

#[derive(Debug, Serialize)]
struct QaReport {
    schema_version: String,
    generated_at: String,
    task: String,
    diff_json_schema_version: String,
    exit_codes: ExitCodes,
    handoff_token_estimate_current: u64,
    candidate_stats: CandidateStats,
    responses_count: u64,
    bench_flow: BenchFlowMetrics,
}

#[derive(Debug, Serialize)]
struct ReasoningReport {
    schema_version: String,
    task: String,
    objective: String,
    links: Vec<ReasoningLink>,
    open_questions: Vec<String>,
    graph: ReasoningGraph,
}

#[derive(Debug, Serialize)]
struct ReasoningDeltaReport {
    schema_version: String,
    task: String,
    generated_at: String,
    baseline_snapshot: Option<String>,
    new_decisions: Vec<String>,
    new_risks: Vec<String>,
    new_actions: Vec<String>,
    new_questions: Vec<String>,
    new_relations: Vec<ReasoningDeltaRelation>,
}

#[derive(Debug, Serialize)]
struct ReasoningDeltaRelation {
    from_kind: String,
    from_text: String,
    relation: String,
    to_text: String,
}

#[derive(Debug, Default)]
struct IngestDeltaSummary {
    new_findings: Vec<FindingDelta>,
    reinforced_findings: Vec<FindingDelta>,
    promoted_findings: Vec<PromotedDelta>,
}

#[derive(Debug)]
struct FindingDelta {
    kind: String,
    text: String,
    confidence_before: Option<f64>,
    confidence_after: Option<f64>,
}

#[derive(Debug)]
struct PromotedDelta {
    kind: String,
    text: String,
    #[allow(dead_code)]
    reason: String,
}

#[derive(Debug)]
struct ReinforceProbe {
    id: String,
    confidence: f64,
    status: CandidateStatus,
}

#[derive(Debug, Serialize)]
struct ReasoningLink {
    decision: String,
    risks: Vec<String>,
    next_steps: Vec<String>,
}

#[derive(Debug, Serialize)]
struct ReasoningGraph {
    nodes: Vec<GraphNode>,
    edges: Vec<GraphEdge>,
}

#[derive(Debug, Serialize)]
struct GraphNode {
    id: String,
    kind: String,
    text: String,
}

#[derive(Debug, Serialize)]
struct GraphEdge {
    from: String,
    to: String,
    relation: String,
}

#[derive(Debug, Serialize)]
struct ExitCodes {
    success: u8,
    runtime_error: u8,
    schema_mismatch: u8,
}

#[derive(Debug, Serialize)]
struct CandidateStats {
    total: u64,
    active: u64,
    promoted: u64,
    rejected: u64,
    pin_rate_proxy: f64,
}

#[derive(Debug, Serialize)]
struct BenchFlowMetrics {
    handoff_ms: u64,
    ingest_ms: u64,
    continue_ms: u64,
    first_value_ms: u64,
    handoff_token_estimate: u64,
    pin_rate_proxy: f64,
    continue_preview_lines: u64,
}

#[derive(Debug, Serialize)]
struct UpdatesReport {
    schema_version: String,
    task: String,
    generated_at: String,
    updates: Vec<UpdateEntry>,
}

#[derive(Debug, Serialize)]
struct UpdateEntry {
    timestamp: String,
    category: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    source: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    detail: Option<String>,
}

#[derive(Debug, Serialize)]
struct ContinueReport {
    schema_version: String,
    task: String,
    generated_at: String,
    delta_mode: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    baseline_snapshot: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    objective: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    last_response: Option<ContinueLastResponse>,
    recent_updates: Vec<UpdateEntry>,
    top_active_findings: Vec<ContinueFinding>,
    currently_important: Vec<ContinueImportant>,
    next_steps: Vec<String>,
    next_model_bullets: Vec<String>,
}

#[derive(Debug, Serialize)]
struct ContinueLastResponse {
    source: String,
    preview: String,
}

#[derive(Debug, Serialize)]
struct ContinueFinding {
    kind: String,
    text: String,
    confidence: f64,
}

#[derive(Debug, Serialize)]
struct ContinueImportant {
    kind: String,
    text: String,
}

#[derive(Debug, Serialize)]
struct KindDiff {
    kind: String,
    added: Vec<String>,
    removed: Vec<String>,
}

fn build_diff_report(
    task: &str,
    baseline_path: &std::path::Path,
    baseline: &thru_core::state::TaskState,
    current: &thru_core::state::TaskState,
) -> DiffReport {
    let mut kind_names: Vec<String> = vec![
        "goal".to_string(),
        "constraint".to_string(),
        "decision".to_string(),
        "question".to_string(),
        "next_step".to_string(),
        "risk".to_string(),
    ];

    for name in current.custom_items.keys() {
        if !kind_names.contains(name) {
            kind_names.push(name.clone());
        }
    }
    for name in baseline.custom_items.keys() {
        if !kind_names.contains(name) {
            kind_names.push(name.clone());
        }
    }

    let mut builtins = kind_names[..6].to_vec();
    let mut custom = kind_names[6..].to_vec();
    builtins.append(&mut custom);
    let kind_names = builtins;

    let mut kinds = Vec::new();
    let mut total_changes = 0usize;

    for kind in kind_names {
        let before = baseline.items(&kind).cloned().unwrap_or_default();
        let after = current.items(&kind).cloned().unwrap_or_default();
        let (added, removed) = compute_item_diff(&before, &after);
        total_changes += added.len() + removed.len();
        kinds.push(KindDiff { kind, added, removed });
    }

    DiffReport {
        schema_version: DIFF_JSON_SCHEMA_VERSION.to_string(),
        task: task.to_string(),
        baseline_snapshot: baseline_path.display().to_string(),
        total_changes,
        kinds,
    }
}

fn compute_item_diff(before: &[StateItem], after: &[StateItem]) -> (Vec<String>, Vec<String>) {
    let before_set: BTreeSet<&str> = before.iter().map(|i| i.text.as_str()).collect();
    let after_set: BTreeSet<&str> = after.iter().map(|i| i.text.as_str()).collect();
    let added: Vec<String> = after_set
        .difference(&before_set)
        .map(|s| (*s).to_string())
        .collect();
    let removed: Vec<String> = before_set
        .difference(&after_set)
        .map(|s| (*s).to_string())
        .collect();
    (added, removed)
}

/// Resolve the baseline for delta operations. Prefers handoff marker when no explicit path given.
fn resolve_delta_baseline(
    ws: &Workspace,
    task: &str,
    against: Option<&str>,
) -> Result<Option<PathBuf>> {
    if let Some(explicit) = against {
        return Ok(Some(PathBuf::from(explicit)));
    }
    if let Some(marker) = ws.read_handoff_marker(task)? {
        let path = PathBuf::from(&marker.snapshot_path);
        if path.exists() {
            return Ok(Some(path));
        }
    }
    Ok(ws.list_snapshots(task)?.last().cloned())
}

fn resolve_diff_baseline(
    ws: &Workspace,
    task: &str,
    last: Option<usize>,
    against: Option<&str>,
) -> Result<PathBuf> {
    if let Some(path) = against {
        return Ok(PathBuf::from(path));
    }

    let snapshots = ws.list_snapshots(task)?;
    if snapshots.is_empty() {
        bail!("no saved snapshots found. run `thru snapshot --save` first");
    }

    let last_n = last.unwrap_or(1);
    if last_n == 0 {
        bail!("--last must be >= 1");
    }
    if last_n > snapshots.len() {
        bail!(
            "requested --last {} but only {} snapshot(s) exist",
            last_n,
            snapshots.len()
        );
    }

    Ok(snapshots[snapshots.len() - last_n].clone())
}

const HANDOFF_DELTA_JSON_SCHEMA_VERSION: &str = "1.0";

#[derive(Debug, Serialize)]
struct HandoffDeltaJsonReport {
    schema_version: String,
    task: String,
    generated_at: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    objective: Option<String>,
    new_decisions: Vec<String>,
    new_risks: Vec<String>,
    new_actions: Vec<String>,
    still_open_questions: Vec<String>,
    relevant_anchors: Vec<String>,
}

#[derive(Debug, Serialize)]
struct HandoffFullJsonReport {
    schema_version: String,
    task: String,
    generated_at: String,
    objective: Option<String>,
    decisions: Vec<String>,
    risks: Vec<String>,
    next_steps: Vec<String>,
    open_questions: Vec<String>,
    constraints: Vec<String>,
    relevant_anchors: Vec<String>,
}

fn build_handoff_delta_json(
    ws: &Workspace,
    task: &str,
    current: &TaskState,
) -> Result<HandoffDeltaJsonReport> {
    let baseline_path = resolve_delta_baseline(ws, task, None)?;
    let (new_decisions, new_risks, new_actions) = if let Some(ref path) = baseline_path {
        let baseline = ws.read_snapshot(path)?;
        let diff = build_diff_report(task, path, &baseline, current);
        let mut nd = Vec::new();
        let mut nr = Vec::new();
        let mut na = Vec::new();
        for kd in &diff.kinds {
            for text in &kd.added {
                match kd.kind.as_str() {
                    "decision" => nd.push(text.clone()),
                    "risk" => nr.push(text.clone()),
                    "next_step" => na.push(text.clone()),
                    _ => {}
                }
            }
        }
        (nd, nr, na)
    } else {
        (Vec::new(), Vec::new(), Vec::new())
    };
    let objective = current.goals.first().map(|g| g.text.clone());
    let still_open_questions = current
        .open_questions
        .iter()
        .map(|q| q.text.clone())
        .collect();
    let relevant_anchors = current.repo_anchors.clone();

    Ok(HandoffDeltaJsonReport {
        schema_version: HANDOFF_DELTA_JSON_SCHEMA_VERSION.to_string(),
        task: task.to_string(),
        generated_at: chrono::Utc::now().to_rfc3339(),
        objective,
        new_decisions,
        new_risks,
        new_actions,
        still_open_questions,
        relevant_anchors,
    })
}

fn build_handoff_full_json(task: &str, state: &TaskState) -> HandoffFullJsonReport {
    HandoffFullJsonReport {
        schema_version: HANDOFF_DELTA_JSON_SCHEMA_VERSION.to_string(),
        task: task.to_string(),
        generated_at: chrono::Utc::now().to_rfc3339(),
        objective: state.goals.first().map(|g| g.text.clone()),
        decisions: state.decisions.iter().map(|d| d.text.clone()).collect(),
        risks: state.risks.iter().map(|r| r.text.clone()).collect(),
        next_steps: state.next_steps.iter().map(|n| n.text.clone()).collect(),
        open_questions: state.open_questions.iter().map(|q| q.text.clone()).collect(),
        constraints: state.constraints.iter().map(|c| c.text.clone()).collect(),
        relevant_anchors: state.repo_anchors.clone(),
    }
}

fn render_delta_handoff(ws: &Workspace, task: &str, current: &TaskState) -> Result<String> {
    // Prefer handoff marker baseline (last handoff) over generic latest snapshot
    let baseline_path = if let Some(marker) = ws.read_handoff_marker(task)? {
        let path = PathBuf::from(&marker.snapshot_path);
        if path.exists() {
            Some(path)
        } else {
            None
        }
    } else {
        None
    };

    let baseline_path = baseline_path.or_else(|| {
        ws.list_snapshots(task)
            .ok()
            .and_then(|s| s.last().cloned())
    });

    let baseline_path = match baseline_path {
        Some(p) => p,
        None => {
            let mut out = String::new();
            out.push_str("No handoff baseline found for delta handoff.\n");
            out.push_str("Run `thru handoff` or `thru snapshot --save` once, then use `thru handoff --delta`.\n");
            return Ok(out);
        }
    };

    let baseline = ws.read_snapshot(&baseline_path)?;
    let report = build_diff_report(task, &baseline_path, &baseline, current);

    let mut out = String::new();
    out.push_str("What changed since the last handoff:\n\n");
    out.push_str(&format!("Baseline: `{}`\n\n", baseline_path.display()));

    let mut has_changes = false;
    for kind in &report.kinds {
        if kind.added.is_empty() && kind.removed.is_empty() {
            continue;
        }
        has_changes = true;
        out.push_str(&format!("{}:\n", kind.kind));
        for text in &kind.added {
            out.push_str(&format!("+ {}\n", text));
        }
        for text in &kind.removed {
            out.push_str(&format!("- {}\n", text));
        }
        out.push('\n');
    }
    if !has_changes {
        out.push_str("No memory deltas since latest snapshot.\n");
    }
    Ok(out)
}

fn collect_repo_anchors(response_text: &str) -> Vec<String> {
    let mut anchors: BTreeSet<String> = BTreeSet::new();

    // path-like mentions in response text
    for word in response_text.split_whitespace() {
        let clean = word.trim_matches(|c: char| c == '`' || c == '\'' || c == '"' || c == ',');
        if (clean.contains('/') || clean.contains('.'))
            && clean.len() > 3
            && clean.len() < 240
            && !clean.contains("://")
            && !clean.starts_with("http")
            && clean.chars().any(|c| c == '/')
        {
            anchors.insert(clean.to_string());
        }
    }

    // lightweight symbol extraction from plain text/code snippets
    for line in response_text.lines() {
        let t = line.trim();
        for prefix in ["fn ", "function ", "class ", "struct ", "enum ", "impl "] {
            if let Some(rest) = t.strip_prefix(prefix) {
                let symbol = rest
                    .split(|c: char| c == '(' || c == '{' || c.is_whitespace() || c == ':')
                    .next()
                    .unwrap_or("")
                    .trim();
                if symbol.len() >= 3 {
                    anchors.insert(format!("symbol:{}", symbol));
                }
            }
        }
    }

    // changed files from git status
    if let Ok(output) = ProcessCommand::new("git")
        .args(["status", "--porcelain"])
        .output()
    {
        if output.status.success() {
            let text = String::from_utf8_lossy(&output.stdout);
            for line in text.lines() {
                if line.len() > 3 {
                    let path = line[3..].trim();
                    if !path.is_empty() {
                        anchors.insert(path.to_string());
                    }
                }
            }
        }
    }

    // changed files from git diff
    if let Ok(output) = ProcessCommand::new("git")
        .args(["diff", "--name-only", "HEAD"])
        .output()
    {
        if output.status.success() {
            let text = String::from_utf8_lossy(&output.stdout);
            for line in text.lines() {
                let path = line.trim();
                if !path.is_empty() {
                    anchors.insert(path.to_string());
                }
            }
        }
    }

    anchors.into_iter().take(12).collect()
}
