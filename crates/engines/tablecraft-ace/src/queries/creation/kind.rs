//! Closed native creation family policy; never accepts arbitrary wire flags.
const UPDATE_CATALOG_FLAGS: u16 = 0x30;
const DELETE_CATALOG_FLAGS: u16 = 0x20;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum QueryFamily {
    Select,
    Update,
    Delete,
}

impl QueryFamily {
    pub(crate) const fn catalog_flags(self) -> u16 {
        match self {
            Self::Select => 0,
            Self::Update => UPDATE_CATALOG_FLAGS,
            Self::Delete => DELETE_CATALOG_FLAGS,
        }
    }

    pub(crate) fn protects(self, flags: u32) -> bool {
        match self {
            Self::Select => flags == 0,
            Self::Update => flags == 0 || flags == u32::from(UPDATE_CATALOG_FLAGS),
            Self::Delete => {
                flags == 0
                    || flags == u32::from(UPDATE_CATALOG_FLAGS)
                    || flags == u32::from(DELETE_CATALOG_FLAGS)
            }
        }
    }
}
