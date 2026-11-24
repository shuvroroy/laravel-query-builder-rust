---
title: Sorting
weight: 2
---

The `sort` query parameter is used to determine by which property the results collection will be ordered. Sorting is ascending by default and can be reversed by adding a hyphen (`-`) to the start of the property name.

All sorts have to be explicitly allowed using the `allowed_sorts()` method. The `allowed_sorts` method takes column names as strings or instances of `AllowedSort`.

Nested array values in `sort` are ignored while valid sibling sorts are still applied. If no usable sorts remain, the configured default sorts apply.

For more advanced use cases, [custom sorts](#content-custom-sorts) can be used.

## Basic usage

```rust
use spatie_query_builder::*;
# mod fixture { include!(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/docs/fixture.rs")); }
# let (database, user, request) = fixture::setup("users", "sort=-name");

// GET /users?sort=-name
let users = QueryBuilder::new(&database, user, request)
    .allowed_sorts(["name"])
    .get()?;
# assert_eq!(fixture::ids(&users), [5, 1, 3, 2, 4, 42, 6]);
# Ok::<(), Error>(())
```

Users will be sorted by name in descending order, from Z to A.

To define a default sort parameter that should be applied without explicitly adding it to the request, you can use the `default_sort` method.

```rust
use spatie_query_builder::*;
# mod fixture { include!(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/docs/fixture.rs")); }
# let (database, user, request) = fixture::setup("users", "");

// GET /users
let users = QueryBuilder::new(&database, user, request)
    .default_sort("name")
    .allowed_sorts(["name", "street"])
    .get()?;
# assert_eq!(fixture::ids(&users), [6, 42, 4, 2, 3, 1, 5]);
# Ok::<(), Error>(())
```

You can use `-` if you want to have the default order sorted descendingly.

```rust
use spatie_query_builder::*;
# mod fixture { include!(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/docs/fixture.rs")); }
# let (database, user, request) = fixture::setup("users", "");

// GET /users
let users = QueryBuilder::new(&database, user, request)
    .default_sort("-name")
    .allowed_sorts(["name", "street"])
    .get()?;
# assert_eq!(fixture::ids(&users), [5, 1, 3, 2, 4, 42, 6]);
# Ok::<(), Error>(())
```

You can define multiple default sorts:

```rust
use spatie_query_builder::*;
# mod fixture { include!(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/docs/fixture.rs")); }
# let (database, user, request) = fixture::setup("users", "");

// GET /users
let users = QueryBuilder::new(&database, user, request)
    .default_sorts(["-street", "name"])
    .allowed_sorts(["name", "street"])
    .get()?;
# assert_eq!(fixture::ids(&users), [2, 3, 4, 1, 42, 5, 6]);
# Ok::<(), Error>(())
```

This sorts users by street in descending order, then by name in ascending order.

You can sort by multiple properties by separating them with a comma:

```rust
use spatie_query_builder::*;
# mod fixture { include!(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/docs/fixture.rs")); }
# let (database, user, request) = fixture::setup("users", "sort=name,-street");

// GET /users?sort=name,-street
let users = QueryBuilder::new(&database, user, request)
    .allowed_sorts(["name", "street"])
    .get()?;
# assert_eq!(fixture::ids(&users), [6, 42, 4, 2, 3, 1, 5]);
# Ok::<(), Error>(())
```

Users are sorted by name in ascending order, then by street in descending order.

## Disallowed sorts

Trying to sort by a property that has not been allowed returns `Error::NotAllowed` with kind `sorts`:

```rust
use spatie_query_builder::*;
# mod fixture { include!(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/docs/fixture.rs")); }
# let (database, user, request) = fixture::setup("users", "sort=password");

// GET /users?sort=password
let users = QueryBuilder::new(&database, user, request)
    .allowed_sorts(["name"])
    .get();
# assert!(matches!(users, Err(Error::NotAllowed { kind: "sorts", .. })));
```

Set `Config::disable_invalid_sort_query_exception` to `true` to ignore unknown sorts instead.

## Custom sorts

You can specify custom sorting methods using the `AllowedSort::custom()` method. Custom sorts are instances of types that implement the `Sort` trait. The `apply` method will receive the current query builder instance, the direction to sort in and the sort's name. This way you can build any sorting query your heart desires.

For example sorting by string column length:

```rust
use spatie_query_builder::*;
# mod fixture { include!(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/docs/fixture.rs")); }
# let (database, user, request) = fixture::setup("users", "sort=name-length");

struct StringLengthSort;

impl Sort for StringLengthSort {
    fn apply(&self, query: &mut Select, descending: bool, property: &str) -> Result<()> {
        let direction = if descending { Direction::Descending } else { Direction::Ascending };
        query.order.push((
            Expression::Length(Box::new(Expression::column(query.qualify(property)))),
            direction,
        ));
        Ok(())
    }
}

// GET /users?sort=name-length
let users = QueryBuilder::new(&database, user, request)
    .allowed_sorts([AllowedSort::custom("name-length", StringLengthSort).internal_name("name")])
    .get()?;
# assert_eq!(fixture::ids(&users), [6, 3, 5, 2, 4, 1, 42]);
# Ok::<(), Error>(())
```

The requested `name-length` sort alias will invoke `StringLengthSort` with the `name` column name.

To change the default direction of a sort you can use `default_direction`:

```rust
use spatie_query_builder::*;
# mod fixture { include!(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/docs/fixture.rs")); }
# let (database, user, request) = fixture::setup("users", "");
# struct SentSort;
# impl Sort for SentSort {
#     fn apply(&self, query: &mut Select, descending: bool, _: &str) -> Result<()> {
#         query.order.push((Expression::column(query.qualify("id")), if descending { Direction::Descending } else { Direction::Ascending }));
#         Ok(())
#     }
# }

let custom_sort = AllowedSort::custom("custom-sort", SentSort)
    .default_direction(Direction::Descending);

let users = QueryBuilder::new(&database, user, request)
    .allowed_sorts([custom_sort.clone()])
    .default_sort(custom_sort)
    .get()?;
# assert_eq!(fixture::ids(&users), [42, 6, 5, 4, 3, 2, 1]);
# Ok::<(), Error>(())
```

A direction supplied in the request takes precedence.

## Using an alias for sorting

There may be occasions where it is not appropriate to expose the column name to the user.

Similar to using an alias when filtering, you can do this for sorts as well.

Use `internal_name` for the column name. It defaults to the property string.

```rust
use spatie_query_builder::*;
# mod fixture { include!(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/docs/fixture.rs")); }
# let (database, user, request) = fixture::setup("users", "sort=-street");

// GET /users?sort=-street
let users = QueryBuilder::new(&database, user, request)
    .allowed_sorts([AllowedSort::field("street").internal_name("actual_column_street")])
    .get()?;
# assert_eq!(users.iter().map(|row| row["actual_column_street"].clone()).collect::<Vec<_>>(), vec![json!("Elm"), json!("Elm"), json!("Baker"), json!("Baker"), json!("Abbey"), json!("Abbey"), Value::Null]);
# Ok::<(), Error>(())
```
