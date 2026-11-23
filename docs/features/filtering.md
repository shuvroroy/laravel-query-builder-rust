---
title: Filtering
weight: 1
---

The `filter` query parameters can be used to add `where` clauses to your query. Out of the box we support filtering results by partial attribute value, exact attribute value or even if an attribute value exists in a given array of values. For anything more advanced, custom filters can be used.

All filters have to be explicitly allowed using `allowed_filters()`. This method takes strings or `AllowedFilter` instances. Strings are automatically converted to partial filters.

## Basic usage

```rust
use spatie_query_builder::*;

fn users(database: &dyn RelationalDatabase) -> Result<Vec<Attributes>> {
    // GET /users?filter[name]=john&filter[email]=gmail
    QueryBuilder::new(database, ModelSchema::new("users"),
        QueryBuilderRequest::from_query("filter[name]=john&filter[email]=gmail")?)
        .allowed_filters(["name", "email"])
        .get()
}
```

The result contains all users with "john" in their name AND "gmail" in their email address.

You can specify multiple matching filter values by passing a comma separated list of values:

```text
GET /users?filter[name]=seb,freek
```

With `allowed_filters(["name"])`, this matches users that contain "seb" OR "freek" in their name.

## Disallowed filters

Trying to filter on properties that have not been allowed returns `Error::NotAllowed` with kind `filters` and a list of allowed filters.

## Disable InvalidFilterQuery exception

Set `disable_invalid_filter_query_exception` to ignore filters that have not been allowed. This does not allow using any filter; it only disables the error.

```rust
use spatie_query_builder::Config;

let config = Config {
    disable_invalid_filter_query_exception: true,
    ..Config::default()
};
```

Pass this configuration to the builder using `.config(config)`. The default is `false`.

## Partial, beginsWith and endsWith filters

By default, strings passed to `allowed_filters` become partial filters. These match a value anywhere in the column. Consider a `begins_with` filter for the beginning of the value or an `ends_with` filter for the end:

```rust
use spatie_query_builder::AllowedFilter;

let filters = [
    AllowedFilter::partial("name"),
    AllowedFilter::begins_with("email"),
    AllowedFilter::ends_with("domain"),
];
```

Partial matching uses case-insensitive `LIKE`. The `%`, `_` and `\` characters in filter values match literally. Whether a database can use an index depends on its collation and query plan.

These filters ignore nested arrays while preserving scalar siblings. For example, `filter[name][0][x]=ignored&filter[name][1]=John` filters for `John`. If no usable values remain, no filter constraint is added, including for related properties.

## Exact filters

When filtering IDs, boolean values or a literal string, you'll want to use exact filters. This way `/users?filter[id]=1` won't match all users having the digit `1` in their ID.

```rust
use spatie_query_builder::*;

fn users(database: &dyn RelationalDatabase) -> Result<Vec<Attributes>> {
    // GET /users?filter[name]=John%20Doe
    QueryBuilder::new(database, ModelSchema::new("users"),
        QueryBuilderRequest::from_query("filter[name]=John%20Doe")?)
        .allowed_filters([AllowedFilter::exact("name")])
        .get()
}
```

This returns only users with the exact name "John Doe".

The request parser maps `true` and `false` to booleans. Exact filters accept comma separated values as an array:

```rust
use spatie_query_builder::*;

fn users(database: &dyn RelationalDatabase) -> Result<Vec<Attributes>> {
    // GET /users?filter[id]=1,2,3,4,5&filter[admin]=true
    QueryBuilder::new(database, ModelSchema::new("users"),
        QueryBuilderRequest::from_query("filter[id]=1,2,3,4,5&filter[admin]=true")?)
        .allowed_filters([
            AllowedFilter::exact("id"),
            AllowedFilter::exact("admin"),
        ])
        .get()
}
```

This returns all admin users with ID 1, 2, 3, 4 or 5. Numeric strings remain strings; the database applies the column's type rules.

## Operator filters

Operator filters allow you to filter using equality, inequality, greater-than, less-than, greater-than-or-equal and less-than-or-equal comparisons.

```rust
use spatie_query_builder::{AllowedFilter, FilterOperator};

// GET /users?filter[salary]=3000
let salary = AllowedFilter::operator("salary", FilterOperator::GreaterThan);
```

This matches users with a salary greater than 3000.

Dynamic operator filters allow you to specify the operator in the filter value:

```rust
use spatie_query_builder::{AllowedFilter, FilterOperator};

