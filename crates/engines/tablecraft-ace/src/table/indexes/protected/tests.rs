//! Genuine reference controls; expected keys/ROWs come from independent Jackcess/literal observations.
use super::resource_attachments;
use crate::{
    InspectError, NativeImage, QueryCreationDefinition, inspect_table_indexes,
    read_saved_query_definition,
};
use std::{env, fs, io::Cursor};
use tablecraft_core::{
    limits::ResourceBudget,
    values::{LegacyDateTime, Value},
};
use tablecraft_model::CatalogScope;
use tablecraft_testkit::fixtures::access::saved_queries::creation::template;

fn budget() -> ResourceBudget {
    ResourceBudget::new(512 * 1024 * 1024, 1_000_000, 500_000_000)
}

fn original() -> Vec<u8> {
    let path = env::var_os("TABLECRAFT_QUERY_CREATION_TEMPLATE_SOURCE").unwrap();
    fs::read(path).unwrap()
}

fn image(bytes: &[u8]) -> NativeImage {
    NativeImage::capture_retained(
        &mut Cursor::new(bytes),
        CatalogScope::new(61410),
        &mut budget(),
        &|| false,
    )
    .unwrap()
}

#[test]
#[ignore = "requires the retained private template; independent literal/Jackcess key and ROW facts"]
fn genuine_protected_membership_and_complete_query_after_match_independent_observations() {
    let source = template::created(original());
    // Independent observed native key1/ROW bytes; no key encoder/engine constants.
    for (page, row) in [(43, 80), (45, 80), (72, 81), (73, 81)] {
        assert_eq!(
            &source.before[page * 4096 + 480..page * 4096 + 489],
            &[0x7f, 0x80, 0, 0, 1, 0, 0, row, 0]
        );
    }
    let composite = [
        0x7f, 0x80, 0, 0, 1, 0x7f, 0x0e, 0x7c, 0x0e, 0x23, 0x0e, 0x23, 0x0e, 0x32, 0x0e, 0x0a,
        0x0e, 0x21, 7, 2, 0x0e, 0x99, 0x0e, 0x2c, 0x0e, 0x21, 0x0e, 0x51, 0x0e, 0x21, 7, 0x33,
        0x0e, 0x99, 0x0e, 0x2c, 0x0e, 0x51, 0x0e, 0xa6, 1, 0, 0, 0, 80, 0,
    ];
    assert_eq!(&source.before[44 * 4096 + 480..44 * 4096 + 526], &composite);
    let before = image(&source.before);
    let links =
        resource_attachments(&before, "MSysResources", "Data", &mut budget(), &|| false).unwrap();
    assert_eq!(links.parents().len(), 1);
    assert_eq!(links.parents()[0].row_reference().page_number(), 81);
    assert_eq!(links.parents()[0].row_reference().slot_number(), 0);
    assert_eq!(links.parents()[0].key(), Some(1));
    assert_eq!(links.parents()[0].child_count(), 1);
    assert_eq!(links.positions(), &[0, 3, 7]);
    assert_eq!(links.children().len(), 1);
    assert_eq!(links.children()[0].0.page_number(), 80);
    assert_eq!(links.children()[0].0.slot_number(), 0);
    assert!(matches!(
        links.children()[0].1.as_slice(),
        [Value::Int32(1), Value::Text(_), Value::Int32(1)]
    ));
    assert_eq!(links.column().flat_table().definition_page(), 41);
    assert_eq!(links.column().type_table().definition_page(), 39);
    let date = LegacyDateTime::from_ole_days(45000.5).unwrap();
    let definition =
        QueryCreationDefinition::capture("Created", "Answer", 99, date, &mut budget(), &|| false)
            .unwrap();
    let candidate = before
        .prepare_query_creation(definition, &mut budget(), &|| false)
        .unwrap();
    assert_eq!(candidate.before_bytes(), source.before);
    assert_eq!(candidate.candidate_bytes(), source.expected);
    let after = image(candidate.candidate_bytes());
    let saved = read_saved_query_definition(
        &mut after.reader(),
        after.catalog().catalog().scope(),
        "Created",
        &mut budget(),
        &|| false,
    )
    .unwrap();
    assert_eq!(saved.origin().native_id(), -2_147_483_639);
    // Fresh AFTER reruns the same complete protected membership independently.
    resource_attachments(&after, "MSysResources", "Data", &mut budget(), &|| false).unwrap();
}

#[test]
#[ignore = "requires the retained private template; causal index/ROW/mapping/empty-role corruptions"]
fn protected_mapping_child_foreign_key_and_all_index_memberships_refuse_corruption() {
    // Literal observed offsets are private independent source evidence, not
    // production selection rules. Each original control must qualify first.
    for (at, expected, replacement) in [
        (43 * 4096 + 488, 0, 1),        // Child FK index: missing logical row slot1.
        (44 * 4096 + 487, 0x7c, 0x7d),  // Actual text composite weight differs.
        (45 * 4096 + 484, 1, 2),        // Child identity key mismatch.
        (72 * 4096 + 484, 1, 2),        // Actual complex-parent Data key mismatch.
        (73 * 4096 + 488, 0, 1),        // Parent ordinary Id index wrong ROW.
        (74 * 4096 + 4063 + 6, 41, 39), // Mapping flatID aliases conceptual template.
        (80 * 4096 + 4003 + 14, 1, 2),  // Actual child foreign key becomes orphaned.
    ] {
        let mut bytes = original();
        let clean = image(&bytes);
        resource_attachments(&clean, "MSysResources", "Data", &mut budget(), &|| false).unwrap();
        assert_eq!(bytes[at], expected);
        bytes[at] = replacement;
        let corrupt = image(&bytes);
        assert!(
            resource_attachments(&corrupt, "MSysResources", "Data", &mut budget(), &|| false)
                .is_err()
        );
        assert_eq!(corrupt.as_bytes(), bytes);
    }
}

