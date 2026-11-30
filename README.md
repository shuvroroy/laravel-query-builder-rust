# Build database queries from API requests

Build allowlisted queries with `laravel-rust` 0.1.0. This crate is not published to crates.io.

Apply allowlisted request filters, sorts and includes to Laravel's real `db::Builder<M>`. Laravel owns the database connection, SQL compilation, model hydration, relationship loading and pagination. There is no bundled framework or database adapter.

## Installation

Requires Rust 1.99 or newer and a C compiler when using SQLite. Add these dependencies to your application:

```toml
[dependencies]
laravel = { package = "laravel-rust", version = "=0.1.0", default-features = false, features = ["database-sqlite"] }
spatie-laravel-query-builder = { git = "https://github.com/spatie/laravel-query-builder-rust" }
```

## Usage

Given a Laravel `User` model with `name`, `score` and `posts`, handle `/users?filter[name]=John&sort=-score&include=posts`:

```rust
use spatie_query_builder::{AllowedFilter, AllowedInclude, QueryBuilder, QueryBuilderRequest};
# mod fixture { include!(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/common/mod.rs")); }
# use fixture::User;
# tokio::runtime::Runtime::new().unwrap().block_on(async {
# fixture::app().scope(async || {
# let request = QueryBuilderRequest::from_query("filter[name]=John&sort=-score&include=posts").unwrap();

let users = QueryBuilder::new(User::query(), request)
    .allowed_filters([AllowedFilter::partial("name", User::name)])
    .allowed_sorts(["score"])
    .allowed_includes([
        AllowedInclude::callback("posts", |query| Ok(query.with(User::posts))),
    ])
    .get()
    .await?;
# assert_eq!(users.iter().map(|user| user.id).collect::<Vec<_>>(), [3, 1]);
# assert_eq!(users[1].posts.len(), 2);
# Ok::<(), spatie_query_builder::Error>(())
# }).await.unwrap();
# });
```

In a handler, obtain `request` using `QueryBuilderRequest::from_request(&request)?`, where the argument is `laravel::http::Request`. Only the URL query is read; body input never overrides it. Explicit JSON input is available through `QueryBuilderRequest::new(value)`.

Start from an existing native query to retain application constraints, named connections and eager loads. `build()` returns another native `Builder<M>` so you can use the rest of Laravel's API. Retrieval is asynchronous. `paginate(per_page, page)` returns Laravel's `Paginator<M>`, not a package-specific page type.

## Filters, relations and fields

- Exact, operator, default, ignored and nullable values are supported. Text filters take a native typed text column so Laravel handles literal wildcard escaping and database-specific matching.
- Relationship filters, nested includes and aggregate includes use explicit callbacks with native `has_where`, `with`, `with_count`, `with_sum` and related methods. Request strings never resolve arbitrary model methods.
- Sparse SQL fields are available on `db::table` queries, returning a native `FromRow` type. Laravel model queries require all model columns, so `allowed_fields` is not available on `QueryBuilder<Model>`.
- Laravel 0.1.0 has no ORM soft deletes. The former stand-in's automatic soft-delete scopes and `trashed` filter have been removed, not emulated.

The Cargo package is `spatie-laravel-query-builder`; Rust imports remain `spatie_query_builder`. The application selects its database driver. SQLite is enabled only for this package's tests. Configuration stays caller-owned: use `Config::from_env` with Laravel's `Env`, optionally store it with `config.set`, then pass it to `.config(...)`. No provider or package installation command is needed.

Read the [guide](docs/introduction.md), [filtering](docs/features/filtering.md), [relationships](docs/features/including-relationships.md), [sparse fields](docs/features/selecting-fields.md) and [pagination](docs/advanced-usage/pagination.md).

## Testing

```sh
./scripts/check
cargo +1.99.0 test --locked --all-targets
./scripts/check-dependencies
```

The suite boots real Laravel applications, runs real migrations against isolated SQLite databases, creates native models, and sends HTTP requests through Laravel's router and middleware. It also checks relationship loading, aggregates, query allowlists, pagination, bound values and the request parser. No framework or database fakes are used. See [testing](docs/testing.md).

## Credits

- [Freek Van der Herten](https://github.com/freekmurze)
- [All contributors](https://github.com/spatie/laravel-query-builder-rust/graphs/contributors)

## License

The MIT License. Please see [LICENSE.md](LICENSE.md) for more information.
