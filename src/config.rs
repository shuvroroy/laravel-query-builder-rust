use laravel::config::Env;
use serde::{Deserialize, Serialize};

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

/// Caller-owned settings, optionally stored as a native typed configuration section.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    pub parameters: Parameters,
    pub delimiter: String,
    pub filter_value_splitting_enabled: bool,
    pub disable_invalid_filter_query_exception: bool,
    pub disable_invalid_sort_query_exception: bool,
    pub disable_invalid_include_query_exception: bool,
    pub convert_field_names_to_snake_case: bool,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            parameters: Parameters::default(),
            delimiter: ",".into(),
            filter_value_splitting_enabled: true,
            disable_invalid_filter_query_exception: false,
            disable_invalid_sort_query_exception: false,
            disable_invalid_include_query_exception: false,
            convert_field_names_to_snake_case: false,
        }
    }
}

impl Config {
    /// Read `QUERY_BUILDER_*` defaults using Laravel's validated environment reader.
    /// Applications can override these settings before passing them to a query.
    pub fn from_env(env: &Env) -> Self {
        let defaults = Self::default();
        Self {
            parameters: Parameters {
                filter: Some(
                    env.get("QUERY_BUILDER_FILTER_PARAMETER")
                        .unwrap_or("filter".into()),
                ),
                sort: env
                    .get("QUERY_BUILDER_SORT_PARAMETER")
                    .unwrap_or("sort".into()),
                include: env
                    .get("QUERY_BUILDER_INCLUDE_PARAMETER")
                    .unwrap_or("include".into()),
                fields: env
                    .get("QUERY_BUILDER_FIELDS_PARAMETER")
                    .unwrap_or("fields".into()),
                append: env
                    .get("QUERY_BUILDER_APPEND_PARAMETER")
                    .unwrap_or("append".into()),
            },
            delimiter: env
                .get("QUERY_BUILDER_DELIMITER")
                .unwrap_or(defaults.delimiter),
            filter_value_splitting_enabled: env
                .get("QUERY_BUILDER_FILTER_VALUE_SPLITTING_ENABLED")
                .unwrap_or(defaults.filter_value_splitting_enabled),
            disable_invalid_filter_query_exception: env
                .get("QUERY_BUILDER_DISABLE_INVALID_FILTER_QUERY_EXCEPTION")
                .unwrap_or(defaults.disable_invalid_filter_query_exception),
            disable_invalid_sort_query_exception: env
                .get("QUERY_BUILDER_DISABLE_INVALID_SORT_QUERY_EXCEPTION")
                .unwrap_or(defaults.disable_invalid_sort_query_exception),
            disable_invalid_include_query_exception: env
                .get("QUERY_BUILDER_DISABLE_INVALID_INCLUDE_QUERY_EXCEPTION")
                .unwrap_or(defaults.disable_invalid_include_query_exception),
            convert_field_names_to_snake_case: env
                .get("QUERY_BUILDER_CONVERT_FIELD_NAMES_TO_SNAKE_CASE")
                .unwrap_or(defaults.convert_field_names_to_snake_case),
        }
    }
}
