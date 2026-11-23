---
title: Selecting fields
weight: 4
---

Sometimes you'll want to fetch only a couple fields to reduce the overall size of your SQL query. Use `allowed_fields()` and the `fields` query parameter.

## Basic usage

The following example fetches only the users' `id` and `name`:

```rust
use spatie_query_builder::*;

fn users(database: &dyn RelationalDatabase) -> Result<Vec<Attributes>> {
    // GET /users?fields[users]=id,name
    QueryBuilder::new(database, ModelSchema::new("users"),
        QueryBuilderRequest::from_query("fields[users]=id,name")?)
        .allowed_fields(["id", "name"])
        .get()
}
```

`fields=id,name` is shorthand for fields on the root table. Without a fields request, the query uses its normal projection. The allowlist alone does not hide sensitive columns; do that in your serializer or start with a restricted query.

Unsupported nested field values are ignored. Valid sibling fields keep their model mapping, and a model entry containing only unsupported values does not override unqualified fields.

## Disallowed fields/selects

Trying to select a column that has not been allowed returns `Error::NotAllowed` with kind `fields`. For example, `fields[users]=email` fails when only `name` is allowed. A fields request always requires an allowlist.

## Selecting fields for included relations

Selecting fields for included models works the same way. This is useful when you only need a couple of columns from a relationship:

```rust
use spatie_query_builder::*;

fn posts(database: &dyn RelationalDatabase) -> Result<Vec<Attributes>> {
    let posts = ModelSchema::new("posts")
        .relation("author", Relation::one(ModelSchema::new("users"), "author_id", "id"));

    // GET /posts?include=author&fields[authors]=id,name
    QueryBuilder::new(database, posts,
        QueryBuilderRequest::from_query("include=author&fields[authors]=id,name")?)
        .allowed_fields(["authors.id", "authors.name"])
        .allowed_includes(["author"])
        .get()
}
```

All posts are fetched, including only the author's ID and name. Use the snake-case plural of the relationship name in `allowed_fields` and `fields[relationship]`. Change this using the [configuration](../installation-setup.md).

`convert_relation_names_to_snake_case_plural: false` uses relationship names unchanged. `convert_relation_table_name_strategy` also accepts related table names using `TableNameStrategy::SnakeCase`, `CamelCase` or `None`. Set `convert_field_names_to_snake_case` to map public names such as `firstName` to columns such as `first_name`.

Relationship matching keys are fetched privately when needed and removed from the returned rows. See [compatibility notes](../../PARITY.md#deliberate-safety-differences) for the difference from PHP's field selection.
