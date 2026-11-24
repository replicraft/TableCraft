//! Bounded fresh ACE 16 database serialization, separate from edit authority.
mod add_column;
#[cfg(feature = "journal")]
mod add_table;
mod autonumber;
#[cfg(feature = "journal")]
mod binary_field_addition;
mod build;
mod column;
mod database;
#[cfg(feature = "journal")]
mod database_options;
#[cfg(feature = "journal")]
pub(crate) use database_options::FieldHistoryOffSource;
#[cfg(feature = "journal")]
mod declared_field_addition;
mod defaults;
pub(crate) mod definition;
#[cfg(feature = "journal")]
pub(crate) mod existing_fields;
#[cfg(feature = "journal")]
mod field_addition;
mod first_table;
mod input;
mod multiple;
mod native;
#[cfg(feature = "journal")]
pub(crate) mod ordinary_field;
mod primary;
pub(crate) mod profile;
pub(crate) mod properties;
pub(crate) mod record;
mod request;
mod stored_text;
#[cfg(feature = "journal")]
mod unadorned_field_addition;
mod variable;

pub use add_column::{AddColumnCandidate, AddColumnError};
#[cfg(feature = "journal")]
pub use add_column::{CreatedAddColumnCandidate, CreatedAddColumnError};
#[cfg(feature = "journal")]
pub use add_column::{
    CreatedDefaultZeroAddColumnCandidate, CreatedDefaultZeroAddColumnError,
    CreatedDefaultZeroColumnRequired, CreatedFieldAdditionSourcePurpose,
    FieldAdditionAfterOffCandidate, FieldAdditionAfterOffError,
    FieldAdditionAfterOffHistoryCandidate, FieldAdditionAfterOffHistoryError,
    FieldAdditionCandidate, FieldAdditionError, FieldAdditionSourceAvailability,
    FieldAdditionSourceError, FieldAdditionSourcePurpose, RepeatedDefaultZeroAddColumnCandidate,
};
#[cfg(feature = "journal")]
pub use add_table::{
    AddTableError, AddTablePlan, AddTableSourceCapabilities, AddTableSourceProfile,
    AuthoredAddTableSourceCapabilities, PopulatedAddTableError, PopulatedAddTablePlan,
    add_table_source_available, add_table_source_capabilities,
    authored_add_table_source_capabilities,
};
pub use column::CreateColumn;
pub use database::{
    CreatedDatabase, create_ace16_database, create_ace16_database_tables,
    create_ace16_int32_database, create_blank_ace16_database,
};
#[cfg(feature = "journal")]
pub use database_options::{
    DatabaseOptionsError, DatabaseOptionsSourceError, DatabaseOptionsSourcePurpose,
    FieldHistoryDatabaseOptionsCandidate, FieldHistoryDatabaseOptionsError,
    NativeDatabaseOptionsPlan,
};
pub use first_table::{
    FirstTableDefinition, FirstTableError, FirstTablePlan, first_table_source_available,
};
pub use multiple::CreateTable;
pub use request::CreateDatabaseError;

#[cfg(test)]
mod tests;

#[cfg(test)]
mod fixed_tests;

#[cfg(test)]
mod catalog_name_tests;

#[cfg(test)]
mod variable_tests;

#[cfg(test)]
mod capacity_tests;

#[cfg(test)]
mod property_tests;

#[cfg(test)]
mod default_tests;

#[cfg(test)]
mod primary_tests;

#[cfg(test)]
mod blank_tests;

#[cfg(test)]
mod description_tests;

#[cfg(feature = "journal")]
pub use field_addition::{RetainedFieldAdditionDefinition, RetainedFieldAdditionType};

#[cfg(feature = "journal")]
pub use declared_field_addition::DeclaredFieldAdditionDefinition;

#[cfg(feature = "journal")]
pub use unadorned_field_addition::UnadornedFieldAdditionDefinition;

#[cfg(feature = "journal")]
pub use binary_field_addition::BinaryFieldAdditionDefinition;
