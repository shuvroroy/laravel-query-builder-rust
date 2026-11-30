---
title: Extending query builder
weight: 1
---

Pass an existing native query into `QueryBuilder::new`. Existing constraints, joins, named connections, limits and eager loads remain on it. Requested or default sorting replaces existing ordering.

```rust
# use spatie_query_builder::*;
# mod fixture { include!(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/common/mod.rs")); }
# use fixture::User;
# tokio::runtime::Runtime::new().unwrap().block_on(async {
# fixture::app().scope(async || {
let query = QueryBuilder::new(
    User::query().filter(User::active.eq(true)),
    QueryBuilderRequest::default(),
).build()?;

let users = query.filter(User::score.gt(50)).get().await?;
# assert_eq!(users[0].id, 3);
# Ok::<(), Error>(())
# }).await.unwrap();
# });
```

Filter, sort and include callbacks take ownership of a native builder and return `Result<Builder<M>>`. Propagate validation failures as package errors and database failures as `Error::Framework`. Do not reconstruct the subject from its table name, which would discard its connection and application constraints.

Use `builder.clone()` to branch a configured query. Changing one branch's allowlists or settings does not change the original. Native subject clauses and eager loads are retained. Models do not need to implement `Clone`; callback captures are shared through `Arc`, so any application-owned mutable callback state remains shared.

## Application-owned models

The package owns no model or queue-job types. `QueryBuilder<M>` preserves the model type supplied by the application, including native `#[model(table = "accounts", connection = "reporting")]` settings, relation declarations and hooks. Pass that model's query directly to `QueryBuilder::new`. No package model config key, replacement model registry or job wrapper is needed.
