//! Renderer extension surface for task state views.

use std::collections::HashMap;
use std::sync::Arc;

use crate::state::TaskState;

pub trait Renderer {
    fn render(&self, state: &TaskState) -> String;
}

pub type RendererRef = Arc<dyn Renderer + Send + Sync>;

#[derive(Default)]
pub struct RendererRegistry {
    renderers: HashMap<String, RendererRef>,
}

impl RendererRegistry {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn register_renderer<R>(&mut self, name: impl Into<String>, renderer: R)
    where
        R: Renderer + Send + Sync + 'static,
    {
        self.renderers.insert(name.into(), Arc::new(renderer));
    }

    pub fn renderer(&self, name: &str) -> Option<RendererRef> {
        self.renderers.get(name).cloned()
    }
}
