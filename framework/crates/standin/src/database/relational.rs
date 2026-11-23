use super::*;
use spatie_laravel_contracts::relational::{
    Aggregate, Comparison, Direction, Expression, Predicate, RelationalDatabase, Select,
};

fn column(name: &str, default: &str) -> Result<String> {
    let parts: Vec<_> = name.split('.').collect();
    match parts.as_slice() {
        [name] => Ok(format!("{}.{}", identifier(default)?, identifier(name)?)),
        [table, name] => Ok(format!("{}.{}", identifier(table)?, identifier(name)?)),
        _ => Err(Error::Invalid(format!("invalid column: {name}"))),
    }
}

fn bind(value: &Value, bindings: &mut Vec<SqlValue>) -> Result<String> {
    bindings.push(match value {
        Value::Null => SqlValue::Null,
        Value::Bool(value) => SqlValue::Integer(i64::from(*value)),
        Value::Number(value) => {
            if let Some(integer) = value.as_i64() {
                SqlValue::Integer(integer)
            } else {
                SqlValue::Real(
                    value
                        .as_f64()
                        .ok_or_else(|| Error::Invalid("invalid number".into()))?,
                )
            }
        }
        Value::String(value) => SqlValue::Text(value.clone()),
        value => SqlValue::Text(serde_json::to_string(value)?),
    });
    Ok("?".into())
}

fn expression(value: &Expression, alias: &str, bindings: &mut Vec<SqlValue>) -> Result<String> {
    Ok(match value {
        Expression::All(table) => format!("{}.*", identifier(table)?),
        Expression::Column(name) => column(name, alias)?,
        Expression::Value(value) => bind(value, bindings)?,
        Expression::JsonPath(value, segments) => {
            let value = expression(value, alias, bindings)?;
            let mut path = String::from("$");
            for segment in segments {
                if let Ok(index) = segment.parse::<usize>() {
                    path.push_str(&format!("[{index}]"));
                } else {
                    path.push('.');
                    path.push_str(&serde_json::to_string(segment)?);
                }
            }
            format!(
                "JSON_EXTRACT({value}, {})",
                bind(&Value::String(path), bindings)?
            )
        }
        Expression::Lower(value) => format!("LOWER({})", expression(value, alias, bindings)?),
        Expression::Length(value) => format!("LENGTH({})", expression(value, alias, bindings)?),
        Expression::Subquery(query) => format!("({})", compile(query, bindings)?),
        Expression::Case(branches, otherwise) => {
            if branches.is_empty() {
                return expression(otherwise, alias, bindings);
            }
            let mut sql = String::from("CASE");
            for (condition, value) in branches {
                sql.push_str(&format!(
                    " WHEN {} THEN {}",
                    predicate(condition, alias, bindings)?,
                    expression(value, alias, bindings)?
                ));
            }
            sql.push_str(&format!(
                " ELSE {} END",
                expression(otherwise, alias, bindings)?
            ));
            sql
        }
        Expression::Aggregate(function, value) => {
            let function = match function {
                Aggregate::Count => "COUNT",
                Aggregate::Min => "MIN",
                Aggregate::Max => "MAX",
                Aggregate::Sum => "SUM",
                Aggregate::Avg => "AVG",
            };
            let value = value
                .as_ref()
                .map(|value| expression(value, alias, bindings))
                .transpose()?
                .unwrap_or_else(|| "*".into());
            format!("{function}({value})")
        }
    })
}

fn predicate(value: &Predicate, alias: &str, bindings: &mut Vec<SqlValue>) -> Result<String> {
    Ok(match value {
        Predicate::Compare(left, operator, right) => {
            let operator = match operator {
                Comparison::Equal => "=",
                Comparison::NotEqual => "<>",
                Comparison::Less => "<",
                Comparison::Greater => ">",
                Comparison::LessOrEqual => "<=",
                Comparison::GreaterOrEqual => ">=",
            };
            format!(
                "{} {operator} {}",
                expression(left, alias, bindings)?,
                expression(right, alias, bindings)?
            )
        }
        Predicate::In(left, values) => {
            let left = expression(left, alias, bindings)?;
            let values = values
                .iter()
                .map(|value| bind(value, bindings))
                .collect::<Result<Vec<_>>>()?;
            format!("{left} IN ({})", values.join(", "))
        }
        Predicate::Like(left, pattern) => format!(
            "{} LIKE {} ESCAPE '\\'",
            expression(left, alias, bindings)?,
            bind(&Value::String(pattern.clone()), bindings)?
        ),
        Predicate::Null(value, negated) => format!(
            "{} IS {}NULL",
            expression(value, alias, bindings)?,
            if *negated { "NOT " } else { "" }
        ),
        Predicate::And(values) | Predicate::Or(values) => {
            if values.is_empty() {
                return Ok(if matches!(value, Predicate::And(_)) {
                    "1"
                } else {
                    "0"
                }
                .into());
            }
            let separator = if matches!(value, Predicate::And(_)) {
                " AND "
            } else {
                " OR "
            };
            format!(
                "({})",
                values
                    .iter()
                    .map(|value| predicate(value, alias, bindings))
                    .collect::<Result<Vec<_>>>()?
                    .join(separator)
            )
        }
        Predicate::Exists(query) => format!("EXISTS ({})", compile(query, bindings)?),
    })
}

