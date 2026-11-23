use crate::{Direction, Result, Select};
use std::sync::Arc;

pub trait Sort: Send + Sync {
    fn apply(&self, query: &mut Select, descending: bool, property: &str) -> Result<()>;
}

impl<F> Sort for F
where
    F: Fn(&mut Select, bool, &str) -> Result<()> + Send + Sync,
{
    fn apply(&self, query: &mut Select, descending: bool, property: &str) -> Result<()> {
        self(query, descending, property)
    }
}

#[derive(Clone)]
pub struct AllowedSort {
    pub(crate) name: String,
    pub(crate) internal: String,
    pub(crate) direction: Direction,
    callback: Option<Arc<dyn Sort>>,
}

impl AllowedSort {
    pub fn field(name: impl Into<String>) -> Self {
        let name = name.into();
        Self {
            direction: if name.starts_with('-') {
                Direction::Descending
            } else {
                Direction::Ascending
            },
            name: name.trim_start_matches('-').into(),
            internal: name.trim_start_matches('-').into(),
            callback: None,
        }
    }
    pub fn custom(name: impl Into<String>, sort: impl Sort + 'static) -> Self {
        Self {
            callback: Some(Arc::new(sort)),
            ..Self::field(name)
        }
    }
    pub fn callback(
        name: impl Into<String>,
        sort: impl Fn(&mut Select, bool, &str) -> Result<()> + Send + Sync + 'static,
    ) -> Self {
        Self::custom(name, sort)
    }
    pub fn internal_name(mut self, name: impl Into<String>) -> Self {
        self.internal = name.into();
        self
    }
    pub fn default_direction(mut self, direction: Direction) -> Self {
        self.direction = direction;
        self
    }
    pub fn name(&self) -> &str {
        &self.name
    }
    pub(crate) fn apply(&self, query: &mut Select, direction: Direction) -> Result<()> {
        if let Some(callback) = &self.callback {
            return callback.apply(query, direction == Direction::Descending, &self.internal);
        }
        let column = if self.internal.contains('.') {
            self.internal.clone()
        } else {
            query.qualify(&self.internal)
        };
        query
            .order
            .push((crate::Expression::column(column), direction));
        Ok(())
    }
}

impl From<&str> for AllowedSort {
    fn from(name: &str) -> Self {
        Self::field(name)
    }
}
