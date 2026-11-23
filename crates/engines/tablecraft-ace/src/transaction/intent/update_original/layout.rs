//! Real old creation and complete replacement envelopes over the same UPDATE body.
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
pub(super) const BODY_KIND: usize = PREDICATE + size_of::<u16>();
pub(super) const TOP: usize = BODY_KIND + size_of::<u16>();
pub(super) const GROUPS: usize = TOP + 3 * size_of::<u32>();
pub(super) const SORTS: usize = GROUPS + size_of::<u32>();
pub(super) const HAVING_LENGTH: usize = SORTS + 2 * size_of::<u32>();
pub(super) const UPDATE_KIND: u16 = 2;
pub(super) const PARAMETER_HEADER: usize = 4 * size_of::<u16>() + size_of::<u32>();
pub(super) const ASSIGNMENT_HEADER: usize = 2 * size_of::<u16>() + size_of::<u32>();
pub(super) const SOURCE_ALIAS: u16 = 1;
pub(super) const WHERE: u16 = 2;
pub(super) const TEXT_LENGTH: u16 = 1;

#[derive(Clone, Copy)]
pub(in crate::transaction::intent) enum Format {
    Creation,
    Definition,
}

pub(super) struct Layout {
    pub header: usize,
    pub parameters: usize,
    pub assignments: usize,
    pub where_length: usize,
    pub name_length: usize,
    pub table_length: usize,
    pub alias_length: usize,
    pub reserved: usize,
}

impl Format {
    pub(super) const fn layout(self) -> Layout {
        match self {
            Self::Creation => {
                let parameters = DATE + size_of::<u64>();
                let assignments = parameters + size_of::<u32>();
                let where_length = assignments + size_of::<u32>();
                let name_length = where_length + size_of::<u32>();
                let table_length = name_length + size_of::<u16>();
                let alias_length = table_length + size_of::<u16>();
                let reserved = alias_length + size_of::<u16>();
                Layout {
                    header: reserved + size_of::<u16>(),
                    parameters,
                    assignments,
                    where_length,
                    name_length,
                    table_length,
                    alias_length,
                    reserved,
                }
            }
            Self::Definition => {
                let parameters = TOP + size_of::<u32>();
                let assignments = parameters + size_of::<u32>();
                let where_length = assignments + 3 * size_of::<u32>();
                let name_length = where_length + 2 * size_of::<u32>();
                let table_length = name_length + size_of::<u16>();
                let alias_length = table_length + size_of::<u16>();
                let reserved = alias_length + size_of::<u16>();
                Layout {
                    header: reserved + size_of::<u16>(),
                    parameters,
                    assignments,
                    where_length,
                    name_length,
                    table_length,
                    alias_length,
                    reserved,
                }
            }
        }
    }
}
