//! Actual native metadata plus parsed syntax, independently of any write plan.
use super::{SavedQueryObservationError, saved_query_original_matches};
use crate::{SavedQueryInspection, SavedReadError, reconstruct_saved_read};
use std::io::Cursor;
use tablecraft_ace::{NativeImage, read_saved_query_definition};
use tablecraft_core::{limits::ResourceBudget, values::LegacyDateTime};
use tablecraft_model::CatalogScope;
use tablecraft_sql::{ParseLimits, parse_query};
use tablecraft_testkit::fixtures::access::saved_queries::creation as raw;

fn work() -> ResourceBudget {
    ResourceBudget::new(64 * 1024 * 1024, 100_000, 10_000_000)
}

#[test]
fn metadata_comparison_is_paid_cancellable_and_does_not_require_a_write_candidate() {
    let source = raw::source(
        "Created",
        "Answer",
        99,
        LegacyDateTime::from_ole_days(45000.5).unwrap(),
    );
    let scope = CatalogScope::new(88000);
    let image = NativeImage::capture_retained(
        &mut Cursor::new(&source.before),
        scope,
        &mut work(),
        &|| false,
    )
    .unwrap();
    let definition =
        read_saved_query_definition(&mut image.reader(), scope, "Saved", &mut work(), &|| false)
            .unwrap();
    let actual = SavedQueryInspection::Read(
        reconstruct_saved_read(definition, ParseLimits::default(), &mut work(), &|| false).unwrap(),
    );
    let original = parse_query("select 42 as [Answer]", ParseLimits::default()).unwrap();
    assert!(
        saved_query_original_matches(
            &original,
            &actual,
            ParseLimits::default(),
            &mut work(),
            &|| false
        )
        .unwrap()
    );
    assert!(matches!(
        saved_query_original_matches(
            &original,
            &actual,
            ParseLimits::default(),
            &mut ResourceBudget::new(0, 0, 0),
            &|| false
        ),
        Err(SavedQueryObservationError::Metadata(SavedReadError::Limit(
            _
        )))
    ));
    assert!(matches!(
        saved_query_original_matches(
            &original,
            &actual,
            ParseLimits::default(),
            &mut work(),
            &|| true
        ),
        Err(SavedQueryObservationError::Metadata(
            SavedReadError::Cancelled
        ))
    ));
}
