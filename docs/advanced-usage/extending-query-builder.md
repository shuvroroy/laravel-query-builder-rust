---
title: Extending query builder
weight: 1
---

Start from an existing `Select` with `.subject()`. Existing predicates, joins, fields and ordering remain available:

```rust
use spatie_query_builder::*;

fn user(database: &dyn RelationalDatabase) -> Result<Option<Attributes>> {
    let mut query = Select::new("users");
    query.where_equal("id", 42);

    QueryBuilder::new(database, ModelSchema::new("users"), QueryBuilderRequest::default())
        .subject(query)
        .where_equal("activated", true)
        .first()
}
```

Use `query_mut()` to edit the subject directly, `build()` to inspect the resulting query, or `clone()` to reuse a configured builder. Implement `Filter`, `Sort` or `Include` for reusable query behavior.
