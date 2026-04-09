//! Extension registration surface for harvest pipeline components.

use std::collections::HashMap;
use std::sync::Arc;

use crate::pipeline::{
    AnchorProvider, Classifier, DefaultAnchorProvider, DefaultClassifier, DefaultSegmenter,
    Segmenter,
};
use crate::promote::{DefaultPromotionPolicy, PromotionPolicy};

pub type SegmenterRef = Arc<dyn Segmenter + Send + Sync>;
pub type ClassifierRef = Arc<dyn Classifier + Send + Sync>;
pub type AnchorProviderRef = Arc<dyn AnchorProvider + Send + Sync>;
pub type PromotionPolicyRef = Arc<dyn PromotionPolicy + Send + Sync>;

/// Registry of named extension implementations for the harvest pipeline.
#[derive(Default)]
pub struct ExtensionRegistry {
    segmenters: HashMap<String, SegmenterRef>,
    classifiers: HashMap<String, ClassifierRef>,
    anchor_providers: HashMap<String, AnchorProviderRef>,
    promotion_policies: HashMap<String, PromotionPolicyRef>,
}

impl ExtensionRegistry {
    pub fn with_defaults() -> Self {
        let mut registry = Self::default();
        registry.register_segmenter("default", DefaultSegmenter);
        registry.register_classifier("default", DefaultClassifier);
        registry.register_anchor_provider("default", DefaultAnchorProvider);
        registry.register_promotion_policy("default", DefaultPromotionPolicy);
        registry
    }

    pub fn register_segmenter<S>(&mut self, name: impl Into<String>, segmenter: S)
    where
        S: Segmenter + Send + Sync + 'static,
    {
        self.segmenters.insert(name.into(), Arc::new(segmenter));
    }

    pub fn register_classifier<C>(&mut self, name: impl Into<String>, classifier: C)
    where
        C: Classifier + Send + Sync + 'static,
    {
        self.classifiers.insert(name.into(), Arc::new(classifier));
    }

    pub fn register_anchor_provider<A>(&mut self, name: impl Into<String>, anchor_provider: A)
    where
        A: AnchorProvider + Send + Sync + 'static,
    {
        self.anchor_providers
            .insert(name.into(), Arc::new(anchor_provider));
    }

    pub fn register_promotion_policy<P>(&mut self, name: impl Into<String>, policy: P)
    where
        P: PromotionPolicy + Send + Sync + 'static,
    {
        self.promotion_policies.insert(name.into(), Arc::new(policy));
    }

    pub fn segmenter(&self, name: &str) -> Option<SegmenterRef> {
        self.segmenters.get(name).cloned()
    }

    pub fn classifier(&self, name: &str) -> Option<ClassifierRef> {
        self.classifiers.get(name).cloned()
    }

    pub fn anchor_provider(&self, name: &str) -> Option<AnchorProviderRef> {
        self.anchor_providers.get(name).cloned()
    }

    pub fn promotion_policy(&self, name: &str) -> Option<PromotionPolicyRef> {
        self.promotion_policies.get(name).cloned()
    }
}
