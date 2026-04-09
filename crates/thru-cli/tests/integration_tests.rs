use std::process::Command;

fn thru() -> Command {
    Command::new(env!("CARGO_BIN_EXE_thru"))
}

fn thru_in(dir: &std::path::Path) -> Command {
    let mut cmd = thru();
    cmd.current_dir(dir);
    cmd
}

fn setup_workspace() -> tempfile::TempDir {
    let dir = tempfile::tempdir().expect("create temp dir");
    let output = thru_in(dir.path())
        .args(["init", "test-task"])
        .output()
        .expect("run init");
    assert!(output.status.success(), "init failed: {}", String::from_utf8_lossy(&output.stderr));
    dir
}

#[test]
fn test_init_creates_workspace() {
    let dir = tempfile::tempdir().unwrap();
    let output = thru_in(dir.path())
        .args(["init", "my-task"])
        .output()
        .unwrap();
    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("Initialized task: my-task"));
    assert!(dir.path().join(".thru/tasks/my-task/state.json").exists());
    assert!(dir.path().join(".thru/tasks/my-task/meta.json").exists());
    assert!(dir.path().join(".thru/config.toml").exists());
}

#[test]
fn test_demo_creates_sample_workspace() {
    let dir = tempfile::tempdir().unwrap();
    let output = thru_in(dir.path())
        .args(["demo", "oauth-flow"])
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "demo failed: stdout={} stderr={}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("Created demo task"));
    assert!(stdout.contains("oauth-flow"));
    assert!(dir.path().join(".thru/tasks/oauth-flow/state.json").exists());
    let state: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(dir.path().join(".thru/tasks/oauth-flow/state.json")).unwrap())
            .unwrap();
    assert!(!state["goals"].as_array().unwrap().is_empty());
    assert!(!state["decisions"].as_array().unwrap().is_empty());
}

#[test]
fn test_demo_oauth_flow_shows_updates_reasoning_handoff_delta() {
    let dir = tempfile::tempdir().unwrap();
    thru_in(dir.path())
        .args(["demo", "oauth-flow"])
        .output()
        .unwrap();

    let updates = thru_in(dir.path()).args(["updates"]).output().unwrap();
    assert!(updates.status.success());
    let stdout = String::from_utf8_lossy(&updates.stdout);
    assert!(stdout.contains("Recent memory updates") || stdout.contains("response ingested") || stdout.contains("candidate"));

    let reasoning = thru_in(dir.path()).args(["reasoning"]).output().unwrap();
    assert!(reasoning.status.success());
    let stdout = String::from_utf8_lossy(&reasoning.stdout);
    assert!(stdout.contains("Implement OAuth PKCE"));
    assert!(stdout.contains("Use PKCE") || stdout.contains("PKCE"));
    assert!(stdout.contains("Solution logic") || stdout.contains("Objective"));

    let handoff_delta = thru_in(dir.path())
        .args(["handoff", "--delta"])
        .output()
        .unwrap();
    assert!(handoff_delta.status.success());
    let stdout = String::from_utf8_lossy(&handoff_delta.stdout);
    assert!(stdout.contains("What changed since the last handoff") || stdout.contains("No memory deltas"));
}

#[test]
fn test_init_with_profile_persists_meta_profile() {
    let dir = tempfile::tempdir().unwrap();
    let output = thru_in(dir.path())
        .args(["init", "research-task", "--profile", "research"])
        .output()
        .unwrap();
    assert!(output.status.success());

    let meta_path = dir.path().join(".thru/tasks/research-task/meta.json");
    let meta_text = std::fs::read_to_string(meta_path).unwrap();
    let meta: serde_json::Value = serde_json::from_str(&meta_text).unwrap();
    assert_eq!(meta["active_profile"], "research");
    assert_eq!(meta["status"], "active");
}

#[test]
fn test_tasks_lists_tasks() {
    let dir = setup_workspace();
    let output = thru_in(dir.path())
        .args(["tasks"])
        .output()
        .unwrap();
    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("test-task"));
}

#[test]
fn test_add_goal_and_state() {
    let dir = setup_workspace();
    let output = thru_in(dir.path())
        .args(["add", "goal", "Build OAuth with PKCE"])
        .output()
        .unwrap();
    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("Added goal"));

    let output = thru_in(dir.path())
        .args(["state"])
        .output()
        .unwrap();
    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("Build OAuth with PKCE"));
    assert!(stdout.contains("Current objective"));
}

#[test]
fn test_add_multiple_item_types() {
    let dir = setup_workspace();

    for (subcmd, text) in [
        ("goal", "Implement refresh token rotation"),
        ("constraint", "No plaintext secrets"),
        ("decision", "Use PKCE for public clients"),
        ("question", "Should we rotate on every renewal?"),
        ("next", "Write integration tests"),
        ("risk", "Mobile session recovery may break"),
    ] {
        let output = thru_in(dir.path())
            .args(["add", subcmd, text])
            .output()
            .unwrap();
        assert!(output.status.success(), "add {} failed", subcmd);
    }

    let output = thru_in(dir.path())
        .args(["state"])
        .output()
        .unwrap();
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("Implement refresh token rotation"));
    assert!(stdout.contains("No plaintext secrets"));
    assert!(stdout.contains("Use PKCE for public clients"));
    assert!(stdout.contains("Should we rotate on every renewal?"));
    assert!(stdout.contains("Write integration tests"));
    assert!(stdout.contains("Mobile session recovery may break"));
}

