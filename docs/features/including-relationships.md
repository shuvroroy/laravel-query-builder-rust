---
title: Including relationships
weight: 3
---

- Declare relationships on native `#[model]` structs.
- Map each public include name to a callback operating on a native query.
- Laravel loads and serializes the relationship.

```rust
# use spatie_query_builder::*;
# use laravel::model::Relation;
# mod fixture { include!(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/common/mod.rs")); }
# use fixture::{User, Post};
# tokio::runtime::Runtime::new().unwrap().block_on(async {
# fixture::app().scope(async || {
let request = QueryBuilderRequest::from_query("include=posts.comments")?;
let users = QueryBuilder::new(User::query(), request)
    .allowed_includes([
        AllowedInclude::callback("posts.comments", |query| {
            Ok(query.with(User::posts.with(Post::comments)))
        }),
        AllowedInclude::callback("postsCount", |query| {
            Ok(query.with_count(User::posts))
        }),
    ])
    .get().await?;
# assert_eq!(users[0].posts[0].comments[0].body, "Great");
# Ok::<(), Error>(())
# }).await.unwrap();
# });
```

- Only the exact requested names run. Allowing `posts.comments` does not also grant `posts`, `postsCount` or any other suffix. Register each exposed operation explicitly.

- For constraints, use `User::posts.query(|posts| posts.order_by(Post::views.desc()).limit(1))`. Laravel applies relation limits per parent.
- The native relation API also supports belongs-to, pivot, through and polymorphic definitions. Use their typed methods in callbacks.

- Count, existence and min/max/sum/average includes call native `with_count`, `with_exists`, `with_min`, `with_max`, `with_sum` and `with_avg`.
- Results stay in Laravel's relation fields and follow its serialization.
- Laravel does not support counting a `morph_to` relation.
