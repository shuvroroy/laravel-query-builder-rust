# Build queries from API requests

Filter, sort and include relationships based on a request. Query parameter names follow the [JSON API specification](https://jsonapi.org/) as closely as possible.

## Basic usage

```rust
use spatie_query_builder::*;

fn users(database: &dyn RelationalDatabase) -> Result<Vec<Attributes>> {
    // GET /users?filter[name]=John&sort=-id&fields[users]=id,name
    QueryBuilder::new(database, ModelSchema::new("users"),
        QueryBuilderRequest::from_query("filter[name]=John&sort=-id&fields[users]=id,name")?)
        .allowed_filters(["name"])
        .allowed_sorts(["id"])
        .allowed_fields(["id", "name"])
        .get()
}
```

This returns users with "John" in their name, sorted by descending ID, with only their ID and name selected. You can also start from an existing query, group filters with OR or AND, and load nested relationships and aggregates.

## Support us

We invest a lot of resources into creating [best in class open source packages](https://spatie.be/open-source). You can support us by [buying one of our paid products](https://spatie.be/open-source/support-us).

## Installation

Requires Rust 1.89 or above. Add a local path dependency:

```toml
[dependencies]
spatie-query-builder = { path = "../laravel-query-builder-rust" }
```

See [installation and setup](docs/installation-setup.md) for configuration.

The `framework/` directory contains the database contracts and SQLite test runtime. No sibling checkout is required. All crates have publishing disabled.

## Documentation

Start with the [introduction](docs/introduction.md), or read about [filtering](docs/features/filtering.md), [sorting](docs/features/sorting.md), [including relationships](docs/features/including-relationships.md) and [selecting fields](docs/features/selecting-fields.md).

[PARITY.md](PARITY.md) lists PHP compatibility differences and database adapter requirements.

### Testing

```sh
./scripts/check
RUSTUP_TOOLCHAIN=1.89.0 ./scripts/check
(cd framework && ./scripts/check)
./scripts/check-dependencies
```

The checks run rustfmt, strict Clippy, tests, executable Markdown examples and API documentation. Dependency checks require `cargo-audit` and `cargo-machete`. For coverage, install `cargo-llvm-cov` and run `cargo llvm-cov --locked --all-targets --summary-only`.

### Changelog

Please see [CHANGELOG.md](CHANGELOG.md) for recent changes.

## Contributing

Please see [Spatie's contributing guidelines](https://github.com/spatie/.github/blob/main/CONTRIBUTING.md).

### Security

If you've found a bug regarding security please mail [security@spatie.be](mailto:security@spatie.be) instead of sharing it publicly.

## License

The MIT License. Please see [LICENSE.md](LICENSE.md) for more information.
