//! A literal local original decodes without constructive native authority.
use super::{Cause, MutationIntent};
use crate::editing::offline::{OfflineWriteSession, SessionState};
use sha2::{Digest, Sha256};
use std::fs;
use tablecraft_ace::LocalSelectQueryCreationIntentError;
use tablecraft_core::{limits::ResourceBudget, values::LegacyDateTime};
use tablecraft_io::journal::{self, filesystem::OfflineJournalPair};
use tablecraft_model::CatalogScope;
use tablecraft_testkit::fixtures::access::saved_queries::creation::local_select as raw;

fn budget() -> ResourceBudget {
    ResourceBudget::new(512 * 1024 * 1024, 1_000_000, 500_000_000)
}

#[test]
fn real_local_data_dispatch_is_terminal_without_create_and_keeps_the_target_unchanged() {
    let at = LegacyDateTime::from_ole_days(45000.5).unwrap();
    let source = raw::source(
        raw::Case::MissingStorage,
        raw::Request {
            destination: "Created",
            table: "Items",
            source_alias: None,
            projections: &[raw::Projection {
                expression: "[Id]",
                alias: None,
            }],
            captured_at: at,
        },
    );
    let mut digest = Sha256::new();
    digest.update(b"TCNI0001:BEFORE\0");
    digest.update((source.before.len() as u64).to_le_bytes());
    digest.update(&source.before);
    let mut wire = b"TCQC0002".to_vec();
    wire.extend(114_u32.to_le_bytes());
    wire.extend(2_u16.to_le_bytes());
    wire.extend(0_u16.to_le_bytes());
    wire.extend((source.before.len() as u64).to_le_bytes());
    wire.extend(digest.finalize());
    wire.extend(source.native_query_id.to_le_bytes());
    wire.extend(7_i32.to_le_bytes());
    wire.extend(7_u32.to_le_bytes());
    wire.extend(at.to_bits().to_le_bytes());
    wire.extend(1_u32.to_le_bytes());
    wire.extend(7_u16.to_le_bytes());
    wire.extend(5_u16.to_le_bytes());
    wire.extend(0_u16.to_le_bytes());
    wire.extend(0_u16.to_le_bytes());
    assert_eq!(wire.len(), 88);
    wire.extend(b"CreatedItems");
    for word in [0_u16, 0, 2, 0, 0, 0] {
        wire.extend(word.to_le_bytes());
    }
    wire.extend(b"Id");
    assert_eq!(wire.len(), 114);
    assert!(matches!(
        MutationIntent::decode(&wire, &mut budget(), &|| false),
        Ok(MutationIntent::LocalSelectQueryCreation(_))
    ));

    // NO_CLONE: This malformed local frame must retain its own terminal cause
    // without changing the valid literal used by the real recovery control.
    let mut malformed = wire.clone();
    malformed[87] = 1;
    assert!(matches!(
        MutationIntent::decode(&malformed, &mut budget(), &|| false),
        Err(Cause::LocalSelectQueryCreationIntent(
            LocalSelectQueryCreationIntentError::InvalidRecord
        ))
    ));

    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("local.accdb");
    let bundle = directory.path().join("journal");
    fs::write(&path, &source.before).unwrap();
    let mut owner =
        OfflineWriteSession::open(&path, CatalogScope::new(1993), &mut budget(), &|| false)
            .unwrap();
    let slot = owner.slot_mut().unwrap();
    let mut pair = OfflineJournalPair::create(
        slot.target.take().unwrap(),
        &bundle,
        wire,
        &mut budget(),
        &|| false,
    )
    .unwrap();
    {
        let (mut target, mut file) = pair.resizable_storage().unwrap();
        drop(
            journal::prepare_resizable_v3_expected(
                &mut target,
                &mut file,
                &source.before,
                &source.expected,
                &mut budget(),
                &|| false,
            )
            .unwrap(),
        );
    }
    slot.pair = Some(pair);
    slot.state = SessionState::RetainedJournal;
    let failure = match owner.recover_pending(&mut budget(), &|| false) {
        Err(failure) => failure,
        Ok(_) => panic!("data-only build cannot acquire local creation authority"),
    };
    assert!(matches!(
        failure.cause(),
        Cause::LocalSelectQueryCreationIntent(
            LocalSelectQueryCreationIntentError::UnsupportedSource
        )
    ));
    failure.into_session().release().unwrap();
    assert_eq!(fs::read(path).unwrap(), source.before);
}
