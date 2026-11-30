mod common;

use common::*;
use spatie_query_builder::*;

// Cases adapted from FilterTest.php at spatie/laravel-query-builder@3070dfc.
#[laravel::test(app = common::app)]
async fn callbacks_preserve_list_shape_and_remove_ignored_values_recursively() {
    for (input, expected) in [
        (json!(["skip", "Jane"]), json!(["Jane"])),
        (json!([["skip", "Jane"], ["skip"]]), json!([["Jane"]])),
        (
            json!({"start": "2016-01-01", "end": "skip"}),
            json!({"start": "2016-01-01"}),
        ),
        (
            json!({"keep": {"inactive": false, "active": true, "skip": "skip"}}),
            json!({"keep": {"inactive": false, "active": true}}),
        ),
    ] {
        QueryBuilder::new(
            User::query(),
            QueryBuilderRequest::new(json!({"filter": {"conditions": input}})).unwrap(),
        )
        .allowed_filters([AllowedFilter::callback("conditions", move |query, value| {
            assert_eq!(value, &expected);
            Ok(query.filter(User::id.eq(2)))
        })
        .ignore([json!("skip")])])
        .get()
        .await
        .map(|users| assert_eq!(ids(&users), [2]))
        .unwrap();
    }
}

#[laravel::test(app = common::app)]
async fn repeated_ignore_accumulates_and_boolean_strings_match_only_their_boolean() {
    let users = query("filter[active]=false")
        .allowed_filters([AllowedFilter::exact("active")
            .ignore([json!(null), json!("")])
            .ignore([json!("true")])])
        .get()
        .await
        .unwrap();
    assert_eq!(ids(&users), [2]);

    let count = query("filter[active]=false")
        .allowed_filters([AllowedFilter::callback("active", |_, _| {
            panic!("ignored value reached callback")
        })
        .ignore([json!("false")])
        .nullable()])
        .count()
        .await
        .unwrap();
    assert_eq!(count, 5);

    let count = query("filter[name]=John")
        .allowed_filters([AllowedFilter::callback("name", |_, _| {
            panic!("ignored value reached callback")
        })
        .ignore([json!("John")])
        .ignore([json!(["Jane", "other"])])])
        .count()
        .await
        .unwrap();
    assert_eq!(count, 5);
}

#[laravel::test(app = common::app)]
async fn text_lists_skip_empty_and_malformed_members_without_losing_valid_siblings() {
    for input in [json!(["", "Jane"]), json!([{}, ["John"], "Jane"])] {
        let users = QueryBuilder::new(
            User::query(),
            QueryBuilderRequest::new(json!({"filter": {"name": input}})).unwrap(),
        )
        .allowed_filters([AllowedFilter::partial("name", User::name)])
        .get()
        .await
        .unwrap();
        assert_eq!(ids(&users), [2]);
    }
}

#[laravel::test(app = common::app)]
async fn grouped_search_preserves_and_or_boundaries_and_application_constraints() {
    // FiltersGroupTest.php: broadcast one value, OR within each group, AND between groups.
    laravel::model::create!(User {
        name: "John",
        score: 100,
        active: false,
        nickname: Some("Ali"),
    })
    .await
    .unwrap();
    let users = QueryBuilder::new(
        User::query().filter(User::active.eq(true)),
        QueryBuilderRequest::from_query("filter[q]=John&filter[other]=Ali").unwrap(),
    )
    .allowed_filters([
        AllowedFilter::callback("q", |query, value| {
            let text = value.as_str().unwrap();
            Ok(query.filter(User::name.contains(text) | User::nickname.contains(text)))
        }),
        AllowedFilter::callback("other", |query, value| {
            let text = value.as_str().unwrap();
            Ok(query.filter(User::name.contains(text) | User::nickname.contains(text)))
        }),
    ])
    .get()
    .await
    .unwrap();
    assert_eq!(ids(&users), [3]);

    let users = query("filter[q]=John")
        .allowed_filters([AllowedFilter::callback("q", |query, value| {
            let text = value.as_str().unwrap();
            Ok(query.filter(User::name.contains(text) & User::nickname.contains(text)))
        })])
        .get()
        .await
        .unwrap();
    assert!(users.is_empty());
}
