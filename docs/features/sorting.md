---
title: Sorting
weight: 2
---

`sort=name,-score` sorts ascending by name, then descending by score. Names must be registered in `allowed_sorts`. Requested sorting replaces the subject's existing ordering. With no requested or default sorting, the subject's ordering remains unchanged.

```rust
# use spatie_query_builder::*;
# mod fixture { include!(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/common/mod.rs")); }
# use fixture::User;
# tokio::runtime::Runtime::new().unwrap().block_on(async {
# fixture::app().scope(async || {
let users = QueryBuilder::new(User::query(), QueryBuilderRequest::default())
    .allowed_sorts([AllowedSort::field("points").internal_name("score")])
    .default_sort("-points")
    .get().await?;
# assert_eq!(users[0].id, 3);
# Ok::<(), Error>(())
# }).await.unwrap();
# });
```

Default sorts use the same allowlist and callbacks as requested sorts. Chain `default_sort` for tie-breakers. `AllowedSort::callback(name, |query, descending| ...)` supports native expressions such as `User::posts.count().desc()` without introducing package SQL expressions.

An application-owned default can remain unavailable to clients. Use `default_sort_with(AllowedSort::field("-score"))`, or pass a callback descriptor. It does not add the name to `allowed_sorts`. On a callback descriptor, `.descending()` selects its default direction. An explicit request sort suppresses all defaults and uses the request's direction.

```rust
# use spatie_query_builder::*;
# mod fixture { include!(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/common/mod.rs")); }
# use fixture::User;
# tokio::runtime::Runtime::new().unwrap().block_on(async {
# fixture::app().scope(async || {
let users = QueryBuilder::new(User::query(), QueryBuilderRequest::default())
    .default_sort_with(AllowedSort::field("-score"))
    .get().await?;
# assert_eq!(users[0].id, 3);
# Ok::<(), Error>(())
# }).await.unwrap();
# });
```

Named `default_sort` and descriptor-based `default_sort_with` tie-breakers run in declaration order.
