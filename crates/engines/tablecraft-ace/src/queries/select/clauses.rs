//! Owned inert SELECT clause data, independent of constructive feature gates.
use crate::{
    NativeSelectQueryParameter, NativeSelectQueryProjection, NativeSelectQuerySort,
    SelectQueryPredicate,
};

/// Owned role payloads without a table identity, destination or save capability.
pub(crate) struct Clauses {
    pub predicate: SelectQueryPredicate,
    pub parameters: Vec<NativeSelectQueryParameter>,
    pub projections: Vec<NativeSelectQueryProjection>,
    pub selection: Option<String>,
    pub group_by: Vec<String>,
    pub having: Option<String>,
    pub order_by: Vec<NativeSelectQuerySort>,
}
