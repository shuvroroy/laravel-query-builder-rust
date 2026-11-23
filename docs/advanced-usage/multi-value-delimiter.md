---
title: Multi value delimiter
weight: 4
---

Sometimes values to filter for could include commas. You can change the delimiter used to split array values by setting the `delimiter` key in the `Config`.

```rust
use spatie_query_builder::Config;

let config = Config { delimiter: "|".into(), ..Config::default() };
# use spatie_query_builder::*;
# mod fixture { include!(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/docs/fixture.rs")); }
# let (database, model, request) = fixture::setup("users", "filter[voltage]=12,4V|4,7V|2,1V");
# let rows = QueryBuilder::new(&database, model, request).config(config).allowed_filters([AllowedFilter::exact("voltage")]).get()?;
# assert_eq!(fixture::ids(&rows), [1, 2]);
# Ok::<(), Error>(())
```

With this configuration, `filter[voltage]=12,4V|4,7V|2,1V` matches `12,4V`, `4,7V` or `2,1V`. Pass the configuration to your query builder with `.config(config)`.

__Note that this applies to ALL values for filters, includes and sorts.__

To disable splitting entirely for all parameters, set the global delimiter to an empty string:

```rust
use spatie_query_builder::Config;

let config = Config { delimiter: String::new(), ..Config::default() };
# use spatie_query_builder::*;
# mod fixture { include!(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/docs/fixture.rs")); }
# let (database, model, request) = fixture::setup("users", "filter[external_id]=a,b");
# assert_eq!(fixture::ids(&QueryBuilder::new(&database, model, request).config(config).allowed_filters([AllowedFilter::exact("external_id")]).get()?), [1]);
# Ok::<(), Error>(())
```

If you need only filter values to stay intact globally, you can disable filter delimiter splitting in config:

```rust
use spatie_query_builder::Config;

let config = Config { filter_value_splitting_enabled: false, ..Config::default() };
# use spatie_query_builder::*;
# mod fixture { include!(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/docs/fixture.rs")); }
# let (database, model, request) = fixture::setup("users", "filter[external_id]=a,b");
# assert_eq!(fixture::ids(&QueryBuilder::new(&database, model, request).config(config).allowed_filters([AllowedFilter::exact("external_id")]).get()?), [1]);
# Ok::<(), Error>(())
```

This only affects filter values. Includes, sorts, fields, and appends will continue using the configured global delimiter. The default value is `true`.

## Per filter delimiter

You can override the delimiter for a specific filter using the `delimiter()` method. This is useful when a filter value may contain the default delimiter character.

```rust
use spatie_query_builder::*;
# mod fixture { include!(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/docs/fixture.rs")); }
# let (database, model, request) = fixture::setup("users", "filter[voltage]=12,4V|4,7V|2,1V&filter[name]=John,Jane");

// GET /api/endpoint?filter[voltage]=12,4V|4,7V|2,1V&filter[name]=John,Jane
let rows = QueryBuilder::new(&database, model, request)
    .allowed_filters([
        AllowedFilter::exact("voltage").delimiter("|"),
        AllowedFilter::exact("name"),
    ])
    .get()?;
# assert_eq!(fixture::ids(&rows), [2]);
# Ok::<(), Error>(())
```

The name filter still uses the default comma delimiter. An explicit per-filter delimiter takes precedence over the global filter-splitting setting.

To disable splitting entirely for a filter, set the delimiter to an empty string:

```rust
use spatie_query_builder::AllowedFilter;

let external_id = AllowedFilter::exact("external_id").delimiter("");
# use spatie_query_builder::*;
# mod fixture { include!(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/docs/fixture.rs")); }
# let (database, model, request) = fixture::setup("users", "filter[external_id]=a,b");
# assert_eq!(fixture::ids(&QueryBuilder::new(&database, model, request).allowed_filters([external_id]).get()?), [1]);
# Ok::<(), Error>(())
```
