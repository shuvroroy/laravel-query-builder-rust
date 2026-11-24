use spatie_laravel_contracts::database::{Column, ColumnType, Database, Table};
use spatie_laravel_standin::database::SqliteDatabase;
use spatie_query_builder::*;

fn table(database: &mut SqliteDatabase, name: &str, columns: &[(&str, ColumnType)]) {
    database
        .create_table(&Table {
            name: name.into(),
            columns: columns
                .iter()
                .map(|(name, kind)| Column {
                    name: (*name).into(),
                    kind: *kind,
                    nullable: true,
                })
                .collect(),
            unique: vec![],
        })
        .unwrap();
}

fn insert(database: &mut SqliteDatabase, table: &str, value: Value) {
    database.insert(table, value.as_object().unwrap()).unwrap();
}

fn fixture() -> SqliteDatabase {
    let mut database = SqliteDatabase::memory().unwrap();
    let fixture: Value = serde_json::from_str(include_str!("fixtures/parity.json")).unwrap();
    table(
        &mut database,
        "users",
        &[
            ("name", ColumnType::Text),
            ("full_name", ColumnType::Text),
            ("salary", ColumnType::Integer),
            ("active", ColumnType::Boolean),
            ("deleted_at", ColumnType::Text),
            ("metadata", ColumnType::Json),
        ],
    );
    for value in fixture["users"].as_array().unwrap() {
        insert(&mut database, "users", value.clone());
    }
    table(
        &mut database,
        "posts",
        &[
            ("user_id", ColumnType::Integer),
            ("title", ColumnType::Text),
            ("views", ColumnType::Integer),
            ("deleted_at", ColumnType::Text),
        ],
    );
    for value in fixture["posts"].as_array().unwrap() {
        insert(&mut database, "posts", value.clone());
    }
    table(
        &mut database,
        "comments",
        &[("post_id", ColumnType::Integer), ("body", ColumnType::Text)],
    );
    for value in [
        json!({"post_id":1,"body":"great"}),
        json!({"post_id":2,"body":"other"}),
        json!({"post_id":3,"body":"great"}),
    ] {
        insert(&mut database, "comments", value);
    }
    table(&mut database, "tags", &[("name", ColumnType::Text)]);
    for value in [json!({"name":"rust"}), json!({"name":"php"})] {
        insert(&mut database, "tags", value);
    }
    table(
        &mut database,
        "tag_user",
        &[
            ("user_id", ColumnType::Integer),
            ("tag_id", ColumnType::Integer),
        ],
    );
    for value in [
        json!({"user_id":1,"tag_id":2}),
        json!({"user_id":2,"tag_id":1}),
        json!({"user_id":2,"tag_id":2}),
    ] {
        insert(&mut database, "tag_user", value);
    }
    database
}

fn schema() -> ModelSchema {
    let posts = ModelSchema::new("posts")
        .soft_deletes("deleted_at")
        .relation(
            "author",
            Relation::one(
                ModelSchema::new("users").soft_deletes("deleted_at"),
                "user_id",
                "id",
            ),
        )
        .relation(
            "comments",
            Relation::many(ModelSchema::new("comments"), "id", "post_id"),
        );
    ModelSchema::new("users")
        .soft_deletes("deleted_at")
        .relation("posts", Relation::many(posts, "id", "user_id"))
        .relation(
            "tags",
            Relation::many(ModelSchema::new("tags"), "id", "id").through(Pivot {
                table: "tag_user".into(),
                parent_key: "user_id".into(),
                related_key: "tag_id".into(),
            }),
        )
}

fn query<'a>(database: &'a SqliteDatabase, request: &str) -> QueryBuilder<'a> {
    QueryBuilder::new(
        database,
        schema(),
        QueryBuilderRequest::from_query(request).unwrap(),
    )
    .default_sort("id")
}
fn ids(rows: Vec<Attributes>) -> Vec<i64> {
    rows.iter().map(|row| row["id"].as_i64().unwrap()).collect()
}

