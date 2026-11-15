//! Actual local source metadata, shared by the SELECT construction profiles.
/// This observation is data, never a reusable source qualification certificate.
pub(crate) struct QuerySourceIdentity {
    pub native_id: i32,
    pub definition: u32,
    pub numbers: Vec<Option<u16>>,
}
