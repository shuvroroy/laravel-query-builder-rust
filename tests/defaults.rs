//! Trusted sort defaults and optional filter defaults.

mod common;

use common::*;
use spatie_query_builder::*;

// SortTest.php: custom defaults, descending direction, multiple defaults, request precedence.
#[laravel::test(app = common::app)]
async fn trusted_default_sorts_do_not_expand_the_request_allowlist() {
    let builder = |request| {
        query(request)
            .default_sort_with(
                AllowedSort::callback("rank", |query, descending| {
                    Ok(query.order_by(if descending {
                        User::active.desc()
                    } else {
                        User::active.asc()
                    }))
                })
                .descending(),
            )
            .default_sort("-points")
            .allowed_sorts([AllowedSort::field("points").internal_name("score")])
    };
    assert_eq!(ids(&builder("").get().await.unwrap()), [3, 1, 5, 4, 2]);
    assert_eq!(
        ids(&builder("sort=points").get().await.unwrap()),
        [4, 5, 1, 2, 3]
    );
    assert!(matches!(
        builder("sort=rank").get().await,
        Err(Error::NotAllowed { kind: "sorts", .. })
    ));

    let users = query("")
        .default_sort_with(AllowedSort::field("-score"))
        .get()
        .await
        .unwrap();
    assert_eq!(ids(&users), [3, 2, 1, 5, 4]);
}

#[laravel::test(app = common::app)]
async fn unset_defaults_do_not_filter_but_explicit_values_still_do() {
    let filter = || AllowedFilter::exact("name").default("John").unset_default();
    assert_eq!(
        query("").allowed_filters([filter()]).count().await.unwrap(),
        5
    );
    let users = query("filter[name]=Jane")
        .allowed_filters([filter()])
        .get()
        .await
        .unwrap();
    assert_eq!(ids(&users), [2]);
}
