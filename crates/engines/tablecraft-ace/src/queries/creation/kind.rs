//! Closed native creation family policy; never accepts arbitrary wire flags.
const UPDATE_CATALOG_FLAGS: u16 = 0x30;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum QueryFamily {
    Select,
    Update,
}

impl QueryFamily {
    pub(crate) const fn catalog_flags(self) -> u16 {
        match self {
            Self::Select => 0,
            Self::Update => UPDATE_CATALOG_FLAGS,
        }
    }

    pub(crate) fn protects(self, flags: u32) -> bool {
        flags == 0 || (self == Self::Update && flags == u32::from(self.catalog_flags()))
    }
}