#[test]
fn test_add_custom_type_renders_in_state() {
    let dir = setup_workspace();
    let output = thru_in(dir.path())
        .args(["add", "type", "assumption", "The API remains backward compatible"])
        .output()
        .unwrap();
    assert!(output.status.success());

    let output = thru_in(dir.path())
        .args(["state"])
        .output()
        .unwrap();
    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("Assumption"));
    assert!(stdout.contains("The API remains backward compatible"));
}

#[test]
fn test_log_records_operations() {
    let dir = setup_workspace();
    thru_in(dir.path())
        .args(["add", "goal", "Test goal"])
        .output()
        .unwrap();
    thru_in(dir.path())
        .args(["add", "decision", "Test decision"])
        .output()
        .unwrap();

    let output = thru_in(dir.path())
        .args(["log"])
        .output()
        .unwrap();
    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("TaskCreated"));
    assert!(stdout.contains("GoalAdded"));
    assert!(stdout.contains("DecisionRecorded"));
}

#[test]
fn test_switch_task() {
    let dir = setup_workspace();
    thru_in(dir.path())
        .args(["init", "second-task"])
        .output()
        .unwrap();
    thru_in(dir.path())
        .args(["switch", "test-task"])
        .output()
        .unwrap();

    let output = thru_in(dir.path())
        .args(["state"])
        .output()
        .unwrap();
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("test-task"));
}

#[test]
fn test_snapshot_outputs_json() {
    let dir = setup_workspace();
    thru_in(dir.path())
        .args(["add", "goal", "Snapshot test goal"])
        .output()
        .unwrap();

    let output = thru_in(dir.path())
        .args(["snapshot"])
        .output()
        .unwrap();
    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    let parsed: serde_json::Value = serde_json::from_str(&stdout).expect("valid JSON");
    assert_eq!(parsed["task"], "test-task");
    assert!(!parsed["goals"].as_array().unwrap().is_empty());
}

#[test]
fn test_render_outputs_frame() {
    let dir = setup_workspace();
    thru_in(dir.path())
        .args(["add", "goal", "Render test"])
        .output()
        .unwrap();

    let output = thru_in(dir.path())
        .args(["render"])
        .output()
        .unwrap();
    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("Task") && stdout.contains("test-task"));
    assert!(stdout.contains("Render test"));
}

#[test]
fn test_render_uses_profile_style_by_default() {
    let dir = tempfile::tempdir().unwrap();
    let output = thru_in(dir.path())
        .args(["init", "plan-task", "--profile", "planning"])
        .output()
        .unwrap();
    assert!(output.status.success());

    thru_in(dir.path())
        .args(["add", "next", "Implement token refresh endpoint"])
        .output()
        .unwrap();

    let output = thru_in(dir.path()).args(["render"]).output().unwrap();
    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("# Plan: plan-task"));
    assert!(stdout.contains("Action Plan"));
}

#[test]
fn test_paste_ingest_output_has_all_four_sections() {
    let dir = setup_workspace();
    let resp = dir.path().join("paste-sections.txt");
    std::fs::write(
        &resp,
        "I recommend using PKCE for public clients.\nDecision: Use feature-flag rollout.\nRisk: Mobile session recovery.\nNext step: Add integration tests.",
    )
    .unwrap();

    let output = thru_in(dir.path())
        .args(["ingest", resp.to_str().unwrap(), "--source", "claude"])
        .output()
        .unwrap();
    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("New reasoning"));
    assert!(stdout.contains("Reinforced"));
    assert!(stdout.contains("Promoted to shared task memory"));
    assert!(stdout.contains("Continue with"));
    assert!(stdout.contains("no manual note-taking"));
}

#[test]
fn test_ingest_from_file_harvests_candidates() {
    let dir = setup_workspace();
    let resp = dir.path().join("response.txt");
    std::fs::write(
        &resp,
        "I recommend using PKCE for public clients.\nNext step: add integration tests.",
    )
    .unwrap();

    let output = thru_in(dir.path())
        .args([
            "ingest",
            resp.to_str().unwrap(),
            "--source",
            "claude",
        ])
        .output()
        .unwrap();
    assert!(output.status.success());
    let ingest_stdout = String::from_utf8_lossy(&output.stdout);
    assert!(ingest_stdout.contains("Reasoning extracted from claude"));
    assert!(ingest_stdout.contains("New reasoning"));
    assert!(ingest_stdout.contains("Reinforced"));
    assert!(ingest_stdout.contains("Promoted to shared task memory"));
    assert!(ingest_stdout.contains("Continue with"));

    let output = thru_in(dir.path()).args(["candidates"]).output().unwrap();
    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(
        stdout.to_lowercase().contains("decision") || stdout.to_lowercase().contains("next step"),
        "expected decision or next step in: {}",
        stdout
    );
}

#[test]
fn test_ingest_duplicate_response_is_skipped() {
    let dir = setup_workspace();
    let resp = dir.path().join("dup.txt");
    std::fs::write(&resp, "Decision: Use PKCE for public clients.").unwrap();

    let output = thru_in(dir.path())
        .args(["ingest", resp.to_str().unwrap(), "--source", "claude"])
        .output()
        .unwrap();
    assert!(output.status.success());

    let output = thru_in(dir.path())
        .args(["ingest", resp.to_str().unwrap(), "--source", "claude"])
        .output()
        .unwrap();
    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("Looks like this response was already imported"));

    let responses_dir = dir.path().join(".thru/tasks/test-task/responses");
    let response_files = std::fs::read_dir(responses_dir).unwrap().count();
    assert_eq!(response_files, 1);
}

