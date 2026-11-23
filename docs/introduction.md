---
title: Introduction
weight: 1
---

This package allows you to filter, sort and include relationships based on a request. Start from a model schema or an existing query. Query parameter names follow the [JSON API specification](https://jsonapi.org/) as closely as possible.

## Basic usage

### Filter a query based on a request: `/users?filter[name]=John`:

```rust
use spatie_query_builder::*;

fn users(database: &dyn RelationalDatabase) -> Result<Vec<Attributes>> {
    QueryBuilder::new(database, ModelSchema::new("users"),
        QueryBuilderRequest::from_query("filter[name]=John")?)
        .allowed_filters(["name"])
        .get()
}
```

This returns all users that contain "John" in their name.

[Read more about partial filters, exact filters, scope filters, custom filters, ignored values and defaults.](features/filtering.md)

### Including relations based on a request: `/users?include=posts`:

```rust
use spatie_query_builder::*;

fn users(database: &dyn RelationalDatabase) -> Result<Vec<Attributes>> {
    let users = ModelSchema::new("users")
        .relation("posts", Relation::many(ModelSchema::new("posts"), "id", "user_id"));
    QueryBuilder::new(database, users, QueryBuilderRequest::from_query("include=posts")?)
        .allowed_includes(["posts"])
        .get()
}
```

This returns all users with their posts loaded.

[Read more about nested relationships, relationship counts and custom includes.](features/including-relationships.md)

### Sorting a query based on a request: `/users?sort=id`:

```rust
use spatie_query_builder::*;

fn users(database: &dyn RelationalDatabase) -> Result<Vec<Attributes>> {
    QueryBuilder::new(database, ModelSchema::new("users"),
        QueryBuilderRequest::from_query("sort=id")?)
        .allowed_sorts(["id"])
        .get()
}
```

This returns all users sorted by ascending ID.

[Read more about custom sorts and sort direction.](features/sorting.md)

### Works together nicely with existing queries:

```rust
use spatie_query_builder::*;

fn users(database: &dyn RelationalDatabase) -> Result<Vec<Attributes>> {
    let mut query = Select::new("users");
    query.where_equal("active", true);

    let mut users = QueryBuilder::new(database, ModelSchema::new("users"),
        QueryBuilderRequest::default()).subject(query);
    users.query_mut().predicates.push(Predicate::Compare(
        Expression::column("users.score"),
        Comparison::Greater,
        Expression::value(42),
    ));
    users.get()
}
```

### Selecting fields for a query: `/users?fields=id,email`

```rust
use spatie_query_builder::*;

fn users(database: &dyn RelationalDatabase) -> Result<Vec<Attributes>> {
    QueryBuilder::new(database, ModelSchema::new("users"),
        QueryBuilderRequest::from_query("fields=id,email")?)
        .allowed_fields(["id", "email"])
        .get()
}
```

The fetched users will only have their ID and email set.

[Read more about selecting fields.](features/selecting-fields.md)
