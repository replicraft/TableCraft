//! Nominal inner profiles select one shared grammar without calling old intents.
use super::{Data, Error, SourceData, SourceView, View};
use crate::transaction::intent::{
    constant_original as constant, delete_original as delete, relational_original as relational,
    select_original as select, update_original as update,
};
use crate::{QueryDefinitionReplacementBody as Ordinary, QueryRelationalReplacementBody as Body};
use tablecraft_core::limits::ResourceBudget;

const INNER_MAGIC: &[u8; 8] = b"TCRB0001";
const INNER_PREFIX: &[u8; 4] = b"TCRB";
pub(super) const SELECT: u16 = 1;
pub(super) const UPDATE: u16 = 2;
pub(super) const DELETE: u16 = 3;
pub(super) const CONSTANT: u16 = 4;
pub(super) const RELATIONAL: u16 = 5;

struct Select(select::Data);
struct Update(update::Data);
struct Delete(delete::Data);
struct Constant(constant::Data);
struct Relational(relational::Data);

impl select::Original for Select {
    const MAGIC: &'static [u8; 8] = INNER_MAGIC;
    const PREFIX: &'static [u8; 4] = INNER_PREFIX;
    const PROFILE: u16 = SELECT;
    const BODY_KIND: u16 = SELECT;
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

impl update::Original for Update {
    const MAGIC: &'static [u8; 8] = INNER_MAGIC;
    const PREFIX: &'static [u8; 4] = INNER_PREFIX;
    const PROFILE: u16 = UPDATE;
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

impl delete::Original for Delete {
    const MAGIC: &'static [u8; 8] = INNER_MAGIC;
    const PREFIX: &'static [u8; 4] = INNER_PREFIX;
    const PROFILE: u16 = DELETE;
    const BODY_KIND: u16 = DELETE;
    fn admits_query_id(_id: i32) -> bool {
        true
    }
    fn from_data(data: delete::Data) -> Self {
        Self(data)
    }
}

impl constant::Original for Constant {
    const MAGIC: &'static [u8; 8] = INNER_MAGIC;
    const PROFILE: u16 = CONSTANT;
    const BODY_KIND: u16 = CONSTANT;
    fn admits_query_id(_id: i32) -> bool {
        true
    }
    fn from_data(data: constant::Data) -> Self {
        Self(data)
    }
}

impl relational::Original for Relational {
    const MAGIC: &'static [u8; 8] = INNER_MAGIC;
    const PREFIX: &'static [u8; 4] = INNER_PREFIX;
    const PROFILE: u16 = RELATIONAL;
    fn admits_query_id(_id: i32) -> bool {
        true
    }
    fn view(&self) -> relational::View<'_> {
        relational::View {
            declaration: &self.0.declaration,
            occurrences: &self.0.occurrences,
            bindings: &self.0.bindings,
            native_id: self.0.native_id,
            before_length: self.0.before_length,
            before_binding: &self.0.before_binding,
        }
    }
    fn from_data(data: relational::Data) -> Self {
        Self(data)
    }
}

pub(super) fn tag(body: &Body) -> u16 {
    match body {
        Body::Ordinary(Ordinary::Select(_)) => SELECT,
        Body::Ordinary(Ordinary::Update(_)) => UPDATE,
        Body::Ordinary(Ordinary::Delete(_)) => DELETE,
        Body::Ordinary(Ordinary::Constant(_)) => CONSTANT,
        Body::RelationalSelect(_) => RELATIONAL,
    }
}

fn single<'a>(view: &View<'a>) -> Result<(i32, u32, &'a [Option<u16>]), Error> {
    match view.source {
        SourceView::Single {
            native_id,
            definition_page,
            numbers,
        } => Ok((native_id, definition_page, numbers)),
        _ => Err(Error::InvalidRecord),
    }
}

fn select_view<'a>(
    view: &'a View<'a>,
    declaration: &'a crate::NativeSelectQueryDeclaration,
) -> Result<select::View<'a>, Error> {
    let (source_id, source_definition, numbers) = single(view)?;
    Ok(select::View {
        declaration,
        numbers,
        native_id: view.native_id,
        source_id,
        source_definition,
        before_length: view.before_length,
        before_binding: view.before_binding,
    })
}

fn update_view<'a>(
    view: &'a View<'a>,
    declaration: &'a crate::NativeUpdateQueryDeclaration,
) -> Result<update::View<'a>, Error> {
    let (source_id, source_definition, numbers) = single(view)?;
    if !numbers.is_empty() {
        return Err(Error::InvalidRecord);
    }
    Ok(update::View {
        declaration,
        native_id: view.native_id,
        source_id,
        source_definition,
        before_length: view.before_length,
        before_binding: view.before_binding,
    })
}

fn delete_view<'a>(
    view: &'a View<'a>,
    declaration: &'a crate::NativeDeleteQueryDeclaration,
) -> Result<delete::View<'a>, Error> {
    let (source_id, source_definition, numbers) = single(view)?;
    if !numbers.is_empty() {
        return Err(Error::InvalidRecord);
    }
    Ok(delete::View {
        declaration,
        native_id: view.native_id,
        source_id,
        source_definition,
        before_length: view.before_length,
        before_binding: view.before_binding,
    })
}

