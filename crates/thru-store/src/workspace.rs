//! Workspace management: `.thru/` directory, task CRUD, state/log I/O.

use std::collections::HashMap;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use thiserror::Error;

use thru_core::candidate::{Candidate, CandidateStatus};
use thru_core::operation::Operation;
use thru_core::response::ResponseRecord;
use thru_core::state::TaskState;

#[derive(Debug, Error)]
pub enum StoreError {
    #[error("workspace not initialized (no .thru/ directory found)")]
    NotInitialized,
    #[error("task '{0}' not found")]
    TaskNotFound(String),
    #[error("task '{0}' already exists")]
    TaskExists(String),
    #[error("no active task (use `thru switch <task>`)")]
    NoActiveTask,
    #[error("workspace is locked by another process")]
    WorkspaceLocked,
    #[error("io error: {0}")]
    Io(#[from] std::io::Error),
    #[error("json error: {0}")]
    Json(#[from] serde_json::Error),
    #[error("toml error: {0}")]
    Toml(String),
}

/// Harvest policy settings.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct HarvestPolicyConfig {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub min_confidence: Option<f64>,
    /// Max findings to surface per ingest (noise suppression). Default: 8.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_findings_per_ingest: Option<usize>,
}

/// Render policy settings.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct RenderPolicyConfig {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub style: Option<String>,
}

/// Effective engine behavior config.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct EngineConfig {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub profile: Option<String>,
    #[serde(default)]
    pub harvest: HarvestPolicyConfig,
    #[serde(default)]
    pub render: RenderPolicyConfig,
}

impl EngineConfig {
    fn merge_from(&mut self, other: &EngineConfig) {
        if other.profile.is_some() {
            self.profile = other.profile.clone();
        }
        if other.harvest.min_confidence.is_some() {
            self.harvest.min_confidence = other.harvest.min_confidence;
        }
        if other.harvest.max_findings_per_ingest.is_some() {
            self.harvest.max_findings_per_ingest = other.harvest.max_findings_per_ingest;
        }
        if other.render.style.is_some() {
            self.render.style = other.render.style.clone();
        }
    }
}

/// Workspace config stored at `.thru/config.toml`.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct WorkspaceConfig {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub active_task: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub default_provider: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub default_profile: Option<String>,
    #[serde(default)]
    pub engine: EngineConfig,
}

/// Task metadata stored at `.thru/tasks/<name>/meta.json`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TaskMeta {
    pub name: String,
    pub status: String,
    pub active_profile: String,
    pub created_at: String,
    pub updated_at: String,
    /// Repo root path when initialized inside a git repo.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub repo_root: Option<String>,
    /// True when .git was detected at init.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub git_detected: Option<bool>,
}

/// Handoff baseline marker stored at `.thru/tasks/<name>/handoff-marker.json`.
/// Records the snapshot used when a handoff was last produced, so `handoff --delta`
/// can show changes since that handoff rather than since an arbitrary snapshot.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HandoffMarker {
    pub timestamp: String,
    pub task: String,
    /// Path to the snapshot that was the baseline for this handoff.
    pub snapshot_path: String,
    pub target: String,
}

/// Handle to the `.thru/` workspace.
pub struct Workspace {
    root: PathBuf,
}

pub struct WorkspaceLockGuard {
    path: PathBuf,
}

impl Drop for WorkspaceLockGuard {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.path);
    }
}

impl Workspace {
    /// Find the `.thru/` directory by walking up from `start`.
    pub fn find(start: &Path) -> Result<Self, StoreError> {
        let mut dir = start.to_path_buf();
        loop {
            let candidate = dir.join(".thru");
            if candidate.is_dir() {
                return Ok(Workspace { root: candidate });
            }
            if !dir.pop() {
                return Err(StoreError::NotInitialized);
            }
        }
    }

