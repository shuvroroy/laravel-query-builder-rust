---
title: Filtering
weight: 1
---

The `filter` query parameters can be used to add `where` clauses to your query. Out of the box we support filtering results by partial attribute value, exact attribute value or even if an attribute value exists in a given array of values. For anything more advanced, custom filters can be used.

By default, all filters have to be explicitly allowed using `allowed_filters()`. This method takes strings or `AllowedFilter` instances as arguments. An allowed filter can be partial, beginsWith, endsWith, exact, scope or custom. By default, any string values passed to `allowed_filters()` will automatically be converted to `AllowedFilter::partial()` filters.

## Basic usage

```rust
use spatie_query_builder::*;
# mod fixture { include!(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/docs/fixture.rs")); }
# let (database, user, request) = fixture::setup("users", "filter[name]=john&filter[email]=gmail");

// GET /users?filter[name]=john&filter[email]=gmail
let users = QueryBuilder::new(&database, user, request)
    .allowed_filters(["name", "email"])
    .get()?;
# assert_eq!(fixture::ids(&users), [1]);
# Ok::<(), Error>(())
```

The result contains all users with "john" in their name AND "gmail" in their email address.

You can specify multiple matching filter values by passing a comma separated list of values:

```rust
use spatie_query_builder::*;
# mod fixture { include!(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/docs/fixture.rs")); }
# let (database, user, request) = fixture::setup("users", "filter[name]=seb,freek");

// GET /users?filter[name]=seb,freek
let users = QueryBuilder::new(&database, user, request)
    .allowed_filters(["name"])
    .get()?;
# assert_eq!(fixture::ids(&users), [4, 5]);
# Ok::<(), Error>(())
```

The result contains all users with "seb" OR "freek" in their name.

By passing column name strings to `allowed_filters`, **partial** filters are automatically applied.

## Disallowed filters

Finally, when trying to filter on properties that have not been allowed using `allowed_filters()` an `Error::NotAllowed` with kind `filters` will be returned along with a list of allowed filters.

## Disable InvalidFilterQuery exception

You can set in configuration to not return an invalid filter error when a filter is not set in the `allowed_filters` method. This does **not** allow using any filter, it just disables the error.

```rust
use spatie_query_builder::Config;

let config = Config {
    disable_invalid_filter_query_exception: true,
    ..Config::default()
};
# use spatie_query_builder::*;
# mod fixture { include!(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/docs/fixture.rs")); }
# let (database, user, request) = fixture::setup("users", "filter[unknown]=anything");
# assert_eq!(QueryBuilder::new(&database, user, request).config(config).get()?.len(), 7);
# Ok::<(), Error>(())
```

Pass this configuration to the builder using `.config(config)`. By default the option is set false.

## Partial, beginsWith and endsWith filters

By default, all values passed to `allowed_filters` are converted to partial filters. The underlying query will be modified to use a case-insensitive `LIKE` statement. Because this can cause missed indexes, it's often worth considering a `begins_with` filter for the beginning of the value, or an `ends_with` filter for the end of the value. These filters will use a `LIKE value%` statement and a `LIKE %value` statement respectively, instead of the default partial filter. This can help optimize query performance and index utilization. Filter values match literally; see [safety differences](https://github.com/spatie/laravel-query-builder-rust/blob/main/PARITY.md#deliberate-safety-differences).

These filters ignore nested arrays in their values while preserving scalar siblings. For example, `filter[name][0][x]=ignored&filter[name][1]=John` filters for `John`. If no usable values remain, no filter constraint is added, including for related properties.

## Exact filters

When filtering IDs, boolean values or a literal string, you'll want to use exact filters. This way `/users?filter[id]=1` won't match all users having the digit `1` in their ID.

```rust
use spatie_query_builder::*;
# mod fixture { include!(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/docs/fixture.rs")); }
# let (database, user, request) = fixture::setup("users", "filter[name]=John%20Doe");

// GET /users?filter[name]=John%20Doe
let users = QueryBuilder::new(&database, user, request)
    .allowed_filters([AllowedFilter::exact("name")])
    .get()?;
# assert_eq!(fixture::ids(&users), [1]);
# Ok::<(), Error>(())
```

This returns only users with the exact name "John Doe".

The request parser maps `true` and `false` to booleans. Exact filters accept comma separated values as an array:

