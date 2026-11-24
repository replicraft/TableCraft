//! Original TCAC15 reconstruction qualifies the same immutable checked V3 owner.
use super::{BinaryFieldAdditionIntentError as Error, NativeBinaryFieldAdditionIntent as Intent};
use crate::QualifiedUnadornedFieldAdditionRecovery;
use crate::{NativeImage, header::check, transaction::qualified_recovery::equal_image};
use std::io::Cursor;
use tablecraft_core::limits::ResourceBudget;
use tablecraft_io::journal::{CheckedV3, DurableStorage};
use tablecraft_model::CatalogScope;

impl Intent {
    /// Rebuild the bound SQL declaration from complete original bytes before effects.
    /// No SQL, clock, default expression or older action decoder is evaluated.
    ///
    /// # Errors
    /// Refuses stale bindings, native source/identity or whole AFTER mismatch,
    /// allocation failure, cumulative resource exhaustion and cancellation.
    pub fn qualify_retained_recovery<'a, J: DurableStorage>(
        self,
        checked: CheckedV3<'a, J>,
        scope: CatalogScope,
        budget: &mut ResourceBudget,
        cancelled: &dyn Fn() -> bool,
    ) -> Result<QualifiedUnadornedFieldAdditionRecovery<'a, J>, Error> {
        let _span = tracing::debug_span!("native.binary_field_addition.qualify_v3").entered();
        check(budget, cancelled)?;
        self.verify_before(checked.before_bytes(), budget, cancelled)?;
        let image = NativeImage::capture_retained(
            &mut Cursor::new(checked.before_bytes()),
            scope,
            budget,
            cancelled,
        )?;
        let (effect, _) = self.rebuild_verified(image, budget, cancelled)?;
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
        Ok(QualifiedUnadornedFieldAdditionRecovery::from_native_qualification(checked))
    }
}
