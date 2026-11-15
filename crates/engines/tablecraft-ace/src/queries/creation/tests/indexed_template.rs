//! Genuine private-template input and an independent complete append oracle.
use super::{at, budget, retained_image};
use crate::{QueryCreationDefinition, QueryCreationError, read_saved_query_definition};
use sha2::{Digest, Sha256};
use std::{env, fs};
use tablecraft_testkit::fixtures::access::saved_queries::creation::template::{self, Fault};

fn original() -> Vec<u8> {
    let path = env::var_os("TABLECRAFT_QUERY_CREATION_TEMPLATE_SOURCE").unwrap();
    let before = fs::read(path).unwrap();
    // Reference provenance only: the engine never sees or admits by this hash.
    assert_eq!(
        <[u8; 32]>::from(Sha256::digest(&before)),
        [
            0xcd, 0xe2, 0x72, 0xfd, 0xb4, 0xb1, 0xcb, 0xf4, 0x67, 0xec, 0x58, 0x88, 0x3f, 0x68,
            0xb2, 0xf4, 0x5e, 0xf0, 0x00, 0x0c, 0xd4, 0x40, 0xe8, 0x5a, 0x09, 0x96, 0x1d, 0xd1,
            0x7e, 0xea, 0x5c, 0x81
        ]
    );
    before
}

fn definition() -> QueryCreationDefinition {
    QueryCreationDefinition::capture("Created", "Answer", 99, at(), &mut budget(), &|| false)
        .unwrap()
}

#[test]
#[ignore = "requires the pinned private retained ACE16 template path"]
fn genuine_default_template_creation_matches_all_data_index_map_and_protected_bytes() {
    let source = template::created(original());
    // The independent Python literal image is also the input to the separate
    // Jackcess read-only observer. This pin is not engine admission authority.
    assert_eq!(
        <[u8; 32]>::from(Sha256::digest(&source.expected)),
        [
            0x57, 0x11, 0x4f, 0xb9, 0xd1, 0x28, 0x7e, 0xe1, 0x2f, 0xf9, 0xc5, 0xe5, 0x0e, 0x63,
            0x38, 0xc3, 0xcb, 0x55, 0x6b, 0xbc, 0xdc, 0xd6, 0x81, 0xd1, 0x16, 0x1c, 0x47, 0x09,
            0xa5, 0xba, 0xbd, 0x13
        ]
    );
    let candidate = retained_image(&source.before)
        .prepare_query_creation(definition(), &mut budget(), &|| false)
        .unwrap();
    assert_eq!(candidate.before_bytes(), source.before);
    assert_eq!(candidate.candidate_bytes(), source.expected);
    assert_eq!(candidate.native_query_id(), -2_147_483_639);
    let fresh = retained_image(candidate.candidate_bytes());
    let saved = read_saved_query_definition(
        &mut fresh.reader(),
        fresh.catalog().catalog().scope(),
        "Created",
        &mut budget(),
        &|| false,
    )
    .unwrap();
    assert_eq!(saved.origin().native_id(), -2_147_483_639);
    assert_eq!(saved.rows().len(), 5);
    let projection = &saved.rows()[3];
    assert_eq!(projection.expression(), Some("99"));
    assert_eq!(projection.name1(), Some("Answer"));
}

#[test]
#[ignore = "requires the pinned private retained ACE16 template path"]
fn actual_default_acl_owner_index_and_protected_data_corruption_refuse_without_a_candidate() {
    for fault in [
        Fault::AclMask,
        Fault::Owner,
        Fault::IndexRow,
        Fault::DataOwner,
    ] {
        let before = template::corrupt(original(), fault);
        let image = retained_image(&before);
        assert!(matches!(
            image.prepare_query_creation(definition(), &mut budget(), &|| false),
            Err(QueryCreationError::Source | QueryCreationError::Inspect(_))
        ));
    }
}
