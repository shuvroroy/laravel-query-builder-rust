# Build Eloquent queries from API requests

[![Tests](https://img.shields.io/github/actions/workflow/status/spatie/laravel-query-builder-rust/ci.yml?branch=main&style=flat-square)](https://github.com/spatie/laravel-query-builder-rust/actions/workflows/ci.yml)
[![License](https://img.shields.io/badge/license-MIT-blue.svg?style=flat-square)](LICENSE.md)

Filter, sort and include relationships based on a request. Query parameter names follow the [JSON API specification](https://jsonapi.org/) as closely as possible.

## Support us

[<img src="https://spatie.be/github-ad-image/laravel-query-builder.jpg" alt="Support Spatie's open source work" width="419px" />](https://spatie.be/github-ad-click/laravel-query-builder)

We invest a lot of resources into creating [best in class open source packages](https://spatie.be/open-source). You can support us by [buying one of our paid products](https://spatie.be/open-source/support-us).

We highly appreciate you sending us a postcard from your hometown, mentioning which of our package(s) you are using. You'll find our address on [our contact page](https://spatie.be/about-us). We publish all received postcards on [our virtual postcard wall](https://spatie.be/open-source/postcards).

## Installation

Requires Rust 1.89 or newer. This package is not published to crates.io. Use a local path dependency:

```toml
[dependencies]
spatie-query-builder = { path = "../laravel-query-builder-rust" }
```

See [installation and setup](docs/installation-setup.md) for configuration.

The `framework/` directory contains the database contracts and SQLite test runtime. No sibling checkout is required. All crates have publishing disabled.

## Usage

### Filter a query based on a request: `/users?filter[name]=John`:

```rust
use spatie_query_builder::*;
# mod fixture { include!(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/docs/fixture.rs")); }
# let (database, user, request) = fixture::setup("users", "filter[name]=John");

let users = QueryBuilder::new(&database, user, request)
    .allowed_filters(["name"])
    .get()?;
# assert_eq!(fixture::ids(&users), [1, 42]);
# Ok::<(), Error>(())
```

All users that contain the string "John" in their name.

[Read more about filtering features like: partial filters, exact filters, scope filters, custom filters, ignored values, default filter values, ...](docs/features/filtering.md)

### Grouping multiple filters with OR/AND: `/users?filter[q]=John`:

```rust
use spatie_query_builder::*;
# mod fixture { include!(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/docs/fixture.rs")); }
# let (database, user, request) = fixture::setup("users", "filter[q]=John");

let users = QueryBuilder::new(&database, user, request)
    .allowed_filters([
        AllowedFilter::partial("name"),
        AllowedFilter::partial("full_name"),
        AllowedFilter::group_or("q", vec![
            AllowedFilter::partial("name"),
            AllowedFilter::partial("full_name"),
        ])?,
    ])
    .get()?;
# assert_eq!(fixture::ids(&users), [1, 5, 42]);
# Ok::<(), Error>(())
```

`AllowedFilter::group_and()` is also available. Members can be any `AllowedFilter` type and the shorthand value is broadcast to every member.

[Read more about the JSON:API Fancy Filters recommendation this feature follows.](https://gist.github.com/e0ipso/efcc4e96ca2aed58e32948e4f70c2460)

### Including relations based on a request: `/users?include=posts`:

```rust
use spatie_query_builder::*;
# mod fixture { include!(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/docs/fixture.rs")); }
# let (database, user, request) = fixture::setup("users", "include=posts");

let users = QueryBuilder::new(&database, user, request)
    .allowed_includes(["posts"])
    .get()?;
# assert_eq!(users[0]["posts"].as_array().unwrap().len(), 2);
# Ok::<(), Error>(())
```

All users with their posts loaded.

[Read more about include features like: including nested relationships, including relationship count, custom includes, ...](docs/features/including-relationships.md)

### Sorting a query based on a request: `/users?sort=id`:

```rust
use spatie_query_builder::*;
# mod fixture { include!(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/docs/fixture.rs")); }
# let (database, user, request) = fixture::setup("users", "sort=id");

let users = QueryBuilder::new(&database, user, request)
    .allowed_sorts(["id"])
    .get()?;
# assert_eq!(fixture::ids(&users), [1, 2, 3, 4, 5, 6, 42]);
# Ok::<(), Error>(())
```

All users sorted by ascending ID.

[Read more about sorting features like: custom sorts, sort direction, ...](docs/features/sorting.md)

### Works together nicely with existing queries:

```rust
use spatie_query_builder::*;
# mod fixture { include!(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/docs/fixture.rs")); }
# let (database, mut user, request) = fixture::setup("users", "");

let mut query = Select::new("users");
query.where_equal("active", true);

user.soft_delete = None; // include soft-deleted users
let mut user_query = QueryBuilder::new(&database, user, request)
    .subject(query)
    .allowed_includes(["posts", "permissions"]);
user_query.query_mut().predicates.push(Predicate::Compare(
    Expression::column("users.score"),
    Comparison::Greater,
    Expression::value(42),
));
# assert_eq!(fixture::ids(&user_query.get()?), [1, 42]);
# Ok::<(), Error>(())
```

### Selecting fields for a query: `/users?fields[users]=id,email`

```rust
use spatie_query_builder::*;
# mod fixture { include!(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/docs/fixture.rs")); }
# let (database, user, request) = fixture::setup("users", "fields[users]=id,email");

let users = QueryBuilder::new(&database, user, request)
    .allowed_fields(["id", "email"])
    .get()?;
# assert_eq!(users[0], json!({"id":1,"email":"john@gmail.com"}).as_object().unwrap().clone());
# Ok::<(), Error>(())
```

The fetched users will only have their ID and email set.

[Read more about selecting fields.](docs/features/selecting-fields.md)

Start with the [introduction](docs/introduction.md), or read about [filtering](docs/features/filtering.md), [sorting](docs/features/sorting.md), [including relationships](docs/features/including-relationships.md) and [selecting fields](docs/features/selecting-fields.md).

[PARITY.md](PARITY.md) lists PHP compatibility differences and database adapter requirements.

## Testing

```sh
./scripts/check
RUSTUP_TOOLCHAIN=1.89.0 ./scripts/check
(cd framework && ./scripts/check)
./scripts/check-dependencies
```

The checks run rustfmt, strict Clippy, tests, executable Markdown examples and API documentation. Dependency checks require `cargo-audit` and `cargo-machete`. For coverage, install `cargo-llvm-cov` and run `cargo llvm-cov --locked --all-targets --summary-only`.

See [all quality checks](docs/testing.md).

## Changelog

Please see [CHANGELOG.md](CHANGELOG.md) for recent changes.

## Contributing

See [CONTRIBUTING.md](CONTRIBUTING.md) and the [Rust API Guidelines](https://rust-lang.github.io/api-guidelines/).

Using an AI coding agent? Load Apollo's [rust-best-practices skill](https://github.com/apollographql/skills/tree/main/skills/rust-best-practices) when writing or reviewing code in this package.

## Security Vulnerabilities

Report vulnerabilities privately using the instructions in [SECURITY.md](SECURITY.md).

## Credits

- [Freek Van der Herten](https://github.com/freekmurze)
- [All contributors](https://github.com/spatie/laravel-query-builder-rust/graphs/contributors)

## License

The MIT License. Please see [LICENSE.md](LICENSE.md) for more information.