#[test]
fn php_reference_fixtures_match_complete_rows() {
    let database = fixture();
    let fixture: Value = serde_json::from_str(include_str!("fixtures/parity.json")).unwrap();
    for case in fixture["cases"].as_array().unwrap() {
        let rows = query(&database, case["query"].as_str().unwrap())
            .allowed_fields(["id", "name", "posts.id", "posts.user_id", "posts.title"])
            .allowed_filters([
                AllowedFilter::partial("name"),
                AllowedFilter::exact("id"),
                AllowedFilter::exact("active"),
                AllowedFilter::exact("alias").internal_name("name"),
                AllowedFilter::exact("color").internal_name("metadata->color"),
                AllowedFilter::begins_with("prefix").internal_name("name"),
                AllowedFilter::ends_with("suffix").internal_name("name"),
                AllowedFilter::operator("salary", FilterOperator::Dynamic),
                AllowedFilter::partial("posts.title"),
                AllowedFilter::group_or(
                    "q",
                    vec![
                        AllowedFilter::partial("name"),
                        AllowedFilter::partial("full_name"),
                    ],
                )
                .unwrap(),
                AllowedFilter::trashed(),
            ])
            .allowed_sorts(["id", "name", "salary", "metadata->color"])
            .allowed_includes([
                AllowedInclude::from("posts"),
                AllowedInclude::min("postsViewsMin", "posts", "views"),
                AllowedInclude::max("postsViewsMax", "posts", "views"),
                AllowedInclude::sum("postsViewsSum", "posts", "views"),
                AllowedInclude::avg("postsViewsAvg", "posts", "views"),
            ])
            .get()
            .unwrap();
        assert_eq!(
            serde_json::to_value(rows).unwrap(),
            case["expected"],
            "{}",
            case["query"]
        );
    }
}

#[test]
fn filters_match_values_not_sql_or_like_syntax() {
    let database = fixture();
    for (request, filter, expected) in [
        ("filter[name]=ali", AllowedFilter::partial("name"), vec![1]),
        (
            "filter[name]=Alice,Bob",
            AllowedFilter::exact("name"),
            vec![1, 2],
        ),
        ("filter[id]=1", AllowedFilter::exact("id"), vec![1]),
        (
            "filter[name]=Al",
            AllowedFilter::begins_with("name"),
            vec![1],
        ),
        (
            "filter[name]=rol",
            AllowedFilter::ends_with("name"),
            vec![3],
        ),
        ("filter[name]=%25_", AllowedFilter::partial("name"), vec![5]),
        ("filter[name]=%5C", AllowedFilter::partial("name"), vec![5]),
        (
            "filter[name]='%20OR%201=1--",
            AllowedFilter::exact("name"),
            vec![],
        ),
        (
            "filter[alias]=Bob",
            AllowedFilter::exact("alias").internal_name("name"),
            vec![2],
        ),
    ] {
        assert_eq!(
            ids(query(&database, request)
                .allowed_filters([filter])
                .get()
                .unwrap()),
            expected,
            "{request}"
        );
    }
}

#[test]
fn boolean_ignored_default_and_nullable_values_remain_distinct() {
    let database = fixture();
    for (request, filter, expected) in [
        (
            "filter[active]=false",
            AllowedFilter::exact("active").ignore([Value::Null, json!("")]),
            vec![2, 3],
        ),
        (
            "filter[active]=false",
            AllowedFilter::exact("active").ignore([json!("false")]),
            vec![1, 2, 3, 5],
        ),
        (
            "",
            AllowedFilter::exact("active").default(false),
            vec![2, 3],
        ),
        (
            "filter[active]=true",
            AllowedFilter::exact("active").default(false),
            vec![1, 5],
        ),
        (
            "filter[id]=1,2,5",
            AllowedFilter::exact("id").ignore([json!(2), json!([5])]),
            vec![1],
        ),
        (
            "filter[full_name]=",
            AllowedFilter::exact("full_name").nullable(),
            vec![5],
        ),
        (
            "",
            AllowedFilter::exact("full_name").default(Value::Null),
            vec![5],
        ),
        (
            "filter[full_name]=",
            AllowedFilter::exact("full_name"),
            vec![],
        ),
    ] {
        assert_eq!(
            ids(query(&database, request)
                .allowed_filters([filter])
                .get()
                .unwrap()),
            expected,
            "{request}"
        );
    }
}

