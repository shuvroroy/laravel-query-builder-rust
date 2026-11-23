---
title: Sorting
weight: 2
---

The `sort` query parameter determines by which property the results will be ordered. Sorting is ascending by default and can be reversed by adding a hyphen (`-`) to the start of the property name.

All sorts have to be explicitly allowed using `allowed_sorts()`. This method takes column names as strings or instances of `AllowedSort`.

Nested array values in `sort` are ignored while valid sibling sorts are still applied. If no usable sorts remain, the configured default sorts apply. For more advanced use cases, use [custom sorts](#custom-sorts).

## Basic usage

```rust
use spatie_query_builder::*;

fn users(database: &dyn RelationalDatabase) -> Result<Vec<Attributes>> {
    // GET /users?sort=-name
    QueryBuilder::new(database, ModelSchema::new("users"),
        QueryBuilderRequest::from_query("sort=-name")?)
        .allowed_sorts(["name"])
        .get()
}
```

Users will be sorted by name in descending order, from Z to A.

Use `default_sort` to apply a sort when the request does not contain one:

```rust
use spatie_query_builder::*;

fn users(database: &dyn RelationalDatabase) -> Result<Vec<Attributes>> {
    QueryBuilder::new(database, ModelSchema::new("users"), QueryBuilderRequest::default())
        .default_sort("name")
        .allowed_sorts(["name", "street"])
        .get()
}
```

Use `default_sort("-name")` for descending order. You can define multiple default sorts with `default_sorts(["-street", "name"])`.

Sort by multiple properties by separating them with a comma:

```text
GET /users?sort=name,-street
```

With `allowed_sorts(["name", "street"])`, users are sorted by name in ascending order, then by street in descending order. A requested sort replaces the defaults, but keeps any ordering already present on the subject query.

## Disallowed sorts

Trying to sort by a property that has not been allowed returns `Error::NotAllowed` with kind `sorts`. For example, `sort=password` fails when only `name` is allowed.

Set `Config::disable_invalid_sort_query_exception` to `true` to ignore unknown sorts instead.

## Custom sorts

Use `AllowedSort::custom()` for a custom sort. Implement the `Sort` trait to receive the query, direction and property name. For example, sorting by string column length:

```rust
use spatie_query_builder::*;

struct StringLengthSort;

impl Sort for StringLengthSort {
    fn apply(&self, query: &mut Select, descending: bool, property: &str) -> Result<()> {
        query.order.push((
            Expression::Length(Box::new(Expression::column(query.qualify(property)))),
            if descending { Direction::Descending } else { Direction::Ascending },
        ));
        Ok(())
    }
}

// GET /users?sort=name-length
let length = AllowedSort::custom("name-length", StringLengthSort).internal_name("name");
```

Register `length` with `allowed_sorts` to sort by the length of `users.name`. Closures also work with `AllowedSort::callback()`.

To change a sort's default direction, use `.default_direction(Direction::Descending)`. Register a clone with `allowed_sorts` and pass the original to `default_sort`. A direction supplied in the request takes precedence.

## Using an alias for sorting

There may be occasions where it is not appropriate to expose the column name to the user. As with filters, you can use an alias:

```rust
use spatie_query_builder::AllowedSort;

// GET /users?sort=-street
let street = AllowedSort::field("street").internal_name("actual_column_street");
```