    /// Initialize a new workspace at `dir/.thru/`.
    pub fn init(dir: &Path) -> Result<Self, StoreError> {
        let root = dir.join(".thru");
        fs::create_dir_all(root.join("tasks"))?;
        let ws = Workspace { root };
        ws.write_config(&WorkspaceConfig::default())?;
        Ok(ws)
    }

    // -- Config --

    fn config_path(&self) -> PathBuf {
        self.root.join("config.toml")
    }

    fn lock_path(&self) -> PathBuf {
        self.root.join(".lock")
    }

    pub fn acquire_lock(&self) -> Result<WorkspaceLockGuard, StoreError> {
        let path = self.lock_path();
        match fs::OpenOptions::new()
            .create_new(true)
            .write(true)
            .open(&path)
        {
            Ok(mut file) => {
                let pid = std::process::id();
                let _ = writeln!(file, "pid={}", pid);
                Ok(WorkspaceLockGuard { path })
            }
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {
                Err(StoreError::WorkspaceLocked)
            }
            Err(e) => Err(StoreError::Io(e)),
        }
    }

    pub fn read_config(&self) -> Result<WorkspaceConfig, StoreError> {
        let path = self.config_path();
        if !path.exists() {
            return Ok(WorkspaceConfig::default());
        }
        let text = fs::read_to_string(&path)?;
        toml::from_str(&text).map_err(|e| StoreError::Toml(e.to_string()))
    }

    pub fn write_config(&self, config: &WorkspaceConfig) -> Result<(), StoreError> {
        let text = toml::to_string_pretty(config).map_err(|e| StoreError::Toml(e.to_string()))?;
        write_text_atomic(&self.config_path(), &text)?;
        Ok(())
    }

    fn read_engine_config_file(path: &Path) -> Result<EngineConfig, StoreError> {
        if !path.exists() {
            return Ok(EngineConfig::default());
        }
        let text = fs::read_to_string(path)?;
        toml::from_str(&text).map_err(|e| StoreError::Toml(e.to_string()))
    }

    // -- Tasks --

    /// Detect if workspace is inside a git repo. Returns (repo_root, git_detected).
    fn detect_repo_context(&self) -> (Option<String>, Option<bool>) {
        let mut dir = self.root.clone();
        if !dir.pop() {
            return (None, Some(false));
        }
        loop {
            let git_dir = dir.join(".git");
            if git_dir.exists() {
                let repo_root = dir.to_string_lossy().to_string();
                return (Some(repo_root), Some(true));
            }
            if !dir.pop() {
                return (None, Some(false));
            }
        }
    }

    fn task_dir(&self, name: &str) -> PathBuf {
        self.root.join("tasks").join(name)
    }

    pub fn task_path(&self, name: &str) -> PathBuf {
        self.task_dir(name)
    }

    fn profile_config_path(&self, profile: &str) -> PathBuf {
        self.root.join("profiles").join(format!("{}.toml", profile))
    }

    /// Create a new task. Returns the initial TaskState.
    pub fn create_task(&self, name: &str) -> Result<TaskState, StoreError> {
        self.create_task_with_profile(name, "coding")
    }

    /// Create a new task with an explicit profile.
    pub fn create_task_with_profile(&self, name: &str, profile: &str) -> Result<TaskState, StoreError> {
        let dir = self.task_dir(name);
        if dir.exists() {
            return Err(StoreError::TaskExists(name.to_string()));
        }
        fs::create_dir_all(dir.join("responses"))?;
        fs::create_dir_all(dir.join("snapshots"))?;

        let (repo_root, git_detected) = self.detect_repo_context();

        let now = chrono::Utc::now().to_rfc3339();
        let meta = TaskMeta {
            name: name.to_string(),
            status: "active".to_string(),
            active_profile: profile.to_string(),
            created_at: now.clone(),
            updated_at: now,
            repo_root,
            git_detected,
        };
        let meta_path = self.task_dir(name).join("meta.json");
        let meta_text = serde_json::to_string_pretty(&meta)?;
        write_text_atomic(&meta_path, &meta_text)?;

        let state = TaskState::new(name);
        self.write_state(name, &state)?;

        Ok(state)
    }

