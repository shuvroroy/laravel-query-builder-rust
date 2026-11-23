---
title: Pagination
weight: 2
---

Use `paginate(per_page, page)` to paginate results:

```rust
use spatie_query_builder::*;

fn users(database: &dyn RelationalDatabase) -> Result<Page> {
    QueryBuilder::new(database, ModelSchema::new("users"), QueryBuilderRequest::default())
        .allowed_filters(["name", "email"])
        .default_sort("id")
        .paginate(25, 2)
}
```

The page contains `data`, `total`, `per_page`, `current_page` and `last_page`. Both arguments must be positive. Use a stable sort when paginating.

## Adding Parameters to Pagination

The page's `query` field contains the original request parameters. Keep those parameters when your application generates next and previous links:

```rust
use spatie_query_builder::*;

fn users(database: &dyn RelationalDatabase) -> Result<Page> {
    let request = QueryBuilderRequest::from_query("filter[name]=John")?;
    let page = QueryBuilder::new(database, ModelSchema::new("users"), request)
        .allowed_filters(["name", "email"])
        .default_sort("id")
        .paginate(25, 1)?;
    assert_eq!(page.query["filter"]["name"], "John");
    Ok(page)
}
```

The application chooses its URLs and page parameter names.
