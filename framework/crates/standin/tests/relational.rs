use serde_json::json;
use spatie_laravel_contracts::{
    Result,
    database::{Column, ColumnType, Database, Table},
    relational::{Comparison, Direction, Expression, Join, Predicate, RelationalDatabase, Select},
};
use spatie_laravel_standin::database::SqliteDatabase;

#[test]
fn relational_projections_keep_joined_types_and_named_scopes_separate() -> Result<()> {
    let mut database = SqliteDatabase::memory()?;
    for (table, kind) in [
        ("parents", ColumnType::Text),
        ("children", ColumnType::Boolean),
    ] {
        database.create_table(&Table {
            name: table.into(),
            columns: vec![
                Column {
                    name: "value".into(),
                    kind,
                    nullable: false,
                },
                Column {
                    name: "details".into(),
                    kind: ColumnType::Json,
                    nullable: true,
                },
                Column {
                    name: "price".into(),
                    kind: ColumnType::Real,
                    nullable: true,
                },
            ],
            unique: vec![],
        })?;
    }
    database.insert(
        "parents",
        json!({"value":"not a boolean"}).as_object().unwrap(),
    )?;
    database.insert(
        "children",
        json!({"value":true,"details":{"x":3},"price":2.75})
            .as_object()
            .unwrap(),
    )?;
    let mut query = Select::new("parents");
    query.joins.push(Join {
        table: "children".into(),
        alias: "child".into(),
        on: Predicate::Compare(
            Expression::column("parents.id"),
            Comparison::Equal,
            Expression::column("child.id"),
        ),
    });
    query.columns = vec![
        (Expression::column("child.value"), "enabled".into()),
        (Expression::column("child.details"), "payload".into()),
        (Expression::column("child.price"), "amount".into()),
    ];
    assert_eq!(
        database.select(&query)?,
        vec![
            json!({"enabled":true,"payload":{"x":3},"amount":2.75})
                .as_object()
                .unwrap()
                .clone()
        ]
    );
    query
        .scopes
        .insert("tenant".into(), Predicate::equal("parents.id", 2));
    assert_eq!(database.count(&query)?, 0);
    query.scopes.remove("tenant");
    query.where_equal("value", "' OR 1=1--");
    assert_eq!(database.count(&query)?, 0);
    query.columns = vec![(
        Expression::column("child.value); DROP TABLE parents;--"),
        "bad".into(),
    )];
    assert!(database.select(&query).is_err());
    assert_eq!(database.count(&Select::new("parents"))?, 1);
    Ok(())
}

#[test]
fn partitioned_limits_offsets_and_distinct_are_executed_by_the_database() -> Result<()> {
    let mut database = SqliteDatabase::memory()?;
    for name in ["events", "duplicates"] {
        database.create_table(&Table {
            name: name.into(),
            columns: vec![
                Column {
                    name: "parent_id".into(),
                    kind: ColumnType::Integer,
                    nullable: false,
                },
                Column {
                    name: "score".into(),
                    kind: ColumnType::Integer,
                    nullable: true,
                },
            ],
            unique: vec![],
        })?;
    }
    for (parent, score) in [(1, 5), (1, 9), (1, 1), (2, 20), (2, 3), (2, 12)] {
        database.insert(
            "events",
            json!({"parent_id":parent,"score":score})
                .as_object()
                .unwrap(),
        )?;
    }
    for parent in [1, 1, 2, 2] {
        database.insert(
            "duplicates",
            json!({"parent_id":parent}).as_object().unwrap(),
        )?;
    }
    let mut query = Select::new("events");
    query.partition_by = vec![Expression::column("events.parent_id")];
    query.order = vec![(Expression::column("events.score"), Direction::Descending)];
    query.offset = 1;
    query.limit = Some(1);
    query.predicates.push(Predicate::Compare(
        Expression::column("score"),
        Comparison::Greater,
        Expression::value(1),
    ));
    let expected = vec![
        json!({"id":1,"parent_id":1,"score":5})
            .as_object()
            .unwrap()
            .clone(),
        json!({"id":6,"parent_id":2,"score":12})
            .as_object()
            .unwrap()
            .clone(),
    ];
    assert_eq!(database.select(&query)?, expected);
    assert_eq!(database.count(&query)?, 2);
    query.joins.push(Join {
        table: "duplicates".into(),
        alias: "duplicates".into(),
        on: Predicate::Compare(
            Expression::column("events.parent_id"),
            Comparison::Equal,
            Expression::column("duplicates.parent_id"),
        ),
    });
    query.distinct = true;
    assert_eq!(database.select(&query)?, expected);
    assert_eq!(database.count(&query)?, 2);
    query.limit = None;
    let rows = database.select(&query)?;
    assert_eq!(
        rows.iter()
            .map(|row| row["id"].as_i64().unwrap())
            .collect::<Vec<_>>(),
        vec![1, 6, 5]
    );
    query.limit = Some(0);
    assert!(database.select(&query)?.is_empty());
    query.offset = u32::MAX;
    query.limit = Some(u32::MAX);
    assert_eq!(database.count(&query)?, 0);
    Ok(())
}
