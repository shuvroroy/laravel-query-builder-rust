use crate::{Builder, Result};
use std::{fmt, sync::Arc};

type Include<M> = Arc<dyn Fn(Builder<M>) -> Result<Builder<M>> + Send + Sync>;

/// An explicit mapping from a public include name to native typed relation operations.
#[must_use]
pub struct AllowedInclude<M> {
    pub(crate) name: String,
    pub(crate) apply: Include<M>,
}

impl<M> fmt::Debug for AllowedInclude<M> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("AllowedInclude")
            .field("name", &self.name)
            .finish_non_exhaustive()
    }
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
    /// Map an exact request name to a native relationship or aggregate operation.
    ///
    /// Callback errors propagate unchanged. Clones share callback captures.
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
