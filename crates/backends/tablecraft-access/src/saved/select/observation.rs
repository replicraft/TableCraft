//! Metadata-only semantic comparison using the same full-model readback owner.
use super::SavedSelectQueryDeclarationError;
use crate::saved::{SavedRead, SavedReadError, context::Context, declaration};
use std::fmt::{self, Write};
use tablecraft_core::limits::{Resource, ResourceBudget};
use tablecraft_sql::{ParseLimits, ParsedQuery, query::Query};

struct ComparisonWork<'a, 'b> {
    context: &'a mut Context<'b>,
    bytes: usize,
    error: Option<SavedReadError>,
}

impl Write for ComparisonWork<'_, '_> {
    fn write_str(&mut self, text: &str) -> fmt::Result {
        if self.error.is_some() {
            return Err(fmt::Error);
        }
        let result = (|| {
            self.context.check()?;
            self.bytes = self
                .bytes
                .checked_add(text.len())
                .filter(|bytes| *bytes <= self.context.limits.max_bytes)
                .ok_or(SavedReadError::SyntaxLimit)?;
            self.context
                .budget
                .charge(Resource::Steps, text.len() as u64)?;
            Ok::<_, SavedReadError>(())
        })();
        if let Err(error) = result {
            self.error = Some(error);
            return Err(fmt::Error);
        }
        Ok(())
    }
}

fn pay(query: &Query, context: &mut Context<'_>) -> Result<(), SavedSelectQueryDeclarationError> {
    let mut work = ComparisonWork {
        context,
        bytes: 0,
        error: None,
    };
    let formatted = write!(work, "{query}");
    if let Some(error) = work.error {
        return Err(error.into());
    }
    formatted.map_err(|_| SavedSelectQueryDeclarationError::Roundtrip)
}

/// Compare an actually parsed authored original with a reconstructed native read.
/// This shares replacement's complete statement and ordered semantic parameter
/// comparison. It never binds sources, executes queries, captures a clock or plans a write.
///
/// # Errors
/// Returns the actual syntax/resource/cancellation error from the shared owner.
pub fn saved_select_original_matches(
    original: &ParsedQuery,
    actual: &SavedRead,
    limits: ParseLimits,
    syntax: &mut ResourceBudget,
    cancelled: &dyn Fn() -> bool,
) -> Result<bool, SavedSelectQueryDeclarationError> {
    let _span = tracing::debug_span!("access.saved_query.observe_original").entered();
    let mut context = Context::new(syntax, cancelled, limits);
    // Both models come from bounded owning constructors. Stream formatting only
    // pays their complete node/text comparison work; no rendered copy is retained.
    pay(original.query(), &mut context)?;
    pay(actual.query(), &mut context)?;
    declaration::matches(original.query(), actual.query(), &mut context)
        .map_err(SavedSelectQueryDeclarationError::from)
}

#[cfg(test)]
mod tests;
