use crate::{
    AllowedFilter, AllowedInclude, AllowedSort, Attributes, Comparison, Config, Direction, Error,
    Expression, FilterContext, Join, ModelSchema, Predicate, QueryBuilderRequest, Relation,
    RelationalDatabase, Result, Select, TableNameStrategy, Value,
    include::{Constraint, Kind},
};
use heck::{ToLowerCamelCase, ToSnakeCase};
use serde::{Serialize, de::DeserializeOwned};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Debug, Clone, Serialize)]
pub struct Page {
    pub data: Vec<Attributes>,
    pub total: u64,
    pub per_page: u32,
    pub current_page: u32,
    pub last_page: u64,
    pub query: serde_json::Map<String, Value>,
}

#[derive(Default)]
struct EagerLoad {
    constraint: Option<Constraint>,
    children: BTreeMap<String, EagerLoad>,
}

/// A request-scoped builder. Construction never reads a global request or database.
#[derive(Clone)]
pub struct QueryBuilder<'a> {
    database: &'a dyn RelationalDatabase,
    model: ModelSchema,
    request: QueryBuilderRequest,
    config: Config,
    subject: Select,
    filters: Vec<AllowedFilter>,
    sorts: Vec<AllowedSort>,
    default_sorts: Vec<AllowedSort>,
    includes: Vec<AllowedInclude>,
    fields: Vec<String>,
}

impl<'a> QueryBuilder<'a> {
    pub fn new(
        database: &'a dyn RelationalDatabase,
        model: ModelSchema,
        request: QueryBuilderRequest,
    ) -> Self {
        let subject = Select::new(&model.table);
        Self {
            database,
            model,
            request,
            subject,
            config: Config::default(),
            filters: vec![],
            sorts: vec![],
            default_sorts: vec![],
            includes: vec![],
            fields: vec![],
        }
    }
    pub fn for_model<M: spatie_laravel_contracts::database::Model>(
        database: &'a dyn RelationalDatabase,
        request: QueryBuilderRequest,
    ) -> Self {
        Self::new(database, ModelSchema::new(M::TABLE), request)
    }
    pub fn config(mut self, config: Config) -> Self {
        self.config = config;
        self
    }
    pub fn subject(mut self, subject: Select) -> Self {
        self.subject = subject;
        self
    }
    pub fn get_subject(&self) -> &Select {
        &self.subject
    }
    pub fn query_mut(&mut self) -> &mut Select {
        &mut self.subject
    }
    pub fn allowed_filters(
        mut self,
        filters: impl IntoIterator<Item = impl Into<AllowedFilter>>,
    ) -> Self {
        self.filters = filters.into_iter().map(Into::into).collect();
        self
    }
    pub fn allowed_sorts(
        mut self,
        sorts: impl IntoIterator<Item = impl Into<AllowedSort>>,
    ) -> Self {
        self.sorts = sorts.into_iter().map(Into::into).collect();
        self
    }
    pub fn default_sort(self, sort: impl Into<AllowedSort>) -> Self {
        self.default_sorts([sort])
    }
    pub fn default_sorts(
        mut self,
        sorts: impl IntoIterator<Item = impl Into<AllowedSort>>,
    ) -> Self {
        self.default_sorts = sorts.into_iter().map(Into::into).collect();
        self
    }
    pub fn allowed_includes(
        mut self,
        includes: impl IntoIterator<Item = impl Into<AllowedInclude>>,
    ) -> Self {
        self.includes = includes.into_iter().map(Into::into).collect();
        self
    }
    pub fn allowed_fields(mut self, fields: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.fields = fields.into_iter().map(Into::into).collect();
        self
    }
    pub fn where_equal(mut self, column: &str, value: impl Into<Value>) -> Self {
        self.subject.where_equal(column, value);
        self
    }
    pub fn limit(mut self, limit: u32) -> Self {
        self.subject.limit = Some(limit);
        self
    }

