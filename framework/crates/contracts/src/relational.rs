//! Backend-neutral relational query plans. Identifiers and values are distinct;
//! adapters must quote identifiers and bind values rather than interpolate them.
use crate::{Result, database::Attributes};
use serde_json::Value;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Comparison {
    Equal,
    NotEqual,
    Less,
    Greater,
    LessOrEqual,
    GreaterOrEqual,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Direction {
    Ascending,
    Descending,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Aggregate {
    Count,
    Min,
    Max,
    Sum,
    Avg,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Expression {
    /// A table wildcard; valid only in projections, with an empty output alias.
    All(String),
    Column(String),
    Value(Value),
    JsonPath(Box<Expression>, Vec<String>),
    Lower(Box<Expression>),
    Length(Box<Expression>),
    Aggregate(Aggregate, Option<Box<Expression>>),
    Subquery(Box<Select>),
    Case(Vec<(Predicate, Expression)>, Box<Expression>),
}

impl Expression {
    pub fn column(name: impl Into<String>) -> Self {
        let name = name.into();
        if let Some((column, path)) = name.split_once("->") {
            return Self::JsonPath(
                Box::new(Self::Column(column.into())),
                path.split("->").map(str::to_owned).collect(),
            );
        }
        Self::Column(name)
    }
    pub fn value(value: impl Into<Value>) -> Self {
        Self::Value(value.into())
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum Predicate {
    Compare(Expression, Comparison, Expression),
    In(Expression, Vec<Value>),
    Like(Expression, String),
    Null(Expression, bool),
    And(Vec<Predicate>),
    Or(Vec<Predicate>),
    Exists(Box<Select>),
}

impl Predicate {
    pub fn equal(column: impl Into<String>, value: impl Into<Value>) -> Self {
        Self::Compare(
            Expression::column(column),
            Comparison::Equal,
            Expression::value(value),
        )
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Join {
    pub table: String,
    pub alias: String,
    pub on: Predicate,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Select {
    pub table: String,
    pub alias: String,
    /// Empty means all columns on the base table. Aliases are output keys.
    pub columns: Vec<(Expression, String)>,
    /// Named framework scopes remain separate from explicit caller predicates.
    pub scopes: std::collections::BTreeMap<String, Predicate>,
    pub predicates: Vec<Predicate>,
    pub joins: Vec<Join>,
    pub order: Vec<(Expression, Direction)>,
    /// When nonempty, limit and offset apply independently within each partition.
    pub partition_by: Vec<Expression>,
    pub limit: Option<u32>,
    pub offset: u32,
    pub distinct: bool,
}

impl Select {
    pub fn new(table: impl Into<String>) -> Self {
        let table = table.into();
        Self {
            alias: table.clone(),
            table,
            columns: vec![],
            scopes: std::collections::BTreeMap::new(),
            predicates: vec![],
            joins: vec![],
            order: vec![],
            partition_by: vec![],
            limit: None,
            offset: 0,
            distinct: false,
        }
    }
    pub fn qualify(&self, column: &str) -> String {
        format!("{}.{}", self.alias, column)
    }
    pub fn where_equal(&mut self, column: &str, value: impl Into<Value>) {
        self.predicates
            .push(Predicate::equal(self.qualify(column), value));
    }
}

/// Optional extension for runtimes with a relational backend.
pub trait RelationalDatabase {
    fn select(&self, query: &Select) -> Result<Vec<Attributes>>;
    /// Count the result of a plan, preserving its distinct and projection semantics.
    fn count(&self, query: &Select) -> Result<u64>;
    /// Add an IN predicate, splitting distinct values into backend-sized batches.
    /// Ordering is preserved within each batch, not globally. Paginated plans
    /// must partition by `column`, so a partition cannot span multiple batches.
    /// Fixed bindings also consume capacity; an oversized fixed plan returns an error.
    fn select_batched(
        &self,
        query: &Select,
        column: &Expression,
        values: &[Value],
    ) -> Result<Vec<Attributes>>;
}

#[derive(Debug, Clone)]
pub struct ModelSchema {
    pub table: String,
    pub key: String,
    pub soft_delete: Option<String>,
    pub relations: Vec<(String, Relation)>,
}

impl ModelSchema {
    pub fn new(table: impl Into<String>) -> Self {
        Self {
            table: table.into(),
            key: "id".into(),
            soft_delete: None,
            relations: vec![],
        }
    }
    pub fn relation(mut self, name: impl Into<String>, relation: Relation) -> Self {
        self.relations.push((name.into(), relation));
        self
    }
    pub fn soft_deletes(mut self, column: impl Into<String>) -> Self {
        self.soft_delete = Some(column.into());
        self
    }
}

#[derive(Debug, Clone)]
pub struct Pivot {
    pub table: String,
    pub parent_key: String,
    pub related_key: String,
}

#[derive(Debug, Clone)]
pub struct Polymorphic {
    pub type_column: String,
    pub targets: Vec<(String, ModelSchema)>,
}

#[derive(Debug, Clone)]
pub struct Relation {
    pub model: Box<ModelSchema>,
    pub local_key: String,
    pub foreign_key: String,
    pub many: bool,
    pub pivot: Option<Pivot>,
    pub pivot_fields: Vec<String>,
    pub polymorphic: Option<Polymorphic>,
    /// Constraints use unqualified column names on the related table.
    pub constraints: Vec<Predicate>,
}

impl Relation {
    pub fn many(
        model: ModelSchema,
        local_key: impl Into<String>,
        foreign_key: impl Into<String>,
    ) -> Self {
        Self {
            model: Box::new(model),
            local_key: local_key.into(),
            foreign_key: foreign_key.into(),
            many: true,
            pivot: None,
            pivot_fields: vec![],
            polymorphic: None,
            constraints: vec![],
        }
    }
    pub fn one(
        model: ModelSchema,
        local_key: impl Into<String>,
        foreign_key: impl Into<String>,
    ) -> Self {
        Self {
            many: false,
            ..Self::many(model, local_key, foreign_key)
        }
    }
    pub fn through(mut self, pivot: Pivot) -> Self {
        self.pivot_fields = vec![pivot.parent_key.clone(), pivot.related_key.clone()];
        self.pivot = Some(pivot);
        self
    }
    pub fn without_pivot(mut self) -> Self {
        self.pivot_fields.clear();
        self
    }
    pub fn with_pivot(mut self, fields: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.pivot_fields.extend(fields.into_iter().map(Into::into));
        self
    }
    pub fn morph_to(
        type_column: impl Into<String>,
        id_column: impl Into<String>,
        targets: Vec<(String, ModelSchema)>,
    ) -> Result<Self> {
        let model = targets
            .first()
            .ok_or_else(|| crate::Error::Invalid("morph relation requires targets".into()))?
            .1
            .clone();
        Ok(Self {
            polymorphic: Some(Polymorphic {
                type_column: type_column.into(),
                targets,
            }),
            ..Self::one(model, id_column, "id")
        })
    }
    pub fn constrained(mut self, predicate: Predicate) -> Self {
        self.constraints.push(predicate);
        self
    }
}
