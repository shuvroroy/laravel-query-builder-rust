//! Native application configuration and caller-owned models.

mod common;

use common::*;
use laravel::{Application, config::database::ConnectionConfig, db, model::model};
use spatie_query_builder::*;

fn configured_app() -> Application {
    Application::configure()
        .for_testing("./")
        .with_env("DB_CONNECTION", "sqlite")
        .with_env("DATABASE_URL", "sqlite::memory:")
        .with_env("QUERY_BUILDER_DELIMITER", "|")
        .with_env("QUERY_BUILDER_FILTER_PARAMETER", "where")
        .with_env("QUERY_BUILDER_SORT_PARAMETER", "order")
        .with_env("QUERY_BUILDER_CONVERT_FIELD_NAMES_TO_SNAKE_CASE", "true")
        .with_providers(|providers| {
            providers.add(service_provider());
        })
        .with_config(|config, _| {
            config
                .database
                .add_connection("reporting", ConnectionConfig::new("sqlite::memory:"));
        })
        .with_migrations(migrations())
        .refresh_database()
        .create()
}

#[laravel::test(app = configured_app)]
async fn native_typed_configuration_reads_environment_and_can_be_overridden() {
    laravel::model::create!(User {
        name: "Jane",
        score: 70,
        active: false,
        nickname: None::<String>,
    })
    .await
    .unwrap();
    let config = laravel::config().section::<Config>().clone();
    let users = QueryBuilder::new(
        User::query(),
        QueryBuilderRequest::from_query("where[name]=John|Jane&order=-score").unwrap(),
    )
    .config(config.clone())
    .allowed_filters([AllowedFilter::exact("name")])
    .allowed_sorts(["score"])
    .get()
    .await
    .unwrap();
    assert_eq!(ids(&users), [1]);

    let count = QueryBuilder::new(
        User::query(),
        QueryBuilderRequest::from_query("where[name]=John|Jane").unwrap(),
    )
    .config(Config {
        filter_value_splitting_enabled: false,
        ..config.clone()
    })
    .allowed_filters([AllowedFilter::exact("name")])
    .count()
    .await
    .unwrap();
    assert_eq!(count, 0);

    let count = QueryBuilder::new(
        User::query(),
        QueryBuilderRequest::from_query("where[name]=John|Jane").unwrap(),
    )
    .config(Config {
        filter_value_splitting_enabled: false,
        ..config
    })
    .allowed_filters([AllowedFilter::exact("name").delimiter("|")])
    .count()
    .await
    .unwrap();
    assert_eq!(count, 1);
}

#[laravel::test]
#[should_panic(expected = "QUERY_BUILDER_FILTER_VALUE_SPLITTING_ENABLED")]
fn invalid_environment_configuration_fails_native_startup() {
    Application::configure()
        .replace_env(laravel::config::Env::from_iter([(
            "QUERY_BUILDER_FILTER_VALUE_SPLITTING_ENABLED",
            "not-a-boolean",
        )]))
        .with_providers(|providers| {
            providers.add(service_provider());
        })
        .create();
}

#[laravel::test]
fn application_configuration_overrides_provider_defaults() {
    let app = Application::configure()
        .replace_env(laravel::config::Env::from_iter([(
            "QUERY_BUILDER_DELIMITER",
            "|",
        )]))
        .with_providers(|providers| {
            providers.add(service_provider());
        })
        .with_config(|config, _| {
            let settings = config.section_mut::<Config>();
            assert_eq!(settings.delimiter, "|");
            settings.delimiter = ";".into();
        })
        .create();

    assert_eq!(app.config().section::<Config>().delimiter, ";");
}

#[laravel::test(app = common::app)]
async fn converted_fields_are_allowlisted_before_native_projection() {
    let builder = |field| {
        QueryBuilder::new(
            db::table("posts"),
            QueryBuilderRequest::new(json!({"fields": {"posts": field}, "sort": "id"})).unwrap(),
        )
        .config(Config {
            convert_field_names_to_snake_case: true,
            ..Config::default()
        })
        .allowed_fields(["posts.user_id"])
        .allowed_sorts(["id"])
    };
    let rows: Vec<(i64,)> = builder("userId").build().unwrap().get().await.unwrap();
    assert_eq!(rows, [(1,), (1,), (2,), (3,)]);
    assert!(matches!(
        builder("secretName").build(),
        Err(Error::NotAllowed { kind: "fields", .. })
    ));
}

#[model(table = "accounts", connection = "reporting")]
struct CustomAccount {
    pub id: i64,
    pub label: String,
}

#[laravel::test(app = configured_app)]
async fn application_model_table_connection_and_type_are_preserved() {
    db::connection("reporting")
        .unwrap()
        .schema()
        .create("accounts", |table| {
            table.id();
            table.string("label");
        })
        .await
        .unwrap();
    laravel::model::create!(CustomAccount { label: "custom" })
        .await
        .unwrap();

    let accounts: Vec<CustomAccount> = QueryBuilder::new(
        CustomAccount::query(),
        QueryBuilderRequest::from_query("filter[label]=custom").unwrap(),
    )
    .allowed_filters([AllowedFilter::exact("label")])
    .get()
    .await
    .unwrap();
    assert_eq!(accounts.len(), 1);
    assert_eq!(accounts[0].label, "custom");
    assert_eq!(accounts[0].id, 1);
    assert_eq!(query("").count().await.unwrap(), 0);
}
