mod common;
use common::*;
use laravel::model::Relation;
use spatie_query_builder::*;

#[tokio::test]
async fn native_relationship_filters_correlate_without_duplicate_parents() {
    app()
        .scope(async || {
            let users = query("filter[posts.title]=Rust")
                .allowed_filters([AllowedFilter::callback("posts.title", |query, value| {
                    let title = value
                        .as_str()
                        .ok_or_else(|| Error::InvalidFilterValue(value.to_string()))?;
                    Ok(query.has_where(User::posts, Post::title.eq(title)))
                })])
                .get()
                .await
                .unwrap();
            assert_eq!(ids(&users), [1, 2]);
            let posts = QueryBuilder::new(
                Post::query(),
                QueryBuilderRequest::from_query("filter[author]=Jane&include=author").unwrap(),
            )
            .allowed_filters([AllowedFilter::callback("author", |query, value| {
                Ok(query.has_where(Post::user, User::name.eq(value.as_str().unwrap())))
            })])
            .allowed_includes([AllowedInclude::callback("author", |query| {
                Ok(query.with(Post::user))
            })])
            .get()
            .await
            .unwrap();
            assert_eq!(posts.len(), 1);
            assert_eq!(posts[0].user.name, "Jane");
        })
        .await;
}

#[tokio::test]
async fn native_eager_loads_nested_relations_and_limits_each_parent() {
    app()
        .scope(async || {
            let users = query("include=posts.comments")
                .allowed_sorts(["id"])
                .default_sort("id")
                .allowed_includes([AllowedInclude::callback("posts.comments", |query| {
                    Ok(query.with(
                        User::posts
                            .query(|posts| posts.order_by(Post::views.desc()).limit(1))
                            .with(Post::comments),
                    ))
                })])
                .get()
                .await
                .unwrap();
            assert_eq!(
                users
                    .iter()
                    .map(|user| user.posts.len())
                    .collect::<Vec<_>>(),
                [1, 1, 1, 0, 0]
            );
            assert_eq!(users[0].posts[0].title, "PHP");
            let users = query("include=posts.comments")
                .allowed_includes([AllowedInclude::callback("posts.comments", |query| {
                    Ok(query.with(User::posts.with(Post::comments)))
                })])
                .get()
                .await
                .unwrap();
            assert_eq!(users[0].posts[0].comments[0].body, "Great");
        })
        .await;
}

#[tokio::test]
async fn native_relation_aggregates_remain_in_laravel_relation_fields() {
    app()
        .scope(async || {
            let users = query("include=postStats&sort=-posts")
                .allowed_sorts([AllowedSort::callback("posts", |query, descending| {
                    Ok(query.order_by(if descending {
                        User::posts.count().desc()
                    } else {
                        User::posts.count().asc()
                    }))
                })])
                .allowed_includes([AllowedInclude::callback("postStats", |query| {
                    Ok(query
                        .with_count(User::posts)
                        .with_exists(User::posts)
                        .with_sum(User::posts, Post::views)
                        .with_min(User::posts, Post::views)
                        .with_max(User::posts, Post::views)
                        .with_avg(User::posts, Post::views))
                })])
                .get()
                .await
                .unwrap();
            assert_eq!(users[0].id, 1);
            assert_eq!(users[0].posts.count(), 2);
            assert!(users[0].posts.exists());
            assert_eq!(users[0].posts.sum(Post::views), 40);
            assert_eq!(users[0].posts.min(Post::views), Some(10));
            assert_eq!(users[0].posts.max(Post::views), Some(30));
            assert_eq!(users[0].posts.avg(Post::views), Some(20.0));
            assert!(users[0].posts.try_loaded().is_none());
            let empty = users.iter().find(|user| user.id == 4).unwrap();
            assert_eq!(empty.posts.count(), 0);
            assert!(!empty.posts.exists());
            assert_eq!(empty.posts.sum(Post::views), 0);
            assert_eq!(empty.posts.min(Post::views), None);
            assert_eq!(empty.posts.max(Post::views), None);
            assert_eq!(empty.posts.avg(Post::views), None);
        })
        .await;
}
