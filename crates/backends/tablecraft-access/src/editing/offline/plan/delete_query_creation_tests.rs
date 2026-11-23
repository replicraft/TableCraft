//! Literal TCQC5 selection is terminal; journal-only data cannot create native effects.
use super::{Cause, MutationIntent};
#[cfg(not(feature = "ace16-create"))]
use crate::editing::offline::{OfflineWriteSession, SessionState};
use sha2::{Digest, Sha256};
#[cfg(not(feature = "ace16-create"))]
use std::{collections::BTreeMap, ffi::OsString, fs, path::Path};
use tablecraft_ace::DeleteQueryCreationIntentError;
use tablecraft_core::{limits::ResourceBudget, values::LegacyDateTime};
#[cfg(not(feature = "ace16-create"))]
use tablecraft_io::journal::{self, filesystem::OfflineJournalPair};
#[cfg(not(feature = "ace16-create"))]
use tablecraft_model::CatalogScope;
use tablecraft_testkit::fixtures::access::saved_queries::creation::{
    delete as raw, local_select::Case,
};

fn budget() -> ResourceBudget {
    ResourceBudget::new(512 * 1024 * 1024, 2_000_000, 500_000_000)
}

fn literal() -> (raw::Source, Vec<u8>) {
    let at = LegacyDateTime::from_ole_days(-2.5).unwrap();
    let targets = ["[Id]"];
    let source = raw::source(
        Case::Ordinary,
        raw::Request {
            destination: "CreatedDelete",
            table: "Items",
            source_alias: None,
            parameters: &[],
            targets: Some(&targets),
            distinct_row: false,
            selection: None,
            captured_at: at,
        },
    );
    // The native codec/planner is never used to make this independent frame.
    let mut digest = Sha256::new();
    digest.update(b"TCNI0001:BEFORE\0");
    digest.update((source.before.len() as u64).to_le_bytes());
    digest.update(&source.before);
    let mut wire = b"TCQC0005".to_vec();
    wire.extend(130_u32.to_le_bytes());
    wire.extend(5_u16.to_le_bytes());
    wire.extend(0_u16.to_le_bytes());
    wire.extend((source.before.len() as u64).to_le_bytes());
    wire.extend(digest.finalize());
    wire.extend(source.native_query_id.to_le_bytes());
    wire.extend(7_i32.to_le_bytes());
    wire.extend(7_u32.to_le_bytes());
    wire.extend(at.to_bits().to_le_bytes());
    wire.extend(0_u16.to_le_bytes());
    wire.extend(0_u16.to_le_bytes());
    for count in [0_u32, 1, 0] {
        wire.extend(count.to_le_bytes());
    }
    for length in [13_u16, 5, 0, 0] {
        wire.extend(length.to_le_bytes());
    }
    assert_eq!(wire.len(), 100);
    wire.extend(b"CreatedDeleteItems");
    wire.extend(4_u32.to_le_bytes());
    wire.extend(0_u32.to_le_bytes());
    wire.extend(b"[Id]");
    assert_eq!(wire.len(), 130);
    (source, wire)
}

#[test]
fn exact_delete_tag_never_retries_another_creation_family_after_body_refusal() {
    let (_, wire) = literal();
    assert!(matches!(
        MutationIntent::decode(&wire, &mut budget(), &|| false),
        Ok(MutationIntent::DeleteQueryCreation(_))
    ));
    for offset in [78, 99, 122] {
        let mut malformed = wire.clone();
        malformed[offset] = 1;
        assert!(matches!(
            MutationIntent::decode(&malformed, &mut budget(), &|| false),
            Err(Cause::DeleteQueryCreationIntent(
                DeleteQueryCreationIntentError::InvalidRecord
            ))
        ));
    }
}

#[cfg(not(feature = "ace16-create"))]
fn contents(path: &Path) -> BTreeMap<OsString, Vec<u8>> {
    fs::read_dir(path)
        .unwrap()
        .map(|entry| {
            let entry = entry.unwrap();
            (entry.file_name(), fs::read(entry.path()).unwrap())
        })
        .collect()
}

#[cfg(not(feature = "ace16-create"))]
#[test]
fn journal_only_delete_original_refuses_recovery_without_touching_target_or_journal() {
    let (source, wire) = literal();
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("delete.accdb");
    let bundle = directory.path().join("journal");
    fs::write(&path, &source.before).unwrap();
    let mut owner =
        OfflineWriteSession::open(&path, CatalogScope::new(19991), &mut budget(), &|| false)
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
        let (mut target, mut journal) = pair.resizable_storage().unwrap();
        drop(
            journal::prepare_resizable_v3_expected(
                &mut target,
                &mut journal,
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
    let journal_before = contents(&bundle);
    let failure = match owner.recover_pending(&mut budget(), &|| false) {
        Err(failure) => failure,
        Ok(_) => panic!("inert data cannot issue native DELETE construction authority"),
    };
    assert!(matches!(
        failure.cause(),
        Cause::DeleteQueryCreationIntent(DeleteQueryCreationIntentError::UnsupportedSource)
    ));
    assert_eq!(fs::read(&path).unwrap(), source.before);
    assert_eq!(contents(&bundle), journal_before);
    failure.into_session().release().unwrap();
}