#[test]
fn operators_cover_boundaries_multivalues_and_nulls() {
    let database = fixture();
    for (value, operator, expected) in [
        ("20", FilterOperator::Equal, vec![3]),
        ("20", FilterOperator::NotEqual, vec![1, 2, 5]),
        ("20", FilterOperator::LessThan, vec![1]),
        ("20", FilterOperator::GreaterThan, vec![2, 5]),
        ("20", FilterOperator::LessThanOrEqual, vec![1, 3]),
        ("20", FilterOperator::GreaterThanOrEqual, vec![2, 3, 5]),
        (">=20,<35", FilterOperator::Dynamic, vec![3]),
        ("<>20", FilterOperator::Dynamic, vec![1, 2, 5]),
    ] {
        assert_eq!(
            ids(query(&database, &format!("filter[salary]={value}"))
                .allowed_filters([AllowedFilter::operator("salary", operator)])
                .get()
                .unwrap()),
            expected
        );
    }
    assert_eq!(
        ids(query(&database, "filter[salary]=<20,>35")
            .allowed_filters([
                AllowedFilter::operator("salary", FilterOperator::Dynamic).or_values()
            ])
            .get()
            .unwrap()),
        vec![1, 5]
    );
    assert_eq!(
        ids(query(&database, "filter[full_name]=<>")
            .allowed_filters([
                AllowedFilter::operator("full_name", FilterOperator::Dynamic).nullable()
            ])
            .get()
            .unwrap()),
        vec![1, 2, 3]
    );
}

#[test]
fn groups_preserve_outer_constraints_and_member_options() {
    let database = fixture();
    let group = AllowedFilter::group_or(
        "q",
        vec![
            AllowedFilter::partial("name"),
            AllowedFilter::partial("full_name"),
        ],
    )
    .unwrap();
    assert_eq!(
        ids(query(&database, "filter[q]=Alice")
            .allowed_filters([group.clone()])
            .get()
            .unwrap()),
        vec![1, 2]
    );
    assert_eq!(
        ids(query(&database, "filter[q]=Alice&filter[active]=false")
            .allowed_filters([group, AllowedFilter::exact("active")])
            .get()
            .unwrap()),
        vec![2]
    );
    let group = AllowedFilter::group_and(
        "q",
        vec![
            AllowedFilter::partial("name"),
            AllowedFilter::partial("full_name"),
        ],
    )
    .unwrap();
    assert_eq!(
        ids(query(&database, "filter[q]=Alice")
            .allowed_filters([group])
            .get()
            .unwrap()),
        Vec::<i64>::new()
    );
    assert!(AllowedFilter::group_or("q", vec![]).is_err());
}

#[test]
fn request_arrays_and_delimiter_overrides_reach_filters() {
    let database = fixture();
    assert_eq!(
        ids(query(
            &database,
            "filter[name][0][x]=ignored&filter[name][1]=Alice"
        )
        .allowed_filters(["name"])
        .get()
        .unwrap()),
        vec![1]
    );
    assert_eq!(
        ids(query(&database, "filter[name][0][x]=ignored")
            .allowed_filters(["name"])
            .get()
            .unwrap()),
        vec![1, 2, 3, 5]
    );
    assert_eq!(
        ids(query(&database, "filter[name]=Alice|Bob")
            .allowed_filters([AllowedFilter::exact("name").delimiter("|")])
            .get()
            .unwrap()),
        vec![1, 2]
    );
    let config = Config {
        filter_value_splitting_enabled: false,
        ..Config::default()
    };
    assert_eq!(
        ids(query(&database, "filter[name]=Alice,Bob")
            .config(config.clone())
            .allowed_filters([AllowedFilter::exact("name")])
            .get()
            .unwrap()),
        Vec::<i64>::new()
    );
    assert_eq!(
        ids(query(&database, "filter[name]=Alice|Bob")
            .config(config)
            .allowed_filters([AllowedFilter::exact("name").delimiter("|")])
            .get()
            .unwrap()),
        vec![1, 2]
    );
}

