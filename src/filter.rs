use crate::{
    Builder, Config, Error, Result, Value, col,
    request::{booleans, scalar},
};
use laravel::{
    db::{self, Condition, Expr},
    model::Column,
};
use std::sync::Arc;

type Filter<M> = Arc<dyn Fn(Builder<M>, &Value) -> Result<Builder<M>> + Send + Sync>;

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

enum Kind<M> {
    Exact,
    Text(Arc<dyn Fn(&str) -> Condition + Send + Sync>),
    Operator(FilterOperator, bool),
    Custom(Filter<M>),
}

pub struct AllowedFilter<M = ()> {
    pub(crate) name: String,
    internal: String,
    kind: Kind<M>,
    pub(crate) default: Option<Value>,
    ignored: Vec<Value>,
    nullable: bool,
    delimiter: Option<String>,
}

impl<M: 'static> AllowedFilter<M> {
    fn new(name: impl Into<String>, kind: Kind<M>) -> Self {
        let name = name.into();
        Self {
            internal: name.clone(),
            name,
            kind,
            default: None,
            ignored: vec![],
            nullable: false,
            delimiter: None,
        }
    }
    pub fn exact(name: impl Into<String>) -> Self {
        Self::new(name, Kind::Exact)
    }
    pub fn partial<C: 'static>(name: impl Into<String>, column: Column<C, String>) -> Self {
        Self::new(
            name,
            Kind::Text(Arc::new(move |text| column.contains(text))),
        )
    }
    pub fn begins_with<C: 'static>(name: impl Into<String>, column: Column<C, String>) -> Self {
        Self::new(
            name,
            Kind::Text(Arc::new(move |text| column.starts_with(text))),
        )
    }
    pub fn ends_with<C: 'static>(name: impl Into<String>, column: Column<C, String>) -> Self {
        Self::new(
            name,
            Kind::Text(Arc::new(move |text| column.ends_with(text))),
        )
    }
    pub fn operator(name: impl Into<String>, operator: FilterOperator) -> Self {
        Self::new(name, Kind::Operator(operator, false))
    }
    pub fn callback(
        name: impl Into<String>,
        callback: impl Fn(Builder<M>, &Value) -> Result<Builder<M>> + Send + Sync + 'static,
    ) -> Self {
        Self::new(name, Kind::Custom(Arc::new(callback)))
    }
    pub fn internal_name(mut self, column: impl Into<String>) -> Self {
        self.internal = column.into();
        self
    }
    pub fn default(mut self, value: impl Into<Value>) -> Self {
        let value = value.into();
        self.nullable |= value.is_null();
        self.default = Some(value);
        self
    }
    pub fn nullable(mut self) -> Self {
        self.nullable = true;
        self
    }
    pub fn ignore(mut self, values: impl IntoIterator<Item = Value>) -> Self {
        self.ignored = values.into_iter().collect();
        self
    }
    pub fn delimiter(mut self, delimiter: impl Into<String>) -> Self {
        self.delimiter = Some(delimiter.into());
        self
    }
    pub fn or_values(mut self) -> Self {
        if let Kind::Operator(_, any) = &mut self.kind {
            *any = true;
        }
        self
    }

    pub(crate) fn apply(
        &self,
        query: Builder<M>,
        value: &Value,
        config: &Config,
    ) -> Result<Builder<M>> {
        let delimiter =
            self.delimiter
                .as_deref()
                .unwrap_or(if config.filter_value_splitting_enabled {
                    &config.delimiter
                } else {
                    ""
                });
        let value = booleans(split(value.clone(), delimiter));
        let mut values = match value {
            Value::Array(values) => values,
            value => vec![value],
        };
        values.retain(|value| !self.ignored.contains(value));
        if self.nullable {
            for value in &mut values {
                if value.as_str() == Some("") {
                    *value = Value::Null;
                }
            }
        } else {
            values.retain(|value| !value.is_null());
        }
        if values.is_empty() {
            return Ok(query);
        }
        if let Kind::Custom(callback) = &self.kind {
            let value = if values.len() == 1 {
                values.remove(0)
            } else {
                Value::Array(values)
            };
            return callback(query, &value);
        }
        let mut conditions = vec![];
        for value in values {
            let column = col(&self.internal);
            conditions.push(match &self.kind {
                Kind::Exact => column.eq(expression(&value)?),
                Kind::Text(condition) => {
                    let text = scalar(&value)
                        .ok_or_else(|| Error::InvalidFilterValue(value.to_string()))?;
                    condition(&text)
                }
                Kind::Operator(operator, _) => {
                    let (operator, value) = operator_value(*operator, value)?;
                    if value.is_null()
                        && !matches!(operator, FilterOperator::Equal | FilterOperator::NotEqual)
                    {
                        return Err(Error::InvalidFilterValue(
                            "null only supports equality operators".into(),
                        ));
                    }
                    let value = expression(&value)?;
                    match operator {
                        FilterOperator::Equal => column.eq(value),
                        FilterOperator::NotEqual => column.ne(value),
                        FilterOperator::LessThan => column.lt(value),
                        FilterOperator::GreaterThan => column.gt(value),
                        FilterOperator::LessThanOrEqual => column.le(value),
                        FilterOperator::GreaterThanOrEqual => column.ge(value),
                        FilterOperator::Dynamic => unreachable!(),
                    }
                }
                Kind::Custom(_) => unreachable!(),
            });
        }
        Ok(
            query.filter(if matches!(self.kind, Kind::Operator(_, false)) {
                db::all(conditions)
            } else {
                db::any(conditions)
            }),
        )
    }
}

