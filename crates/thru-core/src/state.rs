//! Canonical task state: the compact shared memory used for context switching.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

/// Canonical task state. Persisted to `state.json`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TaskState {
    #[serde(default = "default_state_schema_version")]
    pub schema_version: u32,
    /// Task name / slug.
    pub task: String,
    pub goals: Vec<StateItem>,
    pub constraints: Vec<StateItem>,
    pub decisions: Vec<StateItem>,
    pub open_questions: Vec<StateItem>,
    pub next_steps: Vec<StateItem>,
    pub risks: Vec<StateItem>,
    /// Registered but non-core context types are stored here.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub custom_items: BTreeMap<String, Vec<StateItem>>,
    /// File paths, symbols, or anchors into the codebase.
    pub repo_anchors: Vec<String>,
}

/// A single item in canonical state (goal, decision, constraint, etc.).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StateItem {
    pub id: String,
    pub text: String,
    /// Response IDs that contributed to this item.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub sources: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub repo_anchors: Vec<String>,
    pub promoted_at: String,
}

impl TaskState {
    /// Create an empty state for a new task.
    pub fn new(task: &str) -> Self {
        TaskState {
            schema_version: default_state_schema_version(),
            task: task.to_string(),
            goals: Vec::new(),
            constraints: Vec::new(),
            decisions: Vec::new(),
            open_questions: Vec::new(),
            next_steps: Vec::new(),
            risks: Vec::new(),
            custom_items: BTreeMap::new(),
            repo_anchors: Vec::new(),
        }
    }

    /// Return true if the state has no items at all.
    pub fn is_empty(&self) -> bool {
        self.goals.is_empty()
            && self.constraints.is_empty()
            && self.decisions.is_empty()
            && self.open_questions.is_empty()
            && self.next_steps.is_empty()
            && self.risks.is_empty()
            && self.custom_items.values().all(Vec::is_empty)
    }

    /// Get the mutable vec for a given candidate kind.
    pub fn items_mut(&mut self, kind: &str) -> Option<&mut Vec<StateItem>> {
        match kind {
            "goal" => Some(&mut self.goals),
            "constraint" => Some(&mut self.constraints),
            "decision" => Some(&mut self.decisions),
            "question" => Some(&mut self.open_questions),
            "next_step" => Some(&mut self.next_steps),
            "risk" => Some(&mut self.risks),
            other => Some(self.custom_items.entry(other.to_string()).or_default()),
        }
    }

    /// Get the immutable vec for a given candidate kind.
    pub fn items(&self, kind: &str) -> Option<&Vec<StateItem>> {
        match kind {
            "goal" => Some(&self.goals),
            "constraint" => Some(&self.constraints),
            "decision" => Some(&self.decisions),
            "question" => Some(&self.open_questions),
            "next_step" => Some(&self.next_steps),
            "risk" => Some(&self.risks),
            other => self.custom_items.get(other),
        }
    }

    /// Iterate all item collections, including custom typed collections.
    pub fn all_items(&self) -> impl Iterator<Item = (&str, &Vec<StateItem>)> {
        let mut collections: Vec<(&str, &Vec<StateItem>)> = vec![
            ("goal", &self.goals),
            ("constraint", &self.constraints),
            ("decision", &self.decisions),
            ("question", &self.open_questions),
            ("next_step", &self.next_steps),
            ("risk", &self.risks),
        ];
        for (kind, items) in &self.custom_items {
            collections.push((kind.as_str(), items));
        }
        collections.into_iter()
    }
}

fn default_state_schema_version() -> u32 {
    1
}