```rust
use spatie_query_builder::*;
# mod fixture { include!(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/docs/fixture.rs")); }
# let (database, user, request) = fixture::setup("users", "filter[id]=1,2,3,4,5&filter[admin]=true");

// GET /users?filter[id]=1,2,3,4,5&filter[admin]=true
let users = QueryBuilder::new(&database, user, request)
    .allowed_filters([
        AllowedFilter::exact("id"),
        AllowedFilter::exact("admin"),
    ])
    .get()?;
# assert_eq!(fixture::ids(&users), [1, 4]);
# Ok::<(), Error>(())
```

This returns all admin users with ID 1, 2, 3, 4 or 5.

## Operator filters

Operator filters allow you to filter results based on different operators such as `Equal`, `NotEqual`, `GreaterThan`, `LessThan`, `GreaterThanOrEqual`, `LessThanOrEqual`, and `Dynamic`. You can use the `AllowedFilter::operator` method to create operator filters.

```rust
use spatie_query_builder::*;
# mod fixture { include!(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/docs/fixture.rs")); }
# let (database, user, request) = fixture::setup("users", "filter[salary]=3000");

// GET /users?filter[salary]=3000
let users = QueryBuilder::new(&database, user, request)
    .allowed_filters([AllowedFilter::operator("salary", FilterOperator::GreaterThan)])
    .get()?;
# assert_eq!(fixture::ids(&users), [1, 3, 4, 5, 42]);
# Ok::<(), Error>(())
```

This matches users with a salary greater than 3000.

You can also use dynamic operator filters, which allow you to specify the operator in the filter value:

```rust
use spatie_query_builder::*;
# mod fixture { include!(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/docs/fixture.rs")); }
# let (database, user, request) = fixture::setup("users", "filter[salary]=>3000");

// GET /users?filter[salary]=>3000
let users = QueryBuilder::new(&database, user, request)
    .allowed_filters([AllowedFilter::operator("salary", FilterOperator::Dynamic)])
    .get()?;
# assert_eq!(fixture::ids(&users), [1, 3, 4, 5, 42]);
# Ok::<(), Error>(())
```

Supported prefixes are `=`, `<>`, `<`, `>`, `<=` and `>=`. Multiple values are ANDed, so `filter[salary]=>=3000,<6000` applies both bounds. Use `.or_values()` to OR them instead.

## Exact or partial filters for related properties

You can also add filters for a relationship property using the dot-notation: `AllowedFilter::exact("posts.title")`. This works for exact and partial filters. Under the hood we'll add an `EXISTS` statement for the `posts` that filters for the given `title` property as well.

In some cases you'll want to disable this behaviour and just pass the raw filter-property value to the query. For example, when using a joined table's value for filtering. Call `.without_relation_constraint()` on the filter to disable this behaviour:

```rust
use spatie_query_builder::*;
# mod fixture { include!(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/docs/fixture.rs")); }
# let (database, user, request) = fixture::setup("users", "filter[posts.title]=First");

let mut query = Select::new("users");
query.joins.push(Join {
    table: "posts".into(),
    alias: "posts".into(),
    on: Predicate::Compare(
        Expression::column("posts.user_id"),
        Comparison::Equal,
        Expression::column("users.id"),
    ),
});

let user_query = QueryBuilder::new(&database, user, request)
    .subject(query)
    .allowed_filters([AllowedFilter::exact("posts.title").without_relation_constraint()]);
# assert_eq!(fixture::ids(&user_query.get()?), [1]);
# Ok::<(), Error>(())
```

## BelongsTo filters

Declare the relationship on the model schema:

```rust
use spatie_query_builder::*;

let comment = ModelSchema::new("comments")
    .relation("post", Relation::one(ModelSchema::new("posts"), "post_id", "id"));
# mod fixture { include!(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/docs/fixture.rs")); }
# let (database, _, request) = fixture::setup("comments", "filter[post]=1");
# assert_eq!(fixture::ids(&QueryBuilder::new(&database, comment, request).allowed_filters([AllowedFilter::belongs_to("post")]).get()?), [1, 2]);
# Ok::<(), Error>(())
```