fn expression(value: &Value) -> Result<Expr> {
    Ok(match value {
        Value::Null => db::expr(None::<String>),
        Value::Bool(value) => db::expr(*value),
        Value::String(value) => db::expr(value.clone()),
        Value::Number(value) if value.is_i64() => db::expr(value.as_i64()),
        Value::Number(value) if value.is_u64() => db::expr(value.as_u64()),
        Value::Number(value) => db::expr(value.as_f64()),
        _ => {
            return Err(Error::InvalidFilterValue(
                "expected a scalar filter value".into(),
            ));
        }
    })
}

fn split(value: Value, delimiter: &str) -> Value {
    match value {
        Value::String(ref text) if !delimiter.is_empty() && text.contains(delimiter) => {
            Value::Array(
                text.split(delimiter)
                    .map(|value| Value::String(value.into()))
                    .collect(),
            )
        }
        Value::Array(values) => Value::Array(
            values
                .into_iter()
                .flat_map(|value| match split(value, delimiter) {
                    Value::Array(values) => values,
                    value => vec![value],
                })
                .collect(),
        ),
        value => value,
    }
}

fn operator_value(operator: FilterOperator, value: Value) -> Result<(FilterOperator, Value)> {
    if !matches!(operator, FilterOperator::Dynamic) {
        return Ok((operator, value));
    }
    if value.is_null() {
        return Ok((FilterOperator::Equal, value));
    }
    let text = value.as_str().ok_or_else(|| {
        Error::InvalidFilterValue("dynamic operators require a string or null".into())
    })?;
    for (prefix, operator) in [
        ("<=", FilterOperator::LessThanOrEqual),
        (">=", FilterOperator::GreaterThanOrEqual),
        ("<>", FilterOperator::NotEqual),
        ("<", FilterOperator::LessThan),
        (">", FilterOperator::GreaterThan),
        ("=", FilterOperator::Equal),
    ] {
        if let Some(text) = text.strip_prefix(prefix) {
            return Ok((
                operator,
                if text.is_empty() {
                    Value::Null
                } else {
                    Value::String(text.into())
                },
            ));
        }
    }
    Ok((FilterOperator::Equal, value))
}