    /// Compile and validate without executing. Callback errors are propagated.
    pub fn build(&self) -> Result<Select> {
        let mut query = self.subject.clone();
        if query.table != self.model.table {
            return Err(Error::InvalidQuery(
                "subject table must match the model schema".into(),
            ));
        }
        soft_delete(&self.model, &mut query);
        let filters = self.request.filters(&self.config);
        validate(
            "filters",
            filters.keys().cloned(),
            self.filters.iter().map(|filter| filter.name.clone()),
            self.config.disable_invalid_filter_query_exception,
        )?;
        let context = FilterContext {
            database: self.database,
            model: &self.model,
            config: &self.config,
        };
        for filter in &self.filters {
            if let Some(value) = filters.get(&filter.name).or(filter.default.as_ref()) {
                filter.apply(&mut query, value, &context)?;
            }
        }
        let sorts = self.request.sorts(&self.config);
        validate(
            "sorts",
            sorts.iter().map(|name| name.trim_start_matches('-').into()),
            self.sorts.iter().map(|sort| sort.name.clone()),
            self.config.disable_invalid_sort_query_exception,
        )?;
        if sorts.is_empty() {
            for sort in &self.default_sorts {
                sort.apply(&mut query, sort.direction)?;
            }
        }
        for name in sorts {
            if let Some(sort) = self
                .sorts
                .iter()
                .find(|sort| sort.name == name.trim_start_matches('-'))
            {
                sort.apply(
                    &mut query,
                    if name.starts_with('-') {
                        Direction::Descending
                    } else {
                        Direction::Ascending
                    },
                )?;
            }
        }
        let requested_fields = self.request.fields(&self.config);
        let allowed = self.fields.iter().map(|field| {
            if field.contains('.') {
                field.clone()
            } else {
                format!("{}.{}", self.model.table, field)
            }
        });
        validate(
            "fields",
            requested_fields.iter().flat_map(|(table, fields)| {
                fields.iter().map(move |field| {
                    format!(
                        "{}.{}",
                        if table == "_" {
                            &self.model.table
                        } else {
                            table
                        },
                        field
                    )
                })
            }),
            allowed,
            false,
        )?;
        if let Some(fields) = self.model_fields(&self.model, "", &requested_fields) {
            query.columns = projection(
                fields,
                &query.alias,
                self.config.convert_field_names_to_snake_case,
            );
        }
        for include in self.requested_includes()? {
            match &include.kind {
                Kind::Relationship => {
                    relation_at(&self.model, &include.internal)?;
                }
                Kind::Custom(callback) => callback.apply(&mut query, &include.internal)?,
                _ => self.add_aggregate(&mut query, &include)?,
            }
        }
        Ok(query)
    }

    pub fn get(&self) -> Result<Vec<Attributes>> {
        let query = self.build()?;
        self.execute(query)
    }
    pub fn first(&self) -> Result<Option<Attributes>> {
        let mut query = self.build()?;
        query.limit = Some(1);
        Ok(self.execute(query)?.into_iter().next())
    }
    pub fn get_as<T: DeserializeOwned>(&self) -> Result<Vec<T>> {
        self.get()?
            .into_iter()
            .map(|row| Ok(serde_json::from_value(Value::Object(row))?))
            .collect()
    }
    pub fn count(&self) -> Result<u64> {
        let mut query = self.build()?;
        query.limit = None;
        query.offset = 0;
        query.order.clear();
        Ok(self.database.count(&query)?)
    }
    pub fn paginate(&self, per_page: u32, page: u32) -> Result<Page> {
        if per_page == 0 || page == 0 {
            return Err(Error::InvalidQuery(
                "page and per_page must be positive".into(),
            ));
        }
        let mut query = self.build()?;
        query.offset = (page - 1)
            .checked_mul(per_page)
            .ok_or_else(|| Error::InvalidQuery("page offset overflow".into()))?;
        query.limit = Some(per_page);
        let total = self.count()?;
        Ok(Page {
            data: self.execute(query)?,
            total,
            per_page,
            current_page: page,
            last_page: total.div_ceil(u64::from(per_page)).max(1),
            query: self.request.data().clone(),
        })
    }