#[test]
fn test_updates_shows_recent_reasoning_changes() {
    let dir = setup_workspace();
    let resp = dir.path().join("updates.txt");
    std::fs::write(
        &resp,
        "Decision: Use PKCE for public clients.\nRisk: mobile session recovery could break.",
    )
    .unwrap();
    let output = thru_in(dir.path())
        .args(["ingest", resp.to_str().unwrap(), "--source", "claude"])
        .output()
        .unwrap();
    assert!(output.status.success());

    let output = thru_in(dir.path()).args(["updates"]).output().unwrap();
    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("Recent memory updates"));
    assert!(stdout.contains("response ingested"));
    assert!(stdout.contains("candidate"));
}

#[test]
fn test_updates_json_outputs_expected_fields() {
    let dir = setup_workspace();
    let resp = dir.path().join("updates-json.txt");
    std::fs::write(&resp, "Decision: Use PKCE for public clients.").unwrap();
    let output = thru_in(dir.path())
        .args(["ingest", resp.to_str().unwrap(), "--source", "claude"])
        .output()
        .unwrap();
    assert!(output.status.success());

    let output = thru_in(dir.path()).args(["updates", "--json"]).output().unwrap();
    assert!(output.status.success());
    let parsed: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(parsed["schema_version"], "1.0");
    assert_eq!(parsed["task"], "test-task");
    assert!(parsed["updates"].is_array());
}

#[test]
fn test_updates_json_schema_version_flag_accepts_supported_version() {
    let dir = setup_workspace();
    let output = thru_in(dir.path())
        .args(["updates", "--json", "--schema-version", "1.0"])
        .output()
        .unwrap();
    assert!(output.status.success());
    let parsed: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(parsed["schema_version"], "1.0");
}

#[test]
fn test_updates_json_schema_version_flag_rejects_unsupported_version() {
    let dir = setup_workspace();
    let output = thru_in(dir.path())
        .args(["updates", "--json", "--schema-version", "9.9"])
        .output()
        .unwrap();
    assert!(!output.status.success());
    assert_eq!(output.status.code(), Some(2));
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("unsupported updates JSON schema_version"));
}

#[test]
fn test_export_alias_outputs_same_as_handoff() {
    let dir = setup_workspace();
    thru_in(dir.path())
        .args(["add", "goal", "Build OAuth flow"])
        .output()
        .unwrap();

    let handoff = thru_in(dir.path())
        .args(["handoff", "--target", "claude"])
        .output()
        .unwrap();
    assert!(handoff.status.success());

    let export = thru_in(dir.path())
        .args(["export", "--target", "claude"])
        .output()
        .unwrap();
    assert!(export.status.success());
    let stdout = String::from_utf8_lossy(&export.stdout);
    assert!(stdout.contains("Task"));
    assert!(stdout.contains("Build OAuth flow"));
}

#[test]
fn test_export_delta_outputs_changes() {
    let dir = setup_workspace();
    thru_in(dir.path())
        .args(["add", "goal", "Initial goal"])
        .output()
        .unwrap();
    thru_in(dir.path())
        .args(["export"])
        .output()
        .unwrap();
    thru_in(dir.path())
        .args(["add", "decision", "Use PKCE"])
        .output()
        .unwrap();

    let output = thru_in(dir.path())
        .args(["export", "--delta"])
        .output()
        .unwrap();
    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("What changed since the last handoff"));
    assert!(stdout.contains("Use PKCE"));
}

#[test]
fn test_handoff_alias_outputs_rendered_frame() {
    let dir = setup_workspace();
    thru_in(dir.path())
        .args(["add", "goal", "Build OAuth flow"])
        .output()
        .unwrap();

    let output = thru_in(dir.path())
        .args(["handoff", "--target", "claude"])
        .output()
        .unwrap();
    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("Task"));
    assert!(stdout.contains("Build OAuth flow"));
}

#[test]
fn test_handoff_delta_json_outputs_expected_fields() {
    let dir = setup_workspace();
    thru_in(dir.path())
        .args(["add", "goal", "Build OAuth flow"])
        .output()
        .unwrap();
    thru_in(dir.path())
        .args(["handoff"])
        .output()
        .unwrap();
    thru_in(dir.path())
        .args(["add", "decision", "Use PKCE for public clients"])
        .output()
        .unwrap();

    let output = thru_in(dir.path())
        .args(["handoff", "--delta", "--json"])
        .output()
        .unwrap();
    assert!(output.status.success());
    let parsed: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert!(parsed.get("objective").is_some() || parsed.get("new_decisions").is_some());
    assert!(parsed.get("task").is_some());
}

#[test]
fn test_handoff_delta_outputs_changes_since_snapshot() {
    let dir = setup_workspace();
    thru_in(dir.path())
        .args(["add", "goal", "Initial goal"])
        .output()
        .unwrap();
    let output = thru_in(dir.path())
        .args(["snapshot", "--save"])
        .output()
        .unwrap();
    assert!(output.status.success());
    thru_in(dir.path())
        .args(["add", "goal", "Goal added after baseline"])
        .output()
        .unwrap();

    let output = thru_in(dir.path())
        .args(["handoff", "--delta"])
        .output()
        .unwrap();
    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("What changed since the last handoff"));
    assert!(stdout.contains("+ Goal added after baseline"));
}

