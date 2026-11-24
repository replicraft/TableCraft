//! Exact occurrence and direct-field observations; no reusable qualification cap.
/// One freshly qualified physical table behind an ordered source occurrence.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NativeRelationalSourceObservation {
    pub(crate) native_id: i32,
    pub(crate) definition: u32,
}

impl NativeRelationalSourceObservation {
    /// Actual signed native catalog identity, including retained negative IDs.
    pub const fn native_id(self) -> i32 {
        self.native_id
    }

    /// Actual physical TDEF page.
    pub const fn definition_page(self) -> u32 {
        self.definition
    }
}

/// A direct output field's exact occurrence and native column identity.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NativeRelationalProjectionBinding {
    pub(crate) occurrence: u32,
    pub(crate) number: u16,
}

impl NativeRelationalProjectionBinding {
    /// Logical source occurrence ordinal, preserving self-join distinctions.
    pub const fn occurrence(self) -> u32 {
        self.occurrence
    }

    /// Actual native column number, not its display/schema position.
    pub const fn native_number(self) -> u16 {
        self.number
    }
}

#[cfg(feature = "ace16-create")]
pub(crate) struct CapturedSources {
    pub occurrences: Vec<NativeRelationalSourceObservation>,
    pub projections: Vec<Option<NativeRelationalProjectionBinding>>,
}
