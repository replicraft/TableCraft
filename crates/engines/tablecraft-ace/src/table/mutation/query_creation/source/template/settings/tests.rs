//! Optional inert settings do not become source fingerprints.
use super::qualify;
use crate::{InspectError, NativeImage, QueryCreationError};
use std::io::Cursor;
use tablecraft_core::limits::ResourceBudget;
use tablecraft_model::CatalogScope;
use tablecraft_testkit::fixtures::access::database_properties as raw;

fn budget() -> ResourceBudget {
    ResourceBudget::new(64 * 1024 * 1024, 100_000, 10_000_000)
}

fn check(properties: &[u8]) -> Result<(), QueryCreationError> {
    let before = raw::database(Some(properties));
    let image = NativeImage::capture_retained(
        &mut Cursor::new(&before),
        CatalogScope::new(61277),
        &mut budget(),
        &|| false,
    )
    .unwrap();
    qualify(&image, properties, &mut budget(), &|| false)
}

#[test]
fn action_settings_alone_qualify_without_optional_application_metadata() {
    for mode in [0, 1] {
        let properties = raw::name_auto_correct_disabled_with_query_mode(mode);
        check(&properties).unwrap();
    }
}

#[test]
fn missing_ambiguous_or_unqualified_action_options_still_refuse() {
    for (case, properties) in [
        ("absent ANSI mode", raw::name_auto_correct_disabled()),
        (
            "absent Name AutoCorrect prerequisites",
            raw::query_modes(&[(1, 4, &0_i32.to_le_bytes())]),
        ),
        (
            "unknown ANSI value",
            raw::name_auto_correct_disabled_with_query_mode(2),
        ),
        (
            "unqualified ANSI flags",
            raw::name_auto_correct_disabled_with_query_mode_values(&[(0, 4, &0_i32.to_le_bytes())]),
        ),
        (
            "unqualified ANSI type",
            raw::name_auto_correct_disabled_with_query_mode_values(&[(1, 2, &[0])]),
        ),
    ] {
        assert!(
            matches!(check(&properties), Err(QueryCreationError::Source)),
            "{case}"
        );
    }
    // Duplicate property identities fail the actual shared MR2 decoder before
    // any operation-specific setting admission or ANSI-mode observation exists.
    let duplicate = raw::name_auto_correct_disabled_with_query_mode_values(&[
        (1, 4, &0_i32.to_le_bytes()),
        (1, 4, &1_i32.to_le_bytes()),
    ]);
    assert!(matches!(
        check(&duplicate),
        Err(QueryCreationError::Inspect(InspectError::Malformed))
    ));
}
