#![doc = include_str!("../README.md")]

mod builder;
mod config;
mod filter;
mod include;
mod request;
mod sort;

pub use builder::QueryBuilder;
pub use config::{Config, Parameters};
pub use filter::{AllowedFilter, FilterOperator};
pub use include::AllowedInclude;
pub use laravel::db::{Builder, col};
pub use request::QueryBuilderRequest;
pub use serde_json::{Value, json};
pub use sort::AllowedSort;

pub type Result<T> = std::result::Result<T, Error>;

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("invalid {kind}: {unknown:?}; allowed: {allowed:?}")]
    NotAllowed {
        kind: &'static str,
        unknown: Vec<String>,
        allowed: Vec<String>,
    },
    #[error("invalid filter value: {0}")]
    InvalidFilterValue(String),
    #[error("invalid query: {0}")]
    InvalidQuery(String),
    #[error("{0}")]
    Framework(laravel::Error),
    #[error(transparent)]
    Json(#[from] serde_json::Error),
}

impl From<laravel::Error> for Error {
    fn from(error: laravel::Error) -> Self {
        Self::Framework(error)
    }
}

#[cfg(doctest)]
mod guide {
    #[doc = include_str!("../docs/introduction.md")]
    mod introduction {}
    #[doc = include_str!("../docs/installation-setup.md")]
    mod installation {}
    #[doc = include_str!("../docs/features/filtering.md")]
    mod filtering {}
    #[doc = include_str!("../docs/features/sorting.md")]
    mod sorting {}
    #[doc = include_str!("../docs/features/including-relationships.md")]
    mod includes {}
    #[doc = include_str!("../docs/features/selecting-fields.md")]
    mod fields {}
    #[doc = include_str!("../docs/advanced-usage/extending-query-builder.md")]
    mod extending {}
    #[doc = include_str!("../docs/advanced-usage/pagination.md")]
    mod pagination {}
    #[doc = include_str!("../docs/advanced-usage/multi-value-delimiter.md")]
    mod delimiters {}
}
