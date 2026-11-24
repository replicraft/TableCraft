//! Actual nominal plan ownership behind the existing consuming SQL capability.
use crate::{Error, SavedQueryBodyKind, controls::check};
use bytes::Bytes;
use tablecraft_ace::RecoverableNativeQueryExpressionEditsPlan;
#[cfg(feature = "ace16-create")]
use tablecraft_ace::{
    QueryDefinitionReplacementBody, QueryRelationalReplacementBody,
    RecoverableNativeQueryRelationalReplacementPlan,
};
use tablecraft_core::limits::{Resource, ResourceBudget};

#[cfg(feature = "ace16-create")]
const COMPARISON_CHUNK_BYTES: usize = 16 * 1024;

#[cfg_attr(
    feature = "ace16-create",
    expect(
        clippy::large_enum_variant,
        reason = "One plan lives inside the already boxed review State; boxing its body again adds an allocation and enlarges body reviews. Plans are not stored in a collection."
    )
)]
pub(in crate::editing) enum Plan {
    Expression(RecoverableNativeQueryExpressionEditsPlan),
    #[cfg(feature = "ace16-create")]
    Body(RecoverableNativeQueryRelationalReplacementPlan),
}

impl Plan {
    pub(in crate::editing) fn before_bytes(&self) -> &[u8] {
        match self {
            Self::Expression(plan) => plan.before_bytes(),
            #[cfg(feature = "ace16-create")]
            Self::Body(plan) => plan.before_bytes(),
        }
    }

    pub(in crate::editing) fn after_bytes(&self) -> &[u8] {
        match self {
            Self::Expression(plan) => plan.after_bytes(),
            #[cfg(feature = "ace16-create")]
            Self::Body(plan) => plan.after_bytes(),
        }
    }

    pub(super) fn name(&self) -> &str {
        match self {
            Self::Expression(plan) => plan.query(),
            #[cfg(feature = "ace16-create")]
            Self::Body(plan) => plan.intent().name(),
        }
    }

    pub(super) fn native_id(&self) -> i32 {
        match self {
            Self::Expression(plan) => plan.native_id(),
            #[cfg(feature = "ace16-create")]
            Self::Body(plan) => plan.native_query_id(),
        }
    }

    pub(super) fn body_kind(&self) -> SavedQueryBodyKind {
        match self {
            Self::Expression(_) => SavedQueryBodyKind::Read,
            #[cfg(feature = "ace16-create")]
            Self::Body(plan) => match plan.intent().body() {
                QueryRelationalReplacementBody::RelationalSelect(_) => SavedQueryBodyKind::Read,
                QueryRelationalReplacementBody::Ordinary(body) => match body {
                    QueryDefinitionReplacementBody::Constant(_)
                    | QueryDefinitionReplacementBody::Select(_) => SavedQueryBodyKind::Read,
                    QueryDefinitionReplacementBody::Update(_) => SavedQueryBodyKind::Update,
                    QueryDefinitionReplacementBody::Delete(_) => SavedQueryBodyKind::Delete,
                },
            },
        }
    }

    pub(super) fn changed(
        &self,
        native: &mut ResourceBudget,
        cancelled: &dyn Fn() -> bool,
    ) -> Result<bool, Error> {
        check(cancelled)?;
        native.charge(Resource::Steps, 1)?;
        match self {
            Self::Expression(plan) => Ok(plan.changed()),
            #[cfg(feature = "ace16-create")]
            Self::Body(_) => {
                let before = self.before_bytes();
                let after = self.after_bytes();
                if before.len() != after.len() {
                    return Ok(true);
                }
                for (before, after) in before
                    .chunks(COMPARISON_CHUNK_BYTES)
                    .zip(after.chunks(COMPARISON_CHUNK_BYTES))
                {
                    check(cancelled)?;
                    native.charge(Resource::Steps, before.len() as u64)?;
                    if before != after {
                        return Ok(true);
                    }
                }
                Ok(false)
            }
        }
    }

    pub(super) fn expected(
        &self,
        native: &mut ResourceBudget,
        cancelled: &dyn Fn() -> bool,
    ) -> Result<Bytes, Error> {
        match self {
            Self::Expression(plan) => {
                super::super::reopen_image::capture(plan.after_bytes(), native, cancelled)
            }
            #[cfg(feature = "ace16-create")]
            Self::Body(plan) => {
                check(cancelled)?;
                Ok(plan.after_shared_bytes())
            }
        }
    }
}
