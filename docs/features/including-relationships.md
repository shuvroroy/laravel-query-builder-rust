---
title: Including relationships
weight: 3
---

The `include` query parameter will load any declared relation or relation count on the resulting models.
All includes must be explicitly allowed using `allowed_includes()`. This method takes relationship names or `AllowedInclude` instances as arguments.

Nested array values in `include` are ignored while valid sibling includes are still loaded. Unsupported values do not bypass validation of the remaining include names.

## Basic usage

```rust
use spatie_query_builder::*;
# mod fixture { include!(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/docs/fixture.rs")); }
# let (database, user, request) = fixture::setup("users", "include=posts");

// GET /users?include=posts
let users = QueryBuilder::new(&database, user, request)
    .allowed_includes(["posts"])
    .get()?;
# assert_eq!(users[0]["posts"].as_array().unwrap().len(), 2);
# assert_eq!(users[2]["posts"], json!([]));
# Ok::<(), Error>(())
```

You can load multiple relationships by separating them with a comma:

```rust
use spatie_query_builder::*;
# mod fixture { include!(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/docs/fixture.rs")); }
# let (database, user, request) = fixture::setup("users", "include=posts,permissions");

// GET /users?include=posts,permissions
let users = QueryBuilder::new(&database, user, request)
    .allowed_includes(["posts", "permissions"])
    .get()?;
# assert_eq!(users[0]["posts"].as_array().unwrap().len(), 2);
# assert_eq!(users[0]["permissions"][0]["name"], "createPosts");
# Ok::<(), Error>(())
```

## Default includes

There is no default-includes method in this package. Load relationships that should always be present in your application's model or response layer, separately from request-controlled includes.

## Disallowed includes

When trying to include relationships that have not been allowed using `allowed_includes()` an `Error::NotAllowed` with kind `includes` will be returned. Its error message contains the allowed includes for reference.

Set `Config::disable_invalid_include_query_exception` to `true` to ignore unknown includes instead.

## Nested relationships

You can load nested relationships using the dot `.` notation:

```rust
use spatie_query_builder::*;
# mod fixture { include!(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/docs/fixture.rs")); }
# let (database, user, request) = fixture::setup("users", "include=posts.comments,permissions");

// GET /users?include=posts.comments,permissions
let users = QueryBuilder::new(&database, user, request)
    .allowed_includes(["posts.comments", "permissions"])
    .get()?;
# assert_eq!(users[0]["posts"][0]["comments"][0]["body"], "Great");
# assert_eq!(users[0]["permissions"][0]["name"], "createPosts");
# Ok::<(), Error>(())
```

This loads users, their posts, the comments on those posts and permissions.

## Including related model count

Every allowed string include will automatically allow requesting its related model count using a `Count` suffix. On top of that it's also possible to specifically allow requesting and querying the related model count (and not include the entire relationship).

```rust
use spatie_query_builder::*;
# mod fixture { include!(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/docs/fixture.rs")); }
# let (database, user, request) = fixture::setup("users", "include=postsCount,friendsCount");

// GET /users?include=postsCount,friendsCount
let users = QueryBuilder::new(&database, user, request)
    .allowed_includes([
        AllowedInclude::from("posts"),
        AllowedInclude::count("friendsCount"),
    ]);
# let users = users.get()?;
# assert_eq!((users[0]["posts_count"].clone(), users[0]["friends_count"].clone()), (json!(2), json!(1)));
# assert_eq!(users[2]["posts_count"], 0);
# Ok::<(), Error>(())
```

Each user will contain `posts_count` and `friends_count`. An explicit `AllowedInclude::relationship("posts")` allows only the relationship, without the automatic variants.

## Including related model exists

Every allowed string include will automatically allow requesting its related model exists using a `Exists` suffix. On top of that it's also possible to specifically allow requesting and querying the related model exists (and not include the entire relationship).

```rust
use spatie_query_builder::*;
# mod fixture { include!(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/docs/fixture.rs")); }
# let (database, user, request) = fixture::setup("users", "include=postsExists,friendsExists");

// GET /users?include=postsExists,friendsExists
let users = QueryBuilder::new(&database, user, request)
    .allowed_includes([
        AllowedInclude::from("posts"),
        AllowedInclude::exists("friendsExists"),
    ]);
# let users = users.get()?;
# assert_eq!(users[0]["posts_exists"], true);
# assert_eq!(users[0]["friends_exists"], true);
# assert_eq!(users[1]["friends_exists"], false);
# Ok::<(), Error>(())
```

