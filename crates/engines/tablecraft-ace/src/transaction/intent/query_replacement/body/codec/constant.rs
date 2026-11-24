//! Genuine source-absent signed-LONG declaration; no table placeholder exists.
use super::{CONSTANT_KIND, Error, FRAME_MAGIC, FRAME_PROFILE, Intent};
use crate::{
    InspectError, NativeConstantQueryDeclaration, QueryDefinitionReplacementBody,
    header::check,
    queries::{constant::validate_names, select::validation},
    transaction::intent::binding,
};
use tablecraft_core::{
    limits::{Resource, ResourceBudget},
    values::LegacyDateTime,
};

const TOTAL: usize = size_of::<[u8; 8]>();
const PROFILE: usize = TOTAL + size_of::<u32>();
const PRESENCE: usize = PROFILE + size_of::<u16>();
const BEFORE: usize = PRESENCE + size_of::<u16>();
const BINDING: usize = BEFORE + size_of::<u64>();
const QUERY: usize = BINDING + binding::DIGEST_BYTES;
const SOURCE: usize = QUERY + size_of::<i32>();
const DEFINITION: usize = SOURCE + size_of::<i32>();
const DATE: usize = DEFINITION + size_of::<u32>();
const FLAGS: usize = DATE + size_of::<u64>();
const KIND: usize = FLAGS + size_of::<u16>();
const VALUE: usize = KIND + size_of::<u16>();
const NAME: usize = VALUE + size_of::<i32>();
const ALIAS: usize = NAME + size_of::<u16>();
const RESERVED: usize = ALIAS + size_of::<u16>();
const HEADER: usize = RESERVED + size_of::<u32>();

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
    validate_names(declaration.name(), declaration.alias(), budget, cancelled)
        .map_err(data_error)?;
    for value in [declaration.name(), declaration.alias()] {
        u16::try_from(value.len()).map_err(|_| Error::InvalidRecord)?;
    }
    Ok(())
}

pub(super) fn encode(
    intent: &Intent,
    declaration: &NativeConstantQueryDeclaration,
    budget: &mut ResourceBudget,
    cancelled: &dyn Fn() -> bool,
) -> Result<Vec<u8>, Error> {
    validate(intent, declaration, budget, cancelled)?;
    let length = HEADER
        .checked_add(declaration.name().len())
        .and_then(|length| length.checked_add(declaration.alias().len()))
        .ok_or(Error::InvalidRecord)?;
    let total = u32::try_from(length).map_err(|_| Error::InvalidRecord)?;

    budget.charge_allocation(length as u64, 1)?;
    budget.charge(Resource::Steps, length as u64)?;
    let mut bytes = Vec::new();
    bytes
        .try_reserve_exact(length)
        .map_err(|_| InspectError::Allocation)?;
    bytes.extend_from_slice(FRAME_MAGIC);
    bytes.extend_from_slice(&total.to_le_bytes());
    bytes.extend_from_slice(&FRAME_PROFILE.to_le_bytes());
    bytes.extend_from_slice(&0_u16.to_le_bytes());
    bytes.extend_from_slice(&intent.before_length.to_le_bytes());
    bytes.extend_from_slice(&intent.before_binding);
    bytes.extend_from_slice(&intent.native_id.to_le_bytes());
    bytes.extend_from_slice(&0_i32.to_le_bytes());
    bytes.extend_from_slice(&0_u32.to_le_bytes());
    bytes.extend_from_slice(&declaration.captured_at().to_bits().to_le_bytes());
    bytes.extend_from_slice(&0_u16.to_le_bytes());
    bytes.extend_from_slice(&CONSTANT_KIND.to_le_bytes());
    bytes.extend_from_slice(&declaration.value().to_le_bytes());
    bytes.extend_from_slice(&(declaration.name().len() as u16).to_le_bytes());
    bytes.extend_from_slice(&(declaration.alias().len() as u16).to_le_bytes());
    bytes.extend_from_slice(&0_u32.to_le_bytes());
    bytes.extend_from_slice(declaration.name().as_bytes());
    bytes.extend_from_slice(declaration.alias().as_bytes());
    check(budget, cancelled)?;
    Ok(bytes)
}

