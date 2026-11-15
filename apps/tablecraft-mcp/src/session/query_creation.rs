//! Common creation facts never substitute for the actual retained capability.
use super::{Session, reviewed::Reviewed};
use serde_json::{Value, json};
use tablecraft_runtime::{QueryCreationOrigin, QueryCreationReview, ReviewedQueryCreation};

impl Session {
    pub(super) fn retain_query_creation(
        &mut self,
        review: QueryCreationReview,
        capability: ReviewedQueryCreation,
    ) -> Result<Value, String> {
        if self.revision != Some(review.document_revision) || review.id != capability.id() {
            return Err("The query creation review belongs to another issued source".into());
        }
        let origin = match review.origin {
            QueryCreationOrigin::Draft {
                draft_revision,
                source,
                ..
            } => {
                let source = source.map(|source| {
                    json!({
                        "document_revision": source.document_revision,
                        "object_id": source.object_id.to_string(),
                        "name": source.name,
                    })
                });
                json!({
                    "kind": "authored",
                    "draft_revision": draft_revision,
                    "source": source,
                })
            }
            QueryCreationOrigin::Saved(source) => json!({
                "kind": "stored",
                "document_revision": source.document_revision,
                "object_id": source.object_id.to_string(),
                "name": source.name,
            }),
        };
        // The submitted SQL is already caller-owned. Do not duplicate/escape a
        // potentially large text echo and hide the only handle behind output limits.
        self.retain_review(
            Reviewed::QueryCreation(capability),
            json!({
                "native_review_id": review.id,
                "document_revision": review.document_revision,
                "destination": review.destination,
                "native_id": review.native_id,
                "captured_at": {
                    "ole_bits": review.captured_at.to_bits().to_string(),
                },
                "origin": origin,
            }),
        )
    }
}