#[test]
fn test_handoff_includes_recent_findings_after_ingest() {
    let dir = setup_workspace();
    let resp = dir.path().join("handoff-findings.txt");
    std::fs::write(
        &resp,
        "I recommend using PKCE for public clients.\nRisk: mobile session recovery could break.",
    )
    .unwrap();
    thru_in(dir.path())
        .args(["ingest", resp.to_str().unwrap(), "--source", "claude"])
        .output()
        .unwrap();

    let output = thru_in(dir.path()).args(["handoff"]).output().unwrap();
    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("What changed recently"));
    assert!(stdout.contains("decision") || stdout.contains("risk"));
}

#[test]
fn test_ingest_populates_repo_anchors_in_state() {
    let dir = setup_workspace();
    let resp = dir.path().join("anchors.txt");
    std::fs::write(
        &resp,
        "Update src/auth/refresh.ts and function refreshToken for token rotation.",
    )
    .unwrap();
    thru_in(dir.path())
        .args(["ingest", resp.to_str().unwrap(), "--source", "claude"])
        .output()
        .unwrap();

    let output = thru_in(dir.path()).args(["snapshot"]).output().unwrap();
    assert!(output.status.success());
    let parsed: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    let anchors = parsed["repo_anchors"].as_array().unwrap();
    assert!(!anchors.is_empty());
    let has_refresh = anchors
        .iter()
        .any(|a| a.as_str().unwrap_or("").contains("src/auth/refresh.ts"));
    assert!(has_refresh);
}

#[test]
fn test_use_alias_switches_task() {
    let dir = setup_workspace();
    thru_in(dir.path())
        .args(["init", "second-task"])
        .output()
        .unwrap();

    let output = thru_in(dir.path())
        .args(["use", "second-task"])
        .output()
        .unwrap();
    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("Switched to task: second-task"));
}

#[test]
fn test_status_shows_counts() {
    let dir = setup_workspace();
    thru_in(dir.path())
        .args(["add", "goal", "Status test goal"])
        .output()
        .unwrap();

    let output = thru_in(dir.path()).args(["status"]).output().unwrap();
    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("Task: test-task"));
    assert!(stdout.contains("State items:"));
    assert!(stdout.contains("Responses:"));
}

#[test]
fn test_responses_lists_imported_records() {
    let dir = setup_workspace();
    let resp = dir.path().join("response2.txt");
    std::fs::write(&resp, "I recommend adding endpoint tests.").unwrap();

    thru_in(dir.path())
        .args(["ingest", resp.to_str().unwrap(), "--source", "claude"])
        .output()
        .unwrap();

    let output = thru_in(dir.path()).args(["responses"]).output().unwrap();
    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("claude"));
}

#[test]
fn test_stats_outputs_counts() {
    let dir = setup_workspace();
    thru_in(dir.path())
        .args(["add", "goal", "Stats goal"])
        .output()
        .unwrap();

    let output = thru_in(dir.path()).args(["stats"]).output().unwrap();
    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("Task stats"));
    assert!(stdout.contains("canonical_items"));
    assert!(stdout.contains("goals:"));
}

#[test]
fn test_timeline_outputs_events() {
    let dir = setup_workspace();
    thru_in(dir.path())
        .args(["add", "goal", "Timeline goal"])
        .output()
        .unwrap();

    let output = thru_in(dir.path()).args(["timeline"]).output().unwrap();
    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("Task timeline"));
    assert!(stdout.contains("task created"));
    assert!(stdout.contains("goal added"));
}

#[test]
fn test_continue_outputs_summary() {
    let dir = setup_workspace();
    thru_in(dir.path())
        .args(["add", "next", "Implement refresh endpoint"])
        .output()
        .unwrap();
    let resp = dir.path().join("response3.txt");
    std::fs::write(&resp, "I recommend feature flag rollout for refresh changes.").unwrap();
    thru_in(dir.path())
        .args(["ingest", resp.to_str().unwrap(), "--source", "claude"])
        .output()
        .unwrap();

    let output = thru_in(dir.path()).args(["continue"]).output().unwrap();
    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("Current objective"));
    assert!(stdout.contains("What changed recently"));
    assert!(stdout.contains("What is currently important"));
    assert!(stdout.contains("What to do next"));
    assert!(stdout.contains("What the next model should know"));
    assert!(stdout.contains("Use `thru handoff`"));
}

#[test]
fn test_continue_json_outputs_expected_fields() {
    let dir = setup_workspace();
    thru_in(dir.path())
        .args(["add", "next", "Implement refresh endpoint"])
        .output()
        .unwrap();
    let output = thru_in(dir.path())
        .args(["continue", "--json"])
        .output()
        .unwrap();
    assert!(output.status.success());
    let parsed: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(parsed["schema_version"], "1.0");
    assert_eq!(parsed["task"], "test-task");
    assert_eq!(parsed["delta_mode"], false);
    assert!(parsed["recent_updates"].is_array());
    assert!(parsed["next_steps"].is_array());
}