#[test]
fn relationship_filters_do_not_duplicate_parents_or_leak_deleted_rows() {
    let database = fixture();
    for (request, filter, expected) in [
        (
            "filter[posts.title]=a",
            AllowedFilter::partial("posts.title"),
            vec![1, 2],
        ),
        (
            "filter[posts.comments.body]=great",
            AllowedFilter::exact("posts.comments.body"),
            vec![1, 2],
        ),
        (
            "filter[tags.name]=php",
            AllowedFilter::exact("tags.name"),
            vec![1, 2],
        ),
        (
            "filter[posts.title]=Hidden",
            AllowedFilter::exact("posts.title"),
            vec![],
        ),
        (
            "filter[posts.views]=>=4,<9",
            AllowedFilter::operator("posts.views", FilterOperator::Dynamic),
            vec![2],
        ),
    ] {
        assert_eq!(
            ids(query(&database, request)
                .allowed_filters([filter])
                .get()
                .unwrap()),
            expected
        );
    }
}

#[test]
fn relationship_filters_do_not_shadow_the_subject_alias() {
    let database = fixture();
    for alias in ["users", "rel0", "rel1"] {
        let mut subject = Select::new("users");
        subject.alias = alias.into();
        for (property, value, expected) in [
            ("posts.title", "Alpha", vec![1]),
            ("posts.comments.body", "great", vec![1, 2]),
        ] {
            let rows = QueryBuilder::new(
                &database,
                schema(),
                QueryBuilderRequest::new(json!({"filter": {property: value}})).unwrap(),
            )
            .subject(subject.clone())
            .default_sort("id")
            .allowed_filters([AllowedFilter::exact(property)])
            .get()
            .unwrap();
            assert_eq!(ids(rows), expected, "{alias}: {property}");
        }
    }
}

#[test]
fn belongs_to_and_related_scopes_resolve_explicit_model_arguments() {
    let database = fixture();
    let posts = schema().relations[0].1.model.as_ref().clone();
    let builder = QueryBuilder::new(
        &database,
        posts,
        QueryBuilderRequest::from_query("filter[owner]=2").unwrap(),
    )
    .allowed_filters([AllowedFilter::belongs_to("owner").internal_name("author")]);
    assert_eq!(ids(builder.get().unwrap()), vec![3]);
    let scope = AllowedFilter::scope("posts.author.bound", |query, value, _, context| {
        let model = context.resolve("users", "name", value)?;
        query.where_equal("id", model["id"].clone());
        Ok(())
    });
    assert_eq!(
        ids(query(&database, "filter[posts.author.bound]=Bob")
            .allowed_filters([scope.clone()])
            .get()
            .unwrap()),
        vec![2]
    );
    assert!(matches!(
        query(&database, "filter[posts.author.bound]=Missing")
            .allowed_filters([scope])
            .get(),
        Err(Error::InvalidFilterValue(_))
    ));
    assert_eq!(
        ids(query(&database, "filter[owner]=2")
            .allowed_filters([AllowedFilter::belongs_to("owner").internal_name("posts.author")])
            .get()
            .unwrap()),
        vec![2]
    );
}

