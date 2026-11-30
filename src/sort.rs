use crate::{Builder, Result, col};
use std::sync::Arc;

type Sort<M> = Arc<dyn Fn(Builder<M>, bool) -> Result<Builder<M>> + Send + Sync>;

pub struct AllowedSort<M = ()> {
    pub(crate) name: String,
    internal: String,
    pub(crate) descending: bool,
    callback: Option<Sort<M>>,
}

pub(crate) enum DefaultSort<M> {
    Allowed(String),
    Custom(AllowedSort<M>),
}

impl<M> Clone for DefaultSort<M> {
    fn clone(&self) -> Self {
        match self {
            Self::Allowed(name) => Self::Allowed(name.clone()),
            Self::Custom(sort) => Self::Custom(sort.clone()),
        }
    }
}

impl<M> Clone for AllowedSort<M> {
    fn clone(&self) -> Self {
        Self {
            name: self.name.clone(),
            internal: self.internal.clone(),
            descending: self.descending,
            callback: self.callback.clone(),
        }
    }
}

impl<M> AllowedSort<M> {
    pub fn field(name: impl Into<String>) -> Self {
        let name = name.into();
        let descending = name.starts_with('-');
        let name = name.trim_start_matches('-').to_owned();
        Self {
            internal: name.clone(),
            name,
            descending,
            callback: None,
        }
    }
    /// Use descending order when this descriptor is installed as a trusted default sort.
    /// Explicit request signs always take precedence.
    pub fn descending(mut self) -> Self {
        self.descending = true;
        self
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
