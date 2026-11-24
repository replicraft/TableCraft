//! Metadata-only symbol classification mirrors the query owner's field precedence.
use super::Error;
use crate::editing::sql::make_table::shape::{charge_name, relations::Relations};
use tablecraft_ace::NativeColumn;
use tablecraft_core::limits::ResourceBudget;
use tablecraft_schema::NameComparison;
use tablecraft_sql::{
    query::Parameter,
    select::{FieldReference, Projection, Select},
};

pub(super) struct Scope<'a> {
    pub(super) relations: &'a Relations<'a>,
    parameters: &'a [Parameter],
    projections: &'a [Projection],
}

impl<'a> Scope<'a> {
    pub(super) fn new(
        select: &'a Select,
        relations: &'a Relations<'a>,
        parameters: &'a [Parameter],
    ) -> Self {
        Self {
            relations,
            parameters,
            projections: &select.projection,
        }
    }

    pub(super) fn field(
        &self,
        reference: &FieldReference,
        aliases: bool,
        work: &mut ResourceBudget,
        cancelled: &dyn Fn() -> bool,
    ) -> Result<Option<&NativeColumn>, Error> {
        // Clause aliases remain inert tokens. Final query binding owns the
        // exact ORDER/HAVING namespace and duplicate-output rules; recognizing a
        // written output alias here must not first make it an ambiguous input.
        if aliases
            && reference.qualifier.is_none()
            && self.output_name(reference, work, cancelled)?
        {
            return Ok(None);
        }

        if let Some(column) = self.relations.resolve(reference, work, cancelled)? {
            return Ok(Some(column));
        }
        if reference.qualifier.is_some() {
            return Err(Error::Shape);
        }

        for parameter in self.parameters {
            charge_name(
                parameter.name.as_str(),
                reference.name.as_str(),
                work,
                cancelled,
            )?;
            if NameComparison::AsciiInsensitive
                .equals(parameter.name.as_str(), reference.name.as_str())
            {
                return Ok(None);
            }
        }

        Err(Error::Shape)
    }

    fn output_name(
        &self,
        reference: &FieldReference,
        work: &mut ResourceBudget,
        cancelled: &dyn Fn() -> bool,
    ) -> Result<bool, Error> {
        for projection in self.projections {
            let name = match projection {
                Projection::Field { field, alias } => Some(alias.as_ref().unwrap_or(&field.name)),
                Projection::Expression { alias, .. } => alias.as_ref(),
                Projection::Wildcard(qualifier) => {
                    for occurrence in
                        self.relations
                            .wildcard(qualifier.as_ref(), work, cancelled)?
                    {
                        for column in occurrence.schema.columns() {
                            charge_name(column.name(), reference.name.as_str(), work, cancelled)?;
                            if NameComparison::AsciiInsensitive
                                .equals(column.name(), reference.name.as_str())
                            {
                                return Ok(true);
                            }
                        }
                    }
                    None
                }
            };
            if let Some(name) = name {
                charge_name(name.as_str(), reference.name.as_str(), work, cancelled)?;
                if NameComparison::AsciiInsensitive.equals(name.as_str(), reference.name.as_str()) {
                    return Ok(true);
                }
            }
        }
        Ok(false)
    }
}
