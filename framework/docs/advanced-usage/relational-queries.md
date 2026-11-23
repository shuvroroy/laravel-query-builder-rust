---
title: Relational queries
weight: 2
---

Packages needing more than equality lookups use `relational::RelationalDatabase`. It is an optional extension rather than a change to the minimal persistence interface. The contracts crate owns query plans and model relationship metadata. The runtime owns SQL compilation, parameter binding, identifier validation and result decoding.

```rust
use serde_json::json;
use spatie_laravel_contracts::{Result, database::{Column, ColumnType, Database, Table}, relational::*};
use spatie_laravel_standin::database::SqliteDatabase;

let mut database = SqliteDatabase::memory()?;
database.create_table(&Table {
    name: "products".into(),
    columns: vec![Column { name: "price".into(), kind: ColumnType::Real, nullable: false }],
    unique: vec![],
})?;
database.insert("products", json!({"price":2.75}).as_object().unwrap())?;
let mut query = Select::new("products");
query.predicates.push(Predicate::Compare(
    Expression::column("products.price"), Comparison::Greater, Expression::value(2.5),
));
assert_eq!(database.select(&query)?[0]["price"], json!(2.75));
assert_eq!(database.count(&query)?, 1);
let key = Expression::column("products.price");
query.partition_by = vec![key.clone()];
query.limit = Some(1);
assert_eq!(database.select_batched(&query, &key, &[json!(2.75)])?[0]["price"], json!(2.75));
# Ok::<(), spatie_laravel_contracts::Error>(())
```

`Select` supports projections, distinct, ordering, limit/offset, joins, correlated subqueries and named scopes. Scopes are separate from explicit predicates so removing a soft-delete scope cannot remove a caller's visibility restriction. `Predicate` supports comparisons, null, `IN`, escaped `LIKE`, groups and `EXISTS`; expressions include aggregates, conditional `Case` branches, JSON paths, lower-case and length. `Expression::column("metadata->color")` creates a JSON selector with a bound path. Numeric arrow segments address array indexes.

With `Select::partition_by`, limit and offset apply independently inside each partition. SQLite uses a `ROW_NUMBER` subquery and filters ranks before returning rows. Distinct projections deduplicate before ranking. Offset-only queries and zero limits are supported; specify an ordering with a unique tie-breaker for deterministic membership.

`RelationalDatabase::select_batched` adds an `IN` predicate and splits distinct values according to the connection's actual variable limit minus all fixed query bindings. Chunk order is not a global sort. Paginated batch queries must partition by the batch column so a partition never crosses chunks. A fixed plan that consumes the entire bind budget returns an error instead of trying an invalid statement. Callers must provide consistently typed keys. This operation is for eager loading independent parent groups, not for splitting an arbitrary filtered root query.

`ModelSchema` declares table/key names, a soft-delete column and named `Relation` values. One/many cardinality, explicit key mappings, pivot fields, through joins, constraints and polymorphic target maps are metadata; they do not require PHP-style reflection. The consuming package chooses how to eager-load or serialize relationships.

The SQLite adapter binds all values, validates and quotes identifiers, expands wildcards and preserves boolean/JSON types through aliased joined projections. `count` counts the full supplied result plan, including distinct projection and pagination; a caller that wants an unpaginated count must clear limit/offset first. `ColumnType::Real` adds floating-point persistence, not fixed-precision financial arithmetic.

These additions do not supply group-by/having, union, raw SQL, async I/O or a production SQL dialect. A future adapter must implement the same observable semantics or explicitly revise the contract.