fn constant_view<'a>(
    view: &'a View<'a>,
    declaration: &'a crate::NativeConstantQueryDeclaration,
) -> Result<constant::View<'a>, Error> {
    if !matches!(view.source, SourceView::SourceFree) {
        return Err(Error::InvalidRecord);
    }
    Ok(constant::View {
        declaration,
        native_id: view.native_id,
        before_length: view.before_length,
        before_binding: view.before_binding,
    })
}

fn relational_view<'a>(
    view: &'a View<'a>,
    declaration: &'a crate::NativeRelationalSelectDeclaration,
) -> Result<relational::View<'a>, Error> {
    let SourceView::Relational {
        occurrences,
        bindings,
    } = view.source
    else {
        return Err(Error::InvalidRecord);
    };
    Ok(relational::View {
        declaration,
        occurrences,
        bindings,
        native_id: view.native_id,
        before_length: view.before_length,
        before_binding: view.before_binding,
    })
}

pub(super) fn validate(
    view: &View<'_>,
    budget: &mut ResourceBudget,
    cancelled: &dyn Fn() -> bool,
) -> Result<(), Error> {
    match view.body {
        Body::Ordinary(Ordinary::Select(body)) => {
            select::validate::<Select>(&select_view(view, body)?, budget, cancelled)
                .map_err(Error::from)
        }
        Body::Ordinary(Ordinary::Update(body)) => {
            update::validate::<Update>(&update_view(view, body)?, budget, cancelled)
                .map_err(Error::from)
        }
        Body::Ordinary(Ordinary::Delete(body)) => {
            delete::validate::<Delete>(&delete_view(view, body)?, budget, cancelled)
                .map_err(Error::from)
        }
        Body::Ordinary(Ordinary::Constant(body)) => {
            constant::validate::<Constant>(&constant_view(view, body)?, budget, cancelled)
                .map_err(Error::from)
        }
        Body::RelationalSelect(body) => {
            relational::validate::<Relational>(&relational_view(view, body)?, budget, cancelled)
                .map_err(Error::from)
        }
    }
}

pub(super) fn encode(
    view: &View<'_>,
    budget: &mut ResourceBudget,
    cancelled: &dyn Fn() -> bool,
) -> Result<Vec<u8>, Error> {
    match view.body {
        Body::Ordinary(Ordinary::Select(body)) => {
            select::encode::<Select>(select_view(view, body)?, budget, cancelled)
                .map_err(Error::from)
        }
        Body::Ordinary(Ordinary::Update(body)) => {
            update::encode::<Update>(update_view(view, body)?, budget, cancelled)
                .map_err(Error::from)
        }
        Body::Ordinary(Ordinary::Delete(body)) => {
            delete::encode::<Delete>(delete_view(view, body)?, budget, cancelled)
                .map_err(Error::from)
        }
        Body::Ordinary(Ordinary::Constant(body)) => {
            let value = constant_view(view, body)?;
            constant::validate::<Constant>(&value, budget, cancelled)?;
            constant::encode_validated::<Constant>(value, budget, cancelled).map_err(Error::from)
        }
        Body::RelationalSelect(body) => {
            relational::encode::<Relational>(relational_view(view, body)?, budget, cancelled)
                .map_err(Error::from)
        }
    }
}

pub(super) fn decode(
    tag: u16,
    bytes: &[u8],
    budget: &mut ResourceBudget,
    cancelled: &dyn Fn() -> bool,
) -> Result<Data, Error> {
    match tag {
        SELECT => {
            let Select(value) = select::decode::<Select>(bytes, budget, cancelled)?;
            Ok(Data {
                body: Body::Ordinary(Ordinary::Select(value.declaration)),
                source: SourceData::Single {
                    native_id: value.source_id,
                    definition_page: value.source_definition,
                    numbers: value.numbers,
                },
                native_id: value.native_id,
                before_length: value.before_length,
                before_binding: value.before_binding,
            })
        }
        UPDATE => {
            let Update(value) = update::decode::<Update>(bytes, budget, cancelled)?;
            Ok(Data {
                body: Body::Ordinary(Ordinary::Update(value.declaration)),
                source: SourceData::Single {
                    native_id: value.source_id,
                    definition_page: value.source_definition,
                    numbers: Vec::new(),
                },
                native_id: value.native_id,
                before_length: value.before_length,
                before_binding: value.before_binding,
            })
        }
        DELETE => {
            let Delete(value) = delete::decode::<Delete>(bytes, budget, cancelled)?;
            Ok(Data {
                body: Body::Ordinary(Ordinary::Delete(value.declaration)),
                source: SourceData::Single {
                    native_id: value.source_id,
                    definition_page: value.source_definition,
                    numbers: Vec::new(),
                },
                native_id: value.native_id,
                before_length: value.before_length,
                before_binding: value.before_binding,
            })
        }
        CONSTANT => {
            let Constant(value) = constant::decode::<Constant>(bytes, budget, cancelled)?;
            Ok(Data {
                body: Body::Ordinary(Ordinary::Constant(value.declaration)),
                source: SourceData::SourceFree,
                native_id: value.native_id,
                before_length: value.before_length,
                before_binding: value.before_binding,
            })
        }
        RELATIONAL => {
            let Relational(value) = relational::decode::<Relational>(bytes, budget, cancelled)?;
            Ok(Data {
                body: Body::RelationalSelect(value.declaration),
                source: SourceData::Relational {
                    occurrences: value.occurrences,
                    bindings: value.bindings,
                },
                native_id: value.native_id,
                before_length: value.before_length,
                before_binding: value.before_binding,
            })
        }
        _ => Err(Error::InvalidRecord),
    }
}