#[test]
fn test_continue_delta_outputs_changes_since_snapshot() {
    let dir = setup_workspace();
    thru_in(dir.path())
        .args(["add", "next", "Initial step"])
        .output()
        .unwrap();
    let output = thru_in(dir.path())
        .args(["snapshot", "--save"])
        .output()
        .unwrap();
    assert!(output.status.success());
    thru_in(dir.path())
        .args(["add", "next", "Step after baseline"])
        .output()
        .unwrap();

    let output = thru_in(dir.path())
        .args(["continue", "--delta"])
        .output()
        .unwrap();
    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("Current objective"));
    assert!(stdout.contains("What changed recently"));
    assert!(stdout.contains("Step after baseline"));
}

#[test]
fn test_continue_delta_json_includes_baseline_snapshot() {
    let dir = setup_workspace();
    let output = thru_in(dir.path())
        .args(["snapshot", "--save"])
        .output()
        .unwrap();
    assert!(output.status.success());
    let output = thru_in(dir.path())
        .args(["continue", "--json", "--delta"])
        .output()
        .unwrap();
    assert!(output.status.success());
    let parsed: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(parsed["delta_mode"], true);
    assert!(parsed["baseline_snapshot"].as_str().is_some());
}

#[test]
fn test_continue_delta_against_snapshot_path_outputs_changes() {
    let dir = setup_workspace();
    thru_in(dir.path())
        .args(["add", "next", "Baseline step"])
        .output()
        .unwrap();
    let output = thru_in(dir.path())
        .args(["snapshot", "--save"])
        .output()
        .unwrap();
    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    let saved_line = stdout
        .lines()
        .find(|l| l.starts_with("Saved snapshot: "))
        .expect("snapshot path line");
    let snapshot_path = saved_line.trim_start_matches("Saved snapshot: ").trim().to_string();

    thru_in(dir.path())
        .args(["add", "next", "Step after explicit baseline"])
        .output()
        .unwrap();

    let output = thru_in(dir.path())
        .args(["continue", "--delta", "--against", &snapshot_path])
        .output()
        .unwrap();
    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("Current objective"));
    assert!(stdout.contains("Step after explicit baseline"));
}

#[test]
fn test_continue_delta_against_snapshot_path_json_includes_baseline() {
    let dir = setup_workspace();
    let output = thru_in(dir.path())
        .args(["snapshot", "--save"])
        .output()
        .unwrap();
    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    let saved_line = stdout
        .lines()
        .find(|l| l.starts_with("Saved snapshot: "))
        .expect("snapshot path line");
    let snapshot_path = saved_line.trim_start_matches("Saved snapshot: ").trim().to_string();

    let output = thru_in(dir.path())
        .args(["continue", "--json", "--delta", "--against", &snapshot_path])
        .output()
        .unwrap();
    assert!(output.status.success());
    let parsed: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(parsed["delta_mode"], true);
    assert_eq!(parsed["baseline_snapshot"], snapshot_path);
}

#[test]
fn test_continue_json_schema_version_flag_accepts_supported_version() {
    let dir = setup_workspace();
    let output = thru_in(dir.path())
        .args(["continue", "--json", "--schema-version", "1.0"])
        .output()
        .unwrap();
    assert!(output.status.success());
    let parsed: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(parsed["schema_version"], "1.0");
}

#[test]
fn test_continue_json_schema_version_flag_rejects_unsupported_version() {
    let dir = setup_workspace();
    let output = thru_in(dir.path())
        .args(["continue", "--json", "--schema-version", "9.9"])
        .output()
        .unwrap();
    assert!(!output.status.success());
    assert_eq!(output.status.code(), Some(2));
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("unsupported continue JSON schema_version"));
}

#[test]
fn test_reasoning_outputs_solution_logic_header() {
    let dir = setup_workspace();
    thru_in(dir.path())
        .args(["add", "goal", "Implement OAuth PKCE"])
        .output()
        .unwrap();

    let output = thru_in(dir.path()).args(["reasoning"]).output().unwrap();
    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("Solution logic"));
    assert!(stdout.contains("Objective"));
}

#[test]
fn test_reasoning_outputs_links() {
    let dir = setup_workspace();
    thru_in(dir.path())
        .args(["add", "goal", "Implement OAuth PKCE"])
        .output()
        .unwrap();
    thru_in(dir.path())
        .args(["add", "decision", "Use PKCE for public clients"])
        .output()
        .unwrap();
    thru_in(dir.path())
        .args(["add", "risk", "PKCE verifier storage bug could break login"])
        .output()
        .unwrap();
    thru_in(dir.path())
        .args(["add", "next", "Add PKCE integration tests"])
        .output()
        .unwrap();

    let output = thru_in(dir.path()).args(["reasoning"]).output().unwrap();
    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("Objective"));
    assert!(stdout.contains("Supported by decisions"));
    assert!(stdout.contains("Decision: Use PKCE for public clients"));
    assert!(stdout.contains("Introduces risk"));
    assert!(stdout.contains("Drives action"));
}

#[test]
fn test_reasoning_json_outputs_expected_fields() {
    let dir = setup_workspace();
    thru_in(dir.path())
        .args(["add", "goal", "Implement OAuth PKCE"])
        .output()
        .unwrap();
    thru_in(dir.path())
        .args(["add", "decision", "Use PKCE for public clients"])
        .output()
        .unwrap();
    thru_in(dir.path())
        .args(["add", "next", "Add PKCE integration tests"])
        .output()
        .unwrap();

    let output = thru_in(dir.path())
        .args(["reasoning", "--json"])
        .output()
        .unwrap();
    assert!(output.status.success());
    let parsed: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(parsed["schema_version"], "1.0");
    assert_eq!(parsed["task"], "test-task");
    assert!(parsed["objective"].is_string());
    assert!(parsed["links"].is_array());
    assert!(parsed["graph"]["nodes"].is_array());
    assert!(parsed["graph"]["edges"].is_array());
}