// GET /users?filter[salary]=>3000
let salary = AllowedFilter::operator("salary", FilterOperator::Dynamic);
```

Supported prefixes are `=`, `<>`, `<`, `>`, `<=` and `>=`. Multiple values are ANDed, so `filter[salary]=>=3000,<6000` applies both bounds. Use `.or_values()` to OR them instead.

## Exact or partial filters for related properties

You can add filters for a relationship property using dot-notation, such as `AllowedFilter::exact("posts.title")`. This works for exact and partial filters. The query checks for related posts with a matching title.

Declare the relationship on the schema:

```rust
use spatie_query_builder::*;

let users = ModelSchema::new("users")
    .relation("posts", Relation::many(ModelSchema::new("posts"), "id", "user_id"));
let title = AllowedFilter::exact("posts.title");
```

For a joined table's column, disable the relationship constraint with `.without_relation_constraint()` and add the join to the [existing query](../advanced-usage/extending-query-builder.md).

## BelongsTo filters

Use a belongs-to filter to select models by a related model's primary key:

```rust
use spatie_query_builder::*;

let comments = ModelSchema::new("comments")
    .relation("post", Relation::one(ModelSchema::new("posts"), "post_id", "id"));
let post = AllowedFilter::belongs_to("post");

// GET /comments?filter[post_id]=42
let alias = AllowedFilter::belongs_to("post_id").internal_name("post");
```

Nested relationships work too. Declare `post.author` on the schema, then use `AllowedFilter::belongs_to("author_post_id").internal_name("post.author")`.

## Scope filters

Sometimes more advanced filtering options are necessary. This is where scope filters, callback filters and custom filters come in handy.

Scope filters add a named function to your query when its filter appears in the URL. This works on the queried model or its relationships using dot-notation.

```rust
use spatie_query_builder::*;

// GET /events?filter[starts_before]=2018-01-01
let starts_before = AllowedFilter::scope("starts_before", |query, value, _, _| {
    query.predicates.push(Predicate::Compare(
        Expression::column(query.qualify("starts_at")),
        Comparison::LessOrEqual,
        Expression::value(value.clone()),
    ));
    Ok(())
});
```

Pass multiple parameters as a comma separated list. The scope receives them as a JSON array. For example, `filter[schedule.starts_between]=2018-01-01,2018-12-31` passes both dates to the scope on `schedule`.

Use `context.resolve` when a scope needs a model argument:

```rust
use spatie_query_builder::*;

// GET /events?filter[event]=01j0rcpkx5517v0aqyez5vnwn
let event = AllowedFilter::scope("event", |query, value, _, context| {
    let event = context.resolve("events", "ulid", value)?;
    query.where_equal("id", event["id"].clone());
    Ok(())
});
```

An unresolved model returns `Error::InvalidFilterValue`. Use [filter aliases](#filter-aliases) when the public filter name should differ from the scope name.

## Trashed filters

For models with soft deletes, use `AllowedFilter::trashed()` to query deleted records:

- `with`: include soft-deleted records in the result set
- `only`: return only soft-deleted records
- any other value: return only records that are not soft-deleted

```rust
use spatie_query_builder::*;

fn bookings(database: &dyn RelationalDatabase) -> Result<Vec<Attributes>> {
    // GET /bookings?filter[trashed]=only
    QueryBuilder::new(database, ModelSchema::new("bookings").soft_deletes("deleted_at"),
        QueryBuilderRequest::from_query("filter[trashed]=only")?)
        .allowed_filters([AllowedFilter::trashed()])
        .get()
}
```

Use `AllowedFilter::trashed_named("deleted")` for a different filter name.

## Callback filters

If you want to define a tiny custom filter, use a callback filter. The callback receives the query, value, property name and filter context. Modify the query to add your own constraints:

```rust
use spatie_query_builder::*;

let minimum = AllowedFilter::callback("minimum", |query, value, _, _| {
    query.predicates.push(Predicate::Compare(
        Expression::column(query.qualify("salary")),
        Comparison::GreaterOrEqual,
        Expression::value(value.clone()),
    ));
    Ok(())
});
```

## Custom filters

Use `AllowedFilter::custom()` for a reusable filter. Implement the `Filter` trait to receive the query, value, property name and context:

```rust
use spatie_query_builder::*;

struct FiltersUserPermission;

impl Filter for FiltersUserPermission {
    fn apply(&self, query: &mut Select, value: &Value, _: &str,
        _: &FilterContext<'_>) -> Result<()> {
        let mut permissions = Select::new("permissions");
        permissions.predicates.push(Predicate::Compare(
            Expression::column("permissions.user_id"),
            Comparison::Equal,
            Expression::column(query.qualify("id")),
        ));
        permissions.where_equal("name", value.clone());
        query.predicates.push(Predicate::Exists(Box::new(permissions)));
        Ok(())
    }
}

