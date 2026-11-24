//! Explicit TCQR2 body selection over the real shared payload codecs.
use super::{
    NativeQueryDefinitionReplacementIntent as Intent,
    QueryDefinitionReplacementIntentError as Error,
};
use crate::transaction::intent::{select_original as select, update_original as update};
use crate::{
    NativeSelectQueryDeclaration, NativeUpdateQueryDeclaration, QueryDefinitionReplacementBody,
    header::check,
};
use tablecraft_core::limits::ResourceBudget;

const FRAME_MAGIC: &[u8; 8] = b"TCQR0002";
const FRAME_PREFIX: &[u8; 4] = b"TCQR";
const FRAME_PROFILE: u16 = 2;
const BODY_KIND_AT: usize = select::BODY_KIND_AT;
const HEADER_BYTES: usize = select::HEADER_BYTES;
const SELECT_KIND: u16 = 1;
const UPDATE_KIND: u16 = 2;

struct SelectData(select::Data);
struct UpdateData(update::Data);

impl select::Original for SelectData {
    const MAGIC: &'static [u8; 8] = FRAME_MAGIC;
    const PREFIX: &'static [u8; 4] = FRAME_PREFIX;
    const PROFILE: u16 = FRAME_PROFILE;
    const BODY_KIND: u16 = SELECT_KIND;

    fn admits_query_id(_id: i32) -> bool {
        true
    }

    fn view(&self) -> select::View<'_> {
        select::View {
            declaration: &self.0.declaration,
            numbers: &self.0.numbers,
            native_id: self.0.native_id,
            source_id: self.0.source_id,
            source_definition: self.0.source_definition,
            before_length: self.0.before_length,
            before_binding: &self.0.before_binding,
        }
    }

    fn from_data(data: select::Data) -> Self {
        Self(data)
    }
}

impl update::Original for UpdateData {
    const MAGIC: &'static [u8; 8] = FRAME_MAGIC;
    const PREFIX: &'static [u8; 4] = FRAME_PREFIX;
    const PROFILE: u16 = FRAME_PROFILE;
    const FORMAT: update::layout::Format = update::layout::Format::Definition;

    fn admits_query_id(_id: i32) -> bool {
        true
    }

    fn view(&self) -> update::View<'_> {
        update::View {
            declaration: &self.0.declaration,
            native_id: self.0.native_id,
            source_id: self.0.source_id,
            source_definition: self.0.source_definition,
            before_length: self.0.before_length,
            before_binding: &self.0.before_binding,
        }
    }

    fn from_data(data: update::Data) -> Self {
        Self(data)
    }
}

fn select_view<'a>(
    intent: &'a Intent,
    declaration: &'a NativeSelectQueryDeclaration,
) -> select::View<'a> {
    select::View {
        declaration,
        numbers: &intent.numbers,
        native_id: intent.native_id,
        source_id: intent.source_id,
        source_definition: intent.source_definition,
        before_length: intent.before_length,
        before_binding: &intent.before_binding,
    }
}

fn update_view<'a>(
    intent: &'a Intent,
    declaration: &'a NativeUpdateQueryDeclaration,
) -> update::View<'a> {
    update::View {
        declaration,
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
    match &intent.body {
        QueryDefinitionReplacementBody::Constant(_) | QueryDefinitionReplacementBody::Delete(_) => {
            Err(Error::UnsupportedSource)
        }
        QueryDefinitionReplacementBody::Select(body) => {
            select::validate::<SelectData>(&select_view(intent, body), budget, cancelled)
                .map_err(select_error)
        }
        QueryDefinitionReplacementBody::Update(body) => {
            if !intent.numbers.is_empty() {
                return Err(Error::InvalidRecord);
            }
            update::validate::<UpdateData>(&update_view(intent, body), budget, cancelled)
                .map_err(update_error)
        }
    }
}

pub(super) fn encode(
    intent: &Intent,
    budget: &mut ResourceBudget,
    cancelled: &dyn Fn() -> bool,
) -> Result<Vec<u8>, Error> {
    match &intent.body {
        QueryDefinitionReplacementBody::Constant(_) | QueryDefinitionReplacementBody::Delete(_) => {
            Err(Error::UnsupportedSource)
        }
        QueryDefinitionReplacementBody::Select(body) => {
            select::encode::<SelectData>(select_view(intent, body), budget, cancelled)
                .map_err(select_error)
        }
        QueryDefinitionReplacementBody::Update(body) => {
            if !intent.numbers.is_empty() {
                return Err(Error::InvalidRecord);
            }
            update::encode::<UpdateData>(update_view(intent, body), budget, cancelled)
                .map_err(update_error)
        }
    }
}

pub(super) fn decode(
    bytes: &[u8],
    budget: &mut ResourceBudget,
    cancelled: &dyn Fn() -> bool,
) -> Result<Intent, Error> {
    check(budget, cancelled)?;
    if bytes.len() < HEADER_BYTES
        || u32::try_from(bytes.len()).is_err()
        || bytes.get(..FRAME_PREFIX.len()) != Some(FRAME_PREFIX)
    {
        return Err(Error::InvalidRecord);
    }
    if bytes.get(..FRAME_MAGIC.len()) != Some(FRAME_MAGIC) {
        return Err(Error::UnsupportedVersion);
    }
    let kind = u16::from_le_bytes(
        bytes[BODY_KIND_AT..BODY_KIND_AT + size_of::<u16>()]
            .try_into()
            .map_err(|_| Error::InvalidRecord)?,
    );
    match kind {
        SELECT_KIND => {
            let SelectData(data) =
                select::decode::<SelectData>(bytes, budget, cancelled).map_err(select_error)?;
            Ok(Intent {
                body: QueryDefinitionReplacementBody::Select(data.declaration),
                numbers: data.numbers,
                native_id: data.native_id,
                source_id: data.source_id,
                source_definition: data.source_definition,
                before_length: data.before_length,
                before_binding: data.before_binding,
            })
        }
        UPDATE_KIND => {
            let UpdateData(data) =
                update::decode::<UpdateData>(bytes, budget, cancelled).map_err(update_error)?;
            Ok(Intent {
                body: QueryDefinitionReplacementBody::Update(data.declaration),
                numbers: Vec::new(),
                native_id: data.native_id,
                source_id: data.source_id,
                source_definition: data.source_definition,
                before_length: data.before_length,
                before_binding: data.before_binding,
            })
        }
        _ => Err(Error::InvalidRecord),
    }
}

fn select_error(error: select::Error) -> Error {
    match error {
        select::Error::Inspect(error) => Error::Inspect(error),
        select::Error::Binding(error) => Error::Binding(error),
        select::Error::InvalidRecord => Error::InvalidRecord,
        select::Error::UnsupportedVersion => Error::UnsupportedVersion,
    }
}

fn update_error(error: update::Error) -> Error {
    match error {
        update::Error::Inspect(error) => Error::Inspect(error),
        update::Error::Binding(error) => Error::Binding(error),
        update::Error::InvalidRecord => Error::InvalidRecord,
        update::Error::UnsupportedVersion => Error::UnsupportedVersion,
    }
}