#[test]
fn test_reasoning_json_schema_version_flag_accepts_supported_version() {
    let dir = setup_workspace();
    thru_in(dir.path())
        .args(["add", "decision", "Use PKCE for public clients"])
        .output()
        .unwrap();

    let output = thru_in(dir.path())
        .args(["reasoning", "--json", "--schema-version", "1.0"])
        .output()
        .unwrap();
    assert!(output.status.success());
    let parsed: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(parsed["schema_version"], "1.0");
}

#[test]
fn test_reasoning_delta_outputs_changes_since_handoff() {
    let dir = setup_workspace();
    thru_in(dir.path())
        .args(["add", "goal", "Implement OAuth"])
        .output()
        .unwrap();
    thru_in(dir.path())
        .args(["handoff"])
        .output()
        .unwrap();
    thru_in(dir.path())
        .args(["add", "decision", "Use feature-flag rollout"])
        .output()
        .unwrap();
    thru_in(dir.path())
        .args(["add", "risk", "Mobile session recovery may regress"])
        .output()
        .unwrap();

    let output = thru_in(dir.path())
        .args(["reasoning", "--delta"])
        .output()
        .unwrap();
    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(
        stdout.contains("Reasoning changes since last handoff")
            || stdout.contains("No reasoning changes")
            || stdout.contains("feature-flag")
            || stdout.contains("Mobile session")
    );
}

#[test]
fn test_reasoning_json_schema_version_flag_rejects_unsupported_version() {
    let dir = setup_workspace();
    let output = thru_in(dir.path())
        .args(["reasoning", "--json", "--schema-version", "9.9"])
        .output()
        .unwrap();
    assert!(!output.status.success());
    assert_eq!(output.status.code(), Some(2));
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("unsupported reasoning JSON schema_version"));
}

#[test]
fn test_doctor_reports_workspace_ok() {
    let dir = setup_workspace();
    let output = thru_in(dir.path()).args(["doctor"]).output().unwrap();
    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("Workspace OK"));
    assert!(stdout.contains("Active task: test-task"));
}

#[test]
fn test_migrate_rewrites_state_with_schema_version() {
    let dir = setup_workspace();
    let state_path = dir.path().join(".thru/tasks/test-task/state.json");
    let text = std::fs::read_to_string(&state_path).unwrap();
    let mut value: serde_json::Value = serde_json::from_str(&text).unwrap();
    value
        .as_object_mut()
        .unwrap()
        .remove("schema_version");
    std::fs::write(
        &state_path,
        serde_json::to_string_pretty(&value).unwrap(),
    )
    .unwrap();

    let output = thru_in(dir.path()).args(["migrate"]).output().unwrap();
    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("Migration complete."));
    assert!(stdout.contains("target_schema_version: 1"));

    let migrated_text = std::fs::read_to_string(&state_path).unwrap();
    let migrated: serde_json::Value = serde_json::from_str(&migrated_text).unwrap();
    assert_eq!(migrated["schema_version"], 1);
}

#[test]
fn test_migrate_rejects_unsupported_schema_target() {
    let dir = setup_workspace();
    let output = thru_in(dir.path())
        .args(["migrate", "--to", "9"])
        .output()
        .unwrap();
    assert!(!output.status.success());
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("unsupported state schema version"));
}

#[test]
fn test_repair_restores_missing_task_files() {
    let dir = setup_workspace();
    let task_dir = dir.path().join(".thru/tasks/test-task");
    let _ = std::fs::remove_file(task_dir.join("meta.json"));
    let _ = std::fs::remove_file(task_dir.join("state.json"));
    let _ = std::fs::remove_file(task_dir.join("ops.log"));
    let _ = std::fs::remove_file(task_dir.join("candidates.jsonl"));
    let _ = std::fs::remove_dir_all(task_dir.join("responses"));
    let _ = std::fs::remove_dir_all(task_dir.join("snapshots"));

    let output = thru_in(dir.path()).args(["repair"]).output().unwrap();
    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("Repair complete."));
    assert!(task_dir.join("meta.json").exists());
    assert!(task_dir.join("state.json").exists());
    assert!(task_dir.join("ops.log").exists());
    assert!(task_dir.join("candidates.jsonl").exists());
    assert!(task_dir.join("responses").exists());
    assert!(task_dir.join("snapshots").exists());
}

#[test]
fn test_repair_normalizes_duplicate_state_anchors() {
    let dir = setup_workspace();
    let state_path = dir.path().join(".thru/tasks/test-task/state.json");
    let mut value: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(&state_path).unwrap()).unwrap();
    value["repo_anchors"] = serde_json::json!(["src/a.rs", "src/a.rs", "src/b.rs"]);
    std::fs::write(&state_path, serde_json::to_string_pretty(&value).unwrap()).unwrap();

    let output = thru_in(dir.path()).args(["repair"]).output().unwrap();
    assert!(output.status.success());

    let snap = thru_in(dir.path()).args(["snapshot"]).output().unwrap();
    assert!(snap.status.success());
    let parsed: serde_json::Value = serde_json::from_slice(&snap.stdout).unwrap();
    let anchors = parsed["repo_anchors"].as_array().unwrap();
    assert_eq!(anchors.len(), 2);
}