    fn requested_includes(&self) -> Result<Vec<AllowedInclude>> {
        let mut allowed = BTreeMap::new();
        for include in &self.includes {
            if !include.expand {
                allowed
                    .entry(include.name.clone())
                    .or_insert_with(|| include.clone());
                continue;
            }
            let count = self.config.suffix("count");
            let exists = self.config.suffix("exists");
            if !count.is_empty() && include.name.ends_with(count) {
                allowed
                    .entry(include.name.clone())
                    .or_insert_with(|| AllowedInclude::count(&include.name));
                continue;
            }
            if !exists.is_empty() && include.name.ends_with(exists) {
                allowed
                    .entry(include.name.clone())
                    .or_insert_with(|| AllowedInclude::exists(&include.name));
                continue;
            }
            let mut path = String::new();
            for part in include.name.split('.') {
                if !path.is_empty() {
                    path.push('.');
                }
                path.push_str(part);
                allowed
                    .entry(path.clone())
                    .or_insert_with(|| AllowedInclude::relationship(&path));
                if !path.contains('.') {
                    allowed
                        .entry(format!("{path}{count}"))
                        .or_insert_with(|| AllowedInclude::count(format!("{path}{count}")));
                    allowed
                        .entry(format!("{path}{exists}"))
                        .or_insert_with(|| AllowedInclude::exists(format!("{path}{exists}")));
                }
            }
        }
        let requested = self.request.includes(&self.config);
        validate(
            "includes",
            requested.iter().cloned(),
            allowed.keys().cloned(),
            self.config.disable_invalid_include_query_exception,
        )?;
        let mut seen = BTreeSet::new();
        Ok(requested
            .into_iter()
            .filter(|name| seen.insert(name.clone()))
            .filter_map(|name| allowed.get(&name).cloned())
            .collect())
    }

    fn add_aggregate(&self, query: &mut Select, include: &AllowedInclude) -> Result<()> {
        let (path, function, column, exists) = match &include.kind {
            Kind::Count => (
                include
                    .internal
                    .strip_suffix(self.config.suffix("count"))
                    .unwrap_or(&include.internal),
                crate::Aggregate::Count,
                None,
                false,
            ),
            Kind::Exists => (
                include
                    .internal
                    .strip_suffix(self.config.suffix("exists"))
                    .unwrap_or(&include.internal),
                crate::Aggregate::Count,
                None,
                true,
            ),
            Kind::Aggregate(function, path, column) => {
                (path.as_str(), *function, Some(column.as_str()), false)
            }
            _ => unreachable!(),
        };
        let relation = relation_at(&self.model, path)?;
        if path.contains('.') {
            return Err(Error::InvalidQuery(
                "aggregate paths must name a declared relationship; declare a through relationship for indirect targets".into(),
            ));
        }
        let aggregate = |relation: &Relation| -> Result<Expression> {
            let mut sub = related_select(
                relation,
                &format!("{}_aggregate", query.alias),
                &query.alias,
            );
            if let Some(constraint) = &include.constraint {
                constraint(&mut sub)?;
            }
            sub.order.clear();
            sub.columns = vec![(
                Expression::Aggregate(
                    function,
                    column.map(|column| {
                        let column = if let Some(column) =
                            column.strip_prefix(&format!("{}.", relation.model.table))
                        {
                            sub.qualify(column)
                        } else if let Some(pivot) = &relation.pivot
                            && let Some(column) = column.strip_prefix(&format!("{}.", pivot.table))
                        {
                            format!("pivot.{column}")
                        } else {
                            column.into()
                        };
                        Box::new(Expression::column(column))
                    }),
                ),
                "value".into(),
            )];
            Ok(Expression::Subquery(Box::new(sub)))
        };
        let expression = if let Some(polymorphic) = &relation.polymorphic {
            let mut branches = vec![];
            for (kind, target) in &polymorphic.targets {
                let concrete = Relation {
                    model: Box::new(target.clone()),
                    polymorphic: None,
                    ..relation.clone()
                };
                branches.push((
                    Predicate::equal(query.qualify(&polymorphic.type_column), kind.clone()),
                    aggregate(&concrete)?,
                ));
            }
            Expression::Case(
                branches,
                Box::new(Expression::value(if function == crate::Aggregate::Count {
                    Value::from(0)
                } else {
                    Value::Null
                })),
            )
        } else {
            aggregate(relation)?
        };
        let suffix = if exists {
            "exists"
        } else {
            match function {
                crate::Aggregate::Count => "count",
                crate::Aggregate::Min => "min",
                crate::Aggregate::Max => "max",
                crate::Aggregate::Sum => "sum",
                crate::Aggregate::Avg => "avg",
            }
        };
        let name = format!(
            "{}_{}{}",
            path.to_snake_case(),
            suffix,
            column
                .map(|column| format!(
                    "_{}",
                    column
                        .chars()
                        .filter(|character| character.is_ascii_alphanumeric() || *character == '_')
                        .collect::<String>()
                        .to_lowercase()
                        .to_snake_case()
                ))
                .unwrap_or_default()
        );
        if query.columns.is_empty() {
            query
                .columns
                .push((Expression::All(query.alias.clone()), String::new()));
        }
        query.columns.push((expression, name));
        Ok(())
    }

