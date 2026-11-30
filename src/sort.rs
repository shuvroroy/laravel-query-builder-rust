use crate::{Builder, Result, col};
use std::sync::Arc;

type Sort<M> = Arc<dyn Fn(Builder<M>, bool) -> Result<Builder<M>> + Send + Sync>;

pub struct AllowedSort<M = ()> {
    pub(crate) name: String,
    internal: String,
    callback: Option<Sort<M>>,
}

impl<M> AllowedSort<M> {
    pub fn field(name: impl Into<String>) -> Self {
        let name = name.into();
        Self {
            internal: name.clone(),
            name,
            callback: None,
        }
    }
    pub fn internal_name(mut self, column: impl Into<String>) -> Self {
        self.internal = column.into();
        self
    }
    pub fn callback(
        name: impl Into<String>,
        callback: impl Fn(Builder<M>, bool) -> Result<Builder<M>> + Send + Sync + 'static,
    ) -> Self {
        Self {
            callback: Some(Arc::new(callback)),
            ..Self::field(name)
        }
    }
    pub(crate) fn apply(&self, query: Builder<M>, descending: bool) -> Result<Builder<M>> {
        if let Some(callback) = &self.callback {
            return callback(query, descending);
        }
        let column = col(&self.internal);
        Ok(query.order_by(if descending {
            column.desc()
        } else {
            column.asc()
        }))
    }
}

impl<M> From<&str> for AllowedSort<M> {
    fn from(name: &str) -> Self {
        Self::field(name)
    }
}