#[test]
fn test_diff_reports_changes_against_snapshot() {
    let dir = setup_workspace();
    thru_in(dir.path())
        .args(["add", "goal", "Initial goal"])
        .output()
        .unwrap();
    let output = thru_in(dir.path())
        .args(["snapshot", "--save"])
        .output()
        .unwrap();
    assert!(output.status.success());

    thru_in(dir.path())
        .args(["add", "goal", "New goal after snapshot"])
        .output()
        .unwrap();

    let output = thru_in(dir.path()).args(["diff"]).output().unwrap();
    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("Diff vs snapshot"));
    assert!(stdout.contains("goal:"));
    assert!(stdout.contains("+ New goal after snapshot"));
}

#[test]
fn test_diff_last_n_uses_older_snapshot() {
    let dir = setup_workspace();
    thru_in(dir.path())
        .args(["add", "goal", "Goal A"])
        .output()
        .unwrap();
    let output = thru_in(dir.path())
        .args(["snapshot", "--save"])
        .output()
        .unwrap();
    assert!(output.status.success());

    thru_in(dir.path())
        .args(["add", "goal", "Goal B"])
        .output()
        .unwrap();
    let output = thru_in(dir.path())
        .args(["snapshot", "--save"])
        .output()
        .unwrap();
    assert!(output.status.success());

    thru_in(dir.path())
        .args(["add", "goal", "Goal C"])
        .output()
        .unwrap();

    let output = thru_in(dir.path())
        .args(["diff", "--last", "2"])
        .output()
        .unwrap();
    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("+ Goal B"));
    assert!(stdout.contains("+ Goal C"));
}

#[test]
fn test_diff_against_snapshot_path() {
    let dir = setup_workspace();
    thru_in(dir.path())
        .args(["add", "goal", "Base goal"])
        .output()
        .unwrap();

    let output = thru_in(dir.path())
        .args(["snapshot", "--save"])
        .output()
        .unwrap();
    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    let saved_line = stdout
        .lines()
        .find(|l| l.starts_with("Saved snapshot: "))
        .expect("snapshot path line");
    let snapshot_path = saved_line.trim_start_matches("Saved snapshot: ").trim();

    thru_in(dir.path())
        .args(["add", "goal", "New goal with explicit baseline"])
        .output()
        .unwrap();

    let output = thru_in(dir.path())
        .args(["diff", "--against", snapshot_path])
        .output()
        .unwrap();
    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("+ New goal with explicit baseline"));
}

#[test]
fn test_diff_json_outputs_machine_readable_report() {
    let dir = setup_workspace();
    thru_in(dir.path())
        .args(["add", "goal", "Base goal"])
        .output()
        .unwrap();
    let output = thru_in(dir.path())
        .args(["snapshot", "--save"])
        .output()
        .unwrap();
    assert!(output.status.success());

    thru_in(dir.path())
        .args(["add", "goal", "Goal after snapshot"])
        .output()
        .unwrap();

    let output = thru_in(dir.path())
        .args(["diff", "--json"])
        .output()
        .unwrap();
    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    let parsed: serde_json::Value = serde_json::from_str(&stdout).expect("valid JSON diff");
    assert_eq!(parsed["schema_version"], "1.0");
    assert_eq!(parsed["task"], "test-task");
    assert!(parsed["baseline_snapshot"].as_str().unwrap().contains("snapshots"));
    assert!(parsed["total_changes"].as_u64().unwrap() >= 1);
}

#[test]
fn test_diff_json_schema_version_flag_accepts_supported_version() {
    let dir = setup_workspace();
    thru_in(dir.path())
        .args(["add", "goal", "Base goal"])
        .output()
        .unwrap();
    let output = thru_in(dir.path())
        .args(["snapshot", "--save"])
        .output()
        .unwrap();
    assert!(output.status.success());
    thru_in(dir.path())
        .args(["add", "goal", "Goal after snapshot"])
        .output()
        .unwrap();

    let output = thru_in(dir.path())
        .args(["diff", "--json", "--schema-version", "1.0"])
        .output()
        .unwrap();
    assert!(output.status.success());
    let parsed: serde_json::Value =
        serde_json::from_slice(&output.stdout).expect("valid json output");
    assert_eq!(parsed["schema_version"], "1.0");
}

#[test]
fn test_diff_json_schema_version_flag_rejects_unsupported_version() {
    let dir = setup_workspace();
    thru_in(dir.path())
        .args(["add", "goal", "Base goal"])
        .output()
        .unwrap();
    let output = thru_in(dir.path())
        .args(["snapshot", "--save"])
        .output()
        .unwrap();
    assert!(output.status.success());

    let output = thru_in(dir.path())
        .args(["diff", "--json", "--schema-version", "9.9"])
        .output()
        .unwrap();
    assert!(!output.status.success());
    assert_eq!(output.status.code(), Some(2));
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("unsupported diff JSON schema_version"));
}

#[test]
fn test_explain_state_item_outputs_provenance() {
    let dir = setup_workspace();
    thru_in(dir.path())
        .args(["add", "goal", "Explain goal"])
        .output()
        .unwrap();

    let snap = thru_in(dir.path()).args(["snapshot"]).output().unwrap();
    assert!(snap.status.success());
    let parsed: serde_json::Value = serde_json::from_slice(&snap.stdout).unwrap();
    let id = parsed["goals"][0]["id"].as_str().unwrap().to_string();

    let output = thru_in(dir.path())
        .args(["explain", &id])
        .output()
        .unwrap();
    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("State item: Explain goal"));
    assert!(stdout.contains("Kind: goal"));
}