```rust
use spatie_query_builder::*;
# mod fixture { include!(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/docs/fixture.rs")); }
# let (database, comment, request) = fixture::setup("comments", "filter[post]=1");

QueryBuilder::new(&database, comment, request)
    .allowed_filters([AllowedFilter::belongs_to("post")])
    .get()?;
# Ok::<(), Error>(())
```

Alias:

```rust
use spatie_query_builder::*;
# mod fixture { include!(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/docs/fixture.rs")); }
# let (database, comment, request) = fixture::setup("comments", "filter[post_id]=1");

let comments = QueryBuilder::new(&database, comment, request)
    .allowed_filters([AllowedFilter::belongs_to("post_id").internal_name("post")])
    .get()?;
# assert_eq!(fixture::ids(&comments), [1, 2]);
# Ok::<(), Error>(())
```

Nested:

```rust
use spatie_query_builder::*;

let post = ModelSchema::new("posts")
    .relation("author", Relation::one(ModelSchema::new("users"), "author_id", "id"));
# let comment = ModelSchema::new("comments").relation("post", Relation::one(post, "post_id", "id"));
# mod fixture { include!(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/docs/fixture.rs")); }
# let (database, _, request) = fixture::setup("comments", "filter[author_post_id]=1");

let comments = QueryBuilder::new(&database, comment, request)
    .allowed_filters([AllowedFilter::belongs_to("author_post_id").internal_name("post.author")])
    .get()?;
# assert_eq!(fixture::ids(&comments), [1, 2]);
# Ok::<(), Error>(())
```

## Scope filters

Sometimes more advanced filtering options are necessary. This is where scope filters, callback filters and custom filters come in handy.

Scope filters allow you to add local scopes to your query by adding filters to the URL. This works for scopes on the queried model or its relationships using dot-notation. Register the scope as a closure:

```rust
use spatie_query_builder::*;
# mod fixture { include!(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/docs/fixture.rs")); }
# let (database, event, request) = fixture::setup("events", "filter[starts_before]=2018-01-01");

let starts_before = AllowedFilter::scope("starts_before", |query, date, _, _| {
    query.predicates.push(Predicate::Compare(
        Expression::column(query.qualify("starts_at")),
        Comparison::LessOrEqual,
        Expression::value(date.clone()),
    ));
    Ok(())
});

// GET /events?filter[starts_before]=2018-01-01
let events = QueryBuilder::new(&database, event, request)
    .allowed_filters([starts_before])
    .get()?;
# assert_eq!(fixture::ids(&events), [1]);
# Ok::<(), Error>(())
```

You can even pass multiple parameters to the scope by passing a comma separated list to the filter and use dot-notation for querying scopes on a relationship. For example, `filter[schedule.starts_between]=2018-01-01,2018-12-31` passes both dates as a JSON array to the scope on `schedule`.

When passing an array, access its values in the scope:

```rust
use spatie_query_builder::*;
# mod fixture { include!(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/docs/fixture.rs")); }
# let (database, user, request) = fixture::setup("users", "filter[invited_users]=1,4");

let invited_users = AllowedFilter::scope("invited_users", |query, users, _, _| {
    query.predicates.push(Predicate::In(
        Expression::column(query.qualify("id")),
        users.as_array().ok_or_else(|| Error::InvalidFilterValue("expected user IDs".into()))?.clone(),
    ));
    Ok(())
});
# let users = QueryBuilder::new(&database, user, request).allowed_filters([invited_users]).get()?;
# assert_eq!(fixture::ids(&users), [1, 4]);
# Ok::<(), Error>(())
```

Use `context.resolve` when a scope needs a model argument:

```rust
use spatie_query_builder::*;
# mod fixture { include!(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/docs/fixture.rs")); }
# let (database, event, request) = fixture::setup("events", "filter[event]=1");

let event_filter = AllowedFilter::scope("event", |query, value, _, context| {
    let event = context.resolve("events", "id", value)?;
    query.where_equal("id", event["id"].clone());
    Ok(())
});

// GET /events?filter[event]=1
let events = QueryBuilder::new(&database, event, request)
    .allowed_filters([event_filter])
    .get()?;
# assert_eq!(fixture::ids(&events), [1]);
# Ok::<(), Error>(())
```

An unresolved model returns `Error::InvalidFilterValue`. For a different binding column, such as a ULID, pass that column to `context.resolve`:

