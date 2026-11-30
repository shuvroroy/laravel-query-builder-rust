---
title: Installation & setup
weight: 4
---

Install from Git. The package is not published to crates.io.

```toml
[dependencies]
laravel = { package = "laravel-rust", version = "=0.1.0", default-features = false, features = ["database-sqlite"] }
spatie-laravel-query-builder = { git = "https://github.com/spatie/laravel-query-builder-rust" }
```

No sibling framework checkout is required. Cargo downloads the real published framework. Configure its connection and migrations in the application normally. Execute queries inside a Laravel HTTP request, command or `Application::scope`.

Package settings are caller-owned. Pass `.config(config)` to the builder; no service provider is necessary:

```rust
use spatie_query_builder::{Config, Parameters};

let config = Config {
    delimiter: "|".into(),
    parameters: Parameters { sort: "order".into(), ..Parameters::default() },
    ..Config::default()
};
# assert_eq!(config.parameters.sort, "order");
```

The defaults use `filter`, `sort`, `include`, `fields`, and `append`, with a comma delimiter. Setting `parameters.filter` to `None` reads top-level filter parameters. `filter_value_splitting_enabled` controls splitting for filters only. The three `disable_invalid_*_query_exception` flags ignore unknown filters, sorts or includes without allowing access to them. Fields always require an exact allowlist.

## Typed application configuration

Store the settings in Laravel's typed configuration when multiple handlers share them:

```rust
use laravel::Application;
use spatie_query_builder::Config;

let app = Application::configure()
    .with_config(|config, env| {
        config.set(Config::from_env(env));
    })
    .create();
# assert_eq!(app.config().section::<Config>().delimiter, ",");
```

Read `laravel::config().section::<Config>().clone()` inside an application context and pass it to `.config(...)`. A handler can also take a native `laravel::config::Section<Config>` argument. Query builders never read global configuration implicitly. Application code can override any environment-derived field before storing it or before querying.

`Config::from_env` reads these variables through Laravel's environment reader:

- `QUERY_BUILDER_DELIMITER` defaults to `,`.
- `QUERY_BUILDER_FILTER_PARAMETER`, `QUERY_BUILDER_SORT_PARAMETER`, `QUERY_BUILDER_INCLUDE_PARAMETER`, `QUERY_BUILDER_FIELDS_PARAMETER`, and `QUERY_BUILDER_APPEND_PARAMETER` default to the corresponding names above.
- `QUERY_BUILDER_FILTER_VALUE_SPLITTING_ENABLED` defaults to `true`.
- `QUERY_BUILDER_DISABLE_INVALID_FILTER_QUERY_EXCEPTION`, `QUERY_BUILDER_DISABLE_INVALID_SORT_QUERY_EXCEPTION`, and `QUERY_BUILDER_DISABLE_INVALID_INCLUDE_QUERY_EXCEPTION` default to `false`.
- `QUERY_BUILDER_CONVERT_FIELD_NAMES_TO_SNAKE_CASE` defaults to `false`.

Invalid boolean values in application configuration fail startup through Laravel's normal environment validation. Set `parameters.filter = None` in code when filters should use top-level parameters.

The Cargo package name is `spatie-laravel-query-builder`; the library name remains `spatie_query_builder`. The package enables the framework's database API without selecting a driver. The application must enable `database-sqlite`, `database-mysql`, or `database-postgres` on its Laravel dependency.
