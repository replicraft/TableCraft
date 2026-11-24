//! The actual selected native plan, without fabricated common scalar facts.
use tablecraft_ace::{
    NativeQueryStorageChange, RecoverableNativeDeleteQueryCreationPlan,
    RecoverableNativeLocalSelectQueryCreationPlan, RecoverableNativeQueryCreationPlan,
    RecoverableNativeRelationalSelectQueryCreationPlan, RecoverableNativeSelectQueryCreationPlan,
    RecoverableNativeUpdateQueryCreationPlan,
};
use tablecraft_core::values::LegacyDateTime;

/// Source-qualified creation selected positively from an owned query model.
/// No variant is constructed from wire data or arbitrary AFTER bytes.
pub enum SavedQueryCreationPlan {
    /// The existing source-free signed-LONG constant declaration.
    Constant(RecoverableNativeQueryCreationPlan),
    /// Direct fields and dynamic wildcards over one actual local table.
    Local(RecoverableNativeLocalSelectQueryCreationPlan),
    /// One local table with qualified clauses, expressions and declarations.
    Select(RecoverableNativeSelectQueryCreationPlan),
    /// All-source local SELECT relations with their distinct TCQC6 original.
    Relational(RecoverableNativeRelationalSelectQueryCreationPlan),
    /// Complete inert UPDATE metadata over one actual declared local source.
    Update(RecoverableNativeUpdateQueryCreationPlan),
    /// Complete inert DELETE metadata over one actual declared local source.
    Delete(RecoverableNativeDeleteQueryCreationPlan),
}

impl SavedQueryCreationPlan {
    /// Exact destination from the selected native original.
    pub fn name(&self) -> &str {
        match self {
            Self::Constant(plan) => plan.intent().name(),
            Self::Local(plan) => plan.intent().name(),
            Self::Select(plan) => plan.intent().name(),
            Self::Relational(plan) => plan.intent().name(),
            Self::Update(plan) => plan.intent().name(),
            Self::Delete(plan) => plan.intent().name(),
        }
    }

    /// Exact caller-captured catalog DATE.
    pub fn captured_at(&self) -> LegacyDateTime {
        match self {
            Self::Constant(plan) => plan.intent().captured_at(),
            Self::Local(plan) => plan.intent().captured_at(),
            Self::Select(plan) => plan.intent().captured_at(),
            Self::Relational(plan) => plan.intent().captured_at(),
            Self::Update(plan) => plan.intent().captured_at(),
            Self::Delete(plan) => plan.intent().captured_at(),
        }
    }

    /// Real allocated native query identity.
    pub fn native_query_id(&self) -> i32 {
        match self {
            Self::Constant(plan) => plan.native_query_id(),
            Self::Local(plan) => plan.native_query_id(),
            Self::Select(plan) => plan.native_query_id(),
            Self::Relational(plan) => plan.native_query_id(),
            Self::Update(plan) => plan.native_query_id(),
            Self::Delete(plan) => plan.native_query_id(),
        }
    }

    /// Actual technical storage effect selected by native construction.
    pub fn storage_change(&self) -> NativeQueryStorageChange {
        match self {
            Self::Constant(plan) => plan.storage_change(),
            Self::Local(plan) => plan.storage_change(),
            Self::Select(plan) => plan.storage_change(),
            Self::Relational(plan) => plan.storage_change(),
            Self::Update(plan) => plan.storage_change(),
            Self::Delete(plan) => plan.storage_change(),
        }
    }

    /// Complete immutable source image.
    pub fn before_bytes(&self) -> &[u8] {
        match self {
            Self::Constant(plan) => plan.before_bytes(),
            Self::Local(plan) => plan.before_bytes(),
            Self::Select(plan) => plan.before_bytes(),
            Self::Relational(plan) => plan.before_bytes(),
            Self::Update(plan) => plan.before_bytes(),
            Self::Delete(plan) => plan.before_bytes(),
        }
    }

    /// Complete independently proved replacement image.
    pub fn after_bytes(&self) -> &[u8] {
        match self {
            Self::Constant(plan) => plan.after_bytes(),
            Self::Local(plan) => plan.after_bytes(),
            Self::Select(plan) => plan.after_bytes(),
            Self::Relational(plan) => plan.after_bytes(),
            Self::Update(plan) => plan.after_bytes(),
            Self::Delete(plan) => plan.after_bytes(),
        }
    }
}
