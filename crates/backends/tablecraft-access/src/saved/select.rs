//! Paid SELECT declarations and exact readback shared by creation and replacement.
pub(super) mod lower;
mod observation;
pub(super) mod parameters;
pub(super) mod projection;
pub(super) mod readback;
mod source;
pub use observation::saved_select_original_matches;

use super::{SavedReadError, context::Context, render};
use tablecraft_ace::InspectError;
use tablecraft_core::limits::Resource;
use thiserror::Error;

/// Shared SELECT syntax, metadata and complete-model declaration failure.
/// This describes no nominal native creation or replacement proof.
#[derive(Debug, Error)]
pub enum SavedSelectQueryDeclarationError {
    /// Actual source metadata inspection or native caller resources failed.
    #[error(transparent)]
    Native(#[from] InspectError),
    /// Bounded SQL formatting, reconstruction, allocation or cancellation failed.
    #[error(transparent)]
    Metadata(#[from] SavedReadError),
    /// Owned syntax or parameter types are outside the local SELECT declaration.
    #[error("query is outside the one-table SELECT declaration profile")]
    Unsupported,
    /// A rendered leaf or complete fresh model differs from the supplied syntax.
    #[error("SELECT declaration does not retain the supplied owned model")]
    Roundtrip,
}

impl From<render::Error> for SavedSelectQueryDeclarationError {
    fn from(error: render::Error) -> Self {
        match error {
            render::Error::Metadata(error) => Self::Metadata(error),
            render::Error::Unsupported => Self::Unsupported,
            render::Error::Roundtrip => Self::Roundtrip,
        }
    }
}

fn vector<T>(
    count: usize,
    context: &mut Context<'_>,
) -> Result<Vec<T>, SavedSelectQueryDeclarationError> {
    context.check()?;
    context
        .budget
        .charge_allocation(count as u64, size_of::<T>() as u64)
        .map_err(SavedReadError::from)?;
    let mut result = Vec::new();
    result
        .try_reserve_exact(count)
        .map_err(|_| SavedReadError::Allocation)?;
    Ok(result)
}

fn comparison_text(
    text: &str,
    context: &mut Context<'_>,
) -> Result<(), SavedSelectQueryDeclarationError> {
    context.check()?;
    context
        .budget
        .charge(Resource::Steps, text.len() as u64)
        .map_err(SavedReadError::from)?;
    Ok(())
}
