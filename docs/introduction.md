---
title: Introduction
weight: 1
---

- Apply JSON:API-style filters, sorts and includes to native Laravel queries.
- Install [`spatie-laravel-query-builder` 0.1.0 from crates.io](https://crates.io/crates/spatie-laravel-query-builder).

Start with a native model query and explicit request data:

```rust
# use spatie_query_builder::*;
# mod fixture { include!(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/common/mod.rs")); }
# use fixture::User;
# tokio::runtime::Runtime::new().unwrap().block_on(async {
# fixture::app().scope(async || {
let request = QueryBuilderRequest::from_query("filter[name]=John&sort=-score")?;
let users = QueryBuilder::new(User::query(), request)
    .allowed_filters([AllowedFilter::partial("name", User::name)])
    .allowed_sorts(["score"])
    .get().await?;
# assert_eq!(users[0].id, 3);
# Ok::<(), Error>(())
# }).await.unwrap();
# });
```

- In an HTTP handler, replace `from_query` with `QueryBuilderRequest::from_request(&request)`, using Laravel's `http::Request`. The URL query remains separate from JSON/form body input.

- Laravel owns SQL, model hydration, relations and pagination. `build()` returns a native query for further operations.
- Begin with [installation](installation-setup.md), then read about [filtering](features/filtering.md), [sorting](features/sorting.md), [relationships](features/including-relationships.md), and [fields](features/selecting-fields.md).