Each user will contain boolean `posts_exists` and `friends_exists` values.

## Including aggregate values (min, max, sum, avg)

You can include aggregate values for related models using `AllowedInclude::min()`, `AllowedInclude::max()`, `AllowedInclude::sum()`, and `AllowedInclude::avg()`.

Unlike `count` and `exists` includes, aggregate includes require you to specify both the relationship name and the column to aggregate. This means they cannot be auto-generated from strings and must be defined explicitly.

```rust
use spatie_query_builder::*;
# mod fixture { include!(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/docs/fixture.rs")); }
# let (database, user, request) = fixture::setup("users", "include=postsViewsSum,postsViewsAvg");

// GET /users?include=postsViewsSum,postsViewsAvg
let users = QueryBuilder::new(&database, user, request)
    .allowed_includes([
        AllowedInclude::sum("postsViewsSum", "posts", "views"),
        AllowedInclude::avg("postsViewsAvg", "posts", "views"),
    ])
    .get()?;
# assert_eq!(users[0]["posts_sum_views"], 40);
# assert_eq!(users[0]["posts_avg_views"], 20.0);
# assert_eq!(users[2]["posts_sum_views"], Value::Null);
# Ok::<(), Error>(())
```

Each user will contain `posts_sum_views` and `posts_avg_views`. All four aggregate types work the same way:

```rust
use spatie_query_builder::AllowedInclude;

AllowedInclude::min("postsViewsMin", "posts", "views");
AllowedInclude::max("postsViewsMax", "posts", "views");
AllowedInclude::sum("postsViewsSum", "posts", "views");
AllowedInclude::avg("postsViewsAvg", "posts", "views");
# use spatie_query_builder::*;
# mod fixture { include!(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/docs/fixture.rs")); }
# let (database, user, request) = fixture::setup("users", "include=postsViewsMin,postsViewsMax,postsViewsSum,postsViewsAvg");
# let users = QueryBuilder::new(&database, user, request).allowed_includes([AllowedInclude::min("postsViewsMin", "posts", "views"), AllowedInclude::max("postsViewsMax", "posts", "views"), AllowedInclude::sum("postsViewsSum", "posts", "views"), AllowedInclude::avg("postsViewsAvg", "posts", "views")]).get()?;
# assert_eq!((&users[0]["posts_min_views"], &users[0]["posts_max_views"], &users[0]["posts_sum_views"], &users[0]["posts_avg_views"]), (&json!(10), &json!(30), &json!(40), &json!(20.0)));
# Ok::<(), Error>(())
```

The resulting attribute names follow the convention: `{relation}_{function}_{column}` (e.g. `posts_sum_views`).

The suffixes used for matching include names can be customized in the `Config` using the `suffixes` map.

## Constraining aggregate includes

All aggregate includes (`count`, `exists`, `min`, `max`, `sum`, `avg`) accept an optional constraint closure. This allows you to filter which related models are included in the aggregate calculation.

```rust
use spatie_query_builder::*;
# mod fixture { include!(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/docs/fixture.rs")); }
# let (database, user, request) = fixture::setup("users", "include=publishedPostsCount,publishedPostsViewsSum");

let users = QueryBuilder::new(&database, user, request)
    .allowed_includes([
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
    ])
    .get()?;
# assert_eq!(users[0]["posts_count"], 1);
# assert_eq!(users[0]["posts_sum_views"], 10);
# Ok::<(), Error>(())
```

The constraint closure receives a `Select` instance, allowing you to add any query conditions. This works the same way for all aggregate types:

```rust
use spatie_query_builder::AllowedInclude;

AllowedInclude::count("name").internal_name("relation").constrained(|query| {
    query.where_equal("active", true);
    Ok(())
});
AllowedInclude::exists("name").internal_name("relation").constrained(|query| {
    query.where_equal("active", true);
    Ok(())
});
AllowedInclude::min("name", "relation", "column").constrained(|query| {
    query.where_equal("active", true);
    Ok(())
});
AllowedInclude::max("name", "relation", "column").constrained(|query| {
    query.where_equal("active", true);
    Ok(())
});
AllowedInclude::sum("name", "relation", "column").constrained(|query| {
    query.where_equal("active", true);
    Ok(())
});
AllowedInclude::avg("name", "relation", "column").constrained(|query| {
    query.where_equal("active", true);
    Ok(())
});
```

