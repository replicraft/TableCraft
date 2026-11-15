//! Journal-only TCQC4 data cannot acquire UPDATE construction/recovery authority.
use super::{Cause, MutationIntent};
use crate::editing::offline::{OfflineWriteSession, SessionState};
use sha2::{Digest, Sha256};
use std::{collections::BTreeMap, ffi::OsString, fs, path::Path};
use tablecraft_ace::UpdateQueryCreationIntentError;
use tablecraft_core::{limits::ResourceBudget, values::LegacyDateTime};
use tablecraft_io::journal::{self, filesystem::OfflineJournalPair};
use tablecraft_model::CatalogScope;
use tablecraft_testkit::fixtures::access::saved_queries::creation::{
    local_select::Case, update as raw,
};

fn budget() -> ResourceBudget {
    ResourceBudget::new(512 * 1024 * 1024, 2_000_000, 500_000_000)
}

fn contents(path: &Path) -> BTreeMap<OsString, Vec<u8>> {
    fs::read_dir(path)
        .unwrap()
        .map(|entry| {
            let entry = entry.unwrap();
            (entry.file_name(), fs::read(entry.path()).unwrap())
        })
        .collect()
}

#[test]
fn literal_update_original_decodes_terminally_but_no_create_recovery_has_no_effects() {
    let at = LegacyDateTime::from_ole_days(-2.5).unwrap();
    let assignments = [raw::Assignment {
        target: "[Id]",
        expression: "1",
    }];
    let source = raw::source(
        Case::Ordinary,
        raw::Request {
            destination: "CreatedUpdate",
            table: "Items",
            source_alias: None,
            parameters: &[],
            assignments: &assignments,
            selection: None,
            captured_at: at,
        },
    );
    // Independent literal96+8 TCQC4 header/body. No native encoder/planner is
    // available or called in this build, and data is not a creation capability.
    let mut digest = Sha256::new();
    digest.update(b"TCNI0001:BEFORE\0");
    digest.update((source.before.len() as u64).to_le_bytes());
    digest.update(&source.before);
    let mut wire = b"TCQC0004".to_vec();
    wire.extend(127_u32.to_le_bytes());
    wire.extend(4_u16.to_le_bytes());
    wire.extend(0_u16.to_le_bytes());
    wire.extend((source.before.len() as u64).to_le_bytes());
    wire.extend(digest.finalize());
    wire.extend(source.native_query_id.to_le_bytes());
    wire.extend(7_i32.to_le_bytes());
    wire.extend(7_u32.to_le_bytes());
    wire.extend(at.to_bits().to_le_bytes());
    for count in [0_u32, 1, 0] {
        wire.extend(count.to_le_bytes());
    }
    for length in [13_u16, 5, 0, 0] {
        wire.extend(length.to_le_bytes());
    }
    assert_eq!(wire.len(), 96);
    wire.extend(b"CreatedUpdateItems");
    wire.extend(4_u16.to_le_bytes());
    wire.extend(0_u16.to_le_bytes());
    wire.extend(1_u32.to_le_bytes());
    wire.extend(b"[Id]1");
    assert_eq!(wire.len(), 127);
    assert!(matches!(
        MutationIntent::decode(&wire, &mut budget(), &|| false),
        Ok(MutationIntent::UpdateQueryCreation(_))
    ));
    let mut malformed = wire;
    malformed[95] = 1;
    assert!(matches!(
        MutationIntent::decode(&malformed, &mut budget(), &|| false),
        Err(Cause::UpdateQueryCreationIntent(
            UpdateQueryCreationIntentError::InvalidRecord
        ))
    ));
    malformed[95] = 0;
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("update.accdb");
    let bundle = directory.path().join("journal");
    fs::write(&path, &source.before).unwrap();
    let mut owner =
        OfflineWriteSession::open(&path, CatalogScope::new(1999), &mut budget(), &|| false)
            .unwrap();
    let slot = owner.slot_mut().unwrap();
    let mut pair = OfflineJournalPair::create(
        slot.target.take().unwrap(),
        &bundle,
        malformed,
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
        Ok(_) => panic!("data cannot create native UPDATE recovery authority"),
    };
    assert!(matches!(
        failure.cause(),
        Cause::UpdateQueryCreationIntent(UpdateQueryCreationIntentError::UnsupportedSource)
    ));
    assert_eq!(fs::read(&path).unwrap(), source.before);
    assert_eq!(contents(&bundle), journal_before);
    failure.into_session().release().unwrap();
}
