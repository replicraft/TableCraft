//! TCQR3 keeps its closed nominal profile over shared source-free framing.
use super::{CONSTANT_KIND, Error, FRAME_MAGIC, FRAME_PROFILE, Intent, select_error};
use crate::transaction::intent::{binding, constant_original as constant};
use crate::{NativeConstantQueryDeclaration, QueryDefinitionReplacementBody, header::check};
use tablecraft_core::limits::ResourceBudget;

struct Frame(constant::Data);

impl constant::Original for Frame {
    const MAGIC: &'static [u8; 8] = FRAME_MAGIC;
    const PROFILE: u16 = FRAME_PROFILE;
    const BODY_KIND: u16 = CONSTANT_KIND;

    fn admits_query_id(_id: i32) -> bool {
        true
    }

    fn from_data(data: constant::Data) -> Self {
        Self(data)
    }
}

fn view<'a>(
    intent: &'a Intent,
    declaration: &'a NativeConstantQueryDeclaration,
) -> constant::View<'a> {
    constant::View {
        declaration,
        native_id: intent.native_id,
        before_length: intent.before_length,
        before_binding: &intent.before_binding,
    }
}

pub(super) fn validate(
    intent: &Intent,
    declaration: &NativeConstantQueryDeclaration,
    budget: &mut ResourceBudget,
    cancelled: &dyn Fn() -> bool,
) -> Result<(), Error> {
    check(budget, cancelled)?;
    binding::retained_length(intent.before_length)?;
    if intent.source.is_some() || !intent.numbers.is_empty() {
        return Err(Error::InvalidRecord);
    }
    constant::validate_declaration(declaration, budget, cancelled).map_err(select_error)
}

pub(super) fn encode(
    intent: &Intent,
    declaration: &NativeConstantQueryDeclaration,
    budget: &mut ResourceBudget,
    cancelled: &dyn Fn() -> bool,
) -> Result<Vec<u8>, Error> {
    validate(intent, declaration, budget, cancelled)?;
    constant::encode_validated::<Frame>(view(intent, declaration), budget, cancelled)
        .map_err(select_error)
}

pub(super) fn decode(
    bytes: &[u8],
    budget: &mut ResourceBudget,
    cancelled: &dyn Fn() -> bool,
) -> Result<Intent, Error> {
    let Frame(data) = constant::decode::<Frame>(bytes, budget, cancelled).map_err(select_error)?;
    Ok(Intent {
        body: QueryDefinitionReplacementBody::Constant(data.declaration),
        numbers: Vec::new(),
        native_id: data.native_id,
        source: None,
        before_length: data.before_length,
        before_binding: data.before_binding,
    })
}
