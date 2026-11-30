---
title: Installation & setup
weight: 4
---

Use the package only in private applications. It is not published to crates.io, and these docs must not be imported into a public site.

```toml
[dependencies]
laravel = { package = "laravel-rust", version = "=0.1.0", default-features = false, features = ["database-sqlite"] }
spatie-query-builder = { path = "../laravel-query-builder-rust" }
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