#[test]
fn trashed_and_custom_filters_preserve_existing_subjects() {
    let database = fixture();
    assert_eq!(
        ids(query(&database, "filter[deleted]=only")
            .allowed_filters([AllowedFilter::trashed_named("deleted")])
            .get()
            .unwrap()),
        vec![4]
    );
    let mut restricted = Select::new("users");
    restricted.predicates.push(Predicate::Null(
        Expression::column("users.deleted_at"),
        false,
    ));
    assert_eq!(
        ids(query(&database, "filter[trashed]=with")
            .subject(restricted)
            .allowed_filters([AllowedFilter::trashed()])
            .get()
            .unwrap()),
        vec![1, 2, 3, 5]
    );
    for (value, expected) in [
        ("only", vec![4]),
        ("with", vec![1, 2, 3, 4, 5]),
        ("other", vec![1, 2, 3, 5]),
    ] {
        assert_eq!(
            ids(query(&database, &format!("filter[trashed]={value}"))
                .allowed_filters([AllowedFilter::trashed()])
                .get()
                .unwrap()),
            expected
        );
    }
    let mut subject = Select::new("users");
    subject.where_equal("active", false);
    let filter = AllowedFilter::callback("minimum", |query, value, _, _| {
        query.predicates.push(Predicate::Compare(
            Expression::column(query.qualify("salary")),
            Comparison::Greater,
            Expression::value(value.clone()),
        ));
        Ok(())
    });
    let builder = query(&database, "filter[minimum]=20")
        .subject(subject)
        .allowed_filters([filter]);
    assert_eq!(ids(builder.clone().get().unwrap()), vec![2]);
    assert_eq!(builder.get_subject().predicates.len(), 1);
}

#[test]
fn sorting_uses_request_priority_defaults_aliases_and_custom_expressions() {
    let database = fixture();
    assert_eq!(
        ids(query(&database, "sort=active,-salary")
            .allowed_sorts(["active", "salary"])
            .get()
            .unwrap()),
        vec![2, 3, 5, 1]
    );
    assert_eq!(
        ids(query(&database, "sort=-pay")
            .allowed_sorts([AllowedSort::field("pay").internal_name("salary")])
            .get()
            .unwrap()),
        vec![5, 2, 3, 1]
    );
    assert_eq!(
        ids(query(&database, "").default_sort("-salary").get().unwrap()),
        vec![5, 2, 3, 1]
    );
    let sort = AllowedSort::callback("length", |query, descending, _| {
        query.order.push((
            Expression::Length(Box::new(Expression::column(query.qualify("name")))),
            if descending {
                Direction::Descending
            } else {
                Direction::Ascending
            },
        ));
        Ok(())
    });
    assert_eq!(
        ids(query(&database, "sort=-length,id")
            .allowed_sorts([sort, AllowedSort::field("id")])
            .get()
            .unwrap()),
        vec![5, 1, 3, 2]
    );
}

#[test]
fn includes_load_nested_and_pivot_relationships_with_sparse_fields() {
    let database = fixture();
    let rows = query(&database, "include=posts.comments,tags&fields[users]=name&fields[posts]=title&fields[posts.comments]=body&fields[tags]=name")
        .allowed_includes(["posts.comments", "tags"])
        .allowed_fields(["name", "posts.title", "posts.comments.body", "tags.name"]).get().unwrap();
    assert_eq!(rows[0], json!({"name":"Alice","posts":[{"title":"Alpha","comments":[{"body":"great"}]},{"title":"Beta","comments":[{"body":"other"}]}],"tags":[{"name":"php","pivot":{"user_id":1,"tag_id":2}}]}).as_object().unwrap().clone());
    assert_eq!(rows[2]["posts"], json!([]));
    assert_eq!(
        rows[1]["tags"],
        json!([{"name":"rust","pivot":{"user_id":2,"tag_id":1}},{"name":"php","pivot":{"user_id":2,"tag_id":2}}])
    );
}

