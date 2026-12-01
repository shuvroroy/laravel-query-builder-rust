use laravel::config::Env;
use serde::{Deserialize, Serialize};

/// Request parameter names. Set `filter` to `None` for top-level filters.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Parameters {
    /// Filter object name; defaults to `filter`.
    pub filter: Option<String>,
    /// Sort list name; defaults to `sort`.
    pub sort: String,
    /// Include list name; defaults to `include`.
    pub include: String,
    /// Sparse field selection name; defaults to `fields`.
    pub fields: String,
    /// Application response append list name; defaults to `append`.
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
    /// Names used when extracting request values.
    pub parameters: Parameters,
    /// List separator; defaults to `,`. An empty string disables splitting.
    pub delimiter: String,
    /// Split filter strings into lists; defaults to `true`.
    pub filter_value_splitting_enabled: bool,
    /// Ignore unknown filter names instead of rejecting them; defaults to `false`.
    pub disable_invalid_filter_query_exception: bool,
    /// Ignore unknown sort names instead of rejecting them; defaults to `false`.
    pub disable_invalid_sort_query_exception: bool,
    /// Ignore unknown include names instead of rejecting them; defaults to `false`.
    pub disable_invalid_include_query_exception: bool,
    /// Convert requested field names before allowlist validation; defaults to `false`.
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