    fn model_fields<'b>(
        &self,
        model: &ModelSchema,
        path: &str,
        fields: &'b BTreeMap<String, Vec<String>>,
    ) -> Option<&'b Vec<String>> {
        if path.is_empty() {
            let table = match self.config.convert_relation_table_name_strategy {
                Some(TableNameStrategy::CamelCase) => model.table.to_lower_camel_case(),
                _ => model.table.clone(),
            };
            return fields.get(&table).or_else(|| fields.get("_"));
        }
        let relation_name = if self.config.convert_relation_names_to_snake_case_plural {
            let path = path
                .split('.')
                .map(ToSnakeCase::to_snake_case)
                .collect::<Vec<_>>()
                .join(".");
            pluralizer::pluralize(&path, 2, false)
        } else {
            path.into()
        };
        let table =
            self.config
                .convert_relation_table_name_strategy
                .map(|strategy| match strategy {
                    TableNameStrategy::SnakeCase => model.table.to_snake_case(),
                    TableNameStrategy::CamelCase => model.table.to_lower_camel_case(),
                    TableNameStrategy::None => model.table.clone(),
                });
        fields
            .get(&relation_name)
            .or_else(|| table.and_then(|table| fields.get(&table)))
    }

    fn execute(&self, mut query: Select) -> Result<Vec<Attributes>> {
        let includes = self.requested_includes()?;
        let fields = self.request.fields(&self.config);
        let mut eager = EagerLoad::default();
        for include in &includes {
            if matches!(include.kind, Kind::Relationship) {
                let mut node = &mut eager;
                for part in include.internal.split('.') {
                    node = node.children.entry(part.into()).or_default();
                }
                if include.constraint.is_some() {
                    node.constraint.clone_from(&include.constraint);
                }
            }
        }
        let mut hidden = vec![];
        if !query.columns.is_empty()
            && !query
                .columns
                .iter()
                .any(|(column, _)| matches!(column, Expression::All(_)))
        {
            for name in eager.children.keys() {
                let relation = relation_at(&self.model, name)?;
                for key in relation_keys(relation) {
                    if !query.columns.iter().any(|(_, name)| name == key) {
                        query
                            .columns
                            .push((Expression::column(query.qualify(key)), key.into()));
                        hidden.push(key.to_owned());
                    }
                }
            }
        }
        let mut rows = self.database.select(&query)?;
        for (name, node) in &eager.children {
            self.load(&mut rows, &self.model, name, "", node, &fields)?;
        }
        for include in &includes {
            if matches!(include.kind, Kind::Exists) {
                let path = include
                    .internal
                    .strip_suffix(self.config.suffix("exists"))
                    .unwrap_or(&include.internal);
                for row in &mut rows {
                    if let Some(value) = row.get_mut(&format!("{}_exists", path.to_snake_case())) {
                        *value = Value::Bool(value.as_u64().unwrap_or(0) > 0);
                    }
                }
            }
        }
        for row in &mut rows {
            for key in &hidden {
                row.remove(key);
            }
        }
        Ok(rows)
    }

    fn load(
        &self,
        rows: &mut [Attributes],
        model: &ModelSchema,
        head: &str,
        prefix: &str,
        node: &EagerLoad,
        fields: &BTreeMap<String, Vec<String>>,
    ) -> Result<()> {
        let relation = relation_at(model, head)?;
        if let Some(polymorphic) = &relation.polymorphic {
            for row in rows.iter_mut() {
                row.insert(head.into(), Value::Null);
            }
            for (kind, target) in &polymorphic.targets {
                let mut matching: Vec<_> = rows
                    .iter()
                    .filter(|row| {
                        row.get(&polymorphic.type_column).and_then(Value::as_str) == Some(kind)
                    })
                    .cloned()
                    .collect();
                let mut schema = model.clone();
                schema.relations.retain(|(name, _)| name != head);
                schema.relations.push((
                    head.into(),
                    Relation {
                        model: Box::new(target.clone()),
                        polymorphic: None,
                        ..relation.clone()
                    },
                ));
                self.load(&mut matching, &schema, head, prefix, node, fields)?;
                let mut matching = matching.into_iter();
                for row in rows.iter_mut().filter(|row| {
                    row.get(&polymorphic.type_column).and_then(Value::as_str) == Some(kind)
                }) {
                    if let Some(mut loaded) = matching.next() {
                        row.insert(head.into(), loaded.remove(head).unwrap_or(Value::Null));
                    }
                }
            }
            return Ok(());
        }
        let full = if prefix.is_empty() {
            head.into()
        } else {
            format!("{prefix}.{head}")
        };
        let mut query = related_select(relation, "eager_relation", "parent");
        query.predicates.pop();
        let parent_column = if let Some(pivot) = &relation.pivot {
            format!("pivot.{}", pivot.parent_key)
        } else {
            query.qualify(&relation.foreign_key)
        };
        let mut seen = BTreeSet::new();
        let keys: Vec<_> = rows
            .iter()
            .filter_map(|row| row.get(&relation.local_key))
            .filter(|value| !value.is_null())
            .filter(|value| seen.insert(value.to_string()))
            .cloned()
            .collect();
        if keys.is_empty() {
            for row in rows {
                row.insert(
                    head.into(),
                    if relation.many {
                        Value::Array(vec![])
                    } else {
                        Value::Null
                    },
                );
            }
            return Ok(());
        }
        if let Some(constraint) = &node.constraint {
            constraint(&mut query)?;
        }
        query.partition_by = vec![Expression::column(&parent_column)];
        let selected = self.model_fields(&relation.model, &full, fields);
        if let Some(selected) = selected {
            query.columns = projection(
                selected,
                &query.alias,
                self.config.convert_field_names_to_snake_case,
            );
        }
        let mut hidden = vec![];
        if !query.columns.is_empty() {
            for child in node.children.keys() {
                let next = relation_at(&relation.model, child)?;
                for key in relation_keys(next) {
                    if !query.columns.iter().any(|(_, name)| name == key) {
                        query
                            .columns
                            .push((Expression::column(query.qualify(key)), key.into()));
                        hidden.push(key.to_owned());
                    }
                }
            }
        } else {
            query
                .columns
                .push((Expression::All(query.alias.clone()), String::new()));
        }
        query.columns.push((
            Expression::column(&parent_column),
            "__query_builder_parent".into(),
        ));
        for (index, field) in relation.pivot_fields.iter().enumerate() {
            query.columns.push((
                Expression::column(format!("pivot.{field}")),
                format!("__query_builder_pivot_{index}"),
            ));
        }
        let mut related =
            self.database
                .select_batched(&query, &Expression::column(parent_column), &keys)?;
        for (child, node) in &node.children {
            self.load(&mut related, &relation.model, child, &full, node, fields)?;
        }
        let mut grouped = BTreeMap::<String, Vec<Value>>::new();
        for mut row in related {
            let parent = row.remove("__query_builder_parent").unwrap_or(Value::Null);
            for key in &hidden {
                row.remove(key);
            }
            if !relation.pivot_fields.is_empty() {
                let mut pivot = Attributes::new();
                for (index, field) in relation.pivot_fields.iter().enumerate() {
                    if let Some(value) = row.remove(&format!("__query_builder_pivot_{index}")) {
                        pivot.insert(field.clone(), value);
                    }
                }
                row.insert("pivot".into(), Value::Object(pivot));
            }
            grouped
                .entry(parent.to_string())
                .or_default()
                .push(Value::Object(row));
        }
        for row in rows {
            let related = row
                .get(&relation.local_key)
                .and_then(|key| grouped.get(&key.to_string()))
                .cloned()
                .unwrap_or_default();
            row.insert(
                head.into(),
                if relation.many {
                    Value::Array(related)
                } else {
                    related.into_iter().next().unwrap_or(Value::Null)
                },
            );
        }
        Ok(())
    }
}

