---
title: Pagination
weight: 2
---

- `paginate(per_page, page).await` returns Laravel's native `Paginator<M>`.
- Filters and includes apply to a native query. Laravel calculates totals and loads each page.

```rust
# use spatie_query_builder::*;
# mod fixture { include!(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/common/mod.rs")); }
# use fixture::User;
# tokio::runtime::Runtime::new().unwrap().block_on(async {
# fixture::app().scope(async || {
let page = QueryBuilder::new(User::query(), QueryBuilderRequest::default())
    .allowed_sorts(["id"]).default_sort("id")
    .paginate(2, 2).await?;

assert_eq!(page.total(), 5);
assert_eq!(page.items()[0].id, 3);
# Ok::<(), Error>(())
# }).await.unwrap();
# });
```

- Page and per-page values must be positive and their offset must fit `u64`; otherwise the query returns `Error::InvalidPagination`.
- Use a unique sort tie-breaker for deterministic pages.
- Counting and fetching are separate database queries. Use Laravel transactions when a consistent snapshot is needed.

- Inside an HTTP request, call the paginator's `with_query_string()` to retain query parameters in links, or `appends(...)` for explicit parameters.
- For simple/cursor pagination, call `build()?` and then Laravel's `simple_paginate` or `cursor_paginate` directly.
