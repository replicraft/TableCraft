//! Typed direct-field components, not arbitrary native expression text or SQL ASTs.
use crate::queries::local_select::{
    LocalSelectField, LocalSelectProjection, NativeLocalSelectProjection,
};
use crate::{InspectError, QueryCreationError, header::check, identifier};
use tablecraft_core::{
    limits::{Resource, ResourceBudget},
    values::LegacyDateTime,
};
use tablecraft_schema::NameComparison;

/// Source/name projection declaration with one required caller-captured DATE.
/// The consuming native factory owns source/field resolution and complete proof.
pub struct LocalSelectQueryCreationDefinition {
    name: String,
    table: String,
    source_alias: Option<String>,
    fields: Vec<NativeLocalSelectProjection>,
    captured_at: LegacyDateTime,
}

impl LocalSelectQueryCreationDefinition {
    /// Capture typed native names and an ordered field list without reading rows.
    ///
    /// # Errors
    /// Refuses invalid names, empty lists, wrong written qualifiers, unrepresentable
    /// counts, cancellation, fallible allocation and caller resource exhaustion.
    pub fn capture(
        destination: &str,
        table: &str,
        source_alias: Option<&str>,
        fields: &[LocalSelectProjection<'_>],
        captured_at: LegacyDateTime,
        budget: &mut ResourceBudget,
        cancelled: &dyn Fn() -> bool,
    ) -> Result<Self, QueryCreationError> {
        validate(
            destination,
            table,
            source_alias,
            fields.iter().copied(),
            fields.len(),
            budget,
            cancelled,
        )?;

        budget.charge_allocation(
            fields.len() as u64,
            size_of::<NativeLocalSelectProjection>() as u64,
        )?;
        // NO_CLONE: The immutable candidate outlives these borrowed declarations;
        // its names stay independent of the caller's editable SQL/model.
        let mut captured = Vec::new();
        captured
            .try_reserve_exact(fields.len())
            .map_err(|_| InspectError::Allocation)?;
        for field in fields {
            check(budget, cancelled)?;
            captured.push(match *field {
                LocalSelectProjection::Field(LocalSelectField {
                    name,
                    qualifier,
                    alias,
                }) => NativeLocalSelectProjection::field(
                    copy_text(name, budget, cancelled)?,
                    copy_optional(qualifier, budget, cancelled)?,
                    copy_optional(alias, budget, cancelled)?,
                ),
                LocalSelectProjection::Wildcard { qualifier } => {
                    NativeLocalSelectProjection::wildcard(copy_optional(
                        qualifier, budget, cancelled,
                    )?)
                }
            });
        }
        Ok(Self {
            name: copy_text(destination, budget, cancelled)?,
            table: copy_text(table, budget, cancelled)?,
            source_alias: copy_optional(source_alias, budget, cancelled)?,
            fields: captured,
            captured_at,
        })
    }

    pub(crate) fn from_owned(
        name: String,
        table: String,
        source_alias: Option<String>,
        fields: Vec<NativeLocalSelectProjection>,
        captured_at: LegacyDateTime,
        budget: &mut ResourceBudget,
        cancelled: &dyn Fn() -> bool,
    ) -> Result<Self, QueryCreationError> {
        validate(
            &name,
            &table,
            source_alias.as_deref(),
            fields.iter().map(NativeLocalSelectProjection::as_input),
            fields.len(),
            budget,
            cancelled,
        )?;
        Ok(Self {
            name,
            table,
            source_alias,
            fields,
            captured_at,
        })
    }

    pub(crate) fn into_parts(
        self,
    ) -> (
        String,
        String,
        Option<String>,
        Vec<NativeLocalSelectProjection>,
        LegacyDateTime,
    ) {
        (
            self.name,
            self.table,
            self.source_alias,
            self.fields,
            self.captured_at,
        )
    }

    /// Destination native query name.
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Written local source table name.
    pub fn table(&self) -> &str {
        &self.table
    }

    /// Optional written source alias.
    pub fn source_alias(&self) -> Option<&str> {
        self.source_alias.as_deref()
    }

    /// Ordered typed projections; wildcards remain unexpanded.
    pub fn projections(&self) -> &[NativeLocalSelectProjection] {
        &self.fields
    }

    /// Exact caller-captured catalog creation and update timestamp.
    pub const fn captured_at(&self) -> LegacyDateTime {
        self.captured_at
    }
}

fn validate<'a>(
    destination: &str,
    table: &str,
    source_alias: Option<&str>,
    fields: impl Iterator<Item = LocalSelectProjection<'a>>,
    count: usize,
    budget: &mut ResourceBudget,
    cancelled: &dyn Fn() -> bool,
) -> Result<(), QueryCreationError> {
    check(budget, cancelled)?;
    if count == 0 || u32::try_from(count).is_err() {
        return Err(QueryCreationError::Definition);
    }
    name(destination, budget, cancelled)?;
    name(table, budget, cancelled)?;
    if let Some(alias) = source_alias {
        name(alias, budget, cancelled)?;
    }
    let source = source_alias.unwrap_or(table);
    for projection in fields {
        check(budget, cancelled)?;
        let qualifier = match projection {
            LocalSelectProjection::Field(LocalSelectField {
                name: field,
                qualifier,
                alias,
            }) => {
                name(field, budget, cancelled)?;
                if field == "*" {
                    return Err(QueryCreationError::Definition);
                }
                if let Some(alias) = alias {
                    name(alias, budget, cancelled)?;
                }
                qualifier
            }
            LocalSelectProjection::Wildcard { qualifier } => qualifier,
        };
        if let Some(qualifier) = qualifier {
            name(qualifier, budget, cancelled)?;
            budget.charge(Resource::Steps, qualifier.len().max(source.len()) as u64)?;
            if !NameComparison::AsciiInsensitive.equals(qualifier, source) {
                return Err(QueryCreationError::Definition);
            }
        }
    }
    Ok(())
}

fn name(
    value: &str,
    budget: &mut ResourceBudget,
    cancelled: &dyn Fn() -> bool,
) -> Result<(), QueryCreationError> {
    if identifier::valid_name(value, budget, cancelled)? {
        Ok(())
    } else {
        Err(QueryCreationError::Definition)
    }
}

pub(crate) fn copy_text(
    value: &str,
    budget: &mut ResourceBudget,
    cancelled: &dyn Fn() -> bool,
) -> Result<String, QueryCreationError> {
    check(budget, cancelled)?;
    budget.charge_allocation(value.len() as u64, 1)?;
    budget.charge(Resource::Steps, value.len() as u64)?;
    let mut result = String::new();
    result
        .try_reserve_exact(value.len())
        .map_err(|_| InspectError::Allocation)?;
    result.push_str(value);
    Ok(result)
}

fn copy_optional(
    value: Option<&str>,
    budget: &mut ResourceBudget,
    cancelled: &dyn Fn() -> bool,
) -> Result<Option<String>, QueryCreationError> {
    value
        .map(|value| copy_text(value, budget, cancelled))
        .transpose()
}
