---
title: Pagination
weight: 2
---

Use `paginate(per_page, page)` to paginate results:

```rust
use spatie_query_builder::*;
# mod fixture { include!(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/docs/fixture.rs")); }
# let (database, user, request) = fixture::setup("users", "");

let users = QueryBuilder::new(&database, user, request)
    .paginate(25, 1)?;
# assert_eq!(users.total, 7);
# assert_eq!(fixture::ids(&users.data), [1, 2, 3, 4, 5, 6, 42]);
# Ok::<(), Error>(())
```

The page contains `data`, `total`, `per_page`, `current_page` and `last_page`. Both arguments must be positive. Use a stable sort when paginating.

## Adding Parameters to Pagination

The page's `query` field contains the original request parameters. Keep those parameters when your application generates next and previous links:

```rust
use spatie_query_builder::*;
# mod fixture { include!(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/docs/fixture.rs")); }
# let (database, user, request) = fixture::setup("users", "filter[name]=John");

let users = QueryBuilder::new(&database, user, request)
    .allowed_filters(["name", "email"])
    .paginate(25, 1)?;
# assert_eq!(users.query["filter"]["name"], "John");
# assert_eq!(fixture::ids(&users.data), [1, 42]);
# Ok::<(), Error>(())
```

The application chooses its URLs and page parameter names.
