//! Literal TCQC3 dispatch is terminal without constructive native authority.
use super::{Cause, MutationIntent};
use crate::editing::offline::{OfflineWriteSession, SessionState};
use sha2::{Digest, Sha256};
use std::fs;
use tablecraft_ace::SelectQueryCreationIntentError;
use tablecraft_core::{limits::ResourceBudget, values::LegacyDateTime};
use tablecraft_io::journal::{self, filesystem::OfflineJournalPair};
use tablecraft_model::CatalogScope;
use tablecraft_testkit::fixtures::access::saved_queries::creation::{
    local_select::Case, select as raw,
};

fn budget() -> ResourceBudget {
    ResourceBudget::new(512 * 1024 * 1024, 2_000_000, 500_000_000)
}

#[test]
fn actual_select_data_refuses_unavailable_recovery_before_any_target_effect() {
    let at = LegacyDateTime::from_ole_days(45000.5).unwrap();
    let selection = "([Id] > 0)";
    let source = raw::source(
        Case::MissingStorage,
        raw::Request {
            destination: "Created",
            table: "Items",
            source_alias: None,
            flags: 16,
            top: Some("1"),
            parameters: &[],
            projections: &[raw::Projection {
                expression: "[Id]",
                alias: None,
            }],
            selection: Some(selection),
            group_by: &[],
            having: None,
            order_by: &[],
            captured_at: at,
        },
    );
    let mut digest = Sha256::new();
    digest.update(b"TCNI0001:BEFORE\0");
    digest.update((source.before.len() as u64).to_le_bytes());
    digest.update(&source.before);
    let mut wire = b"TCQC0003".to_vec();
    wire.extend(0_u32.to_le_bytes());
    wire.extend(3_u16.to_le_bytes());
    wire.extend(2_u16.to_le_bytes());
    wire.extend((source.before.len() as u64).to_le_bytes());
    wire.extend(digest.finalize());
    wire.extend(source.native_query_id.to_le_bytes());
    wire.extend(7_i32.to_le_bytes());
    wire.extend(7_u32.to_le_bytes());
    wire.extend(at.to_bits().to_le_bytes());
    wire.extend(16_u16.to_le_bytes());
    wire.extend(0_u16.to_le_bytes());
    wire.extend(1_u32.to_le_bytes());
    for count in [0_u32, 1, 0, 0] {
        wire.extend(count.to_le_bytes());
    }
    wire.extend(u32::try_from(selection.len()).unwrap().to_le_bytes());
    wire.extend(0_u32.to_le_bytes());
    for length in [7_u16, 5, 0, 0] {
        wire.extend(length.to_le_bytes());
    }
    assert_eq!(wire.len(), 116);
    wire.extend(b"CreatedItems");
    wire.extend(0_u16.to_le_bytes());
    wire.extend([0, 0]);
    wire.extend(2_u32.to_le_bytes());
    for length in [0_u16, 0] {
        wire.extend(length.to_le_bytes());
    }
    wire.extend(0_u32.to_le_bytes());
    wire.extend(b"Id");
    wire.extend(selection.as_bytes());
    let length = u32::try_from(wire.len()).unwrap();
    wire[8..12].copy_from_slice(&length.to_le_bytes());
    assert!(matches!(
        MutationIntent::decode(&wire, &mut budget(), &|| false),
        Ok(MutationIntent::SelectQueryCreation(_))
    ));
    // NO_CLONE: A malformed frame retains its own mutation independently of the
    // valid original used to prepare the actual filesystem recovery session.
    let mut malformed = wire.clone();
    malformed[115] = 1;
    assert!(matches!(
        MutationIntent::decode(&malformed, &mut budget(), &|| false),
        Err(Cause::SelectQueryCreationIntent(
            SelectQueryCreationIntentError::InvalidRecord
        ))
    ));

    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("select.accdb");
    let bundle = directory.path().join("journal");
    fs::write(&path, &source.before).unwrap();
    let mut owner =
        OfflineWriteSession::open(&path, CatalogScope::new(1997), &mut budget(), &|| false)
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
    let failure = match owner.recover_pending(&mut budget(), &|| false) {
        Err(failure) => failure,
        Ok(_) => panic!("data cannot grant unavailable SELECT construction authority"),
    };
    assert!(matches!(
        failure.cause(),
        Cause::SelectQueryCreationIntent(SelectQueryCreationIntentError::UnsupportedSource)
    ));
    failure.into_session().release().unwrap();
    assert_eq!(fs::read(&path).unwrap(), source.before);
    assert!(bundle.exists());
}
