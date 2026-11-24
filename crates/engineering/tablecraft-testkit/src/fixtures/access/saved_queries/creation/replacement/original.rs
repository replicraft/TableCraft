//! Literal original frames shared by old and new native data-codec tests.
use crate::fixtures::access::saved_queries::creation::relational_select;
use crate::fixtures::access::{put16, put32};
use tablecraft_core::values::LegacyDateTime;

/// Closed ordinary fixture bodies use one meaningful declaration per family.
#[derive(Clone, Copy)]
pub enum OrdinaryKind {
    Select,
    Update,
    Delete,
    Constant,
}

impl OrdinaryKind {
    /// Literal semantic tag in these independent golden recipes.
    pub const fn tag(self) -> u16 {
        match self {
            Self::Select => 1,
            Self::Update => 2,
            Self::Delete => 3,
            Self::Constant => 4,
        }
    }
}

/// The old original and new private payload deliberately have distinct headers.
#[derive(Clone, Copy)]
pub enum FrameProfile {
    Body3,
    RelationalPayload,
}

/// Fixed Target/Items/After/Answer recipe, independent of native declaration codecs.
pub struct OrdinaryRequest<'a> {
    pub before_length: u64,
    pub before_binding: [u8; 32],
    pub query_id: i32,
    pub kind: OrdinaryKind,
    pub expression: &'a str,
    pub captured_at: LegacyDateTime,
    pub profile: FrameProfile,
}

/// Reuse the exact independent four-family recipe without sharing production tags.
pub fn ordinary(request: OrdinaryRequest<'_>) -> Vec<u8> {
    let kind = request.kind.tag();
    let header = match request.kind {
        OrdinaryKind::Select | OrdinaryKind::Update => 116,
        OrdinaryKind::Delete => 100,
        OrdinaryKind::Constant => 92,
    };
    let mut bytes = vec![0; header];
    let (magic, profile): (&[u8; 8], u16) = match request.profile {
        FrameProfile::Body3 => (b"TCQR0003", 3),
        FrameProfile::RelationalPayload => (b"TCRB0001", kind),
    };
    bytes[..8].copy_from_slice(magic);
    put16(&mut bytes, 12, profile);
    bytes[16..24].copy_from_slice(&request.before_length.to_le_bytes());
    bytes[24..56].copy_from_slice(&request.before_binding);
    bytes[56..60].copy_from_slice(&request.query_id.to_le_bytes());
    bytes[68..76].copy_from_slice(&request.captured_at.to_bits().to_le_bytes());
    put16(&mut bytes, 78, kind);
    if !matches!(request.kind, OrdinaryKind::Constant) {
        bytes[60..64].copy_from_slice(&7_i32.to_le_bytes());
        put32(&mut bytes, 64, 7);
    }
    match request.kind {
        OrdinaryKind::Select | OrdinaryKind::Update => {
            put32(&mut bytes, 88, 1);
            put16(&mut bytes, 108, 6);
            put16(&mut bytes, 110, 5);
            bytes.extend_from_slice(b"TargetItems");
            if matches!(request.kind, OrdinaryKind::Select) {
                bytes.extend_from_slice(&0_u16.to_le_bytes());
                bytes.extend_from_slice(&[2, 2]);
                bytes.extend_from_slice(&(request.expression.len() as u32).to_le_bytes());
                bytes.extend_from_slice(&0_u16.to_le_bytes());
                bytes.extend_from_slice(&5_u16.to_le_bytes());
                bytes.extend_from_slice(&0_u32.to_le_bytes());
                bytes.extend_from_slice(request.expression.as_bytes());
                bytes.extend_from_slice(b"After");
            } else {
                bytes.extend_from_slice(&7_u16.to_le_bytes());
                bytes.extend_from_slice(&0_u16.to_le_bytes());
                bytes.extend_from_slice(&(request.expression.len() as u32).to_le_bytes());
                bytes.extend_from_slice(b"[Score]");
                bytes.extend_from_slice(request.expression.as_bytes());
            }
        }
        OrdinaryKind::Delete => {
            put16(&mut bytes, 14, 2);
            put16(&mut bytes, 76, 1);
            put32(&mut bytes, 88, request.expression.len() as u32);
            put16(&mut bytes, 92, 6);
            put16(&mut bytes, 94, 5);
            bytes.extend_from_slice(b"TargetItems");
            bytes.extend_from_slice(request.expression.as_bytes());
        }
        OrdinaryKind::Constant => {
            bytes[80..84].copy_from_slice(&(-17_i32).to_le_bytes());
            put16(&mut bytes, 84, 6);
            put16(&mut bytes, 86, 6);
            bytes.extend_from_slice(b"TargetAnswer");
        }
    }
    let length = u32::try_from(bytes.len()).unwrap();
    put32(&mut bytes, 8, length);
    bytes
}

/// Wrap an independently authored inner payload in the exact TCQR4 envelope.
pub fn envelope(tag: u16, payload: Vec<u8>) -> Vec<u8> {
    let mut bytes = vec![0; 24];
    bytes[..8].copy_from_slice(b"TCQR0004");
    put16(&mut bytes, 12, 4);
    put16(&mut bytes, 14, tag);
    put32(&mut bytes, 16, u32::try_from(payload.len()).unwrap());
    bytes.extend_from_slice(&payload);
    let length = u32::try_from(bytes.len()).unwrap();
    put32(&mut bytes, 8, length);
    bytes
}

/// Genuine ordered source facts reuse the existing independent relational frame.
pub fn relational(
    source: &relational_select::Source,
    captured_at: LegacyDateTime,
    before_binding: [u8; 32],
) -> Vec<u8> {
    let mut payload =
        relational_select::original::frame(source, "Target", captured_at, before_binding);
    payload[..8].copy_from_slice(b"TCRB0001");
    put16(&mut payload, 12, 5);
    envelope(5, payload)
}
