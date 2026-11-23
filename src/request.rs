use crate::{Error, Result};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use std::collections::BTreeMap;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Parameters {
    pub filter: Option<String>,
    pub sort: String,
    pub include: String,
    pub fields: String,
    pub append: String,
}

impl Default for Parameters {
    fn default() -> Self {
        Self {
            filter: Some("filter".into()),
            sort: "sort".into(),
            include: "include".into(),
            fields: "fields".into(),
            append: "append".into(),
        }
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub enum TableNameStrategy {
    #[serde(rename = "snake_case")]
    SnakeCase,
    #[serde(rename = "camelCase")]
    CamelCase,
    #[serde(rename = "none")]
    None,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    pub parameters: Parameters,
    pub delimiter: String,
    pub filter_value_splitting_enabled: bool,
    pub suffixes: BTreeMap<String, String>,
    pub disable_invalid_filter_query_exception: bool,
    pub disable_invalid_sort_query_exception: bool,
    pub disable_invalid_include_query_exception: bool,
    pub convert_relation_names_to_snake_case_plural: bool,
    pub convert_relation_table_name_strategy: Option<TableNameStrategy>,
    pub convert_field_names_to_snake_case: bool,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            parameters: Parameters::default(),
            delimiter: ",".into(),
            filter_value_splitting_enabled: true,
            suffixes: [
                ("count", "Count"),
                ("exists", "Exists"),
                ("min", "Min"),
                ("max", "Max"),
                ("sum", "Sum"),
                ("avg", "Avg"),
            ]
            .into_iter()
            .map(|(key, value)| (key.into(), value.into()))
            .collect(),
            disable_invalid_filter_query_exception: false,
            disable_invalid_sort_query_exception: false,
            disable_invalid_include_query_exception: false,
            convert_relation_names_to_snake_case_plural: true,
            convert_relation_table_name_strategy: None,
            convert_field_names_to_snake_case: false,
        }
    }
}

impl Config {
    pub fn from_runtime(config: &dyn spatie_laravel_contracts::Config) -> Result<Self> {
        Ok(serde_json::from_value(
            config
                .get("query-builder")
                .unwrap_or(Value::Object(Map::new())),
        )?)
    }
    pub(crate) fn suffix(&self, kind: &str) -> &str {
        self.suffixes
            .get(kind)
            .map(String::as_str)
            .unwrap_or(match kind {
                "count" => "Count",
                "exists" => "Exists",
                "min" => "Min",
                "max" => "Max",
                "sum" => "Sum",
                _ => "Avg",
            })
    }
}

/// Explicit request data: works with query strings or already-parsed HTTP bodies.
#[derive(Debug, Clone, Default)]
pub struct QueryBuilderRequest {
    data: Map<String, Value>,
}

