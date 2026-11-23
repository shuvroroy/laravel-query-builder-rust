use spatie_laravel_contracts::database::{Column, ColumnType, Database, Table};
use spatie_laravel_standin::database::SqliteDatabase;
use spatie_query_builder::*;

fn fixture() -> (SqliteDatabase, Value) {
    let fixture: Value = serde_json::from_str(include_str!("fixtures/relationships.json")).unwrap();
    let mut database = SqliteDatabase::memory().unwrap();
    for (name, definition) in fixture["tables"].as_object().unwrap() {
        database
            .create_table(&Table {
                name: name.clone(),
                columns: definition["columns"]
                    .as_object()
                    .unwrap()
                    .iter()
                    .map(|(name, kind)| Column {
                        name: name.clone(),
                        kind: if kind == "integer" {
                            ColumnType::Integer
                        } else {
                            ColumnType::Text
                        },
                        nullable: true,
                    })
                    .collect(),
                unique: vec![],
            })
            .unwrap();
        for row in definition["rows"].as_array().unwrap() {
            let mut attributes = row.as_object().unwrap().clone();
            let id = attributes.remove("id").unwrap();
            assert_eq!(json!(database.insert(name, &attributes).unwrap()), id);
        }
    }
    (database, fixture)
}

fn schema(table: &str) -> ModelSchema {
    let owners = ModelSchema::new("owners").soft_deletes("deleted_at");
    let labels = ModelSchema::new("labels").soft_deletes("deleted_at");
    let children = ModelSchema::new("children").soft_deletes("deleted_at");
    let through = Relation::many(ModelSchema::new("leaves"), "id", "child_id")
        .through(Pivot {
            table: "children".into(),
            parent_key: "owner_id".into(),
            related_key: "id".into(),
        })
        .without_pivot()
        .constrained(Predicate::Null(
            Expression::column("pivot.deleted_at"),
            false,
        ));
    let badges = Relation::many(ModelSchema::new("badges"), "id", "owner_id")
        .constrained(Predicate::equal("owner_type", "owner"));
    let label_relation = Relation::many(labels.clone(), "id", "id").through(Pivot {
        table: "label_owner".into(),
        parent_key: "owner_id".into(),
        related_key: "label_id".into(),
    });
    if table == "labels" {
        return labels.relation(
            "owners",
            Relation::many(owners, "id", "id")
                .through(Pivot {
                    table: "label_owner".into(),
                    parent_key: "label_id".into(),
                    related_key: "owner_id".into(),
                })
                .constrained(Predicate::equal("pivot.owner_type", "owner")),
        );
    }
    owners
        .clone()
        .relation(
            "children",
            Relation::many(children.clone(), "id", "owner_id"),
        )
        .relation("firstChild", Relation::one(children, "id", "owner_id"))
        .relation("manager", Relation::one(owners.clone(), "manager_id", "id"))
        .relation("reports", Relation::many(owners, "id", "manager_id"))
        .relation(
            "firstLeaf",
            Relation {
                many: false,
                ..through.clone()
            },
        )
        .relation("leaves", through)
        .relation(
            "badge",
            Relation {
                many: false,
                ..badges.clone()
            },
        )
        .relation("badges", badges)
        .relation("labels", label_relation.clone())
        .relation(
            "morphLabels",
            label_relation.constrained(Predicate::equal("pivot.owner_type", "owner")),
        )
}

#[test]
fn all_php_relationship_aggregate_kinds_match_complete_reference_rows() {
    let (database, fixture) = fixture();
    for case in fixture["aggregates"].as_array().unwrap() {
        let relation = case["relation"].as_str().unwrap();
        let column = case["column"].as_str().unwrap();
        let mut includes = vec![
            AllowedInclude::count("count").internal_name(relation),
            AllowedInclude::exists("exists").internal_name(relation),
            AllowedInclude::min("min", relation, column),
            AllowedInclude::max("max", relation, column),
            AllowedInclude::sum("sum", relation, column),
            AllowedInclude::avg("avg", relation, column),
        ];
        if case["constrained"] == true {
            includes = includes
                .into_iter()
                .map(|include| {
                    include.constrained(|query| {
                        query.predicates.push(Predicate::Compare(
                            Expression::column(query.qualify("score")),
                            Comparison::Greater,
                            Expression::value(5),
                        ));
                        query.order.push((
                            Expression::column(query.qualify("score")),
                            Direction::Descending,
                        ));
                        Ok(())
                    })
                })
                .collect();
        }
        let mut subject = Select::new(case["table"].as_str().unwrap());
        subject.alias = "aggregate_relation".into();
        let rows = QueryBuilder::new(
            &database,
            schema(case["table"].as_str().unwrap()),
            QueryBuilderRequest::from_query("include=count,exists,min,max,sum,avg&fields=id")
                .unwrap(),
        )
        .allowed_fields(["id"])
        .allowed_includes(includes)
        .subject(subject)
        .default_sort("id")
        .get()
        .unwrap();
        assert_eq!(
            serde_json::to_value(rows).unwrap(),
            case["expected"],
            "{case}"
        );
    }
}

