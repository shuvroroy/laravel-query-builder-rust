use crate::{
    AllowedFilter, AllowedInclude, AllowedSort, Builder, Config, Error, QueryBuilderRequest,
    Result, sort::DefaultSort,
};
use laravel::{model::Model, pagination::Paginator};
use std::collections::BTreeSet;

type Projection<M> = fn(Builder<M>, Vec<String>) -> Builder<M>;

/// Applies request allowlists to a native Laravel query, retaining its connection and clauses.
pub struct QueryBuilder<M = ()> {
    subject: Builder<M>,
    request: QueryBuilderRequest,
    config: Config,
    filters: Vec<AllowedFilter<M>>,
    sorts: Vec<AllowedSort<M>>,
    default_sorts: Vec<DefaultSort<M>>,
    includes: Vec<AllowedInclude<M>>,
    fields: Vec<String>,
    projection: Option<Projection<M>>,
}

impl<M> Clone for QueryBuilder<M> {
    fn clone(&self) -> Self {
        Self {
            subject: self.subject.clone(),
            request: self.request.clone(),
            config: self.config.clone(),
            filters: self.filters.clone(),
            sorts: self.sorts.clone(),
            default_sorts: self.default_sorts.clone(),
            includes: self.includes.clone(),
            fields: self.fields.clone(),
            projection: self.projection,
        }
    }
}

impl<M: 'static> QueryBuilder<M> {
    pub fn new(subject: Builder<M>, request: QueryBuilderRequest) -> Self {
        Self {
            subject,
            request,
            config: Config::default(),
            filters: vec![],
            sorts: vec![],
            default_sorts: vec![],
            includes: vec![],
            fields: vec![],
            projection: None,
        }
    }

    pub fn config(mut self, config: Config) -> Self {
        self.config = config;
        self
    }

    pub fn allowed_filters(
        mut self,
        filters: impl IntoIterator<Item = impl Into<AllowedFilter<M>>>,
    ) -> Self {
        self.filters = filters.into_iter().map(Into::into).collect();
        self
    }

    pub fn allowed_sorts(
        mut self,
        sorts: impl IntoIterator<Item = impl Into<AllowedSort<M>>>,
    ) -> Self {
        self.sorts = sorts.into_iter().map(Into::into).collect();
        self
    }

    /// Defaults use the same allowlisted names (and callbacks) as requested sorts.
    pub fn default_sort(mut self, sort: impl Into<String>) -> Self {
        self.default_sorts.push(DefaultSort::Allowed(sort.into()));
        self
    }

    /// Install an application-owned default without exposing it to request sorting.
    pub fn default_sort_with(mut self, sort: AllowedSort<M>) -> Self {
        self.default_sorts.push(DefaultSort::Custom(sort));
        self
    }

    pub fn allowed_includes(
        mut self,
        includes: impl IntoIterator<Item = AllowedInclude<M>>,
    ) -> Self {
        self.includes = includes.into_iter().collect();
        self
    }

    /// Validate all request names before invoking any application callbacks.
    pub fn build(&self) -> Result<Builder<M>> {
        let filters = self.request.filters(&self.config);
        let requested_sorts = self.request.sorts(&self.config);
        let sorts: Vec<_> = if requested_sorts.is_empty() {
            self.default_sorts
                .iter()
                .filter_map(|sort| match sort {
                    DefaultSort::Allowed(name) => Some(name.as_str()),
                    DefaultSort::Custom(_) => None,
                })
                .collect()
        } else {
            requested_sorts.iter().map(String::as_str).collect()
        };
        let includes = self.request.includes(&self.config);
        let fields = self.request.fields(&self.config);
        validate(
            "filters",
            filters.keys().map(String::as_str),
            self.filters.iter().map(|f| f.name.as_str()),
            self.config.disable_invalid_filter_query_exception,
        )?;
        validate(
            "sorts",
            sorts.iter().map(|s| s.trim_start_matches('-')),
            self.sorts.iter().map(|s| s.name.as_str()),
            self.config.disable_invalid_sort_query_exception,
        )?;
        validate(
            "includes",
            includes.iter().map(String::as_str),
            self.includes.iter().map(|i| i.name.as_str()),
            self.config.disable_invalid_include_query_exception,
        )?;
        let fields: Vec<String> = fields
            .into_iter()
            .flat_map(|(table, fields)| {
                fields.into_iter().map(move |field| {
                    if table == "_" {
                        field
                    } else {
                        format!("{table}.{field}")
                    }
                })
            })
            .collect();
        validate(
            "fields",
            fields.iter().map(String::as_str),
            self.fields.iter().map(String::as_str),
            false,
        )?;
        if !fields.is_empty() && self.projection.is_none() {
            return Err(Error::InvalidQuery(
                "sparse fields require a db::table query, not a model query".into(),
            ));
        }

        let mut query = self.subject.clone();
        for filter in &self.filters {
            if let Some(value) = filters.get(&filter.name).or(filter.default.as_ref()) {
                query = filter.apply(query, value, &self.config)?;
            }
        }
        let sorts: Vec<_> = if requested_sorts.is_empty() {
            self.default_sorts
                .iter()
                .filter_map(|sort| match sort {
                    DefaultSort::Allowed(name) => self
                        .sorts
                        .iter()
                        .find(|sort| sort.name == name.trim_start_matches('-'))
                        .map(|sort| (sort, name.starts_with('-'))),
                    DefaultSort::Custom(sort) => Some((sort, sort.descending)),
                })
                .collect()
        } else {
            sorts
                .iter()
                .filter_map(|name| {
                    self.sorts
                        .iter()
                        .find(|sort| sort.name == name.trim_start_matches('-'))
                        .map(|sort| (sort, name.starts_with('-')))
                })
                .collect()
        };
        if !sorts.is_empty() {
            query = query.unordered();
        }
        for (sort, descending) in sorts {
            query = sort.apply(query, descending)?;
        }
        for name in includes {
            if let Some(include) = self.includes.iter().find(|include| include.name == name) {
                query = (include.apply)(query)?;
            }
        }
        if !fields.is_empty()
            && let Some(project) = self.projection
        {
            query = project(query, fields);
        }
        Ok(query)
    }

    pub async fn count(&self) -> Result<u64> {
        Ok(self.build()?.count().await?)
    }
}

