use crate::{Builder, Result};
use std::sync::Arc;

type Include<M> = Arc<dyn Fn(Builder<M>) -> Result<Builder<M>> + Send + Sync>;

/// An explicit mapping from a public include name to native typed relation operations.
pub struct AllowedInclude<M> {
    pub(crate) name: String,
    pub(crate) apply: Include<M>,
}

impl<M> Clone for AllowedInclude<M> {
    fn clone(&self) -> Self {
        Self {
            name: self.name.clone(),
            apply: Arc::clone(&self.apply),
        }
    }
}

impl<M> AllowedInclude<M> {
    pub fn callback(
        name: impl Into<String>,
        apply: impl Fn(Builder<M>) -> Result<Builder<M>> + Send + Sync + 'static,
    ) -> Self {
        Self {
            name: name.into(),
            apply: Arc::new(apply),
        }
    }
}