#[test]
fn aggregate_includes_return_database_aggregates_and_boolean_existence() {
    let database = fixture();
    let rows = query(
        &database,
        "include=postsCount,postsExists,low,high,total,average",
    )
    .allowed_includes([
        AllowedInclude::count("postsCount"),
        AllowedInclude::exists("postsExists"),
        AllowedInclude::min("low", "posts", "views"),
        AllowedInclude::max("high", "posts", "views"),
        AllowedInclude::sum("total", "posts", "views"),
        AllowedInclude::avg("average", "posts", "views"),
    ])
    .get()
    .unwrap();
    assert_eq!(rows[0]["posts_count"], 2);
    assert_eq!(rows[0]["posts_exists"], true);
    assert_eq!(rows[0]["posts_min_views"], 3);
    assert_eq!(rows[0]["posts_max_views"], 9);
    assert_eq!(rows[0]["posts_sum_views"], 12);
    assert_eq!(rows[0]["posts_avg_views"], 6.0);
    assert_eq!(rows[2]["posts_count"], 0);
    assert_eq!(rows[2]["posts_exists"], false);
    assert_eq!(rows[2]["posts_sum_views"], Value::Null);
    assert_eq!(rows[0]["metadata"], json!({"color":"red"}));
    assert_eq!(rows[0]["active"], true);
}

#[test]
fn constrained_aliases_and_count_only_allowlists_are_respected() {
    let database = fixture();
    let rows = query(&database, "include=articles,visibleCount,visibleExists")
        .allowed_includes([
            AllowedInclude::callback("articles", |query| {
                query.where_equal("title", "Beta");
                Ok(())
            })
            .internal_name("posts"),
            AllowedInclude::count("visibleCount")
                .internal_name("posts")
                .constrained(|query| {
                    query.where_equal("title", "Gamma");
                    Ok(())
                }),
            AllowedInclude::exists("visibleExists")
                .internal_name("posts")
                .constrained(|query| {
                    query.where_equal("title", "Gamma");
                    Ok(())
                }),
        ])
        .get()
        .unwrap();
    assert_eq!(rows[0]["posts"].as_array().unwrap().len(), 1);
    assert_eq!(rows[0]["posts"][0]["title"], "Beta");
    assert_eq!(rows[0]["posts_count"], 0);
    assert_eq!(rows[1]["posts_count"], 1);
    assert_eq!(rows[1]["posts_exists"], true);
    assert_eq!(
        ids(query(&database, "include=visible")
            .allowed_includes([AllowedInclude::custom(
                "visible",
                |query: &mut Select, property: &str| {
                    query.where_equal(property, true);
                    Ok(())
                }
            )
            .internal_name("active")])
            .get()
            .unwrap()),
        vec![1, 5]
    );
    assert!(matches!(
        query(&database, "include=posts")
            .allowed_includes([AllowedInclude::count("postsCount")])
            .get(),
        Err(Error::NotAllowed {
            kind: "includes",
            ..
        })
    ));
    assert_eq!(
        query(&database, "include=postsCount")
            .allowed_includes(["posts"])
            .first()
            .unwrap()
            .unwrap()["posts_count"],
        2
    );
}

#[test]
fn pagination_cloning_and_first_preserve_filtered_results() {
    let database = fixture();
    let builder = query(&database, "filter[active]=false&sort=-salary")
        .allowed_filters([AllowedFilter::exact("active")])
        .allowed_sorts(["salary"]);
    let page = builder.paginate(1, 2).unwrap();
    assert_eq!(ids(page.data), vec![3]);
    assert_eq!(page.total, 2);
    assert_eq!(page.last_page, 2);
    assert_eq!(page.query["filter"]["active"], "false");
    assert_eq!(builder.first().unwrap().unwrap()["id"], 2);
    assert_eq!(builder.clone().where_equal("id", 3).count().unwrap(), 1);
    assert_eq!(builder.count().unwrap(), 2);
    assert!(builder.paginate(0, 1).is_err());
    assert!(builder.paginate(2, u32::MAX).is_err());
}