fn projection(fields: &[String], alias: &str, snake: bool) -> Vec<(Expression, String)> {
    fields
        .iter()
        .map(|field| {
            let field = if snake {
                field.to_snake_case()
            } else {
                field.clone()
            };
            (Expression::column(format!("{alias}.{field}")), field)
        })
        .collect()
}
fn relation_keys(relation: &Relation) -> Vec<&str> {
    let mut keys = vec![relation.local_key.as_str()];
    if let Some(polymorphic) = &relation.polymorphic {
        keys.push(&polymorphic.type_column);
    }
    keys
}
fn validate(
    kind: &'static str,
    requested: impl IntoIterator<Item = String>,
    allowed: impl IntoIterator<Item = String>,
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
        unknown: unknown.into_iter().collect(),
        allowed: allowed.into_iter().collect(),
    })
}
fn relation_at<'a>(model: &'a ModelSchema, path: &str) -> Result<&'a Relation> {
    let (head, tail) = path.split_once('.').unwrap_or((path, ""));
    let relation = model
        .relations
        .iter()
        .find(|(name, _)| name == head)
        .map(|(_, relation)| relation)
        .ok_or_else(|| Error::InvalidQuery(format!("unknown relationship: {head}")))?;
    if tail.is_empty() {
        Ok(relation)
    } else {
        relation_at(&relation.model, tail)
    }
}
fn soft_delete(model: &ModelSchema, query: &mut Select) {
    if let Some(column) = &model.soft_delete {
        query.scopes.insert(
            "soft_delete".into(),
            Predicate::Null(Expression::column(query.qualify(column)), false),
        );
    }
}
pub(crate) fn related_select(relation: &Relation, alias: &str, parent: &str) -> Select {
    let mut query = Select::new(&relation.model.table);
    query.alias = alias.into();
    query.predicates = relation.constraints.clone();
    soft_delete(&relation.model, &mut query);
    let foreign = if let Some(pivot) = &relation.pivot {
        query.joins.push(Join {
            table: pivot.table.clone(),
            alias: "pivot".into(),
            on: Predicate::Compare(
                Expression::column(format!("pivot.{}", pivot.related_key)),
                Comparison::Equal,
                Expression::column(query.qualify(&relation.foreign_key)),
            ),
        });
        format!("pivot.{}", pivot.parent_key)
    } else {
        query.qualify(&relation.foreign_key)
    };
    query.predicates.push(Predicate::Compare(
        Expression::column(foreign),
        Comparison::Equal,
        Expression::column(format!("{parent}.{}", relation.local_key)),
    ));
    query
}
