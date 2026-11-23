#![doc = include_str!("../README.md")]

mod builder;
mod filter;
mod include;
mod request;
mod sort;

pub use builder::{Page, QueryBuilder};
pub use filter::{AllowedFilter, Filter, FilterContext, FilterOperator};
pub use include::{AllowedInclude, Include};
pub use request::{Config, Parameters, QueryBuilderRequest, TableNameStrategy};
pub use serde_json::{Value, json};
pub use sort::{AllowedSort, Sort};
pub use spatie_laravel_contracts::database::Attributes;
pub use spatie_laravel_contracts::relational::*;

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
    #[error(transparent)]
    Framework(#[from] spatie_laravel_contracts::Error),
    #[error(transparent)]
    Json(#[from] serde_json::Error),
}

/// Register package configuration without binding a global request or database.
pub struct QueryBuilderServiceProvider;

impl spatie_laravel_contracts::ServiceProvider for QueryBuilderServiceProvider {
    fn register(
        &self,
        runtime: &mut dyn spatie_laravel_contracts::Runtime,
    ) -> spatie_laravel_contracts::Result<()> {
        runtime
            .config_mut()
            .defaults("query-builder", serde_json::to_value(Config::default())?)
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