// GET /users?filter[permission]=createPosts
let permission = AllowedFilter::custom("permission", FiltersUserPermission);
```

This matches users with the `createPosts` permission. Callbacks and custom filters should only change the query; building, counting and retrieving may call them separately.

## Filter aliases

It can be useful to specify an alias for a filter to avoid exposing database column names. For example, `user_passport_full_name` is a horrible name for a filter. Use a shorter name:

```rust
use spatie_query_builder::AllowedFilter;

// GET /users?filter[name]=John
let name = AllowedFilter::exact("name").internal_name("user_passport_full_name");
```

## Ignored filters values

Specify ignored values to skip a filter when these values are submitted:

```rust
use spatie_query_builder::{AllowedFilter, Value, json};

let name = AllowedFilter::exact("name").ignore([Value::Null, json!("forbidden")]);
let ids = AllowedFilter::exact("id").ignore([json!([0, -1])]);
```

`ignore()` accepts an iterable of JSON values and flattens nested arrays. Given several filter values, only non-ignored values reach the filter. If all values are ignored, the filter is not applied.

Boolean values are only ignored by the matching boolean or its string spelling. Ignoring null or an empty string does not drop `filter[active]=false`. Non-boolean values use loose comparisons, so ignoring `6` also ignores `"6"`.

## Default Filter Values

Specify a default value when a filter is not present in the request. This is especially useful for boolean filters:

```rust
use spatie_query_builder::{AllowedFilter, Value};

let name = AllowedFilter::exact("name").default("Joe");
let active = AllowedFilter::exact("active").default(false);
let permission = AllowedFilter::exact("permission").default(Value::Null);
```

Use `.unset_default()` to remove a default. A null default also makes the filter nullable.

## Nullable Filter

Mark a filter nullable to retrieve entries whose filtered value is null. Apply the filter with an empty value:

```rust
use spatie_query_builder::AllowedFilter;

// GET /users?filter[name]=
let name = AllowedFilter::exact("name").nullable();
```

## Filter groups (OR / AND conjunction)

Group multiple filters under a single URL parameter with an explicit conjunction. This follows the [JSON:API Fancy Filters](https://gist.github.com/e0ipso/efcc4e96ca2aed58e32948e4f70c2460) extension recommendation.

### Basic usage

```rust
use spatie_query_builder::*;

let search = AllowedFilter::group_or("q", vec![
    AllowedFilter::partial("name"),
    AllowedFilter::partial("full_name"),
])?;
# Ok::<(), Error>(())
```

`/users?filter[q]=John` matches users with "John" in their name OR full name.

### `groupAnd`

Use `group_and` when every member must match:

```rust
use spatie_query_builder::*;

let search = AllowedFilter::group_and("match", vec![
    AllowedFilter::partial("name"),
    AllowedFilter::partial("full_name"),
])?;
# Ok::<(), Error>(())
```

`/users?filter[match]=John` matches users with "John" in both columns.

### Multiple independent groups

Groups are AND-joined to each other:

```rust
use spatie_query_builder::*;

let filters = [
    AllowedFilter::group_or("q", vec![
        AllowedFilter::partial("name"),
        AllowedFilter::partial("full_name"),
    ])?,
    AllowedFilter::group_or("loc", vec![
        AllowedFilter::partial("city"),
        AllowedFilter::partial("country"),
    ])?,
];
# Ok::<(), Error>(())
```

`/users?filter[q]=John&filter[loc]=ist` matches either name column AND either location column.

### Combining with top-level filters

If a member is also registered as a top-level filter, both apply:

```rust
use spatie_query_builder::*;

let filters = [
    AllowedFilter::partial("name"),
    AllowedFilter::group_or("q", vec![
        AllowedFilter::partial("name"),
        AllowedFilter::partial("full_name"),
    ])?,
];
# Ok::<(), Error>(())
```

`/users?filter[name]=Ali&filter[q]=John` requires "Ali" in the name AND "John" in either name column.

### Mixed member types

Members can be any filter type. The same value is passed to each member:

```rust
use spatie_query_builder::*;

let search = AllowedFilter::group_or("q", vec![
    AllowedFilter::partial("name"),
    AllowedFilter::exact("status"),
])?;
# Ok::<(), Error>(())
```

Make sure the value is meaningful for every member. For boolean scopes or other type-specific filters, prefer separate top-level filters.

### Validation

The members must be non-empty; an empty group returns an error at registration. Rust checks member types at compile time. Choose the conjunction with `group_or` or `group_and`.