impl<M: Model> QueryBuilder<M> {
    pub async fn get(&self) -> Result<Vec<M>> {
        Ok(self.build()?.get().await?)
    }

    pub async fn first(&self) -> Result<Option<M>> {
        Ok(self.build()?.first().await?)
    }

    pub async fn paginate(&self, per_page: u64, page: u64) -> Result<Paginator<M>> {
        check_page(per_page, page)?;
        Ok(self.build()?.paginate(per_page).page(page).await?)
    }
}

impl QueryBuilder {
    /// Laravel deliberately permits projection only for table queries, not model queries.
    pub fn allowed_fields(mut self, fields: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.fields = fields.into_iter().map(Into::into).collect();
        self.projection = Some(|query, fields| query.select(fields));
        self
    }
}

fn check_page(per_page: u64, page: u64) -> Result<()> {
    if per_page == 0 || page == 0 || (page - 1).checked_mul(per_page).is_none() {
        return Err(Error::InvalidQuery(
            "page and per_page must be positive and their offset must fit u64".into(),
        ));
    }
    Ok(())
}

fn validate<'a>(
    kind: &'static str,
    requested: impl IntoIterator<Item = &'a str>,
    allowed: impl IntoIterator<Item = &'a str>,
    disabled: bool,
) -> Result<()> {
    if disabled {
        return Ok(());
    }
    let allowed: BTreeSet<_> = allowed.into_iter().collect();
    let unknown: BTreeSet<_> = requested
        .into_iter()
        .filter(|name| !allowed.contains(name))
        .collect();
    if unknown.is_empty() {
        return Ok(());
    }
    Err(Error::NotAllowed {
        kind,
        unknown: unknown.into_iter().map(str::to_owned).collect(),
        allowed: allowed.into_iter().map(str::to_owned).collect(),
    })
}
