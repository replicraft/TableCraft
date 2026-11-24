//! Independent two-table joined UPDATE input with a retained target and sibling.
use super::{
    Target, append, fields, populated,
    rows::{self, Input, Profile},
};

pub struct Source {
    pub bytes: Vec<u8>,
    pub target_definition: u32,
}

/// Table1 has original ID/Score rows [1,17] and [2,NULL]. Changes adds independent
/// [1,5] and [2,7] records at actual EOF; the existing Other table stays untouched.
pub fn source() -> Source {
    let source = fields::source(fields::Case::FirstNumber);
    let definition = (source.bytes.len() / 4096) as u32;
    let empty = append(&source.bytes, "Changes", Target::GeneratedNumber);
    let first = rows::append(&empty, definition, Profile::NativeNumber, Input::Number(5));
    let bytes = rows::append(&first, definition, Profile::NativeNumber, Input::Number(7));
    Source {
        bytes,
        target_definition: source.definition,
    }
}

/// Distinct physical field names make bare Score identify Table1 alone.
/// Changes has manual CopiedScore values1,2; no production writer/evaluator runs.
pub fn distinct_source() -> Source {
    let source = fields::source(fields::Case::FirstNumber);
    let bytes = populated::numbers(&source.bytes, "Changes", &[Some(1), Some(2)]);
    Source {
        bytes,
        target_definition: source.definition,
    }
}