    /// List all task names.
    pub fn list_tasks(&self) -> Result<Vec<String>, StoreError> {
        let tasks_dir = self.root.join("tasks");
        if !tasks_dir.exists() {
            return Ok(Vec::new());
        }
        let mut names = Vec::new();
        for entry in fs::read_dir(tasks_dir)? {
            let entry = entry?;
            if entry.file_type()?.is_dir() {
                if let Some(name) = entry.file_name().to_str() {
                    names.push(name.to_string());
                }
            }
        }
        names.sort();
        Ok(names)
    }

    /// Get the active task name from config, or error.
    pub fn active_task(&self) -> Result<String, StoreError> {
        let config = self.read_config()?;
        config.active_task.ok_or(StoreError::NoActiveTask)
    }

    /// Set the active task.
    pub fn set_active_task(&self, name: &str) -> Result<(), StoreError> {
        if !self.task_dir(name).exists() {
            return Err(StoreError::TaskNotFound(name.to_string()));
        }
        let mut config = self.read_config()?;
        config.active_task = Some(name.to_string());
        self.write_config(&config)
    }

    pub fn read_task_meta(&self, task: &str) -> Result<TaskMeta, StoreError> {
        let path = self.task_dir(task).join("meta.json");
        if !path.exists() {
            return Err(StoreError::TaskNotFound(task.to_string()));
        }
        let text = fs::read_to_string(&path)?;
        Ok(serde_json::from_str(&text)?)
    }

    pub fn write_task_meta(&self, task: &str, meta: &TaskMeta) -> Result<(), StoreError> {
        let path = self.task_dir(task).join("meta.json");
        let text = serde_json::to_string_pretty(meta)?;
        write_text_atomic(&path, &text)?;
        Ok(())
    }

    pub fn ensure_task_support_files(&self, task: &str) -> Result<(), StoreError> {
        let dir = self.task_dir(task);
        if !dir.exists() {
            return Err(StoreError::TaskNotFound(task.to_string()));
        }
        fs::create_dir_all(dir.join("responses"))?;
        fs::create_dir_all(dir.join("snapshots"))?;
        let ops = dir.join("ops.log");
        if !ops.exists() {
            write_text_atomic(&ops, "")?;
        }
        let candidates = dir.join("candidates.jsonl");
        if !candidates.exists() {
            write_text_atomic(&candidates, "")?;
        }
        Ok(())
    }

    /// Build effective policy config using precedence:
    /// global -> workspace -> task -> profile.
    pub fn effective_engine_config(&self, task: &str) -> Result<EngineConfig, StoreError> {
        let mut effective = EngineConfig::default();

        // global: ~/.config/thru/config.toml
        if let Ok(home) = std::env::var("HOME") {
            let global_path = PathBuf::from(home).join(".config/thru/config.toml");
            let global = Self::read_engine_config_file(&global_path)?;
            effective.merge_from(&global);
        }

        // workspace: .thru/config.toml (engine subtree + default profile)
        let ws_config = self.read_config()?;
        effective.merge_from(&ws_config.engine);
        if effective.profile.is_none() {
            effective.profile = ws_config.default_profile.clone();
        }

        // task: .thru/tasks/<task>/config.toml
        let task_cfg = Self::read_engine_config_file(&self.task_dir(task).join("config.toml"))?;
        effective.merge_from(&task_cfg);

        // task meta profile fallback
        if effective.profile.is_none() {
            let meta = self.read_task_meta(task)?;
            effective.profile = Some(meta.active_profile);
        }

        // profile: .thru/profiles/<name>.toml
        if let Some(profile_name) = effective.profile.clone() {
            let profile_cfg = Self::read_engine_config_file(&self.profile_config_path(&profile_name))?;
            effective.merge_from(&profile_cfg);
        }

        Ok(effective)
    }

    // -- State --

