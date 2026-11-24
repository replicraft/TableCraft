//! Inert complete bodies for the distinct selected-relational replacement profile.
use crate::{NativeRelationalSelectDeclaration, QueryDefinitionReplacementBody};
use tablecraft_core::values::LegacyDateTime;

/// Complete proposed data without changing any retained scalar-body language.
/// Neither arm grants native source qualification, execution or publication.
pub enum QueryRelationalReplacementBody {
    /// The actual shared Constant/one-source SELECT/UPDATE/DELETE data owner.
    Ordinary(QueryDefinitionReplacementBody),
    /// Distinct ordered local relations and the shared SELECT clause vocabulary.
    RelationalSelect(NativeRelationalSelectDeclaration),
}

impl QueryRelationalReplacementBody {
    /// Exact selected query name; this operation never renames it.
    pub fn name(&self) -> &str {
        match self {
            Self::Ordinary(body) => body.name(),
            Self::RelationalSelect(body) => body.name(),
        }
    }

    /// Caller-captured DateUpdate, never an engine clock observation.
    pub const fn captured_update(&self) -> LegacyDateTime {
        match self {
            Self::Ordinary(body) => body.captured_update(),
            Self::RelationalSelect(body) => body.captured_at(),
        }
    }
}
