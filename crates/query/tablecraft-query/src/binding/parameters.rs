use super::Binder;
use crate::{OutputType, QueryError, Source, profile::PARAMETER_NAMES};
use tablecraft_core::{
    limits::{Resource, ResourceBudget},
    values::Value,
};
use tablecraft_expressions::numeric::OperandDeclaration;
use tablecraft_schema::{SchemaName, TypeDescriptor};
use tablecraft_sql::query::DataType;

mod declaration;
pub use declaration::{
    ParameterDeclarationFamily, ResolvedParameterDeclaration, resolve_parameter_declaration,
};

pub(crate) struct Parameter {
    pub name: SchemaName,
    pub data_type: ParameterType,
}

/// Resolved Access parameter carrier, independent of source binding or values.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ParameterType {
    /// A declared stored scalar carrier with its exact length/precision constraints.
    Scalar(TypeDescriptor),
    /// An explicitly declared VALUE parameter, retaining the supplied carrier.
    Value,
}

impl ParameterType {
    /// Whether a supplied carrier meets this declaration without coercion.
    pub fn accepts(self, value: &Value) -> bool {
        match self {
            Self::Scalar(data_type) => data_type.validate_value(value).is_ok(),
            Self::Value => true,
        }
    }

    pub(crate) fn output_type(self) -> OutputType {
        match self {
            Self::Scalar(data_type) => OutputType::Scalar {
                data_type,
                nullable: true,
            },
            Self::Value => OutputType::Dynamic,
        }
    }

    pub(crate) fn declaration(self) -> OperandDeclaration {
        match self {
            Self::Scalar(_) => OperandDeclaration::Scalar,
            Self::Value => OperandDeclaration::Variant,
        }
    }
}

impl Binder<'_> {
    pub(super) fn parameter_name_work(
        &mut self,
        left: usize,
        right: usize,
    ) -> Result<(), QueryError> {
        self.work()?;
        let work = left.checked_add(right).ok_or(QueryError::StructureLimit)?;
        if let Some(budget) = &mut self.budget {
            budget.charge(Resource::Steps, work as u64)?;
        }
        Ok(())
    }

    pub(super) fn bind_parameters(
        &mut self,
        declarations: &[tablecraft_sql::query::Parameter],
    ) -> Result<Vec<Parameter>, QueryError> {
        if declarations.len() > crate::profile::MAX_PARAMETERS {
            return Err(QueryError::StructureLimit);
        }
        self.charge(declarations.len() * size_of::<Parameter>())?;
        let mut parameters: Vec<Parameter> = Vec::new();
        parameters
            .try_reserve_exact(declarations.len())
            .map_err(|_| QueryError::Allocation)?;
        for parameter in declarations {
            let text = parameter.name.as_str();
            self.parameter_name_work(text.len(), text.len())?;
            self.charge(text.len())?;
            // NO_CLONE: A prepared parameter scope outlives the caller's editable
            // AST. SchemaName owns its captured spelling independently of it.
            let mut owned = String::new();
            owned
                .try_reserve_exact(text.len())
                .map_err(|_| QueryError::Allocation)?;
            owned.push_str(text);
            let name = SchemaName::new(owned)?;
            for previous in &parameters {
                self.parameter_name_work(previous.name.as_str().len(), name.as_str().len())?;
                if PARAMETER_NAMES.equals(previous.name.as_str(), name.as_str()) {
                    return Err(QueryError::AmbiguousName);
                }
            }
            let data_type = resolve_parameter_type(&parameter.data_type)?;
            parameters.push(Parameter { name, data_type });
        }
        Ok(parameters)
    }
}

/// Bind only original declarations, without relation metadata or row access.
/// The actual allocations and declaration traversal consume the caller's pool.
pub(crate) fn bind_declared_parameters<'a>(
    declarations: &[tablecraft_sql::query::Parameter],
    source: &'a dyn Source,
    budget: &'a mut ResourceBudget,
    cancelled: &'a dyn Fn() -> bool,
) -> Result<Vec<Parameter>, QueryError> {
    super::mutation_parameters::admit(declarations, Some(budget), cancelled)?;
    let mut binder = Binder::mutation(source, budget, cancelled);
    binder.bind_parameters(declarations)
}

/// Resolve a parsed Access declaration using the same rules as query binding.
/// This performs no row reads, source binding, prompting or value conversion.
/// Names, declaration counts and operation budgets remain the caller's checks.
pub fn resolve_parameter_type(data_type: &DataType) -> Result<ParameterType, QueryError> {
    Ok(resolve_parameter_declaration(data_type)?.parameter_type())
}