fn compile(query: &Select, bindings: &mut Vec<SqlValue>) -> Result<String> {
    let partitioned = !query.partition_by.is_empty() && (query.limit.is_some() || query.offset > 0);
    let columns = if query.columns.is_empty() {
        format!("{}.*", identifier(&query.alias)?)
    } else {
        query
            .columns
            .iter()
            .map(|(value, name)| {
                if matches!(value, Expression::All(_)) {
                    return expression(value, &query.alias, bindings);
                }
                Ok(format!(
                    "{} AS {}",
                    expression(value, &query.alias, bindings)?,
                    identifier(name)?
                ))
            })
            .collect::<Result<Vec<_>>>()?
            .join(", ")
    };
    let mut columns = columns;
    if partitioned {
        let partition = query
            .partition_by
            .iter()
            .map(|value| expression(value, &query.alias, bindings))
            .collect::<Result<Vec<_>>>()?
            .join(", ");
        columns.push_str(&format!(
            ", ROW_NUMBER() OVER (PARTITION BY {partition}{} ) AS \"_standin_row\"",
            ordering(query, bindings)?
        ));
    }
    let mut sql = format!(
        "SELECT {}{columns} FROM {} AS {}",
        if query.distinct && !partitioned {
            "DISTINCT "
        } else {
            ""
        },
        identifier(&query.table)?,
        identifier(&query.alias)?
    );
    for join in &query.joins {
        sql.push_str(&format!(
            " INNER JOIN {} AS {} ON {}",
            identifier(&join.table)?,
            identifier(&join.alias)?,
            predicate(&join.on, &query.alias, bindings)?
        ));
    }
    if !query.predicates.is_empty() || !query.scopes.is_empty() {
        sql.push_str(&format!(
            " WHERE {}",
            predicate(
                &Predicate::And(
                    query
                        .scopes
                        .values()
                        .chain(&query.predicates)
                        .cloned()
                        .collect()
                ),
                &query.alias,
                bindings
            )?
        ));
    }
    if partitioned {
        if query.distinct {
            sql.push_str(&format!(
                " GROUP BY {}",
                (1..=query.columns.len())
                    .map(|index| index.to_string())
                    .collect::<Vec<_>>()
                    .join(", ")
            ));
        }
        let upper = query
            .limit
            .map(|limit| {
                format!(
                    " AND \"_standin_row\" <= {}",
                    u64::from(query.offset) + u64::from(limit)
                )
            })
            .unwrap_or_default();
        return Ok(format!(
            "SELECT * FROM ({sql}) AS \"_standin_partition\" WHERE \"_standin_row\" > {}{upper} ORDER BY \"_standin_row\"",
            query.offset
        ));
    }
    sql.push_str(&ordering(query, bindings)?);
    sql.push_str(&format!(
        " LIMIT {} OFFSET {}",
        query.limit.map(i64::from).unwrap_or(-1),
        query.offset
    ));
    Ok(sql)
}

fn ordering(query: &Select, bindings: &mut Vec<SqlValue>) -> Result<String> {
    if query.order.is_empty() {
        return Ok(String::new());
    }
    let order = query
        .order
        .iter()
        .map(|(value, direction)| {
            Ok(format!(
                "{} {}",
                expression(value, &query.alias, bindings)?,
                if *direction == Direction::Descending {
                    "DESC"
                } else {
                    "ASC"
                }
            ))
        })
        .collect::<Result<Vec<_>>>()?
        .join(", ");
    Ok(format!(" ORDER BY {order}"))
}

fn expand_columns(
    query: &mut Select,
    tables: &std::collections::BTreeMap<String, Vec<Field>>,
) -> Result<()> {
    if query.columns.is_empty() {
        query
            .columns
            .push((Expression::All(query.alias.clone()), String::new()));
    }
    for (expression, name) in std::mem::take(&mut query.columns) {
        if let Expression::All(alias) = expression {
            let fields = tables
                .get(&alias)
                .ok_or_else(|| Error::Invalid(format!("unknown table alias: {alias}")))?;
            query.columns.extend(fields.iter().map(|field| {
                (
                    Expression::column(format!("{alias}.{}", field.name)),
                    field.name.clone(),
                )
            }));
        } else {
            query.columns.push((expression, name));
        }
    }
    Ok(())
}

