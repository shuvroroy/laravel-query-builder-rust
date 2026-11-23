---
title: Introduction
weight: 1
---

This package allows you to filter, sort and include relationships based on a request. Start from a model schema or an existing query. Query parameter names follow the [JSON API specification](https://jsonapi.org/) as closely as possible.

The examples use your application's `database`, model schema (`user`, `post` or `comment`) and current `request`. For example, `user` is a `ModelSchema::new("users")` with the model's relationships declared on it.

## Basic usage

### Filter a query based on a request: `/users?filter[name]=John`:

```rust
use spatie_query_builder::*;
# mod fixture { include!(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/docs/fixture.rs")); }
# let (database, user, request) = fixture::setup("users", "filter[name]=John");

let users = QueryBuilder::new(&database, user, request)
    .allowed_filters(["name"])
    .get()?;
# assert_eq!(fixture::ids(&users), [1, 42]);
# Ok::<(), Error>(())
```

This returns all users that contain "John" in their name.

[Read more about filtering features like: partial filters, exact filters, scope filters, custom filters, ignored values, default filter values, ...](features/filtering.md)

### Including relations based on a request: `/users?include=posts`:

```rust
use spatie_query_builder::*;
# mod fixture { include!(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/docs/fixture.rs")); }
# let (database, user, request) = fixture::setup("users", "include=posts");

let users = QueryBuilder::new(&database, user, request)
    .allowed_includes(["posts"])
    .get()?;
# assert_eq!(users[0]["posts"].as_array().unwrap().len(), 2);
# assert_eq!(users[2]["posts"], json!([]));
# Ok::<(), Error>(())
```

This returns all users with their posts loaded.

[Read more about include features like: including nested relationships, including relationship count, ...](features/including-relationships.md)

### Sorting a query based on a request: `/users?sort=id`:

```rust
use spatie_query_builder::*;
# mod fixture { include!(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/docs/fixture.rs")); }
# let (database, user, request) = fixture::setup("users", "sort=id");

let users = QueryBuilder::new(&database, user, request)
    .allowed_sorts(["id"])
    .get()?;
# assert_eq!(fixture::ids(&users), [1, 2, 3, 4, 5, 6, 42]);
# Ok::<(), Error>(())
```

This returns all users sorted by ascending ID.

[Read more about sorting features like: custom sorts, sort direction, ...](features/sorting.md)

### Works together nicely with existing queries:

```rust
use spatie_query_builder::*;
# mod fixture { include!(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/docs/fixture.rs")); }
# let (database, mut user, request) = fixture::setup("users", "");

let mut query = Select::new("users");
query.where_equal("active", true);

user.soft_delete = None; // include soft-deleted users
let mut user_query = QueryBuilder::new(&database, user, request)
    .subject(query)
    .allowed_includes(["posts", "permissions"]);
user_query.query_mut().predicates.push(Predicate::Compare(
    Expression::column("users.score"),
    Comparison::Greater,
    Expression::value(42),
));
# assert_eq!(fixture::ids(&user_query.get()?), [1, 42]);
# Ok::<(), Error>(())
```

### Selecting fields for a query: `/users?fields=id,email`

```rust
use spatie_query_builder::*;
# mod fixture { include!(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/docs/fixture.rs")); }
# let (database, user, request) = fixture::setup("users", "fields=id,email");

let users = QueryBuilder::new(&database, user, request)
    .allowed_fields(["id", "email"])
    .get()?;
# assert_eq!(users[0], json!({"id":1,"email":"john@gmail.com"}).as_object().unwrap().clone());
# Ok::<(), Error>(())
```

The fetched users will only have their ID and email set.

[Read more about selecting fields.](features/selecting-fields.md)