    pub fn read_state(&self, task: &str) -> Result<TaskState, StoreError> {
        let path = self.task_dir(task).join("state.json");
        if !path.exists() {
            return Err(StoreError::TaskNotFound(task.to_string()));
        }
        let text = fs::read_to_string(&path)?;
        Ok(serde_json::from_str(&text)?)
    }

    pub fn write_state(&self, task: &str, state: &TaskState) -> Result<(), StoreError> {
        let path = self.task_dir(task).join("state.json");
        let text = serde_json::to_string_pretty(state)?;
        write_text_atomic(&path, &text)?;
        Ok(())
    }

    // -- Operations log --

    pub fn append_op(&self, task: &str, op: &Operation) -> Result<(), StoreError> {
        let path = self.task_dir(task).join("ops.log");
        let mut line = serde_json::to_string(op)?;
        line.push('\n');
        use std::io::Write;
        let mut file = fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(path)?;
        file.write_all(line.as_bytes())?;
        Ok(())
    }

    pub fn read_ops(&self, task: &str) -> Result<Vec<Operation>, StoreError> {
        let path = self.task_dir(task).join("ops.log");
        if !path.exists() {
            return Ok(Vec::new());
        }
        let text = fs::read_to_string(&path)?;
        let mut ops = Vec::new();
        for line in text.lines() {
            if !line.trim().is_empty() {
                ops.push(serde_json::from_str(line)?);
            }
        }
        Ok(ops)
    }

    // -- Candidates --

    pub fn append_candidate(&self, task: &str, candidate: &Candidate) -> Result<(), StoreError> {
        let path = self.task_dir(task).join("candidates.jsonl");
        let mut line = serde_json::to_string(candidate)?;
        line.push('\n');
        use std::io::Write;
        let mut file = fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(path)?;
        file.write_all(line.as_bytes())?;
        Ok(())
    }

    pub fn read_candidates(&self, task: &str) -> Result<Vec<Candidate>, StoreError> {
        let path = self.task_dir(task).join("candidates.jsonl");
        if !path.exists() {
            return Ok(Vec::new());
        }
        let text = fs::read_to_string(&path)?;
        let mut candidates = Vec::new();
        for line in text.lines() {
            if !line.trim().is_empty() {
                candidates.push(serde_json::from_str(line)?);
            }
        }
        Ok(candidates)
    }

    /// Rewrite the candidates file (used after status changes like promote/reject).
    pub fn write_candidates(&self, task: &str, candidates: &[Candidate]) -> Result<(), StoreError> {
        let path = self.task_dir(task).join("candidates.jsonl");
        let mut buf = String::new();
        for c in candidates {
            buf.push_str(&serde_json::to_string(c)?);
            buf.push('\n');
        }
        write_text_atomic(&path, &buf)?;
        Ok(())
    }

    /// Return only active (non-promoted, non-rejected, non-expired) candidates.
    pub fn active_candidates(&self, task: &str) -> Result<Vec<Candidate>, StoreError> {
        Ok(self
            .read_candidates(task)?
            .into_iter()
            .filter(|c| matches!(c.status, CandidateStatus::New | CandidateStatus::Reinforced))
            .collect())
    }

    /// Build a lookup of candidate text -> list of candidates for reinforcement detection.
    pub fn candidate_text_index(
        &self,
        task: &str,
    ) -> Result<HashMap<String, Vec<Candidate>>, StoreError> {
        let candidates = self.active_candidates(task)?;
        let mut index: HashMap<String, Vec<Candidate>> = HashMap::new();
        for c in candidates {
            let key = c.text.to_lowercase();
            index.entry(key).or_default().push(c);
        }
        Ok(index)
    }

    // -- Responses --

    pub fn save_response(&self, task: &str, response: &ResponseRecord) -> Result<(), StoreError> {
        let dir = self.task_dir(task).join("responses");
        fs::create_dir_all(&dir)?;
        let count = fs::read_dir(&dir)?.count();
        let filename = format!("{:06}.json", count + 1);
        let path = dir.join(filename);
        let text = serde_json::to_string_pretty(response)?;
        write_text_atomic(&path, &text)?;
        Ok(())
    }