impl RelationalDatabase for SqliteDatabase {
    fn select_batched(
        &self,
        query: &Select,
        column: &Expression,
        values: &[Value],
    ) -> Result<Vec<Attributes>> {
        if (query.limit.is_some() || query.offset > 0) && query.partition_by != [column.clone()] {
            return Err(Error::Invalid(
                "batched pagination must partition by the batch column".into(),
            ));
        }
        let mut query = query.clone();
        query.predicates.push(Predicate::In(column.clone(), vec![]));
        let mut bindings = vec![];
        compile(&query, &mut bindings)?;
        let capacity = (self
            .connection
            .limit(rusqlite::limits::Limit::SQLITE_LIMIT_VARIABLE_NUMBER)
            .map_err(backend)? as usize)
            .saturating_sub(bindings.len());
        if capacity == 0 {
            return Err(Error::Invalid(
                "fixed query bindings exhaust the backend bind limit".into(),
            ));
        }
        let mut seen = std::collections::BTreeSet::new();
        let values = values
            .iter()
            .filter(|value| seen.insert(value.to_string()))
            .cloned()
            .collect::<Vec<_>>();
        let mut rows = vec![];
        for batch in values.chunks(capacity) {
            *query.predicates.last_mut().expect("batch predicate") =
                Predicate::In(column.clone(), batch.to_vec());
            rows.extend(self.select(&query)?);
        }
        Ok(rows)
    }

    fn count(&self, query: &Select) -> Result<u64> {
        let mut query = query.clone();
        let mut tables = std::collections::BTreeMap::new();
        tables.insert(query.alias.clone(), self.fields(&query.table)?);
        for join in &query.joins {
            tables.insert(join.alias.clone(), self.fields(&join.table)?);
        }
        expand_columns(&mut query, &tables)?;
        let mut bindings = vec![];
        let sql = format!("SELECT COUNT(*) FROM ({})", compile(&query, &mut bindings)?);
        self.connection
            .query_row(&sql, params_from_iter(bindings), |row| row.get::<_, i64>(0))
            .map(|count| count as u64)
            .map_err(backend)
    }

    fn select(&self, query: &Select) -> Result<Vec<Attributes>> {
        let mut query = query.clone();
        let mut tables = std::collections::BTreeMap::new();
        tables.insert(query.alias.clone(), self.fields(&query.table)?);
        for join in &query.joins {
            tables.insert(join.alias.clone(), self.fields(&join.table)?);
        }
        expand_columns(&mut query, &tables)?;
        let mut bindings = vec![];
        let sql = compile(&query, &mut bindings)?;
        let mut statement = self.connection.prepare(&sql).map_err(backend)?;
        let names: Vec<String> = statement.column_names().map(str::to_owned).collect();
        let mut rows = statement
            .query(params_from_iter(bindings))
            .map_err(backend)?;
        let mut result = vec![];
        while let Some(row) = rows.next().map_err(backend)? {
            let mut attributes = Attributes::new();
            for (index, name) in names.iter().enumerate() {
                if name == "_standin_row" {
                    continue;
                }
                let source =
                    query
                        .columns
                        .get(index)
                        .and_then(|(expression, _)| match expression {
                            Expression::Column(name) => {
                                Some(name.split_once('.').unwrap_or((&query.alias, name)))
                            }
                            _ => None,
                        });
                let kind = source
                    .and_then(|(table, source)| {
                        tables.get(table)?.iter().find(|field| field.name == source)
                    })
                    .map(|field| field.kind.as_str());
                let value = match (kind, row.get::<_, SqlValue>(index).map_err(backend)?) {
                    (_, SqlValue::Null) => Value::Null,
                    (Some("BOOLEAN"), SqlValue::Integer(value)) => Value::Bool(value != 0),
                    (Some("JSON"), SqlValue::Text(value)) => serde_json::from_str(&value)?,
                    (_, SqlValue::Integer(value)) => Value::from(value),
                    (_, SqlValue::Real(value)) => Value::from(value),
                    (_, SqlValue::Text(value)) => Value::String(value),
                    _ => {
                        return Err(Error::Invalid(format!(
                            "unsupported stored type for {name}"
                        )));
                    }
                };
                attributes.insert(name.clone(), value);
            }
            result.push(attributes);
        }
        Ok(result)
    }
}
