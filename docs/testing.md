---
title: Testing
weight: 99
---

Run from the package directory:

```sh
./scripts/check
rustup toolchain install 1.99.0 --profile minimal
cargo +1.99.0 test --locked --all-targets
cargo +1.99.0 test --locked --doc
```

`check` validates guide links, formatting, strict Clippy, integration tests, executable guide examples and API docs. `tests/common/mod.rs` boots a real Laravel application with `refresh_database`, native model factories via `create!` and migrations from `tests/migrations`. Each application uses an isolated in-memory SQLite database. HTTP tests use Laravel's real request dispatcher, router and middleware without opening a socket. No database adapter or framework fake is used.

The fixture uses the package's current directory (`for_testing("./")`) as its application base. Keep the trailing forward slash: Laravel 0.1.0 rebases SQLx's generated in-memory filename against this base, and Windows drive prefixes or backslash separators make SQLx 0.9.1 panic while serializing its connection URL. The relative forward-slash base avoids that upstream issue without replacing SQLite, skipping Windows tests or patching the framework.

Coverage includes URL/body isolation, request allowlists, literal wildcard and SQL-shaped input, exact/boolean/null/default/operator filters, aliases and delimiters, custom callbacks, native subject constraints, sorting, nested and per-parent constrained relations, belongs-to, count/sum, sparse table results and native pagination. Parser property tests check URL encoding round trips.

`tests/filter_values.rs`, `tests/defaults.rs` and `tests/configuration.rs` use native `#[laravel::test]` application scopes. They cover recursive ignored values, preserved callback list shape, grouped conditions, custom default sorts, environment-backed typed sections, field conversion and a caller-defined model with a custom table and named connection. Storage, queues and event dispatch are not part of this package, so those fakes are not needed.

CI runs the checks on stable Rust for Linux, macOS and Windows, plus Rust 1.99 on Linux. No crates.io publish step runs. For a standalone docs build, select a native database driver explicitly:

```sh
RUSTDOCFLAGS='-D warnings' cargo doc --locked --no-deps --features laravel/database-sqlite
```

Dependency checks require `cargo-audit` and `cargo-machete`:

```sh
cargo install cargo-audit cargo-machete --locked
./scripts/check-dependencies
```

The audit reads the committed lockfile and RustSec advisory database. It does not patch or suppress upstream framework advisories.