#[test]
fn unknown_parameters_fail_closed_and_disabled_errors_do_not_grant_access() {
    let database = fixture();
    for request in [
        "filter[secret]=1",
        "sort=-secret",
        "include=secret",
        "fields=secret",
    ] {
        assert!(
            matches!(
                query(&database, request).get(),
                Err(Error::NotAllowed { .. })
            ),
            "{request}"
        );
    }
    let config = Config {
        disable_invalid_filter_query_exception: true,
        disable_invalid_sort_query_exception: true,
        disable_invalid_include_query_exception: true,
        ..Config::default()
    };
    assert_eq!(
        ids(
            query(&database, "filter[secret]=x&sort=secret&include=secret")
                .config(config)
                .get()
                .unwrap()
        ),
        vec![1, 2, 3, 5]
    );
    assert!(
        query(&database, "fields[users]=name%22%3Bdrop%20table%20users--")
            .allowed_fields(["name"])
            .get()
            .is_err()
    );
    assert_eq!(query(&database, "").count().unwrap(), 4);
}

#[test]
fn overlapping_includes_merge_children_and_apply_limits_per_parent() {
    let database = fixture();
    let rows = query(&database, "include=posts.comments,posts.author,posts")
        .allowed_includes(["posts.comments", "posts.author"])
        .get()
        .unwrap();
    assert_eq!(rows[0]["posts"][0]["comments"][0]["body"], "great");
    assert_eq!(rows[0]["posts"][0]["author"]["name"], "Alice");
    let rows = query(&database, "include=posts,posts.comments")
        .allowed_includes([
            AllowedInclude::callback("posts", |query| {
                query.order.push((
                    Expression::column(query.qualify("views")),
                    Direction::Descending,
                ));
                query.limit = Some(1);
                Ok(())
            }),
            AllowedInclude::relationship("posts.comments"),
        ])
        .get()
        .unwrap();
    assert_eq!(rows[0]["posts"].as_array().unwrap().len(), 1);
    assert_eq!(rows[0]["posts"][0]["title"], "Beta");
    assert_eq!(rows[0]["posts"][0]["comments"][0]["body"], "other");
    assert_eq!(rows[1]["posts"].as_array().unwrap().len(), 1);
}

#[test]
fn reverse_polymorphic_relations_keep_types_separate_and_hide_matching_keys() {
    let mut database = fixture();
    table(
        &mut database,
        "attachments",
        &[
            ("parent_type", ColumnType::Text),
            ("parent_id", ColumnType::Integer),
            ("name", ColumnType::Text),
        ],
    );
    for value in [
        json!({"parent_type":"user","parent_id":1,"name":"a"}),
        json!({"parent_type":"post","parent_id":1,"name":"b"}),
        json!({"parent_type":"user","parent_id":999,"name":"c"}),
        json!({"parent_type":"other","parent_id":1,"name":"d"}),
    ] {
        insert(&mut database, "attachments", value);
    }
    let model = ModelSchema::new("attachments").relation(
        "parent",
        Relation::morph_to(
            "parent_type",
            "parent_id",
            vec![
                ("user".into(), ModelSchema::new("users")),
                ("post".into(), ModelSchema::new("posts")),
            ],
        )
        .unwrap(),
    );
    let rows = QueryBuilder::new(
        &database,
        model.clone(),
        QueryBuilderRequest::from_query("include=parent&fields=name").unwrap(),
    )
    .allowed_includes(["parent"])
    .allowed_fields(["name"])
    .get()
    .unwrap();
    assert_eq!(rows[0]["parent"]["name"], "Alice");
    assert_eq!(rows[1]["parent"]["title"], "Alpha");
    assert_eq!(rows[2]["parent"], Value::Null);
    assert_eq!(rows[3]["parent"], Value::Null);
    assert!(!rows[0].contains_key("parent_id"));
    assert!(!rows[0].contains_key("parent_type"));
    let rows = QueryBuilder::new(
        &database,
        model,
        QueryBuilderRequest::from_query("filter[parent.id]=1").unwrap(),
    )
    .allowed_filters([AllowedFilter::exact("parent.id")])
    .get()
    .unwrap();
    assert_eq!(ids(rows), vec![1, 2]);
}