#[test]
fn per_parent_limits_match_php_for_direct_through_pivot_and_morph_relations() {
    let (database, fixture) = fixture();
    for case in fixture["limits"].as_array().unwrap() {
        let relation = case["relation"].as_str().unwrap();
        let offset = case["offset"].as_u64().unwrap() as u32;
        let limit = case["limit"].as_u64().map(|value| value as u32);
        let rows = QueryBuilder::new(
            &database,
            schema(case["table"].as_str().unwrap()),
            QueryBuilderRequest::from_query(&format!("include={relation}&fields=id")).unwrap(),
        )
        .allowed_fields(["id"])
        .allowed_includes([AllowedInclude::callback(relation, move |query| {
            query.order.push((
                Expression::column(query.qualify("score")),
                Direction::Descending,
            ));
            query.order.push((
                Expression::column(query.qualify("id")),
                Direction::Descending,
            ));
            query.offset = offset;
            query.limit = limit;
            Ok(())
        })])
        .default_sort("id")
        .get()
        .unwrap();
        let actual = rows.iter().map(|row| json!({"id":row["id"],"related":row[relation].as_array().unwrap().iter().map(|row| row["id"].clone()).collect::<Vec<_>>()})).collect::<Vec<_>>();
        assert_eq!(json!(actual), case["expected"], "{case}");
    }
}

#[test]
fn reverse_morph_aggregates_dispatch_by_type_and_respect_scopes_and_constraints() {
    let (mut database, _) = fixture();
    for attributes in [
        json!({"owner_type":"owner","owner_id":3}),
        json!({"owner_type":"child","owner_id":4}),
        json!({"owner_type":"owner","owner_id":999}),
        json!({"owner_type":"unknown","owner_id":1}),
        json!({"owner_type":null,"owner_id":1}),
    ] {
        database
            .insert("badges", attributes.as_object().unwrap())
            .unwrap();
    }
    let model = ModelSchema::new("badges").relation(
        "owner",
        Relation::morph_to(
            "owner_type",
            "owner_id",
            vec![
                (
                    "owner".into(),
                    ModelSchema::new("owners").soft_deletes("deleted_at"),
                ),
                (
                    "child".into(),
                    ModelSchema::new("children").soft_deletes("deleted_at"),
                ),
            ],
        )
        .unwrap(),
    );
    for constrained in [false, true] {
        let includes = vec![
            AllowedInclude::count("count").internal_name("owner"),
            AllowedInclude::exists("exists").internal_name("owner"),
            AllowedInclude::min("min", "owner", "score"),
            AllowedInclude::max("max", "owner", "score"),
            AllowedInclude::sum("sum", "owner", "score"),
            AllowedInclude::avg("avg", "owner", "score"),
        ]
        .into_iter()
        .map(|include| {
            if constrained {
                include.constrained(|query| {
                    query.predicates.push(Predicate::Compare(
                        Expression::column(query.qualify("score")),
                        Comparison::Greater,
                        Expression::value(5),
                    ));
                    Ok(())
                })
            } else {
                include
            }
        })
        .collect::<Vec<_>>();
        let rows = QueryBuilder::new(
            &database,
            model.clone(),
            QueryBuilderRequest::from_query("include=count,exists,min,max,sum,avg&fields=id")
                .unwrap(),
        )
        .allowed_fields(["id"])
        .allowed_includes(includes)
        .default_sort("id")
        .get()
        .unwrap();
        assert_eq!(rows.len(), 9);
        for (row, score) in rows.iter().zip([
            Some(10),
            Some(10),
            if constrained { None } else { Some(3) },
            Some(30),
            None,
            None,
            None,
            None,
            None,
        ]) {
            assert_eq!(row["owner_count"], i32::from(score.is_some()));
            assert_eq!(row["owner_exists"], score.is_some());
            for function in ["min", "max", "sum"] {
                assert_eq!(row[&format!("owner_{function}_score")], json!(score));
            }
            assert_eq!(row["owner_avg_score"], json!(score.map(f64::from)));
        }
    }
}

#[test]
fn eager_loading_exceeds_sqlite_bind_capacity_without_losing_parents_or_children() {
    let mut database = SqliteDatabase::memory().unwrap();
    for (name, columns) in [
        ("parents", vec![]),
        (
            "children",
            vec![Column {
                name: "parent_id".into(),
                kind: ColumnType::Integer,
                nullable: false,
            }],
        ),
    ] {
        database
            .create_table(&Table {
                name: name.into(),
                columns,
                unique: vec![],
            })
            .unwrap();
    }
    for id in 1..=33_000 {
        database.insert("parents", &Attributes::new()).unwrap();
        if [1, 32_765, 32_766, 32_767, 33_000].contains(&id) {
            for _ in 0..3 {
                database
                    .insert("children", json!({"parent_id":id}).as_object().unwrap())
                    .unwrap();
            }
        }
    }
    let rows = QueryBuilder::new(
        &database,
        ModelSchema::new("parents").relation(
            "children",
            Relation::many(ModelSchema::new("children"), "id", "parent_id"),
        ),
        QueryBuilderRequest::from_query("include=children").unwrap(),
    )
    .allowed_includes([AllowedInclude::callback("children", |query| {
        query.order.push((
            Expression::column(query.qualify("id")),
            Direction::Descending,
        ));
        query.offset = 1;
        query.limit = Some(1);
        query.predicates.push(Predicate::Compare(
            Expression::column(query.qualify("id")),
            Comparison::Greater,
            Expression::value(0),
        ));
        Ok(())
    })])
    .default_sort("id")
    .get()
    .unwrap();
    assert_eq!(rows.len(), 33_000);
    let actual = rows
        .iter()
        .filter(|row| !row["children"].as_array().unwrap().is_empty())
        .map(|row| (row["id"].as_i64().unwrap(), row["children"].clone()))
        .collect::<Vec<_>>();
    assert_eq!(
        actual,
        vec![
            (1, json!([{"id":2,"parent_id":1}])),
            (32_765, json!([{"id":5,"parent_id":32_765}])),
            (32_766, json!([{"id":8,"parent_id":32_766}])),
            (32_767, json!([{"id":11,"parent_id":32_767}])),
            (33_000, json!([{"id":14,"parent_id":33_000}])),
        ]
    );
}
