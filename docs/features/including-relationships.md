---
title: Including relationships
weight: 3
---

The `include` query parameter loads relationships or relation counts on the resulting models. All includes must be explicitly allowed using `allowed_includes()`. This method takes relationship names or `AllowedInclude` instances.

Nested array values in `include` are ignored while valid sibling includes are still loaded. Unsupported values do not bypass validation of the remaining include names.

## Basic usage

```rust
use spatie_query_builder::*;

fn users(database: &dyn RelationalDatabase) -> Result<Vec<Attributes>> {
    let users = ModelSchema::new("users")
        .relation("posts", Relation::many(ModelSchema::new("posts"), "id", "user_id"));

    // GET /users?include=posts
    QueryBuilder::new(database, users, QueryBuilderRequest::from_query("include=posts")?)
        .allowed_includes(["posts"])
        .get()
}
```

Every user will have their posts loaded. Load multiple relationships by separating them with a comma:

```text
GET /users?include=posts,permissions
```

Declare both relationships on the schema and use `allowed_includes(["posts", "permissions"])`.

## Default includes

There is no default-includes method in this package. Load relationships that should always be present in your application's model or response layer, separately from request-controlled includes.

## Disallowed includes

Trying to include a relationship that has not been allowed returns `Error::NotAllowed` with kind `includes`. The error contains the allowed includes for reference.

Set `Config::disable_invalid_include_query_exception` to `true` to ignore unknown includes instead.

## Nested relationships

Load nested relationships using dot-notation:

```rust
use spatie_query_builder::*;

fn users(database: &dyn RelationalDatabase) -> Result<Vec<Attributes>> {
    let posts = ModelSchema::new("posts")
        .relation("comments", Relation::many(ModelSchema::new("comments"), "id", "post_id"));
    let users = ModelSchema::new("users")
        .relation("posts", Relation::many(posts, "id", "user_id"));

    // GET /users?include=posts.comments
    QueryBuilder::new(database, users,
        QueryBuilderRequest::from_query("include=posts.comments")?)
        .allowed_includes(["posts.comments"])
        .get()
}
```

This loads users, their posts and the comments on those posts. Each level loads in batches, not once per parent. Repeated and overlapping paths merge.

## Including related model count

Allowing a relationship name as a string also allows its `Count` and `Exists` variants. To allow only a count, use `AllowedInclude::count()`:

```rust
use spatie_query_builder::AllowedInclude;

// GET /users?include=postsCount,friendsCount
let includes = [
    AllowedInclude::from("posts"),
    AllowedInclude::count("friendsCount"),
];
```

Each user will contain `posts_count` and `friends_count`. An explicit `AllowedInclude::relationship("posts")` allows only the relationship, without the automatic variants.

## Including related model exists

Use the `Exists` suffix to request whether a relationship has any records. To allow only this check, use `AllowedInclude::exists()`:

```rust
use spatie_query_builder::AllowedInclude;

// GET /users?include=postsExists,friendsExists
let includes = [
    AllowedInclude::from("posts"),
    AllowedInclude::exists("friendsExists"),
];
```

Each user will contain boolean `posts_exists` and `friends_exists` values.

## Including aggregate values (min, max, sum, avg)

Include aggregate values for related models using `AllowedInclude::min()`, `max()`, `sum()` and `avg()`.

Unlike count and exists includes, these require both a relationship name and a column. Define them explicitly:

```rust
use spatie_query_builder::AllowedInclude;

// GET /users?include=postsViewsSum,postsViewsAvg
let includes = [
    AllowedInclude::sum("postsViewsSum", "posts", "views"),
    AllowedInclude::avg("postsViewsAvg", "posts", "views"),
];
```

Each user will contain `posts_sum_views` and `posts_avg_views`. All four aggregate types work the same way:

```rust
use spatie_query_builder::AllowedInclude;

let includes = [
    AllowedInclude::min("postsViewsMin", "posts", "views"),
    AllowedInclude::max("postsViewsMax", "posts", "views"),
    AllowedInclude::sum("postsViewsSum", "posts", "views"),
    AllowedInclude::avg("postsViewsAvg", "posts", "views"),
];
```

Attribute names follow `{relation}_{function}_{column}`, such as `posts_sum_views`. Customize include suffixes through `Config::suffixes`.

Aggregates work on one, many, through, pivot and polymorphic relationships. For indirect targets, declare a through relationship rather than a dotted aggregate path. Empty sets return zero for counts, false for existence, and null for min, max, sum and avg.

## Constraining aggregate includes

All aggregate includes accept a constraint closure. Use it to filter which related models enter the calculation:

```rust
use spatie_query_builder::AllowedInclude;

let includes = [
    AllowedInclude::count("publishedPostsCount").internal_name("posts")
        .constrained(|query| {
            query.where_equal("published", true);
            Ok(())
        }),
    AllowedInclude::sum("publishedPostsViewsSum", "posts", "views")
        .constrained(|query| {
            query.where_equal("published", true);
            Ok(())
        }),
];
```

The closure receives the related query. The same `.constrained()` method works for count, exists, min, max, sum and avg.

## Include aliases

Use an alias for a friendlier relationship name. For example, a `userProfile` relationship might be neater as `profile`:

```rust
use spatie_query_builder::AllowedInclude;

// GET /users?include=profile
let profile = AllowedInclude::relationship("profile").internal_name("userProfile");
```

This loads `userProfile`. The alias changes the accepted request name, not the relationship's output key.

## Custom includes

Use `AllowedInclude::custom()` for a reusable custom include. Implement `Include` to receive the root query and include name. For example, to add the sum of comment votes to posts:

```rust
use spatie_query_builder::*;

struct CommentsVotes;

impl Include for CommentsVotes {
    fn apply(&self, query: &mut Select, _: &str) -> Result<()> {
        let mut comments = Select::new("comments");
        comments.columns.push((
            Expression::Aggregate(Aggregate::Sum,
                Some(Box::new(Expression::column("comments.votes")))),
            "".into(),
        ));
        comments.predicates.push(Predicate::Compare(
            Expression::column("comments.post_id"),
            Comparison::Equal,
            Expression::column(query.qualify("id")),
        ));
        if query.columns.is_empty() {
            query.columns.push((Expression::All(query.alias.clone()), "".into()));
        }
        query.columns.push((Expression::Subquery(Box::new(comments)),
            "comments_sum_votes".into()));
        Ok(())
    }
}

// GET /posts?include=comments_sum_votes
let votes = AllowedInclude::custom("comments_sum_votes", CommentsVotes);
```

For ordinary aggregates, prefer the built-in aggregate includes above.

## Callback includes

For a small custom include, use a callback to add constraints to the related query:

```rust
use spatie_query_builder::*;

let latest_post = AllowedInclude::callback("latest_post", |query| {
    query.order.push((Expression::column(query.qualify("id")), Direction::Descending));
    query.limit = Some(1);
    Ok(())
}).internal_name("posts");
```

This loads each user's latest post. Limits and offsets apply per parent in the database query. Parent keys are split into batches within the database's binding limit.

## Selecting included fields

Select only some fields using [`allowed_fields`](selecting-fields.md).

## Include casing

Relationship names are passed from the request directly. `/users?include=blog-posts` requests the `blog-posts` relationship; `/users?include=blogPosts` requests `blogPosts`. Declare those names on the schema or use aliases.

## Eloquent API resources

Use your application's response types to serialize the included relationships. `get()` returns attribute maps; `get_as::<T>()` deserializes them into your own types. Only add a relationship to the response when it was loaded.