pub(super) fn decode(
    bytes: &[u8],
    budget: &mut ResourceBudget,
    cancelled: &dyn Fn() -> bool,
) -> Result<Intent, Error> {
    check(budget, cancelled)?;
    if bytes.len() < HEADER || u32::try_from(bytes.len()).is_err() {
        return Err(Error::InvalidRecord);
    }
    budget.charge(Resource::Steps, bytes.len() as u64)?;
    if bytes.get(..FRAME_MAGIC.len()) != Some(FRAME_MAGIC)
        || u32::from_le_bytes(read(bytes, TOTAL)?) as usize != bytes.len()
        || u16::from_le_bytes(read(bytes, PROFILE)?) != FRAME_PROFILE
        || u16::from_le_bytes(read(bytes, PRESENCE)?) != 0
        || i32::from_le_bytes(read(bytes, SOURCE)?) != 0
        || u32::from_le_bytes(read(bytes, DEFINITION)?) != 0
        || u16::from_le_bytes(read(bytes, FLAGS)?) != 0
        || u16::from_le_bytes(read(bytes, KIND)?) != CONSTANT_KIND
        || u32::from_le_bytes(read(bytes, RESERVED)?) != 0
    {
        return Err(Error::InvalidRecord);
    }

    let before_length = u64::from_le_bytes(read(bytes, BEFORE)?);
    binding::retained_length(before_length)?;
    let captured_at = LegacyDateTime::from_bits(u64::from_le_bytes(read(bytes, DATE)?))
        .map_err(|_| Error::InvalidRecord)?;
    let name_length = usize::from(u16::from_le_bytes(read(bytes, NAME)?));
    let alias_length = usize::from(u16::from_le_bytes(read(bytes, ALIAS)?));
    let alias_at = HEADER
        .checked_add(name_length)
        .ok_or(Error::InvalidRecord)?;
    let end = alias_at
        .checked_add(alias_length)
        .ok_or(Error::InvalidRecord)?;
    if end != bytes.len() {
        return Err(Error::InvalidRecord);
    }
    let name = std::str::from_utf8(bytes.get(HEADER..alias_at).ok_or(Error::InvalidRecord)?)
        .map_err(|_| Error::InvalidRecord)?;
    let alias = std::str::from_utf8(bytes.get(alias_at..end).ok_or(Error::InvalidRecord)?)
        .map_err(|_| Error::InvalidRecord)?;
    validate_names(name, alias, budget, cancelled).map_err(data_error)?;

    // The entire borrowed frame is valid before either owned name is allocated.
    let declaration = NativeConstantQueryDeclaration::from_owned(
        own(name, budget, cancelled)?,
        own(alias, budget, cancelled)?,
        i32::from_le_bytes(read(bytes, VALUE)?),
        captured_at,
        budget,
        cancelled,
    )
    .map_err(data_error)?;
    Ok(Intent {
        body: QueryDefinitionReplacementBody::Constant(declaration),
        numbers: Vec::new(),
        native_id: i32::from_le_bytes(read(bytes, QUERY)?),
        source: None,
        before_length,
        before_binding: read(bytes, BINDING)?,
    })
}

fn own(
    value: &str,
    budget: &mut ResourceBudget,
    cancelled: &dyn Fn() -> bool,
) -> Result<String, Error> {
    check(budget, cancelled)?;
    budget.charge_allocation(value.len() as u64, 1)?;
    budget.charge(Resource::Steps, value.len() as u64)?;
    let mut result = String::new();
    result
        .try_reserve_exact(value.len())
        .map_err(|_| InspectError::Allocation)?;
    result.push_str(value);
    Ok(result)
}

fn read<const N: usize>(bytes: &[u8], offset: usize) -> Result<[u8; N], Error> {
    let end = offset.checked_add(N).ok_or(Error::InvalidRecord)?;
    bytes
        .get(offset..end)
        .ok_or(Error::InvalidRecord)?
        .try_into()
        .map_err(|_| Error::InvalidRecord)
}

fn data_error(error: validation::Error) -> Error {
    match error {
        validation::Error::Inspect(error) => Error::Inspect(error),
        validation::Error::Invalid => Error::InvalidRecord,
    }
}
