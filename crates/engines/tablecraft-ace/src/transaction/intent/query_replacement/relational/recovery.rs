//! Fresh complete reconstruction qualifies the same checked V3 owner.
use super::{
    NativeQueryRelationalReplacementIntent as Intent,
    QueryRelationalReplacementIntentError as Error,
};
#[cfg(feature = "ace16-create")]
use crate::{NativeImage, transaction::qualified_recovery::equal_image};
use crate::{QualifiedNativeQueryBodyReplacementRecovery, header::check};
#[cfg(feature = "ace16-create")]
use std::io::Cursor;
use tablecraft_core::limits::ResourceBudget;
use tablecraft_io::journal::{CheckedV3, DurableStorage};
use tablecraft_model::CatalogScope;

impl Intent {
    /// Verify complete BEFORE, recapture its retained source and reconstruct the
    /// semantic definition, retained ID and complete AFTER before target effects.
    /// No clock, SQL execution, patched AFTER or other action decoder is used.
    ///
    /// # Errors
    /// Refuses binding/identity/source/image mismatch, allocation, cancellation
    /// and caller limits. Without native replacement support this returns UnsupportedSource.
    pub fn qualify_retained_recovery<'a, J: DurableStorage>(
        self,
        checked: CheckedV3<'a, J>,
        scope: CatalogScope,
        budget: &mut ResourceBudget,
        cancelled: &dyn Fn() -> bool,
    ) -> Result<QualifiedNativeQueryBodyReplacementRecovery<'a, J>, Error> {
        let _span =
            tracing::debug_span!("native.query_relational_replacement.recovery_qualify").entered();
        check(budget, cancelled)?;
        #[cfg(feature = "ace16-create")]
        {
            self.verify_before(checked.before_bytes(), budget, cancelled)?;
            let image = NativeImage::capture_retained(
                &mut Cursor::new(checked.before_bytes()),
                scope,
                budget,
                cancelled,
            )?;
            let (effect, _original) = self.reconstruct(image, budget, cancelled)?;
            equal_image(
                effect.before_bytes(),
                checked.before_bytes(),
                budget,
                cancelled,
            )?;
            equal_image(
                effect.after_bytes(),
                checked.after_bytes(),
                budget,
                cancelled,
            )?;
            check(budget, cancelled)?;
            Ok(QualifiedNativeQueryBodyReplacementRecovery::from_native_qualification(checked))
        }
        #[cfg(not(feature = "ace16-create"))]
        {
            let _ = (checked, scope);
            Err(Error::UnsupportedSource)
        }
    }
}
