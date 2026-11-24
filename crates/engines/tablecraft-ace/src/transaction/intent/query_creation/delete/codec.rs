//! Closed TCQC5 profile over the shared real DELETE declaration codec.
use super::{DeleteQueryCreationIntentError as Error, NativeDeleteQueryCreationIntent as Intent};
use crate::transaction::intent::{delete_original as delete, select_original};
use tablecraft_core::limits::ResourceBudget;

struct Creation(delete::Data);

impl delete::Original for Creation {
    const MAGIC: &'static [u8; 8] = b"TCQC0005";
    const PREFIX: &'static [u8; 4] = b"TCQC";
    const PROFILE: u16 = 5;
    const BODY_KIND: u16 = 0;

    fn admits_query_id(id: i32) -> bool {
        (i32::MIN + 1..0).contains(&id)
    }

    fn from_data(data: delete::Data) -> Self {
        Self(data)
    }
}

fn view(intent: &Intent) -> delete::View<'_> {
    delete::View {
        declaration: &intent.declaration,
        native_id: intent.native_id,
        source_id: intent.source_id,
        source_definition: intent.source_definition,
        before_length: intent.before_length,
        before_binding: &intent.before_binding,
    }
}

#[cfg(feature = "ace16-create")]
pub(super) fn validate(
    intent: &Intent,
    budget: &mut ResourceBudget,
    cancelled: &dyn Fn() -> bool,
) -> Result<(), Error> {
    delete::validate::<Creation>(&view(intent), budget, cancelled).map_err(error)
}

pub(super) fn encode(
    intent: &Intent,
    budget: &mut ResourceBudget,
    cancelled: &dyn Fn() -> bool,
) -> Result<Vec<u8>, Error> {
    delete::encode::<Creation>(view(intent), budget, cancelled).map_err(error)
}

pub(super) fn decode(
    bytes: &[u8],
    budget: &mut ResourceBudget,
    cancelled: &dyn Fn() -> bool,
) -> Result<Intent, Error> {
    let Creation(data) = delete::decode::<Creation>(bytes, budget, cancelled).map_err(error)?;
    Ok(Intent {
        declaration: data.declaration,
        native_id: data.native_id,
        source_id: data.source_id,
        source_definition: data.source_definition,
        before_length: data.before_length,
        before_binding: data.before_binding,
    })
}

fn error(error: select_original::Error) -> Error {
    match error {
        select_original::Error::Inspect(error) => Error::Inspect(error),
        select_original::Error::Binding(error) => Error::Binding(error),
        select_original::Error::InvalidRecord => Error::InvalidRecord,
        select_original::Error::UnsupportedVersion => Error::UnsupportedVersion,
    }
}
