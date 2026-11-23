use spatie_laravel_contracts::database::{Column, ColumnType, Database, Table};
use spatie_laravel_standin::database::SqliteDatabase;
use spatie_query_builder::*;

pub fn setup(table: &str, query: &str) -> (SqliteDatabase, ModelSchema, QueryBuilderRequest) {
    let mut database = SqliteDatabase::memory().unwrap();
    for (name, text, integers) in [
        (
            "users",
            "name,email,full_name,street,actual_column_street,user_passport_full_name,city,country,status,deleted_at,voltage,external_id,permission",
            "active,activated,admin,salary,score",
        ),
        ("posts", "title", "user_id,author_id,views,published"),
        ("comments", "body", "post_id,votes"),
        ("permissions", "name", "user_id"),
        ("friends", "name", "user_id"),
        ("profiles", "bio", "user_id"),
        ("bookings", "deleted_at", ""),
        ("events", "starts_at,ulid", ""),
    ] {
        database
            .create_table(&Table {
                name: name.into(),
                columns: [(text, ColumnType::Text), (integers, ColumnType::Integer)]
                    .into_iter()
                    .flat_map(|(names, kind)| {
                        names
                            .split(',')
                            .filter(|name| !name.is_empty())
                            .map(move |name| Column {
                                name: name.into(),
                                kind,
                                nullable: true,
                            })
                    })
                    .collect(),
                unique: vec![],
            })
            .unwrap();
    }
    for (table, rows) in [
        (
            "users",
            vec![
                json!({"id":1,"name":"John Doe","email":"john@gmail.com","full_name":"John Doe","active":1,"activated":1,"admin":1,"salary":4000,"score":50,"street":"Baker","actual_column_street":"Baker","user_passport_full_name":"John","city":"Istanbul","country":"Turkey","status":"member","voltage":"12,4V","external_id":"a,b"}),
                json!({"id":2,"name":"Jane","email":"jane@example.com","full_name":"Jane Smith","active":0,"activated":0,"admin":0,"salary":2000,"score":20,"street":"Elm","actual_column_street":"Elm","user_passport_full_name":"Jane","city":"Paris","country":"France","status":"member","voltage":"4,7V"}),
                json!({"id":3,"name":"Joe","email":"joe@example.com","full_name":"Joe Bloggs","active":1,"activated":1,"admin":0,"salary":6000,"street":"Elm","actual_column_street":"Elm"}),
                json!({"id":4,"name":"Freek","email":"freek@gmail.com","full_name":"Freek Van der Herten","active":1,"activated":1,"admin":1,"salary":3500,"street":"Baker","actual_column_street":"Baker"}),
                json!({"id":5,"name":"Seb","email":"seb@example.com","full_name":"John Seb","active":1,"activated":1,"admin":0,"salary":5000,"street":"Abbey","actual_column_street":"Abbey"}),
                json!({"id":6,"name":null,"active":0,"salary":1000}),
                json!({"id":42,"name":"Alice John","email":"alice@example.com","full_name":"John Ali","active":1,"activated":1,"admin":0,"salary":4500,"score":60,"street":"Abbey","actual_column_street":"Abbey","city":"Bristol","country":"UK","status":"John"}),
            ],
        ),
        (
            "posts",
            vec![
                json!({"id":1,"user_id":1,"author_id":1,"title":"First","views":10,"published":1}),
                json!({"id":2,"user_id":1,"author_id":1,"title":"Second","views":30,"published":0}),
                json!({"id":3,"user_id":2,"author_id":2,"title":"Other","views":20,"published":1}),
            ],
        ),
        (
            "comments",
            vec![
                json!({"post_id":1,"body":"Great","votes":3}),
                json!({"post_id":1,"body":"Thanks","votes":5}),
            ],
        ),
        (
            "permissions",
            vec![
                json!({"user_id":1,"name":"createPosts"}),
                json!({"user_id":2,"name":"readPosts"}),
            ],
        ),
        ("friends", vec![json!({"user_id":1,"name":"Jane"})]),
        ("profiles", vec![json!({"user_id":1,"bio":"Hello"})]),
        (
            "bookings",
            vec![
                json!({"deleted_at":null}),
                json!({"deleted_at":"2024-01-01"}),
            ],
        ),
        (
            "events",
            vec![
                json!({"starts_at":"2017-12-31","ulid":"01j0rcpkx5517v0aqyez5vnwn"}),
                json!({"starts_at":"2019-01-01","ulid":"other"}),
            ],
        ),
    ] {
        let mut next_id = 1;
        for row in rows {
            let mut attributes = row.as_object().unwrap().clone();
            let id = attributes
                .remove("id")
                .and_then(|id| id.as_i64())
                .unwrap_or(next_id);
            while next_id < id {
                let unused = database.insert(table, &Attributes::new()).unwrap();
                database.delete(table, unused).unwrap();
                next_id += 1;
            }
            assert_eq!(database.insert(table, &attributes).unwrap(), id);
            next_id += 1;
        }
    }
    let posts = ModelSchema::new("posts")
        .relation(
            "comments",
            Relation::many(ModelSchema::new("comments"), "id", "post_id"),
        )
        .relation(
            "author",
            Relation::one(ModelSchema::new("users"), "author_id", "id"),
        );
    let user = ModelSchema::new("users")
        .soft_deletes("deleted_at")
        .relation("posts", Relation::many(posts.clone(), "id", "user_id"))
        .relation(
            "permissions",
            Relation::many(ModelSchema::new("permissions"), "id", "user_id"),
        )
        .relation(
            "friends",
            Relation::many(ModelSchema::new("friends"), "id", "user_id"),
        )
        .relation(
            "userProfile",
            Relation::one(ModelSchema::new("profiles"), "id", "user_id"),
        );
    let model = match table {
        "users" => user,
        "posts" => posts,
        "comments" => {
            ModelSchema::new("comments").relation("post", Relation::one(posts, "post_id", "id"))
        }
        "bookings" => ModelSchema::new("bookings").soft_deletes("deleted_at"),
        _ => ModelSchema::new(table),
    };
    (
        database,
        model,
        QueryBuilderRequest::from_query(query).unwrap(),
    )
}

pub fn ids(rows: &[Attributes]) -> Vec<i64> {
    rows.iter().map(|row| row["id"].as_i64().unwrap()).collect()
}

pub fn deleted(query: &mut Select, value: &Value, _: &str, _: &FilterContext<'_>) -> Result<()> {
    query.predicates.push(Predicate::Null(
        Expression::column(query.qualify("deleted_at")),
        value != &json!(false),
    ));
    Ok(())
}

pub fn permission(query: &mut Select, value: &Value, _: &str, _: &FilterContext<'_>) -> Result<()> {
    if value.is_null() {
        query.predicates.push(Predicate::Null(
            Expression::column(query.qualify("permission")),
            false,
        ));
    } else {
        query.where_equal("permission", value.clone());
    }
    Ok(())
}
