use crate::{Error, Result, Value, request::booleans};
use laravel::db::{self, Expr};

pub(super) fn expression(value: Value) -> Result<Expr> {
    Ok(match value {
        Value::Null => db::expr(None::<String>),
        Value::Bool(value) => db::expr(value),
        Value::String(value) => db::expr(value),
        Value::Number(value) if value.is_i64() => db::expr(value.as_i64()),
        Value::Number(value) if value.is_u64() => db::expr(value.as_u64()),
        Value::Number(value) => db::expr(value.as_f64()),
        _ => return Err(Error::ExpectedScalar),
    })
}

pub(super) fn extend_ignored(ignored: &mut Vec<Value>, values: impl IntoIterator<Item = Value>) {
    for value in values {
        match value {
            Value::Array(values) => extend_ignored(ignored, values),
            value => ignored.push(booleans(value)),
        }
    }
}

pub(super) fn resolve(
    value: Value,
    delimiter: &str,
    ignored: &[Value],
    nullable: bool,
) -> Option<Value> {
    match value {
        Value::String(ref text) if !delimiter.is_empty() && text.contains(delimiter) => resolve(
            Value::Array(text.split(delimiter).map(|text| text.into()).collect()),
            "",
            ignored,
            nullable,
        ),
        Value::Array(values) => {
            let values: Vec<_> = values
                .into_iter()
                .filter_map(|value| resolve(value, delimiter, ignored, nullable))
                .collect();
            (!values.is_empty()).then_some(Value::Array(values))
        }
        Value::Object(values) => {
            let values: serde_json::Map<_, _> = values
                .into_iter()
                .filter_map(|(key, value)| {
                    resolve(value, delimiter, ignored, nullable).map(|value| (key, value))
                })
                .collect();
            (!values.is_empty()).then_some(Value::Object(values))
        }
        value => {
            let value = booleans(value);
            if ignored.contains(&value) || (value.is_null() && !nullable) {
                return None;
            }
            Some(if nullable && value.as_str() == Some("") {
                Value::Null
            } else {
                value
            })
        }
    }
}
