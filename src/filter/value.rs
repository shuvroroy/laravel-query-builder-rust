use crate::{Value, request::booleans};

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