#[test]
fn test_explain_candidate_outputs_details() {
    let dir = setup_workspace();
    let resp = dir.path().join("explain-candidate.txt");
    std::fs::write(&resp, "I recommend using PKCE for public clients.").unwrap();
    thru_in(dir.path())
        .args(["ingest", resp.to_str().unwrap(), "--source", "claude"])
        .output()
        .unwrap();

    let cands = thru_in(dir.path())
        .args(["candidates", "--ids"])
        .output()
        .unwrap();
    assert!(cands.status.success());
    let stdout = String::from_utf8_lossy(&cands.stdout);
    let line = stdout.lines().next().expect("candidate line");
    let id = line
        .split(']')
        .next()
        .unwrap()
        .trim_start_matches("  [")
        .to_string();

    let output = thru_in(dir.path())
        .args(["explain", &id])
        .output()
        .unwrap();
    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("Candidate:"));
    assert!(stdout.contains("Source label: claude"));
}

#[test]
fn test_bench_flow_outputs_metrics() {
    let dir = tempfile::tempdir().unwrap();
    let output = thru_in(dir.path())
        .args(["bench-flow"])
        .output()
        .unwrap();
    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("bench_flow"));
    assert!(stdout.contains("first_value_ms:"));
    assert!(stdout.contains("handoff_token_estimate:"));
    assert!(stdout.contains("pin_rate_proxy:"));
}

#[test]
fn test_qa_report_json_outputs_expected_fields() {
    let dir = setup_workspace();
    let output = thru_in(dir.path())
        .args(["qa-report", "--json"])
        .output()
        .unwrap();
    assert!(output.status.success());
    let parsed: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(parsed["schema_version"], "1.0");
    assert_eq!(parsed["diff_json_schema_version"], "1.0");
    assert!(parsed["bench_flow"]["first_value_ms"].as_u64().is_some());
    assert!(parsed["candidate_stats"]["pin_rate_proxy"].is_number());
}

#[test]
fn test_empty_state_message() {
    let dir = setup_workspace();
    let output = thru_in(dir.path())
        .args(["state"])
        .output()
        .unwrap();
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("no state yet"));
}

#[test]
fn test_no_workspace_error() {
    let dir = tempfile::tempdir().unwrap();
    let output = thru_in(dir.path())
        .args(["state"])
        .output()
        .unwrap();
    assert!(!output.status.success());
}

#[test]
fn test_agent_json_workflow_all_commands_produce_valid_json() {
    let dir = setup_workspace();
    thru_in(dir.path())
        .args(["add", "goal", "Build OAuth PKCE"])
        .output()
        .unwrap();
    thru_in(dir.path())
        .args(["add", "decision", "Use PKCE for public clients"])
        .output()
        .unwrap();
    thru_in(dir.path())
        .args(["handoff"])
        .output()
        .unwrap();

    for (args, required_fields) in [
        (vec!["state", "--json"], vec!["task", "goals"]),
        (vec!["stats", "--json"], vec!["task"]),
        (vec!["handoff", "--json"], vec!["objective", "decisions"]),
        (vec!["handoff", "--delta", "--json"], vec!["task"]),
        (vec!["reasoning", "--json"], vec!["objective", "links", "graph"]),
        (vec!["reasoning", "--delta", "--json"], vec!["task"]),
        (vec!["updates", "--json"], vec!["schema_version", "task", "updates"]),
        (vec!["continue", "--json"], vec!["objective", "next_steps"]),
        (vec!["continue", "--delta", "--json"], vec!["delta_mode"]),
    ] {
        let output = thru_in(dir.path()).args(&args).output().unwrap();
        assert!(
            output.status.success(),
            "{} failed: {}",
            args.join(" "),
            String::from_utf8_lossy(&output.stderr)
        );
        let parsed: serde_json::Value = serde_json::from_slice(&output.stdout)
            .unwrap_or_else(|e| panic!("{} produced invalid JSON: {}", args.join(" "), e));
        for field in &required_fields {
            assert!(
                parsed.get(field).is_some(),
                "{} missing field '{}'",
                args.join(" "),
                field
            );
        }
    }
}

#[test]
fn test_eval_fixture_oauth_flow_passes() {
    let dir = tempfile::tempdir().unwrap();
    let project_root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap().parent().unwrap();
    let fixture_path = project_root.join("eval").join("fixtures").join("oauth-flow");
    if !fixture_path.is_dir() {
        return; // skip if eval fixtures not present
    }
    let output = thru_in(dir.path())
        .args(["eval-fixture", fixture_path.to_str().unwrap()])
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "eval-fixture failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("checks:") && stdout.contains("passed"));
}

#[test]
fn test_log_last_n() {
    let dir = setup_workspace();
    for i in 0..5 {
        thru_in(dir.path())
            .args(["add", "goal", &format!("Goal {}", i)])
            .output()
            .unwrap();
    }

    let output = thru_in(dir.path())
        .args(["log", "--last", "2"])
        .output()
        .unwrap();
    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    let lines: Vec<&str> = stdout.lines().collect();
    assert_eq!(lines.len(), 2);
}
