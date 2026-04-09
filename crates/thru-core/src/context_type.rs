//! Typed context registry and identifiers.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

/// A canonical context type identifier (for example: `decision`, `risk`).
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct ContextType(String);

impl ContextType {
    pub fn new(value: impl Into<String>) -> Self {
        let value = value.into().trim().to_ascii_lowercase();
        ContextType(value)
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }

    pub fn goal() -> Self {
        Self::new("goal")
    }
    pub fn constraint() -> Self {
        Self::new("constraint")
    }
    pub fn decision() -> Self {
        Self::new("decision")
    }
    pub fn question() -> Self {
        Self::new("question")
    }
    pub fn next_step() -> Self {
        Self::new("next_step")
    }
    pub fn risk() -> Self {
        Self::new("risk")
    }
    pub fn artifact_ref() -> Self {
        Self::new("artifact_ref")
    }
    pub fn anchor() -> Self {
        Self::new("anchor")
    }
    pub fn note() -> Self {
        Self::new("note")
    }
}

impl std::fmt::Display for ContextType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

/// A merge policy for promoted state items of this type.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MergeStrategy {
    Append,
    SemanticDedupe,
    ReplaceLatest,
}

/// A render hint for default renderers.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RenderClass {
    AcceptedState,
    OpenLoop,
    Evidence,
    Neutral,
}

/// Definition of a registered context type.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ContextTypeDefinition {
    pub canonical_name: ContextType,
    pub description: String,
    pub merge_strategy: MergeStrategy,
    pub render_class: RenderClass,
    pub default_priority: u8,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub schema_ref: Option<String>,
}

/// Registry of known context types.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ContextTypeRegistry {
    definitions: BTreeMap<String, ContextTypeDefinition>,
}

impl ContextTypeRegistry {
    pub fn with_builtins() -> Self {
        let mut registry = ContextTypeRegistry::default();
        for def in builtin_definitions() {
            registry.register(def);
        }
        registry
    }

    pub fn register(&mut self, definition: ContextTypeDefinition) {
        self.definitions
            .insert(definition.canonical_name.as_str().to_string(), definition);
    }

    pub fn get(&self, name: &str) -> Option<&ContextTypeDefinition> {
        self.definitions.get(&name.to_ascii_lowercase())
    }

    pub fn contains(&self, name: &str) -> bool {
        self.definitions.contains_key(&name.to_ascii_lowercase())
    }

    pub fn definitions(&self) -> impl Iterator<Item = &ContextTypeDefinition> {
        self.definitions.values()
    }
}

pub fn builtin_definitions() -> Vec<ContextTypeDefinition> {
    vec![
        builtin(ContextType::goal(), "Desired end state", MergeStrategy::SemanticDedupe, RenderClass::AcceptedState, 95),
        builtin(
            ContextType::constraint(),
            "Known boundary or requirement",
            MergeStrategy::SemanticDedupe,
            RenderClass::AcceptedState,
            92,
        ),
        builtin(
            ContextType::decision(),
            "Chosen or likely chosen approach",
            MergeStrategy::SemanticDedupe,
            RenderClass::AcceptedState,
            90,
        ),
        builtin(
            ContextType::question(),
            "Open uncertainty needing resolution",
            MergeStrategy::Append,
            RenderClass::OpenLoop,
            80,
        ),
        builtin(
            ContextType::next_step(),
            "Near-term action item",
            MergeStrategy::Append,
            RenderClass::OpenLoop,
            85,
        ),
        builtin(
            ContextType::risk(),
            "Potential failure mode or downside",
            MergeStrategy::SemanticDedupe,
            RenderClass::OpenLoop,
            88,
        ),
        builtin(
            ContextType::artifact_ref(),
            "Reference to external artifact",
            MergeStrategy::Append,
            RenderClass::Evidence,
            70,
        ),
        builtin(
            ContextType::anchor(),
            "Anchor into relevant workspace context",
            MergeStrategy::Append,
            RenderClass::Evidence,
            75,
        ),
        builtin(
            ContextType::note(),
            "General context note",
            MergeStrategy::Append,
            RenderClass::Neutral,
            60,
        ),
    ]
}

fn builtin(
    canonical_name: ContextType,
    description: &str,
    merge_strategy: MergeStrategy,
    render_class: RenderClass,
    default_priority: u8,
) -> ContextTypeDefinition {
    ContextTypeDefinition {
        canonical_name,
        description: description.to_string(),
        merge_strategy,
        render_class,
        default_priority,
        schema_ref: None,
    }
}
