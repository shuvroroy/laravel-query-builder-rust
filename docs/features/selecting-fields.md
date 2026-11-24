---
title: Selecting fields
weight: 4
---

Sometimes you'll want to fetch only a couple fields to reduce the overall size of your SQL query. This can be done by specifying some fields using the `allowed_fields` method and using the `fields` request query parameter.

## Basic usage

The following example fetches only the users' `id` and `name`:

```rust
use spatie_query_builder::*;
# mod fixture { include!(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/docs/fixture.rs")); }
# let (database, user, request) = fixture::setup("users", "fields[users]=id,name");

// GET /users?fields[users]=id,name
let users = QueryBuilder::new(&database, user, request)
    .allowed_fields(["id", "name"])
    .build()?;
# assert_eq!(users.columns, vec![(Expression::column("users.id"), "id".into()), (Expression::column("users.name"), "name".into())]);
# assert_eq!(database.select(&users)?[0], json!({"id":1,"name":"John Doe"}).as_object().unwrap().clone());
# Ok::<(), Error>(())
```

`build()` returns the query plan, with only `users.id` and `users.name` selected. `fields=id,name` is shorthand for fields on the root table. Without a fields request, the query uses its normal projection.

Unsupported nested field values are ignored. Valid sibling fields keep their model mapping, and a model entry containing only unsupported values does not override unqualified fields.

## Disallowed fields/selects

Trying to select a column that has not been allowed returns `Error::NotAllowed` with kind `fields`:

```rust
use spatie_query_builder::*;
# mod fixture { include!(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/docs/fixture.rs")); }
# let (database, user, request) = fixture::setup("users", "fields[users]=email");

// GET /users?fields[users]=email
let users = QueryBuilder::new(&database, user, request)
    .allowed_fields(["name"])
    .get();
# assert!(matches!(users, Err(Error::NotAllowed { kind: "fields", .. })));
```

## Selecting fields for included relations

Selecting fields for included models works the same way. This is especially useful when you only need a couple of columns from an included relationship. Consider the following example:

```rust
use spatie_query_builder::*;
# mod fixture { include!(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/docs/fixture.rs")); }
# let (database, post, request) = fixture::setup("posts", "include=author&fields[authors]=id,name");

// GET /posts?include=author&fields[authors]=id,name
let post_query = QueryBuilder::new(&database, post, request)
    .allowed_fields(["authors.id", "authors.name"])
    .allowed_includes(["author"]);
# let posts = post_query.get()?;
# assert_eq!(posts[0]["author"], json!({"id":1,"name":"John Doe"}));
# assert_eq!(posts[2]["author"], json!({"id":2,"name":"Jane"}));
# Ok::<(), Error>(())
```

All posts will be fetched including only the ID and name of the author.

In `allowed_fields`, you must always use the _snake case plural_ of your relation name. If you want to change this behavior, you can change the settings in the [configuration](../installation-setup.md).

`convert_relation_names_to_snake_case_plural: false` uses relationship names unchanged. `convert_relation_table_name_strategy` also accepts related table names using `TableNameStrategy::SnakeCase`, `CamelCase` or `None`. Set `convert_field_names_to_snake_case` to map public names such as `firstName` to columns such as `first_name`.

Relationship matching keys are fetched privately when needed and removed from the returned rows. See [compatibility notes](https://github.com/spatie/laravel-query-builder-rust/blob/main/PARITY.md#deliberate-safety-differences) for the difference from PHP's field selection.
