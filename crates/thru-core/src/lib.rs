//! thru-core: shared types for the thru AI work state engine.
//!
//! Defines the data model for task state, candidates, operations, and responses.

pub mod candidate;
pub mod context_type;
pub mod id;
pub mod operation;
pub mod renderer;
pub mod response;
pub mod state;

pub use candidate::{Candidate, CandidateStatus};
pub use context_type::{
    builtin_definitions, ContextType, ContextTypeDefinition, ContextTypeRegistry, MergeStrategy,
    RenderClass,
};
pub use id::{gen_id, sha256_hex};
pub use operation::{OpKind, Operation};
pub use renderer::{Renderer, RendererRef, RendererRegistry};
pub use response::{ResponseRecord, TokenUsage};
pub use state::{StateItem, TaskState};
