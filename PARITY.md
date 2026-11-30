# Integration migration notes (private)

The former `framework/` contracts and SQLite stand-in are removed. The package depends on published, unmodified `laravel-rust = 0.1.0`. Nothing here is intended for public documentation or crate publication.

## Native ownership

`QueryBuilder::new` takes `laravel::db::Builder<M>` and request data. It clones the subject and applies allowlisted operations; it does not translate a home-made SQL tree. Laravel executes every query, constructs every model, loads every relationship and creates each paginator. Named connections and existing query constraints remain on the subject.

Text filters use Laravel's typed `Column::contains`, `starts_with` and `ends_with`. Exact/operator filters use native bound expressions. Text matching follows the database's Laravel behavior, including ASCII-only case folding on SQLite. Ignored values use exact JSON equality; there is no PHP loose scalar coercion.

## Breaking changes and framework limits

- Rust 1.99 replaces 1.89 because the real framework requires it. SQLite is enabled in the dependency; MySQL and PostgreSQL are not verified by this suite.
- Synchronous `RelationalDatabase`, `Select`, `ModelSchema`, fake models and package-specific `Page` are gone. Use native queries, `#[model]`, native relation declarations and `Paginator`.
- Text filters require a typed `Column<M, String>` and a public name. There is no string shorthand; use `AllowedFilter::partial("name", User::name)`. Nullable text matching can use a callback with the model's optional column.
- Relations are typed in Laravel, not looked up from strings. Each public include/filter maps explicitly to a native query callback. This covers nested, constrained, pivot, through and polymorphic operations supported by the application's native model. Built-in relation-name expansion, automatic aggregate suffixes, scope reflection, route-bound argument resolution and relationship naming strategies are removed. Callbacks can compose native conditions with `&`/`|` for grouped filters and call application scope functions.
- Laravel model queries deliberately have no `select`; all model columns are required. Sparse projection is limited to native `db::table` queries and `FromRow` results. No partial model or sparse relationship loader is emulated.
- Laravel 0.1.0 has no ORM soft-delete API. The `trashed` filter and automatic deleted-row exclusion are removed. Applications may add ordinary predicates to a native subject, but this package does not claim that provides soft-delete semantics.
- Configuration is a caller-owned `Config`. The fake service provider and its arbitrary configuration namespace are removed. Supply `.config(config)` from application configuration.
- Default sort names must be explicitly allowed. All request names are checked before callbacks run. Unknown names can be ignored by configuration, but never gain access.
- `from_request` reads the real HTTP request URI only. The package retains its bounded JSON:API bracket parser because this is package query syntax, not a replacement HTTP request. JSON bodies are accepted only through the explicit `new` constructor.
- Paginator metadata and serialization now follow Laravel. Per-page/page values must be positive and the offset must fit `u64`. Query-string links can use native `Paginator::appends` or `with_query_string` in a real request context.

## Verification scope

The retained suite executes on real SQLite with real migration files, native `create!` models and Laravel HTTP test requests. It covers filtering, native subject constraints, sorts, fields, pagination, nested and constrained has-many loading, belongs-to filtering/loading, relationship count/exists/sum/min/max/average and custom sorts. It checks unknown allowlists through HTTP, body/query isolation, database error propagation and literal wildcard/injection-shaped values. Parser property tests remain.

The former fake-runtime PHP differential fixtures and generators were removed; they do not establish native Laravel compatibility. This suite does not claim complete PHP parity or exhaustive validation of every Laravel relation type. No upstream framework code is vendored or patched.