#[test]
#[ignore = "requires the retained private template; empty conceptual roles remain structural only"]
fn nonempty_conceptual_declarations_and_explicit_work_refusals_do_not_gain_carriers() {
    for definition_page in [35, 39] {
        let mut bytes = original();
        let count_at = definition_page * 4096 + 16;
        assert_eq!(&bytes[count_at..count_at + 4], &[0; 4]);
        bytes[count_at..count_at + 4].copy_from_slice(&1_u32.to_le_bytes());
        let date = LegacyDateTime::from_ole_days(45000.5).unwrap();
        let definition =
            QueryCreationDefinition::capture("Created", "Answer", 99, date, &mut budget(), &|| {
                false
            })
            .unwrap();
        let corrupt = image(&bytes);
        assert!(
            corrupt
                .prepare_query_creation(definition, &mut budget(), &|| false)
                .is_err()
        );
    }
    let bytes = original();
    let clean = image(&bytes);
    assert!(
        resource_attachments(&clean, "MSysResources", "Data", &mut budget(), &|| true).is_err()
    );
    assert!(
        resource_attachments(
            &clean,
            "MSysResources",
            "Data",
            &mut ResourceBudget::new(0, 0, 0),
            &|| false
        )
        .is_err()
    );
    assert_eq!(clean.as_bytes(), bytes);
}

#[test]
#[ignore = "requires private template; preserved empty Decimal declaration parameters"]
fn valid_empty_decimal_precision_scale_preserves_full_independent_after() {
    let mut bytes = original();
    assert_eq!(&bytes[35 * 4096 + 74..35 * 4096 + 76], &[18, 0]);
    bytes[35 * 4096 + 74..35 * 4096 + 76].copy_from_slice(&[17, 1]);
    let source = template::created(bytes);
    let date = LegacyDateTime::from_ole_days(45000.5).unwrap();
    let definition =
        QueryCreationDefinition::capture("Created", "Answer", 99, date, &mut budget(), &|| false)
            .unwrap();
    let candidate = image(&source.before)
        .prepare_query_creation(definition, &mut budget(), &|| false)
        .unwrap();
    assert_eq!(candidate.candidate_bytes(), source.expected);
}

#[test]
#[ignore = "requires retained private template; unused attachment values remain live-LVAL protected"]
fn selective_key_projection_does_not_materialize_unused_binary_but_full_source_still_checks_it() {
    let mut bytes = original();
    // Literal actual Single-page FileData descriptor starts at child80:0+18.
    // Only its LVAL reference changes69:0→88:0; no projected key/reference moves.
    let descriptor = 80 * 4096 + 4003 + 18;
    assert_eq!(
        &bytes[descriptor..descriptor + 12],
        &[0xae, 0x0b, 0, 0x40, 0, 69, 0, 0, 0, 0, 0, 0]
    );
    bytes[descriptor + 5] = 88;
    let source = image(&bytes);
    let projected =
        resource_attachments(&source, "MSysResources", "Data", &mut budget(), &|| false).unwrap();
    assert_eq!(projected.positions(), &[0, 3, 7]);
    assert_eq!(projected.children()[0].1.len(), 3);
    let date = LegacyDateTime::from_ole_days(45000.5).unwrap();
    let definition =
        QueryCreationDefinition::capture("Created", "Answer", 99, date, &mut budget(), &|| false)
            .unwrap();
    assert!(
        source
            .prepare_query_creation(definition, &mut budget(), &|| false)
            .is_err()
    );
}

#[test]
#[ignore = "requires retained private template; each physical index needs a qualified logical representative"]
fn valid_alias_metadata_cannot_hide_an_unrepresented_physical_index() {
    for (definition, offset, old, replacement, expected) in [
        (70, 408, 1_u32, 0_u32, &[0_u32, 0][..]),
        (41, 631, 0_u32, 2_u32, &[2_u32, 1, 2][..]),
    ] {
        let mut bytes = original();
        let clean_image = image(&bytes);
        let clean = resource_attachments(
            &clean_image,
            "MSysResources",
            "Data",
            &mut budget(),
            &|| false,
        )
        .unwrap();
        let at = definition * 4096 + offset;
        assert_eq!(&bytes[at..at + 4], &old.to_le_bytes());
        bytes[at..at + 4].copy_from_slice(&replacement.to_le_bytes());
        let changed = image(&bytes);
        let table = if definition == 70 {
            "MSysResources"
        } else {
            clean.column().flat_table().name()
        };
        // The actual metadata owner accepts the aliases individually. Its
        // general policy is unchanged; complete source protection is narrower.
        let metadata = inspect_table_indexes(
            &mut changed.reader(),
            changed.catalog().catalog().scope(),
            table,
            &mut budget(),
            &|| false,
        )
        .unwrap();
        assert_eq!(metadata.schema().definition_page() as usize, definition);
        assert_eq!(
            metadata.schema().physical_layout().physical_indexes,
            expected.len()
        );
        assert_eq!(
            metadata
                .indexes()
                .iter()
                .map(|index| index.data_number())
                .collect::<Vec<_>>(),
            expected
        );
        assert!(matches!(
            resource_attachments(&changed, "MSysResources", "Data", &mut budget(), &|| false),
            Err(InspectError::Unsupported)
        ));
        assert_eq!(changed.as_bytes(), bytes);
    }
}
