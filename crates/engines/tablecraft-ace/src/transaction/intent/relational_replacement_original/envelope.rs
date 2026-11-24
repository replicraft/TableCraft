//! Exact outer framing is complete before the one selected inner decoder runs.
use super::{Data, Error, View, payload};
use crate::{InspectError, header::check};
use tablecraft_core::limits::{Resource, ResourceBudget};

const MAGIC: &[u8; 8] = b"TCQR0004";
const PREFIX: &[u8; 4] = b"TCQR";
const TOTAL: usize = MAGIC.len();
const PROFILE: usize = TOTAL + size_of::<u32>();
const TAG: usize = PROFILE + size_of::<u16>();
const PAYLOAD_LENGTH: usize = TAG + size_of::<u16>();
const RESERVED: usize = PAYLOAD_LENGTH + size_of::<u32>();
const HEADER: usize = RESERVED + size_of::<u32>();
const VERSION: u16 = 4;

pub(in crate::transaction::intent) fn encode(
    view: View<'_>,
    budget: &mut ResourceBudget,
    cancelled: &dyn Fn() -> bool,
) -> Result<Vec<u8>, Error> {
    check(budget, cancelled)?;
    let tag = payload::tag(view.body);
    let mut bytes = payload::encode(&view, budget, cancelled)?;
    let payload_length = u32::try_from(bytes.len()).map_err(|_| Error::InvalidRecord)?;
    let length = bytes
        .len()
        .checked_add(HEADER)
        .ok_or(Error::InvalidRecord)?;
    let total = u32::try_from(length).map_err(|_| Error::InvalidRecord)?;
    check(budget, cancelled)?;
    budget.charge_allocation(HEADER as u64, 1)?;
    budget.charge(Resource::Steps, length as u64)?;
    bytes
        .try_reserve_exact(HEADER)
        .map_err(|_| InspectError::Allocation)?;
    bytes.resize(length, 0);
    bytes.copy_within(..payload_length as usize, HEADER);
    bytes[..MAGIC.len()].copy_from_slice(MAGIC);
    bytes[TOTAL..PROFILE].copy_from_slice(&total.to_le_bytes());
    bytes[PROFILE..TAG].copy_from_slice(&VERSION.to_le_bytes());
    bytes[TAG..PAYLOAD_LENGTH].copy_from_slice(&tag.to_le_bytes());
    bytes[PAYLOAD_LENGTH..RESERVED].copy_from_slice(&payload_length.to_le_bytes());
    bytes[RESERVED..HEADER].fill(0);
    check(budget, cancelled)?;
    Ok(bytes)
}

pub(in crate::transaction::intent) fn decode(
    bytes: &[u8],
    budget: &mut ResourceBudget,
    cancelled: &dyn Fn() -> bool,
) -> Result<Data, Error> {
    check(budget, cancelled)?;
    if bytes.get(..MAGIC.len()) != Some(MAGIC) {
        return Err(if bytes.starts_with(PREFIX) {
            Error::UnsupportedVersion
        } else {
            Error::InvalidRecord
        });
    }
    if bytes.len() < HEADER || u32::try_from(bytes.len()).is_err() {
        return Err(Error::InvalidRecord);
    }
    budget.charge(Resource::Steps, HEADER as u64)?;
    let total = u32::from_le_bytes(read(bytes, TOTAL)?) as usize;
    let version = u16::from_le_bytes(read(bytes, PROFILE)?);
    let tag = u16::from_le_bytes(read(bytes, TAG)?);
    let length = u32::from_le_bytes(read(bytes, PAYLOAD_LENGTH)?) as usize;
    if total != bytes.len()
        || version != VERSION
        || !(payload::SELECT..=payload::RELATIONAL).contains(&tag)
        || u32::from_le_bytes(read(bytes, RESERVED)?) != 0
        || HEADER.checked_add(length) != Some(bytes.len())
    {
        return Err(Error::InvalidRecord);
    }
    payload::decode(tag, &bytes[HEADER..], budget, cancelled)
}

fn read<const N: usize>(bytes: &[u8], offset: usize) -> Result<[u8; N], Error> {
    let end = offset.checked_add(N).ok_or(Error::InvalidRecord)?;
    bytes
        .get(offset..end)
        .ok_or(Error::InvalidRecord)?
        .try_into()
        .map_err(|_| Error::InvalidRecord)
}