#[test]
fn morph_many_and_has_many_through_use_declared_relationship_constraints() {
    let mut database = fixture();
    table(
        &mut database,
        "attachments",
        &[
            ("parent_type", ColumnType::Text),
            ("parent_id", ColumnType::Integer),
            ("name", ColumnType::Text),
        ],
    );
    for value in [
        json!({"parent_type":"user","parent_id":1,"name":"a"}),
        json!({"parent_type":"post","parent_id":1,"name":"b"}),
    ] {
        insert(&mut database, "attachments", value);
    }
    let model = schema()
        .relation(
            "attachments",
            Relation::many(ModelSchema::new("attachments"), "id", "parent_id")
                .constrained(Predicate::equal("parent_type", "user")),
        )
        .relation(
            "comments",
            Relation::many(ModelSchema::new("comments"), "id", "post_id")
                .through(Pivot {
                    table: "posts".into(),
                    parent_key: "user_id".into(),
                    related_key: "id".into(),
                })
                .without_pivot(),
        );
    let rows = QueryBuilder::new(
        &database,
        model,
        QueryBuilderRequest::from_query("include=attachments,comments").unwrap(),
    )
    .allowed_includes(["attachments", "comments"])
    .get()
    .unwrap();
    assert_eq!(rows[0]["attachments"].as_array().unwrap().len(), 1);
    assert_eq!(rows[0]["attachments"][0]["name"], "a");
    assert_eq!(rows[0]["comments"].as_array().unwrap().len(), 2);
    assert!(
        !rows[0]["comments"][0]
            .as_object()
            .unwrap()
            .contains_key("pivot")
    );
}

#[test]
fn field_name_and_relation_table_strategies_select_database_columns() {
    let database = fixture();
    let config = Config {
        convert_field_names_to_snake_case: true,
        convert_relation_names_to_snake_case_plural: false,
        convert_relation_table_name_strategy: Some(TableNameStrategy::None),
        ..Config::default()
    };
    let model = schema().relation("articles", schema().relations[0].1.clone());
    let rows = QueryBuilder::new(
        &database,
        model,
        QueryBuilderRequest::from_query(
            "fields[users]=fullName&fields[posts]=title&include=articles",
        )
        .unwrap(),
    )
    .config(config)
    .allowed_fields(["fullName", "posts.title"])
    .allowed_includes(["articles"])
    .get()
    .unwrap();
    assert_eq!(rows[0]["full_name"], "A Smith");
    assert_eq!(rows[0]["articles"][0], json!({"title":"Alpha"}));
}

#[test]
fn joined_subjects_can_disable_relation_filtering_and_count_distinct_results() {
    let database = fixture();
    let mut subject = Select::new("users");
    subject.joins.push(Join {
        table: "posts".into(),
        alias: "posts".into(),
        on: Predicate::Compare(
            Expression::column("posts.user_id"),
            Comparison::Equal,
            Expression::column("users.id"),
        ),
    });
    subject.distinct = true;
    let builder = query(&database, "filter[posts.title]=a")
        .subject(subject)
        .allowed_filters([AllowedFilter::partial("posts.title").without_relation_constraint()]);
    assert_eq!(ids(builder.get().unwrap()), vec![1, 2]);
    assert_eq!(builder.paginate(1, 2).unwrap().total, 2);
}

proptest::proptest! {
    #[test]
    fn dynamic_operator_ranges_match_numeric_interval_intersection(low in -100_i64..100, width in 0_i64..50) {
        let database = fixture();
        let upper = low + width;
        let request = format!("filter[salary]=>={low},<{upper}");
        let actual = ids(query(&database, &request).allowed_filters([AllowedFilter::operator("salary", FilterOperator::Dynamic)]).get().unwrap());
        let expected: Vec<_> = [(1,12),(2,35),(3,20),(5,50)].into_iter().filter(|(_, salary)| *salary >= low && *salary < upper).map(|(id,_)| id).collect();
        proptest::prop_assert_eq!(actual, expected);
    }
}
