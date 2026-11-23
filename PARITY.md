# PHP compatibility

Query syntax and behavior follow `spatie/laravel-query-builder` at revision `3070dfc320803281131fc2b0684c195f3ac4dd02`. The differences below concern API declarations, safety or application integration, not missing filter, sort or relationship features.

## Language-level API differences

- PHP's runtime reflection, magic method forwarding, class inheritance and dynamically typed scope signatures cannot be exposed as the same statically checked Rust API. Declare schemas and relationships explicitly, start from a `Select`, and use closures or the `Filter`, `Sort` and `Include` traits. Scopes receive JSON values and resolve model arguments with `FilterContext::resolve` rather than runtime type injection.
- Rust has no PHP-style exceptions. Fallible operations return `Result` with typed errors. Method names use snake_case. Aliases use `.internal_name()` rather than PHP's optional positional arguments.

## Deliberate safety differences

These are policy choices, not claims that the PHP package has an exploitable vulnerability.

- A fields request always requires an allowlist, even if `allowed_fields` was never called. Omitting `fields` still returns the subject's normal projection. The allowlist alone does not redact sensitive columns.
- The SQLite adapter validates identifiers using a restricted ASCII grammar. Raw SQL and driver-specific identifier quoting are not accepted as field, sort or relationship names. Trusted extensions build typed expressions, and values remain bound parameters.
- Partial, begins-with and ends-with filters escape `%`, `_` and `\` in request values, so these characters match literally rather than becoming SQL wildcard patterns.
- The query-string parser rejects malformed brackets, nesting beyond 32 segments and explicit indexes above 10,000. PHP deployments may use different parser limits. HTTP adapters must also limit request size and parameter count.
- Relationships, polymorphic targets and scope functions come from trusted application definitions. Request values cannot select function names, raw SQL or arbitrary target tables. No shell or source-code evaluation is used.
- Ordered comparisons against null and invalid pagination values return errors instead of generating ambiguous SQL or overflowing offsets.
- Sparse includes fetch missing association keys privately and remove them from returned rows. Omitting those keys does not silently produce empty relationships, as can happen with Eloquent.
- Nullable empty-string filters become null without HTTP normalization middleware. This preserves nullable-filter behavior for applications without that middleware.

## Application integration

Pass the database and request explicitly. `QueryBuilderRequest::new` accepts parsed JSON/form data; `from_query` accepts a query string. The HTTP adapter chooses query/body precedence. Encode literal `+` characters as `%2B` in URLs.

Query configuration is validated by `build()` or retrieval, so the order of `allowed_fields` and `allowed_includes` does not matter. Empty filter groups return an error at construction; Rust checks member types at compile time.

Responses contain attribute maps or application types deserialized with `get_as::<T>()`. Sparse results need matching types or optional fields. Computed attributes and unconditional relationship loading belong to the application's model or response layer. Appends can be parsed for serializers; the PHP query builder does not apply them either.

`Relation::one` covers has-one and belongs-to; `Relation::many` covers has-many. Set local and related keys explicitly. Use `.through(Pivot { ... })` for pivot and through relations, `.with_pivot()` for additional pivot fields, and `.without_pivot()` to omit pivot output. Use constrained type columns for forward polymorphic relations and `Relation::morph_to` for reverse polymorphic relations. Declare nested paths and soft-delete columns on the target schemas.

Aggregates name declared relationships, not dotted paths. This also applies to the PHP implementation; declare a through relationship for indirect targets. Reverse polymorphic aggregates dispatch to trusted target schemas. Unknown types and missing or deleted targets use empty-set results: zero for counts, false for existence and null for other aggregates. The PHP reference fails direct morph-to counts and offset-only SQLite eager queries in the comparison cases; both work here.

## Database adapters

Implement `RelationalDatabase::{select,count,select_batched}` to use another backend. Bind values and quote identifiers in the adapter. JSON selectors such as `metadata->color` must be explicitly allowed; arrow-separated integer segments address array indexes.

`Select::partition_by` makes eager limits and offsets apply per parent in SQL. `select_batched` splits parent keys within the backend's binding capacity, reserving room for all fixed bindings. A fixed expression that exhausts the entire bind budget returns an error; splitting parent keys cannot make that expression executable. Unrestricted includes can still return large results. Use a unique ordering tie-breaker for deterministic slices.

Pagination runs count and select separately, without an implicit transaction. Supply a transaction-scoped adapter for a consistent snapshot during writes. Count ignores root ordering, limit and offset while preserving joins and distinct projections.

SQLite is the verified backend. CI checks both the package and bundled framework on Linux, macOS and Windows. Other SQL dialects and concurrent HTTP integration have not been verified. The current contracts are synchronous, and the supplied model persistence API generates integer IDs. Related query keys can be strings or integers. These are adapter boundaries, not Rust language limitations.

## Compatibility checks

The test corpus compares complete rows for 21 general requests, 28 relationship aggregate cases and 21 eager-limit cases. It includes through, pivot, self-referencing and polymorphic relations, empty sets, constraints and sparse fields. Separate tests check a 33,000-parent batch and database-side per-parent limits.

Run the comparisons against a PHP source checkout with Composer dependencies installed:

```sh
php scripts/php-parity.php /path/to/php-source
cargo test --locked --test query_builder php_reference_fixtures_match_complete_rows
cargo test --locked --test relationships
```

Use `--update` as the PHP script's second argument only when intentionally changing expected results, then review the fixture diff.

The upstream PHP test suite is not a green compatibility check on SQLite. Its last run had 311 passing tests, 54 SQL-string assertion failures and two skips. Those failures compare MySQL quoting or omit SQLite's LIKE escape clause; assertions after a failure may not have run.
