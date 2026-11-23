---
title: Multi value delimiter
weight: 4
---

Sometimes values to filter for include commas. Change the delimiter used to split array values through `Config::delimiter`:

```rust
use spatie_query_builder::Config;

let config = Config { delimiter: "|".into(), ..Config::default() };
```

With this configuration, `filter[voltage]=12,4V|4,7V|2,1V` matches `12,4V`, `4,7V` or `2,1V`. Pass the configuration to your query builder with `.config(config)`.

This applies to all values for filters, includes, sorts and fields. Set the delimiter to an empty string to disable splitting entirely:

```rust
use spatie_query_builder::Config;

let config = Config { delimiter: String::new(), ..Config::default() };
```

To disable splitting only for filter values, set `filter_value_splitting_enabled` to `false`:

```rust
use spatie_query_builder::Config;

let config = Config { filter_value_splitting_enabled: false, ..Config::default() };
```

Includes, sorts, fields and appends continue using the global delimiter. The default is `true`.

## Per filter delimiter

Override the delimiter for a specific filter with `delimiter()`. This is useful when a filter value contains the default delimiter:

```rust
use spatie_query_builder::AllowedFilter;

// GET /users?filter[voltage]=12,4V|4,7V|2,1V&filter[name]=John,Jane
let filters = [
    AllowedFilter::exact("voltage").delimiter("|"),
    AllowedFilter::exact("name"),
];
```

The name filter still uses the default comma delimiter. An explicit per-filter delimiter takes precedence over the global filter-splitting setting.

To disable splitting for one filter, use an empty delimiter:

```rust
use spatie_query_builder::AllowedFilter;

let external_id = AllowedFilter::exact("external_id").delimiter("");
```