## Include aliases

It can be useful to specify an alias for an include to enable friendly relationship names. For example, your users table might have a `userProfile` relationship, which might be neater just specified as `profile`. Using aliases you can specify a new, shorter name for this include:

```rust
use spatie_query_builder::*;
# mod fixture { include!(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/docs/fixture.rs")); }
# let (database, user, request) = fixture::setup("users", "include=profile");

// GET /users?include=profile
let users = QueryBuilder::new(&database, user, request)
    .allowed_includes([AllowedInclude::relationship("profile").internal_name("userProfile")])
    .get()?;
# assert_eq!(users[0]["userProfile"]["bio"], "Hello");
# assert!(!users[0].contains_key("profile"));
# Ok::<(), Error>(())
```

This loads `userProfile`. The alias changes the accepted request name, not the relationship's output key.

## Custom includes

You can specify custom includes using the `AllowedInclude::custom()` method. Custom includes are instances of types that implement the `Include` trait. The `apply` method will receive the current query builder instance and the include name. This way you can build any query your heart desires.

For example:

```rust
use spatie_query_builder::*;
# mod fixture { include!(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/docs/fixture.rs")); }
# let (database, post, request) = fixture::setup("posts", "include=comments_sum_votes");

struct AggregateInclude {
    column: String,
    function: Aggregate,
}

impl Include for AggregateInclude {
    fn apply(&self, query: &mut Select, relations: &str) -> Result<()> {
        let mut related = Select::new(relations);
        related.columns.push((
            Expression::Aggregate(self.function,
                Some(Box::new(Expression::column(related.qualify(&self.column))))),
            "aggregate".into(),
        ));
        related.predicates.push(Predicate::Compare(
            Expression::column(related.qualify("post_id")),
            Comparison::Equal,
            Expression::column(query.qualify("id")),
        ));
        if query.columns.is_empty() {
            query.columns.push((Expression::All(query.alias.clone()), "".into()));
        }
        let function = match self.function {
            Aggregate::Count => "count",
            Aggregate::Min => "min",
            Aggregate::Max => "max",
            Aggregate::Sum => "sum",
            Aggregate::Avg => "avg",
        };
        query.columns.push((Expression::Subquery(Box::new(related)),
            format!("{relations}_{function}_{}", self.column)));
        Ok(())
    }
}

// GET /posts?include=comments_sum_votes
let posts = QueryBuilder::new(&database, post, request)
    .allowed_includes([AllowedInclude::custom("comments_sum_votes", AggregateInclude {
        column: "votes".into(),
        function: Aggregate::Sum,
    }).internal_name("comments")])
    .get()?;
# assert_eq!(posts[0]["comments_sum_votes"], 8);
# assert_eq!(posts[1]["comments_sum_votes"], Value::Null);
# Ok::<(), Error>(())
```

For ordinary aggregates, prefer the built-in aggregate includes above.

## Callback includes

If you want to define a tiny custom include, you can use a callback include. Using `AllowedInclude::callback` you can specify a closure that will be executed when the include is requested.

You can modify the `Select` object to add your own query constraints.

For example:

```rust
use spatie_query_builder::*;
# mod fixture { include!(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/docs/fixture.rs")); }
# let (database, user, request) = fixture::setup("users", "include=latest_post");

let user_query = QueryBuilder::new(&database, user, request)
    .allowed_includes([AllowedInclude::callback("latest_post", |query| {
        query.order.push((Expression::column(query.qualify("id")), Direction::Descending));
        query.limit = Some(1);
        Ok(())
    }).internal_name("posts")]);
# let users = user_query.get()?;
# assert_eq!(users[0]["posts"].as_array().unwrap().len(), 1);
# assert_eq!(users[0]["posts"][0]["id"], 2);
# assert_eq!(users[1]["posts"][0]["id"], 3);
# Ok::<(), Error>(())
```

This loads each user's latest post.

## Selecting included fields

You can select only some fields to be included using the [`allowed_fields` method on the query builder](selecting-fields.md).

## Include casing

Relation/include names will be passed from request URL to the query directly. This means `/users?include=blog-posts` will try to load `blog-posts` relationship and `/users?include=blogPosts` will try to load the `blogPosts` relationship.

## Eloquent API resources

Use your application's response types to serialize the included relationships. `get()` returns attribute maps; `get_as::<T>()` deserializes them into your own types. Only add a relationship to the response when it was loaded.
