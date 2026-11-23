use crate::{Aggregate, Result, Select};
use std::sync::Arc;

pub trait Include: Send + Sync {
    fn apply(&self, query: &mut Select, property: &str) -> Result<()>;
}
impl<F> Include for F
where
    F: Fn(&mut Select, &str) -> Result<()> + Send + Sync,
{
    fn apply(&self, query: &mut Select, property: &str) -> Result<()> {
        self(query, property)
    }
}

pub(crate) type Constraint = Arc<dyn Fn(&mut Select) -> Result<()> + Send + Sync>;

#[derive(Clone)]
pub(crate) enum Kind {
    Relationship,
    Count,
    Exists,
    Aggregate(Aggregate, String, String),
    Custom(Arc<dyn Include>),
}

#[derive(Clone)]
pub struct AllowedInclude {
    pub(crate) name: String,
    pub(crate) internal: String,
    pub(crate) kind: Kind,
    pub(crate) constraint: Option<Constraint>,
    pub(crate) expand: bool,
}

impl AllowedInclude {
    fn new(name: impl Into<String>, kind: Kind) -> Self {
        let name = name.into();
        Self {
            internal: name.clone(),
            name,
            kind,
            constraint: None,
            expand: false,
        }
    }
    pub fn relationship(name: impl Into<String>) -> Self {
        Self::new(name, Kind::Relationship)
    }
    pub fn count(name: impl Into<String>) -> Self {
        Self::new(name, Kind::Count)
    }
    pub fn exists(name: impl Into<String>) -> Self {
        Self::new(name, Kind::Exists)
    }
    pub fn min(
        name: impl Into<String>,
        relation: impl Into<String>,
        column: impl Into<String>,
    ) -> Self {
        Self::aggregate(name, relation, column, Aggregate::Min)
    }
    pub fn max(
        name: impl Into<String>,
        relation: impl Into<String>,
        column: impl Into<String>,
    ) -> Self {
        Self::aggregate(name, relation, column, Aggregate::Max)
    }
    pub fn sum(
        name: impl Into<String>,
        relation: impl Into<String>,
        column: impl Into<String>,
    ) -> Self {
        Self::aggregate(name, relation, column, Aggregate::Sum)
    }
    pub fn avg(
        name: impl Into<String>,
        relation: impl Into<String>,
        column: impl Into<String>,
    ) -> Self {
        Self::aggregate(name, relation, column, Aggregate::Avg)
    }
    fn aggregate(
        name: impl Into<String>,
        relation: impl Into<String>,
        column: impl Into<String>,
        function: Aggregate,
    ) -> Self {
        Self::new(
            name,
            Kind::Aggregate(function, relation.into(), column.into()),
        )
    }
    pub fn callback(
        name: impl Into<String>,
        callback: impl Fn(&mut Select) -> Result<()> + Send + Sync + 'static,
    ) -> Self {
        Self::relationship(name).constrained(callback)
    }
    pub fn custom(name: impl Into<String>, include: impl Include + 'static) -> Self {
        Self::new(name, Kind::Custom(Arc::new(include)))
    }
    pub fn internal_name(mut self, name: impl Into<String>) -> Self {
        self.internal = name.into();
        self
    }
    pub fn constrained(
        mut self,
        callback: impl Fn(&mut Select) -> Result<()> + Send + Sync + 'static,
    ) -> Self {
        self.constraint = Some(Arc::new(callback));
        self
    }
    pub fn name(&self) -> &str {
        &self.name
    }
}

impl From<&str> for AllowedInclude {
    fn from(name: &str) -> Self {
        Self {
            expand: true,
            ..Self::relationship(name)
        }
    }
}