    pub fn response_count(&self, task: &str) -> Result<usize, StoreError> {
        let dir = self.task_dir(task).join("responses");
        if !dir.exists() {
            return Ok(0);
        }
        Ok(fs::read_dir(dir)?.count())
    }

    pub fn read_responses(&self, task: &str) -> Result<Vec<ResponseRecord>, StoreError> {
        let dir = self.task_dir(task).join("responses");
        if !dir.exists() {
            return Ok(Vec::new());
        }
        let mut entries = Vec::new();
        for entry in fs::read_dir(&dir)? {
            let entry = entry?;
            if entry.file_type()?.is_file() {
                entries.push(entry.path());
            }
        }
        entries.sort();
        let mut responses = Vec::new();
        for path in entries {
            let text = fs::read_to_string(path)?;
            responses.push(serde_json::from_str(&text)?);
        }
        Ok(responses)
    }

    pub fn save_snapshot(&self, task: &str, state: &TaskState) -> Result<PathBuf, StoreError> {
        let dir = self.task_dir(task).join("snapshots");
        fs::create_dir_all(&dir)?;
        let filename = format!("{}.json", chrono::Utc::now().timestamp_millis());
        let path = dir.join(filename);
        let text = serde_json::to_string_pretty(state)?;
        write_text_atomic(&path, &text)?;
        Ok(path)
    }

    pub fn list_snapshots(&self, task: &str) -> Result<Vec<PathBuf>, StoreError> {
        let dir = self.task_dir(task).join("snapshots");
        if !dir.exists() {
            return Ok(Vec::new());
        }
        let mut paths = Vec::new();
        for entry in fs::read_dir(dir)? {
            let entry = entry?;
            if entry.file_type()?.is_file() {
                paths.push(entry.path());
            }
        }
        paths.sort();
        Ok(paths)
    }

    pub fn read_snapshot(&self, path: &Path) -> Result<TaskState, StoreError> {
        let text = fs::read_to_string(path)?;
        Ok(serde_json::from_str(&text)?)
    }

    // -- Handoff marker --

    fn handoff_marker_path(&self, task: &str) -> PathBuf {
        self.task_dir(task).join("handoff-marker.json")
    }

    /// Read the last handoff marker for a task, if any.
    pub fn read_handoff_marker(&self, task: &str) -> Result<Option<HandoffMarker>, StoreError> {
        let path = self.handoff_marker_path(task);
        if !path.exists() {
            return Ok(None);
        }
        let text = fs::read_to_string(&path)?;
        Ok(Some(serde_json::from_str(&text)?))
    }

    /// Write the handoff marker for a task.
    pub fn write_handoff_marker(&self, task: &str, marker: &HandoffMarker) -> Result<(), StoreError> {
        let path = self.handoff_marker_path(task);
        let text = serde_json::to_string_pretty(marker)?;
        write_text_atomic(&path, &text)?;
        Ok(())
    }
}

fn write_text_atomic(path: &Path, contents: &str) -> Result<(), StoreError> {
    let parent = path
        .parent()
        .ok_or_else(|| std::io::Error::new(std::io::ErrorKind::Other, "path has no parent"))?;
    fs::create_dir_all(parent)?;
    let tmp_name = format!(
        ".{}.tmp-{}-{}",
        path.file_name()
            .and_then(|s| s.to_str())
            .unwrap_or("file"),
        std::process::id(),
        chrono::Utc::now().timestamp_nanos_opt().unwrap_or_default()
    );
    let tmp_path = parent.join(tmp_name);
    {
        let mut tmp = fs::File::create(&tmp_path)?;
        tmp.write_all(contents.as_bytes())?;
        tmp.sync_all()?;
    }
    fs::rename(&tmp_path, path)?;
    Ok(())
}