impl QueryBuilderRequest {
    pub fn new(data: Value) -> Result<Self> {
        match data {
            Value::Object(data) => Ok(Self { data }),
            _ => Err(Error::InvalidQuery("request data must be an object".into())),
        }
    }
    pub fn from_query(query: &str) -> Result<Self> {
        let mut value = Value::Object(Map::new());
        for (key, item) in form_urlencoded::parse(query.trim_start_matches('?').as_bytes()) {
            let mut parts = vec![];
            let mut rest = key.as_ref();
            if let Some(index) = rest.find('[') {
                parts.push(&rest[..index]);
                rest = &rest[index..];
            } else {
                parts.push(rest);
                rest = "";
            }
            while !rest.is_empty() {
                let Some(tail) = rest.strip_prefix('[') else {
                    return Err(Error::InvalidQuery("malformed bracket parameter".into()));
                };
                let Some(index) = tail.find(']') else {
                    return Err(Error::InvalidQuery("unclosed bracket parameter".into()));
                };
                parts.push(&tail[..index]);
                rest = &tail[index + 1..];
                if parts.len() > 32 {
                    return Err(Error::InvalidQuery("parameter nesting exceeds 32".into()));
                }
            }
            insert(&mut value, &parts, Value::String(item.into_owned()))?;
        }
        Self::new(value)
    }
    pub fn data(&self) -> &Map<String, Value> {
        &self.data
    }
    pub fn filters(&self, config: &Config) -> Map<String, Value> {
        let value = config
            .parameters
            .filter
            .as_ref()
            .and_then(|name| self.data.get(name));
        let object = if config.parameters.filter.is_none() {
            Some(&self.data)
        } else {
            value.and_then(Value::as_object)
        };
        object
            .map(|object| {
                object
                    .iter()
                    .map(|(key, value)| (key.clone(), booleans(value.clone())))
                    .collect()
            })
            .unwrap_or_default()
    }
    pub fn sorts(&self, config: &Config) -> Vec<String> {
        self.parts(&config.parameters.sort, config)
    }
    pub fn includes(&self, config: &Config) -> Vec<String> {
        self.parts(&config.parameters.include, config)
    }
    pub fn appends(&self, config: &Config) -> Vec<String> {
        self.parts(&config.parameters.append, config)
    }
    fn parts(&self, name: &str, config: &Config) -> Vec<String> {
        parts(
            self.data.get(name).unwrap_or(&Value::Null),
            &config.delimiter,
        )
        .into_iter()
        .filter(|value| !value.is_empty() && value != "0")
        .collect()
    }
    pub fn fields(&self, config: &Config) -> BTreeMap<String, Vec<String>> {
        let mut fields = BTreeMap::<String, Vec<String>>::new();
        let Some(value) = self.data.get(&config.parameters.fields) else {
            return fields;
        };
        if let Value::Object(tables) = value {
            for (table, value) in tables {
                for field in parts(value, &config.delimiter) {
                    fields
                        .entry(table.clone())
                        .or_default()
                        .push(field.rsplit('.').next().unwrap_or(&field).into());
                }
            }
            return fields;
        }
        for field in parts(value, &config.delimiter) {
            let (table, name) = field.rsplit_once('.').unwrap_or(("_", &field));
            fields.entry(table.into()).or_default().push(name.into());
        }
        fields
    }
}

fn insert(target: &mut Value, parts: &[&str], value: Value) -> Result<()> {
    if parts.is_empty() {
        *target = value;
        return Ok(());
    }
    let part = parts[0];
    if part.is_empty() || part.bytes().all(|byte| byte.is_ascii_digit()) {
        if !target.is_array() {
            *target = Value::Array(vec![]);
        }
        let items = target.as_array_mut().unwrap();
        let index = if part.is_empty() {
            items.len()
        } else {
            part.parse::<usize>()
                .map_err(|_| Error::InvalidQuery("invalid array index".into()))?
        };
        if index > 10_000 {
            return Err(Error::InvalidQuery(
                "parameter array index exceeds 10000".into(),
            ));
        }
        items.resize(items.len().max(index + 1), Value::Null);
        return insert(&mut items[index], &parts[1..], value);
    }
    if !target.is_object() {
        *target = Value::Object(Map::new());
    }
    insert(
        target
            .as_object_mut()
            .unwrap()
            .entry(part)
            .or_insert(Value::Null),
        &parts[1..],
        value,
    )
}

pub(crate) fn scalar(value: &Value) -> Option<String> {
    match value {
        Value::String(value) => Some(value.clone()),
        Value::Bool(value) => Some(if *value { "1" } else { "" }.into()),
        Value::Number(value) => Some(value.to_string()),
        _ => None,
    }
}

fn parts(value: &Value, delimiter: &str) -> Vec<String> {
    if let Value::Array(values) = value {
        return values.iter().filter_map(scalar).collect();
    }
    let Some(value) = scalar(value).filter(|value| !value.is_empty()) else {
        return vec![];
    };
    if delimiter.is_empty() {
        vec![value]
    } else {
        value.split(delimiter).map(str::to_owned).collect()
    }
}

fn booleans(value: Value) -> Value {
    match value {
        Value::String(ref text) if text == "true" => Value::Bool(true),
        Value::String(ref text) if text == "false" => Value::Bool(false),
        Value::Array(values) => Value::Array(values.into_iter().map(booleans).collect()),
        Value::Object(values) => Value::Object(
            values
                .into_iter()
                .map(|(key, value)| (key, booleans(value)))
                .collect(),
        ),
        value => value,
    }
}
