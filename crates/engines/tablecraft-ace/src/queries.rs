mod attribute;
mod columns;
mod metadata;
pub(crate) mod parameter_prompt;
#[cfg(all(feature = "journal", feature = "ace16-create"))]
pub use parameter_prompt::encode_query_parameter_prompt;
pub use parameter_prompt::{QueryParameterPromptError, decode_query_parameter_prompt};
mod read;
mod record;
pub use attribute::QueryAttribute;
pub use metadata::{SavedQueryDefinition, SavedQueryRow};
pub use read::read_saved_query_definition;

#[cfg(feature = "journal")]
mod expression_edit;
#[cfg(feature = "journal")]
pub use expression_edit::{
    NativeQueryExpressionEditsPlan, OwnedQueryFragmentExpressionEdit, QueryExpressionEditsError,
    QueryFragmentExpressionEdit, query_expression_replacement_prefers_inline,
};

#[cfg(feature = "journal")]
mod fitting;
#[cfg(feature = "journal")]
pub use fitting::{NativeQueryExpressionPlan, QueryExpressionError};

#[cfg(all(feature = "journal", feature = "ace16-create"))]
pub(crate) mod creation;
#[cfg(all(feature = "journal", feature = "ace16-create"))]
pub use creation::{
    NativeQueryCreationCandidate, NativeQueryStorageChange, QueryCreationDefinition,
    QueryCreationError,
};

#[cfg(feature = "journal")]
pub(crate) mod local_select;
#[cfg(all(feature = "journal", feature = "ace16-create"))]
pub use creation::local_select::{
    LocalSelectQueryCreationDefinition, NativeLocalSelectQueryCreationCandidate,
};
#[cfg(feature = "journal")]
pub use local_select::{
    LocalSelectField, LocalSelectProjection, NativeLocalSelectProjection,
    NativeLocalSelectProjectionKind,
};

#[cfg(feature = "journal")]
pub(crate) mod relational_select;
#[cfg(all(feature = "journal", feature = "ace16-create"))]
pub use creation::relational_select::{
    NativeRelationalSelectQueryCreationCandidate, RelationalSelectQueryCreationDefinition,
};
#[cfg(feature = "journal")]
pub use relational_select::{
    NativeRelationalProjectionBinding, NativeRelationalSelectDeclaration,
    NativeRelationalSelectNode, NativeRelationalSelectSource, NativeRelationalSourceObservation,
    RelationalSelectJoinKind, RelationalSelectQueryNode, RelationalSelectQuerySpec,
};

#[cfg(feature = "journal")]
pub(crate) mod select;
#[cfg(all(feature = "journal", feature = "ace16-create"))]
pub use creation::select::{NativeSelectQueryCreationCandidate, SelectQueryCreationDefinition};
#[cfg(feature = "journal")]
pub use select::{
    NativeSelectQueryDeclaration, NativeSelectQueryParameter, NativeSelectQueryProjection,
    NativeSelectQuerySort, SelectQueryDistinct, SelectQueryParameter, SelectQueryParameterType,
    SelectQueryPredicate, SelectQueryProjection, SelectQuerySort, SelectQuerySource,
    SelectQuerySpec, SelectQueryTop,
};

#[cfg(feature = "journal")]
pub(crate) mod select_flags;

#[cfg(feature = "journal")]
mod definition;
#[cfg(feature = "journal")]
pub use definition::QueryDefinitionReplacementBody;

#[cfg(all(feature = "journal", feature = "ace16-create"))]
pub(crate) mod replacement;
#[cfg(all(feature = "journal", feature = "ace16-create"))]
pub use replacement::{
    NativeQueryDefinitionReplacementCandidate, NativeSelectQueryReplacementCandidate,
    QueryDefinitionReplacementDefinition, QueryDefinitionReplacementError, QueryReplacementError,
    SelectQueryReplacementDefinition,
};

#[cfg(feature = "journal")]
mod relational_replacement;
#[cfg(feature = "journal")]
pub use relational_replacement::QueryRelationalReplacementBody;
#[cfg(all(feature = "journal", feature = "ace16-create"))]
pub use replacement::relational::{
    NativeQueryRelationalReplacementCandidate, NativeQueryRelationalReplacementSources,
    QueryRelationalReplacementDefinition,
};

#[cfg(feature = "journal")]
pub(crate) mod update;
#[cfg(all(feature = "journal", feature = "ace16-create"))]
pub use creation::update::{NativeUpdateQueryCreationCandidate, UpdateQueryCreationDefinition};
#[cfg(feature = "journal")]
pub use update::{
    NativeUpdateQueryAssignment, NativeUpdateQueryDeclaration, UpdateQueryAssignment,
    UpdateQuerySpec,
};

#[cfg(feature = "journal")]
pub(crate) mod delete;
#[cfg(all(feature = "journal", feature = "ace16-create"))]
pub use creation::delete::{DeleteQueryCreationDefinition, NativeDeleteQueryCreationCandidate};
#[cfg(feature = "journal")]
pub use delete::{DeleteQuerySpec, DeleteQueryTargets, NativeDeleteQueryDeclaration};

#[cfg(feature = "journal")]
pub(crate) mod constant;
#[cfg(feature = "journal")]
pub use constant::NativeConstantQueryDeclaration;
#[cfg(all(feature = "journal", feature = "ace16-create"))]
pub use replacement::body::NativeQueryBodyReplacementCandidate;

#[cfg(all(feature = "journal", feature = "ace16-create"))]
pub use replacement::preservation::NativeQueryBodyPreservationCandidate;
