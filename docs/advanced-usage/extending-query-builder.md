---
title: Extending query builder
weight: 1
---

Start from an existing `Select` with `.subject()`. Existing predicates, joins, fields and ordering remain available:

```rust
use spatie_query_builder::*;
# mod fixture { include!(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/docs/fixture.rs")); }
# let (database, user, request) = fixture::setup("users", "");

let mut query = Select::new("users");
query.where_equal("id", 42);

let user = QueryBuilder::new(&database, user, request)
    .subject(query)
    .allowed_includes(["posts"])
    .where_equal("activated", true)
    .first()?;
# assert_eq!(user.unwrap()["id"], 42);
# Ok::<(), Error>(())
```

Use `query_mut()` to edit the subject directly, `build()` to inspect the resulting query, or `clone()` to reuse a configured builder. Implement `Filter`, `Sort` or `Include` for reusable query behavior.
