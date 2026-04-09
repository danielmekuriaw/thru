//! thru-store: workspace and state storage for the thru AI work state engine.
//!
//! Manages the `.thru/` directory, task state, operation logs, candidate memory,
//! and response records.

pub mod workspace;

pub use workspace::{
    EngineConfig, HandoffMarker, HarvestPolicyConfig, RenderPolicyConfig, TaskMeta, Workspace,
    WorkspaceConfig,
};
