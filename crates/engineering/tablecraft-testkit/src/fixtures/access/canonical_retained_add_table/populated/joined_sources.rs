//! Two independently populated local tables; no query or native writer runs.
use super::super::fields;
use super::numbers;

/// Physical source ledger shared by adapter and runtime acceptance.
pub struct Source {
    /// Complete ACE 16 image, including both real native table declarations.
    pub before: Vec<u8>,
    /// Actual RightValues TDEF page; its first DATA page follows it.
    pub right_definition: u32,
}

/// LeftValues has1,2,3; RightValues has1,3. Both fields are manual native LONG.
pub fn source() -> Source {
    let seed = fields::source(fields::Case::FirstNumber).bytes;
    let before = numbers(&seed, "LeftValues", &[Some(1), Some(2), Some(3)]);
    let right_definition = u32::try_from(before.len() / 4096).unwrap();
    let before = numbers(&before, "RightValues", &[Some(1), Some(3)]);
    Source {
        before,
        right_definition,
    }
}
