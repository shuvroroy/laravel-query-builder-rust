---
title: Installation & setup
weight: 4
---

Add the package to your application's `Cargo.toml` using a local path:

```toml
[dependencies]
spatie-query-builder = { path = "../laravel-query-builder-rust" }
```

The package is not published on crates.io. Its database contracts and test runtime are included in `framework/`; no sibling checkout is required.

Pass a `Config` to the builder using `.config(config)`. You can also register `QueryBuilderServiceProvider` with your application to merge defaults into the `query-builder` configuration namespace. Existing application settings are kept:

```rust
use spatie_query_builder::{Config, Result};

fn configuration(runtime: &dyn spatie_laravel_contracts::Runtime) -> Result<Config> {
    Config::from_runtime(runtime.config())
}
```

These are the default settings:

```rust
use spatie_query_builder::{Config, Parameters};

let config = Config {
    parameters: Parameters {
        include: "include".into(),
        filter: Some("filter".into()),
        sort: "sort".into(),
        fields: "fields".into(),
        append: "append".into(),
    },
    delimiter: ",".into(),
    filter_value_splitting_enabled: true,
    suffixes: [
        ("count", "Count"),
        ("exists", "Exists"),
        ("min", "Min"),
        ("max", "Max"),
        ("sum", "Sum"),
        ("avg", "Avg"),
    ].into_iter().map(|(key, value)| (key.into(), value.into())).collect(),
    disable_invalid_filter_query_exception: false,
    disable_invalid_sort_query_exception: false,
    disable_invalid_include_query_exception: false,
    convert_relation_names_to_snake_case_plural: true,
    convert_relation_table_name_strategy: None,
    convert_field_names_to_snake_case: false,
};
assert_eq!(serde_json::to_value(config)?, serde_json::to_value(Config::default())?);
# Ok::<(), serde_json::Error>(())
```

Change `parameters` to customize the query-string names. Set `parameters.filter` to `None` to accept top-level filter parameters instead of `filter[name]`.

`delimiter` splits list values, with a comma as the default. `filter_value_splitting_enabled` controls splitting for filters only. See [multi value delimiter](advanced-usage/multi-value-delimiter.md).

The three `disable_invalid_*_query_exception` settings ignore unknown filters, sorts or includes instead of returning an error. They do not allow access to unregistered properties.

By default, `fields[relationship]` uses snake-case plural relationship names. For a `userOwner` relationship, use `fields[user_owners]`. Set `convert_relation_names_to_snake_case_plural` to `false` to use `fields[userOwner]` instead.

Set `convert_relation_table_name_strategy` to `Some(TableNameStrategy::SnakeCase)`, `Some(TableNameStrategy::CamelCase)` or `Some(TableNameStrategy::None)` to also match the related table's name. `None` disables table-name matching; `Some(TableNameStrategy::None)` matches the unchanged table name.

Set `convert_field_names_to_snake_case` to `true` to map requested names such as `firstName` to database columns such as `first_name`. Allow the public spelling in `allowed_fields`.
