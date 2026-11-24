//! Ordered local occurrences borrow the one query source's paid native schemas.
use super::{NativeMakeTableError as Error, charge_name, check};
use crate::NativeSource;
use std::cell::RefCell;
use tablecraft_ace::{InspectError, NativeColumn, NativeReadSource, TableSchema};
use tablecraft_core::limits::{Resource, ResourceBudget};
use tablecraft_query::QueryError;
use tablecraft_schema::NameComparison;
use tablecraft_sql::select::{FieldReference, Name, Select, Table, TableSource};

pub(super) struct Occurrence<'a> {
    table: &'a Table,
    pub(super) schema: &'a TableSchema,
}

impl Occurrence<'_> {
    fn label(&self) -> &str {
        self.table
            .alias
            .as_ref()
            .unwrap_or(&self.table.name)
            .as_str()
    }
}

pub(in crate::editing::sql::make_table) struct Relations<'a> {
    occurrences: Vec<Occurrence<'a>>,
}

impl<'a> Relations<'a> {
    pub(in crate::editing::sql::make_table) fn capture<R: NativeReadSource>(
        select: &'a Select,
        source: &'a NativeSource<'_, R>,
        native: &RefCell<ResourceBudget>,
        cancelled: &dyn Fn() -> bool,
    ) -> Result<Self, Error> {
        let mut pending = Vec::new();
        let mut occurrences: Vec<Occurrence<'a>> = Vec::new();
        for relation in select.from.iter().rev() {
            push(&mut pending, relation, &mut *work(native)?, cancelled)?;
        }
        while let Some(relation) = pending.pop() {
            check(&mut *work(native)?, cancelled)?;
            match relation {
                TableSource::Table(table) => {
                    if table.database.is_some() {
                        return Err(Error::Shape);
                    }
                    let label = table.alias.as_ref().unwrap_or(&table.name).as_str();
                    for earlier in &occurrences {
                        charge_name(label, earlier.label(), &mut *work(native)?, cancelled)?;
                        if NameComparison::AsciiInsensitive.equals(label, earlier.label()) {
                            return Err(Error::Shape);
                        }
                    }
                    // Release our own budget borrow before the source loads its
                    // immutable schema under the same cumulative native pool.
                    let schema = source.native_table_schema(table.name.as_str()).map_err(
                        |error| match error {
                            QueryError::UnknownName | QueryError::AmbiguousName => Error::Shape,
                            other => Error::Query(tablecraft_query::MakeTableError::Query(other)),
                        },
                    )?;
                    push(
                        &mut occurrences,
                        Occurrence { table, schema },
                        &mut *work(native)?,
                        cancelled,
                    )?;
                }
                TableSource::Join { left, right, .. } => {
                    push(&mut pending, right.as_ref(), &mut *work(native)?, cancelled)?;
                    push(&mut pending, left.as_ref(), &mut *work(native)?, cancelled)?;
                }
                TableSource::Group {
                    source,
                    alias: None,
                } => {
                    push(
                        &mut pending,
                        source.as_ref(),
                        &mut *work(native)?,
                        cancelled,
                    )?;
                }
                TableSource::Group { alias: Some(_), .. } | TableSource::Derived { .. } => {
                    return Err(Error::Shape);
                }
            }
        }
        if occurrences.is_empty() {
            return Err(Error::Shape);
        }
        Ok(Self { occurrences })
    }

    pub(super) fn resolve(
        &self,
        field: &FieldReference,
        budget: &mut ResourceBudget,
        cancelled: &dyn Fn() -> bool,
    ) -> Result<Option<&'a NativeColumn>, Error> {
        let mut found = None;
        let mut qualified = false;
        for occurrence in &self.occurrences {
            check(budget, cancelled)?;
            if let Some(qualifier) = &field.qualifier {
                charge_name(qualifier.as_str(), occurrence.label(), budget, cancelled)?;
                if !NameComparison::AsciiInsensitive.equals(qualifier.as_str(), occurrence.label())
                {
                    continue;
                }
                qualified = true;
            }
            for column in occurrence.schema.columns() {
                charge_name(column.name(), field.name.as_str(), budget, cancelled)?;
                if NameComparison::AsciiInsensitive.equals(column.name(), field.name.as_str()) {
                    if found.replace(column).is_some() {
                        // Physical schema caching never collapses two logical
                        // occurrences into an unambiguous field or parameter.
                        return Err(Error::Shape);
                    }
                }
            }
        }
        if field.qualifier.is_some() && !qualified {
            return Err(Error::Shape);
        }
        Ok(found)
    }

    pub(super) fn wildcard(
        &self,
        qualifier: Option<&Name>,
        budget: &mut ResourceBudget,
        cancelled: &dyn Fn() -> bool,
    ) -> Result<&[Occurrence<'a>], Error> {
        check(budget, cancelled)?;
        let Some(qualifier) = qualifier else {
            return Ok(&self.occurrences);
        };
        for (index, occurrence) in self.occurrences.iter().enumerate() {
            charge_name(qualifier.as_str(), occurrence.label(), budget, cancelled)?;
            if NameComparison::AsciiInsensitive.equals(qualifier.as_str(), occurrence.label()) {
                return Ok(&self.occurrences[index..index + 1]);
            }
        }
        Err(Error::Shape)
    }
}

fn work(native: &RefCell<ResourceBudget>) -> Result<std::cell::RefMut<'_, ResourceBudget>, Error> {
    native
        .try_borrow_mut()
        .map_err(|_| InspectError::Unsupported.into())
}

fn push<T>(
    values: &mut Vec<T>,
    value: T,
    budget: &mut ResourceBudget,
    cancelled: &dyn Fn() -> bool,
) -> Result<(), Error> {
    check(budget, cancelled)?;
    if values.len() == values.capacity() {
        let added = values.capacity().max(1);
        budget
            .charge(Resource::Steps, values.len() as u64)
            .map_err(InspectError::from)?;
        budget
            .charge_allocation(added as u64, size_of::<T>() as u64)
            .map_err(InspectError::from)?;
        values
            .try_reserve_exact(added)
            .map_err(|_| InspectError::Allocation)?;
    }
    values.push(value);
    Ok(())
}