```rust
use spatie_query_builder::*;
# mod fixture { include!(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/docs/fixture.rs")); }
# let (database, event, request) = fixture::setup("events", "filter[event]=01j0rcpkx5517v0aqyez5vnwn");

// GET /events?filter[event]=01j0rcpkx5517v0aqyez5vnwn
let event_filter = AllowedFilter::scope("event", |query, value, _, context| {
    let event = context.resolve("events", "ulid", value)?;
    query.where_equal("id", event["id"].clone());
    Ok(())
});
# assert_eq!(fixture::ids(&QueryBuilder::new(&database, event, request).allowed_filters([event_filter]).get()?), [1]);
# Ok::<(), Error>(())
```

Scopes are usually not named with query filters in mind. Use [filter aliases](#content-filter-aliases) to alias them to something more appropriate:

```rust
use spatie_query_builder::*;
# mod fixture { include!(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/docs/fixture.rs")); }
# let (database, user, request) = fixture::setup("users", "filter[unconfirmed]=1");

let where_has_unconfirmed_email = AllowedFilter::scope("unconfirmed", |query, _, _, _| {
    query.where_equal("activated", false);
    Ok(())
});
let user_query = QueryBuilder::new(&database, user, request)
    .allowed_filters([where_has_unconfirmed_email]);
# assert_eq!(fixture::ids(&user_query.get()?), [2]);
# Ok::<(), Error>(())
```

## Trashed filters

When using soft deletes you can use the `AllowedFilter::trashed()` filter to query these models. The trashed filter responds to particular values:

- `with`: include soft-deleted records in the result set
- `only`: return only soft-deleted records
- any other value: return only records that are not soft-deleted

```rust
use spatie_query_builder::*;
# mod fixture { include!(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/docs/fixture.rs")); }
# let (database, booking, request) = fixture::setup("bookings", "filter[trashed]=only");

let booking_query = QueryBuilder::new(&database, booking, request)
    .allowed_filters([AllowedFilter::trashed()]);

// GET /bookings?filter[trashed]=only returns only soft-deleted models
# assert_eq!(fixture::ids(&booking_query.get()?), [2]);
# Ok::<(), Error>(())
```

## Callback filters

If you want to define a tiny custom filter, you can use a callback filter. Using `AllowedFilter::callback` you can specify a callable that will be executed when the filter is requested.

The filter callback will receive the query, value, property name and filter context. You can modify the `Select` object to add your own query constraints. For example:

```rust
use spatie_query_builder::*;
# mod fixture { include!(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/docs/fixture.rs")); }
# let (database, user, request) = fixture::setup("users", "filter[has_posts]=true");

let user_query = QueryBuilder::new(&database, user, request)
    .allowed_filters([AllowedFilter::callback("has_posts", |query, _, _, _| {
        let mut posts = Select::new("posts");
        posts.predicates.push(Predicate::Compare(
            Expression::column("posts.user_id"),
            Comparison::Equal,
            Expression::column(query.qualify("id")),
        ));
        query.predicates.push(Predicate::Exists(Box::new(posts)));
        Ok(())
    })]);
# assert_eq!(fixture::ids(&user_query.get()?), [1, 2]);
# Ok::<(), Error>(())
```

## Custom filters

You can specify custom filters using the `AllowedFilter::custom()` method. Custom filters are instances of types that implement the `Filter` trait. The `apply` method will receive the current query builder instance, the filter name/value and context. This way you can build any query your heart desires.

For example:

```rust
use spatie_query_builder::*;
# mod fixture { include!(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/docs/fixture.rs")); }
# let (database, user, request) = fixture::setup("users", "filter[permission]=createPosts");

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
let users = QueryBuilder::new(&database, user, request)
    .allowed_filters([AllowedFilter::custom("permission", FiltersUserPermission)])
    .get()?;
# assert_eq!(fixture::ids(&users), [1]);
# Ok::<(), Error>(())
```

This matches users with the `createPosts` permission.

## Filter aliases

It can be useful to specify an alias for a filter to avoid exposing database column names. For example, your users table might have a `user_passport_full_name` column, which is a horrible name for a filter. Using aliases you can specify a new, shorter name for this filter:

```rust
use spatie_query_builder::*;
# mod fixture { include!(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/docs/fixture.rs")); }
# let (database, user, request) = fixture::setup("users", "filter[name]=John");

// GET /users?filter[name]=John
let users = QueryBuilder::new(&database, user, request)
    .allowed_filters([AllowedFilter::exact("name").internal_name("user_passport_full_name")])
    .get()?;
# assert_eq!(fixture::ids(&users), [1]);
# Ok::<(), Error>(())
```

## Ignored filters values

You can specify a set of ignored values for every filter. This allows you to not apply a filter when these values are submitted.

```rust
use spatie_query_builder::*;
# mod fixture { include!(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/docs/fixture.rs")); }
# let (database, user, request) = fixture::setup("users", "");

let users = QueryBuilder::new(&database, user, request)
    .allowed_filters([AllowedFilter::exact("name").ignore([Value::Null])])
    .get()?;
# assert_eq!(users.len(), 7);
# Ok::<(), Error>(())
```

`ignore()` accepts an iterable of JSON values and flattens nested arrays. Each of these calls is valid:

```rust
# use spatie_query_builder::*;
AllowedFilter::exact("name").ignore([json!("should_be_ignored")]);
AllowedFilter::exact("name").ignore([Value::Null, json!("-1")]);
AllowedFilter::exact("name").ignore([json!([null, "ignore_me", "also_ignored"])]);
```

The filter values `true` and `false` are only ignored by `ignore([json!("true")])`/`ignore([json!(true)])` or `ignore([json!("false")])`/`ignore([json!(false)])`, so ignoring `null` or `""` on a boolean filter does not drop `filter[active]=false`.

This also applies to boolean values in arrays and defaults. Non-boolean values still use loose comparisons, so ignoring `6` also ignores `"6"`.

Given an array of values to filter for, only the subset of non-ignored values get passed to the filter. If all values are ignored, the filter does not get applied.

```rust
use spatie_query_builder::*;
# mod fixture { include!(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/docs/fixture.rs")); }
# let (database, user, request) = fixture::setup("users", "filter[name]=forbidden,John%20Doe");

// GET /user?filter[name]=forbidden,John%20Doe
let users = QueryBuilder::new(&database, user, request)
    .allowed_filters([AllowedFilter::exact("name").ignore([json!("forbidden")])])
    .get()?;
# assert_eq!(fixture::ids(&users), [1]);
# let (database, user, request) = fixture::setup("users", "filter[name]=ignored,ignored_too");

// GET /user?filter[name]=ignored,ignored_too
let users = QueryBuilder::new(&database, user, request)
    .allowed_filters([AllowedFilter::exact("name").ignore([json!(["ignored", "ignored_too"])])])
    .get()?;
# assert_eq!(users.len(), 7);
# Ok::<(), Error>(())
```

## Default Filter Values

You can specify a default value for a filter if a value for the filter was not present on the request. This is especially useful for boolean filters.

Here, `deleted` and `permission` are your model's scope functions.

```rust
use spatie_query_builder::*;
# mod fixture { include!(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/docs/fixture.rs")); }
# let (database, user, request) = fixture::setup("users", "");
# use fixture::{deleted, permission};

let users = QueryBuilder::new(&database, user, request)
    .allowed_filters([
        AllowedFilter::exact("name").default("Joe"),
        AllowedFilter::scope("deleted", deleted).default(false),
        AllowedFilter::scope("permission", permission).default(Value::Null),
    ])
    .get()?;
# assert_eq!(fixture::ids(&users), [3]);
# Ok::<(), Error>(())
```

Use `.unset_default()` to remove a default. A null default also makes the filter nullable.

## Nullable Filter

You can mark a filter nullable if you want to retrieve entries whose filtered value is null. This way you can apply the filter with an empty value, as shown in the example.

```rust
use spatie_query_builder::*;
# mod fixture { include!(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/docs/fixture.rs")); }
# let (database, user, request) = fixture::setup("users", "filter[name]=&filter[permission]=");
# use fixture::permission;

// GET /user?filter[name]=&filter[permission]=
let users = QueryBuilder::new(&database, user, request)
    .allowed_filters([
        AllowedFilter::exact("name").nullable(),
        AllowedFilter::scope("permission", permission).nullable(),
    ])
    .get()?;
# assert_eq!(fixture::ids(&users), [6]);
# Ok::<(), Error>(())
```

## Filter groups (OR / AND conjunction)

Group multiple filters under a single URL parameter with an explicit conjunction.
Anchored on the [JSON:API Fancy Filters](https://gist.github.com/e0ipso/efcc4e96ca2aed58e32948e4f70c2460)
extension recommendation; the JSON:API base spec's `filter` parameter family is
intentionally extension-friendly.

### Basic usage

```rust
use spatie_query_builder::*;
# mod fixture { include!(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/docs/fixture.rs")); }
# let (database, user, request) = fixture::setup("users", "filter[q]=John");

let user_query = QueryBuilder::new(&database, user, request)
    .allowed_filters([AllowedFilter::group_or("q", vec![
        AllowedFilter::partial("name"),
        AllowedFilter::partial("full_name"),
    ])?]);
# assert_eq!(fixture::ids(&user_query.get()?), [1, 5, 42]);
# Ok::<(), Error>(())
```

`/users?filter[q]=John` matches users with "John" in their name OR full name.

### `groupAnd`

```rust
use spatie_query_builder::*;

let search = AllowedFilter::group_and("match", vec![
    AllowedFilter::partial("name"),
    AllowedFilter::partial("full_name"),
])?;
# mod fixture { include!(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/docs/fixture.rs")); }
# let (database, user, request) = fixture::setup("users", "filter[match]=John");
# assert_eq!(fixture::ids(&QueryBuilder::new(&database, user, request).allowed_filters([search]).get()?), [1, 42]);
# Ok::<(), Error>(())
```

`/users?filter[match]=John` matches users with "John" in both columns.

### Multiple independent groups

Groups are AND-joined to each other:

```rust
use spatie_query_builder::*;
# mod fixture { include!(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/docs/fixture.rs")); }
# let (database, user, request) = fixture::setup("users", "filter[q]=John&filter[loc]=ist");

let user_query = QueryBuilder::new(&database, user, request)
    .allowed_filters([
        AllowedFilter::group_or("q", vec![
            AllowedFilter::partial("name"),
            AllowedFilter::partial("full_name"),
        ])?,
        AllowedFilter::group_or("loc", vec![
            AllowedFilter::partial("city"),
            AllowedFilter::partial("country"),
        ])?,
    ]);
# assert_eq!(fixture::ids(&user_query.get()?), [1, 42]);
# Ok::<(), Error>(())
```

`/users?filter[q]=John&filter[loc]=ist` matches either name column AND either location column.

### Combining with top-level filters

If a member's name is also registered as a top-level filter, both apply (AND-joined):

```rust
use spatie_query_builder::*;
# mod fixture { include!(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/docs/fixture.rs")); }
# let (database, user, request) = fixture::setup("users", "filter[name]=Ali&filter[q]=John");

let user_query = QueryBuilder::new(&database, user, request)
    .allowed_filters([
        AllowedFilter::partial("name"),
        AllowedFilter::group_or("q", vec![
            AllowedFilter::partial("name"),
            AllowedFilter::partial("full_name"),
        ])?,
    ]);
# assert_eq!(fixture::ids(&user_query.get()?), [42]);
# Ok::<(), Error>(())
```

`/users?filter[name]=Ali&filter[q]=John` requires "Ali" in the name AND "John" in either name column.

### Mixed member types

Members can be any filter type. The shorthand value is broadcast to every member as-is:

```rust
use spatie_query_builder::*;

let search = AllowedFilter::group_or("q", vec![
    AllowedFilter::partial("name"),
    AllowedFilter::exact("status"),
    AllowedFilter::scope("active", |query, value, _, _| {
        query.where_equal("active", value.clone());
        Ok(())
    }),
])?;
# mod fixture { include!(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/docs/fixture.rs")); }
# let (database, user, request) = fixture::setup("users", "filter[q]=John");
# assert_eq!(fixture::ids(&QueryBuilder::new(&database, user, request).allowed_filters([search]).get()?), [1, 42]);
# Ok::<(), Error>(())
```

The same raw filter value is passed to every member; the caller must ensure it's meaningful for each filter type.
For boolean scopes or other type-specific filters, prefer registering them as separate top-level filters instead.

### Validation

The members must be non-empty; an empty group returns an error at registration. Rust checks member types at compile time. Choose the conjunction with `group_or` or `group_and`.
