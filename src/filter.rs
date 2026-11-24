use crate::{
    Attributes, Comparison, Config, Error, Expression, ModelSchema, Predicate, Relation,
    RelationalDatabase, Result, Select, Value, builder::related_select, request::scalar,
};
use std::sync::Arc;

pub struct FilterContext<'a> {
    pub database: &'a dyn RelationalDatabase,
    pub model: &'a ModelSchema,
    pub config: &'a Config,
}

impl FilterContext<'_> {
    /// Resolve an explicit route-bound model argument; missing values are errors.
    pub fn resolve(&self, table: &str, key: &str, value: &Value) -> Result<Attributes> {
        let mut query = Select::new(table);
        query.where_equal(key, value.clone());
        query.limit = Some(1);
        self.database
            .select(&query)?
            .pop()
            .ok_or_else(|| Error::InvalidFilterValue(value.to_string()))
    }
}

pub trait Filter: Send + Sync {
    fn apply(
        &self,
        query: &mut Select,
        value: &Value,
        property: &str,
        context: &FilterContext<'_>,
    ) -> Result<()>;
}

impl<F> Filter for F
where
    F: Fn(&mut Select, &Value, &str, &FilterContext<'_>) -> Result<()> + Send + Sync,
{
    fn apply(
        &self,
        query: &mut Select,
        value: &Value,
        property: &str,
        context: &FilterContext<'_>,
    ) -> Result<()> {
        self(query, value, property, context)
    }
}

#[derive(Debug, Clone, Copy)]
pub enum FilterOperator {
    Equal,
    NotEqual,
    LessThan,
    GreaterThan,
    LessThanOrEqual,
    GreaterThanOrEqual,
    Dynamic,
}

#[derive(Clone)]
enum Kind {
    Exact,
    Partial,
    BeginsWith,
    EndsWith,
    Operator(FilterOperator, bool),
    BelongsTo,
    Trashed,
    Custom(Arc<dyn Filter>),
    Scope(Arc<dyn Filter>),
    Group(bool, Vec<AllowedFilter>),
}

#[derive(Clone)]
pub struct AllowedFilter {
    pub(crate) name: String,
    internal: String,
    kind: Kind,
    ignored: Vec<Value>,
    pub(crate) default: Option<Value>,
    nullable: bool,
    delimiter: Option<String>,
    relation_constraint: bool,
}

impl AllowedFilter {
    fn new(name: impl Into<String>, kind: Kind) -> Self {
        let name = name.into();
        Self {
            internal: name.clone(),
            name,
            kind,
            ignored: vec![],
            default: None,
            nullable: false,
            delimiter: None,
            relation_constraint: true,
        }
    }
    pub fn exact(name: impl Into<String>) -> Self {
        Self::new(name, Kind::Exact)
    }
    pub fn partial(name: impl Into<String>) -> Self {
        Self::new(name, Kind::Partial)
    }
    pub fn begins_with(name: impl Into<String>) -> Self {
        Self::new(name, Kind::BeginsWith)
    }
    pub fn ends_with(name: impl Into<String>) -> Self {
        Self::new(name, Kind::EndsWith)
    }
    pub fn belongs_to(name: impl Into<String>) -> Self {
        Self::new(name, Kind::BelongsTo)
    }
    pub fn trashed() -> Self {
        Self::new("trashed", Kind::Trashed)
    }
    pub fn trashed_named(name: impl Into<String>) -> Self {
        Self::new(name, Kind::Trashed)
    }
    pub fn operator(name: impl Into<String>, operator: FilterOperator) -> Self {
        Self::new(name, Kind::Operator(operator, false))
    }
    /// OR the individual values of an operator filter, rather than AND them.
    pub fn or_values(mut self) -> Self {
        if let Kind::Operator(_, any) = &mut self.kind {
            *any = true;
        }
        self
    }
    pub fn custom(name: impl Into<String>, filter: impl Filter + 'static) -> Self {
        Self::new(name, Kind::Custom(Arc::new(filter)))
    }
    pub fn callback(
        name: impl Into<String>,
        filter: impl Fn(&mut Select, &Value, &str, &FilterContext<'_>) -> Result<()>
        + Send
        + Sync
        + 'static,
    ) -> Self {
        Self::custom(name, filter)
    }
    /// Rust scopes are explicit functions, not model-method reflection.
    pub fn scope(
        name: impl Into<String>,
        scope: impl Fn(&mut Select, &Value, &str, &FilterContext<'_>) -> Result<()>
        + Send
        + Sync
        + 'static,
    ) -> Self {
        Self::new(name, Kind::Scope(Arc::new(scope)))
    }
    pub fn group_or(name: impl Into<String>, members: Vec<Self>) -> Result<Self> {
        Self::group(name, members, true)
    }
    pub fn group_and(name: impl Into<String>, members: Vec<Self>) -> Result<Self> {
        Self::group(name, members, false)
    }
    fn group(name: impl Into<String>, members: Vec<Self>, any: bool) -> Result<Self> {
        if members.is_empty() {
            return Err(Error::InvalidQuery(
                "filter group requires at least one member".into(),
            ));
        }
        Ok(Self::new(name, Kind::Group(any, members)))
    }
    pub fn internal_name(mut self, name: impl Into<String>) -> Self {
        self.internal = name.into();
        self
    }
    pub fn name(&self) -> &str {
        &self.name
    }
    pub fn ignore(mut self, values: impl IntoIterator<Item = Value>) -> Self {
        for value in values {
            flatten(value, &mut self.ignored);
        }
        self
    }
    pub fn default(mut self, value: impl Into<Value>) -> Self {
        let value = value.into();
        if value.is_null() {
            self.nullable = true;
        }
        self.default = Some(value);
        self
    }
    pub fn unset_default(mut self) -> Self {
        self.default = None;
        self
    }
    pub fn nullable(mut self) -> Self {
        self.nullable = true;
        self
    }
    pub fn delimiter(mut self, delimiter: impl Into<String>) -> Self {
        self.delimiter = Some(delimiter.into());
        self
    }
    pub fn without_relation_constraint(mut self) -> Self {
        self.relation_constraint = false;
        self
    }

    pub(crate) fn apply(
        &self,
        query: &mut Select,
        value: &Value,
        context: &FilterContext<'_>,
    ) -> Result<()> {
        let delimiter =
            self.delimiter
                .as_deref()
                .unwrap_or(if context.config.filter_value_splitting_enabled {
                    &context.config.delimiter
                } else {
                    ""
                });
        let value = split(value.clone(), delimiter);
        let Some(mut value) = remove_ignored(value, &self.ignored) else {
            return Ok(());
        };
        if self.nullable && value == Value::String(String::new()) {
            value = Value::Null;
        }
        if value.is_null() && !self.nullable {
            return Ok(());
        }
        self.apply_value(query, &value, &self.internal, context)
    }

    fn apply_value(
        &self,
        query: &mut Select,
        value: &Value,
        property: &str,
        context: &FilterContext<'_>,
    ) -> Result<()> {
        if let Kind::Group(any, members) = &self.kind {
            let mut groups = vec![];
            for member in members {
                let mut sub = Select::new(&query.table);
                sub.alias.clone_from(&query.alias);
                member.apply(&mut sub, value, context)?;
                if !sub.predicates.is_empty() {
                    groups.push(Predicate::And(sub.predicates));
                }
            }
            if !groups.is_empty() {
                query.predicates.push(if *any {
                    Predicate::Or(groups)
                } else {
                    Predicate::And(groups)
                });
            }
            return Ok(());
        }
        if matches!(self.kind, Kind::Partial | Kind::BeginsWith | Kind::EndsWith)
            && value.is_array()
            && values(value)
                .iter()
                .all(|value| scalar(value).is_none_or(|text| text.is_empty()))
        {
            return Ok(());
        }
        if self.relation_constraint && !matches!(self.kind, Kind::Custom(_) | Kind::Trashed) {
            let path = if matches!(self.kind, Kind::BelongsTo) {
                Some(property.split_once('.').unwrap_or((property, "")))
            } else {
                property.split_once('.')
            };
            if let Some((head, tail)) = path {
                if let Some((_, relation)) = context
                    .model
                    .relations
                    .iter()
                    .find(|(name, _)| name == head)
                {
                    if let Some(polymorphic) = &relation.polymorphic {
                        let mut variants = vec![];
                        for (kind, model) in &polymorphic.targets {
                            let concrete = Relation {
                                model: Box::new(model.clone()),
                                polymorphic: None,
                                ..relation.clone()
                            };
                            let mut schema = context.model.clone();
                            schema.relations.retain(|(name, _)| name != head);
                            schema.relations.push((head.into(), concrete));
                            let mut sub = Select::new(&query.table);
                            sub.alias.clone_from(&query.alias);
                            let nested = FilterContext {
                                model: &schema,
                                ..*context
                            };
                            self.apply_value(&mut sub, value, property, &nested)?;
                            sub.predicates.push(Predicate::equal(
                                query.qualify(&polymorphic.type_column),
                                kind.clone(),
                            ));
                            variants.push(Predicate::And(sub.predicates));
                        }
                        query.predicates.push(Predicate::Or(variants));
                        return Ok(());
                    }
                    let mut sub = related_select(
                        relation,
                        &format!("{}_relation", query.alias),
                        &query.alias,
                    );
                    let nested = FilterContext {
                        model: &relation.model,
                        ..*context
                    };
                    if matches!(self.kind, Kind::BelongsTo) && tail.is_empty() {
                        sub.predicates.push(Predicate::In(
                            Expression::column(sub.qualify(&relation.model.key)),
                            values(value),
                        ));
                    } else {
                        self.apply_value(&mut sub, value, tail, &nested)?;
                    }
                    query.predicates.push(Predicate::Exists(Box::new(sub)));
                    return Ok(());
                }
                if matches!(self.kind, Kind::BelongsTo) {
                    return Err(Error::InvalidQuery(format!("unknown relationship: {head}")));
                }
            }
        }
        let column = Expression::column(if property.contains('.') {
            property.into()
        } else {
            query.qualify(property)
        });
        match &self.kind {
            Kind::Exact | Kind::BelongsTo => {
                query.predicates.push(if value.is_null() {
                    Predicate::Null(column, false)
                } else if value.is_array() {
                    Predicate::In(column, values(value))
                } else {
                    Predicate::Compare(column, Comparison::Equal, Expression::value(value.clone()))
                });
            }
            Kind::Partial | Kind::BeginsWith | Kind::EndsWith => {
                let mut predicates = vec![];
                for item in values(value) {
                    let Some(mut text) = scalar(&item).or_else(|| item.is_null().then(String::new))
                    else {
                        continue;
                    };
                    if value.is_array() && text.is_empty() {
                        continue;
                    }
                    let mut column = column.clone();
                    if matches!(self.kind, Kind::Partial) {
                        text = text.to_lowercase();
                        column = Expression::Lower(Box::new(column));
                    }
                    let text = text
                        .replace('\\', "\\\\")
                        .replace('%', "\\%")
                        .replace('_', "\\_");
                    let pattern = match self.kind {
                        Kind::BeginsWith => format!("{text}%"),
                        Kind::EndsWith => format!("%{text}"),
                        _ => format!("%{text}%"),
                    };
                    predicates.push(Predicate::Like(column, pattern));
                }
                if !predicates.is_empty() {
                    query.predicates.push(Predicate::Or(predicates));
                }
            }
            Kind::Operator(operator, any) => {
                let mut predicates = vec![];
                for value in values(value) {
                    let (operator, value) = operator_value(*operator, value)?;
                    if value.is_null() {
                        if !matches!(operator, Comparison::Equal | Comparison::NotEqual) {
                            return Err(Error::InvalidFilterValue(
                                "null only supports equality operators".into(),
                            ));
                        }
                        predicates.push(Predicate::Null(
                            column.clone(),
                            operator == Comparison::NotEqual,
                        ));
                    } else {
                        predicates.push(Predicate::Compare(
                            column.clone(),
                            operator,
                            Expression::value(value),
                        ));
                    }
                }
                query.predicates.push(if *any {
                    Predicate::Or(predicates)
                } else {
                    Predicate::And(predicates)
                });
            }
            Kind::Trashed => {
                let key = context.model.soft_delete.as_ref().ok_or_else(|| {
                    Error::InvalidQuery("trashed requires a soft-delete column".into())
                })?;
                let column = Expression::column(query.qualify(key));
                query.scopes.remove("soft_delete");
                match value.as_str() {
                    Some("with") => {}
                    Some("only") => query.predicates.push(Predicate::Null(column, true)),
                    _ => query.predicates.push(Predicate::Null(column, false)),
                }
            }
            Kind::Custom(filter) | Kind::Scope(filter) => {
                filter.apply(query, value, property, context)?
            }
            Kind::Group(_, _) => unreachable!(),
        }
        Ok(())
    }
}

impl From<&str> for AllowedFilter {
    fn from(name: &str) -> Self {
        Self::partial(name)
    }
}

fn values(value: &Value) -> Vec<Value> {
    match value {
        Value::Array(values) => values.clone(),
        value => vec![value.clone()],
    }
}
fn flatten(value: Value, result: &mut Vec<Value>) {
    match value {
        Value::Array(values) => {
            for value in values {
                flatten(value, result);
            }
        }
        value => result.push(value),
    }
}
fn split(value: Value, delimiter: &str) -> Value {
    match value {
        Value::String(ref text) if !delimiter.is_empty() && text.contains(delimiter) => {
            Value::Array(
                text.split(delimiter)
                    .map(|text| Value::String(text.into()))
                    .collect(),
            )
        }
        Value::Array(values) => Value::Array(
            values
                .into_iter()
                .map(|value| split(value, delimiter))
                .collect(),
        ),
        Value::Object(values) => Value::Object(
            values
                .into_iter()
                .map(|(key, value)| (key, split(value, delimiter)))
                .collect(),
        ),
        value => value,
    }
}
fn ignored(value: &Value, ignore: &Value) -> bool {
    if let Value::Bool(boolean) = value {
        return ignore == value || ignore.as_str() == Some(if *boolean { "true" } else { "false" });
    }
    if value == ignore {
        return true;
    }
    if value.is_null() {
        return ignore.as_str() == Some("");
    }
    match (scalar(value), scalar(ignore)) {
        (Some(left), Some(right)) => {
            left == right
                || left
                    .parse::<f64>()
                    .ok()
                    .zip(right.parse::<f64>().ok())
                    .is_some_and(|(left, right)| left == right)
        }
        _ => false,
    }
}
fn remove_ignored(value: Value, ignores: &[Value]) -> Option<Value> {
    match value {
        Value::Array(values) => {
            let values: Vec<_> = values
                .into_iter()
                .filter_map(|value| remove_ignored(value, ignores))
                .collect();
            (!values.is_empty()).then_some(Value::Array(values))
        }
        Value::Object(values) => {
            let values: serde_json::Map<_, _> = values
                .into_iter()
                .filter_map(|(key, value)| remove_ignored(value, ignores).map(|value| (key, value)))
                .collect();
            (!values.is_empty()).then_some(Value::Object(values))
        }
        value => (!ignores.iter().any(|ignore| ignored(&value, ignore))).then_some(value),
    }
}
fn operator_value(operator: FilterOperator, mut value: Value) -> Result<(Comparison, Value)> {
    let comparison = match operator {
        FilterOperator::Equal => Comparison::Equal,
        FilterOperator::NotEqual => Comparison::NotEqual,
        FilterOperator::LessThan => Comparison::Less,
        FilterOperator::GreaterThan => Comparison::Greater,
        FilterOperator::LessThanOrEqual => Comparison::LessOrEqual,
        FilterOperator::GreaterThanOrEqual => Comparison::GreaterOrEqual,
        FilterOperator::Dynamic => {
            let mut comparison = Comparison::Equal;
            if let Some(text) = value.as_str() {
                for (prefix, candidate) in [
                    ("<=", Comparison::LessOrEqual),
                    (">=", Comparison::GreaterOrEqual),
                    ("<>", Comparison::NotEqual),
                    ("<", Comparison::Less),
                    (">", Comparison::Greater),
                    ("=", Comparison::Equal),
                ] {
                    if let Some(text) = text.strip_prefix(prefix) {
                        comparison = candidate;
                        value = if text.is_empty() {
                            Value::Null
                        } else {
                            Value::String(text.into())
                        };
                        break;
                    }
                }
            } else if !value.is_null() {
                return Err(Error::InvalidFilterValue(
                    "dynamic operators require a string or null".into(),
                ));
            }
            comparison
        }
    };
    Ok((comparison, value))
}
