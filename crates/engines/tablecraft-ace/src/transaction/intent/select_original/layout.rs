//! Shared SELECT declaration frame; operation magic/profile remain nominal.
pub(super) const TOTAL: usize = size_of::<[u8; 8]>();
pub(super) const PROFILE_AT: usize = TOTAL + size_of::<u32>();
pub(super) const PRESENCE: usize = PROFILE_AT + size_of::<u16>();
pub(super) const BEFORE_LENGTH: usize = PRESENCE + size_of::<u16>();
pub(super) const BINDING: usize = BEFORE_LENGTH + size_of::<u64>();
pub(super) const QUERY_ID: usize = BINDING + super::binding::DIGEST_BYTES;
pub(super) const SOURCE_ID: usize = QUERY_ID + size_of::<i32>();
pub(super) const SOURCE_DEFINITION: usize = SOURCE_ID + size_of::<i32>();
pub(super) const DATE: usize = SOURCE_DEFINITION + size_of::<u32>();
pub(super) const PREDICATE: usize = DATE + size_of::<u64>();
pub(super) const RESERVED: usize = PREDICATE + size_of::<u16>();
pub(super) const TOP: usize = RESERVED + size_of::<u16>();
pub(super) const PARAMETERS: usize = TOP + size_of::<u32>();
pub(super) const PROJECTIONS: usize = PARAMETERS + size_of::<u32>();
pub(super) const GROUPS: usize = PROJECTIONS + size_of::<u32>();
pub(super) const SORTS: usize = GROUPS + size_of::<u32>();
pub(super) const WHERE_LENGTH: usize = SORTS + size_of::<u32>();
pub(super) const HAVING_LENGTH: usize = WHERE_LENGTH + size_of::<u32>();
pub(super) const NAME_LENGTH: usize = HAVING_LENGTH + size_of::<u32>();
pub(super) const TABLE_LENGTH: usize = NAME_LENGTH + size_of::<u16>();
pub(super) const ALIAS_LENGTH: usize = TABLE_LENGTH + size_of::<u16>();
pub(super) const TAIL_RESERVED: usize = ALIAS_LENGTH + size_of::<u16>();
pub(super) const HEADER: usize = TAIL_RESERVED + size_of::<u16>();
pub(in crate::transaction::intent) const PARAMETER_HEADER: usize =
    4 * size_of::<u16>() + size_of::<u32>();
pub(in crate::transaction::intent) const PROJECTION_HEADER: usize =
    4 * size_of::<u16>() + 2 * size_of::<u32>();
pub(in crate::transaction::intent) const GROUP_HEADER: usize = 2 * size_of::<u32>();
pub(in crate::transaction::intent) const SORT_HEADER: usize =
    size_of::<u32>() + 2 * size_of::<u16>();
pub(super) const SOURCE_ALIAS: u16 = 1;
pub(super) const WHERE: u16 = 2;
pub(super) const HAVING: u16 = 4;
pub(super) const QUALIFIER: u8 = 1;
pub(super) const OUTPUT_ALIAS: u8 = 2;
pub(super) const FIELD: u8 = 0;
pub(super) const WILDCARD: u8 = 1;
pub(super) const EXPRESSION: u8 = 2;
pub(super) const TEXT_LENGTH: u16 = 1;
