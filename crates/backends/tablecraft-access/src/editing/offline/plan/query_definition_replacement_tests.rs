//! TCQR2 has a closed terminal decoder without constructive native features.
use super::{Cause, MutationIntent};
use crate::editing::offline::{OfflineWriteSession, SessionState};
use sha2::{Digest, Sha256};
use std::fs;
use tablecraft_ace::{
    QueryDefinitionReplacementIntentError as Error, SelectQueryReplacementIntentError,
};
use tablecraft_core::{limits::ResourceBudget, values::LegacyDateTime};
use tablecraft_io::journal::{self, filesystem::OfflineJournalPair};
use tablecraft_model::CatalogScope;
use tablecraft_testkit::fixtures::access::saved_queries::creation::{
    local_select::Case, replacement, replacement::definition as oracle, select, update,
};

fn budget() -> ResourceBudget {
    ResourceBudget::new(512 * 1024 * 1024, 2_000_000, 500_000_000)
}

fn literal() -> (replacement::Source, Vec<u8>) {
    let created = LegacyDateTime::from_ole_days(-2.5).unwrap();
    let updated = LegacyDateTime::from_ole_days(45000.5).unwrap();
    let columns = [select::Projection {
        expression: "[Id]",
        alias: None,
    }];
    let assignments = [update::Assignment {
        target: "[Score]",
        expression: "77",
    }];
    let previous = select::Request {
        destination: "Target",
        table: "Items",
        source_alias: None,
        flags: 0,
        top: None,
        parameters: &[],
        projections: &columns,
        selection: None,
        group_by: &[],
        having: None,
        order_by: &[],
        captured_at: created,
    };
    let next = update::Request {
        destination: "Target",
        table: "Items",
        source_alias: None,
        parameters: &[],
        assignments: &assignments,
        selection: None,
        captured_at: created,
    };
    let source = oracle::source(
        Case::Ordinary,
        oracle::Body::Select(previous),
        oracle::Body::Update(next),
        updated,
    );
    let mut digest = Sha256::new();
    digest.update(b"TCNI0001:BEFORE\0");
    digest.update((source.before.len() as u64).to_le_bytes());
    digest.update(&source.before);
    let mut wire = vec![0; 116];
    wire[..8].copy_from_slice(b"TCQR0002");
    wire[12..14].copy_from_slice(&2_u16.to_le_bytes());
    wire[16..24].copy_from_slice(&(source.before.len() as u64).to_le_bytes());
    wire[24..56].copy_from_slice(&digest.finalize());
    wire[56..60].copy_from_slice(&source.native_query_id.to_le_bytes());
    wire[60..64].copy_from_slice(&7_i32.to_le_bytes());
    wire[64..68].copy_from_slice(&7_u32.to_le_bytes());
    wire[68..76].copy_from_slice(&updated.to_bits().to_le_bytes());
    wire[78..80].copy_from_slice(&2_u16.to_le_bytes());
    wire[88..92].copy_from_slice(&1_u32.to_le_bytes());
    wire[108..110].copy_from_slice(&6_u16.to_le_bytes());
    wire[110..112].copy_from_slice(&5_u16.to_le_bytes());
    wire.extend(b"TargetItems");
    wire.extend(7_u16.to_le_bytes());
    wire.extend(0_u16.to_le_bytes());
    wire.extend(2_u32.to_le_bytes());
    wire.extend(b"[Score]77");
    let length = u32::try_from(wire.len()).unwrap();
    wire[8..12].copy_from_slice(&length.to_le_bytes());
    (source, wire)
}

#[test]
fn literal_tcqr2_decode_is_terminal_and_legacy_tcqr1_keeps_its_own_reserved_language() {
    let (_, wire) = literal();
    let intent = MutationIntent::decode(&wire, &mut budget(), &|| false).unwrap();
    assert!(matches!(
        intent,
        MutationIntent::QueryDefinitionReplacement(_)
    ));
    for offset in [78, 114] {
        let mut malformed = wire.clone();
        malformed[offset] = if offset == 78 { 0 } else { 1 };
        assert!(matches!(
            MutationIntent::decode(&malformed, &mut budget(), &|| false),
            Err(Cause::QueryDefinitionReplacementIntent(
                Error::InvalidRecord
            ))
        ));
    }
    assert!(matches!(
        MutationIntent::decode(&wire[..8], &mut budget(), &|| false),
        Err(Cause::QueryDefinitionReplacementIntent(
            Error::InvalidRecord
        ))
    ));
    let mut legacy = wire.clone();
    legacy[..8].copy_from_slice(b"TCQR0001");
    legacy[12..14].copy_from_slice(&1_u16.to_le_bytes());
    assert!(matches!(
        MutationIntent::decode(&legacy, &mut budget(), &|| false),
        Err(Cause::SelectQueryReplacementIntent(
            SelectQueryReplacementIntentError::InvalidRecord
        ))
    ));
    let mut unknown = wire.clone();
    unknown[..8].copy_from_slice(b"TCQR0009");
    assert!(matches!(
        MutationIntent::decode(&unknown, &mut budget(), &|| false),
        Err(Cause::SelectQueryReplacementIntent(
            SelectQueryReplacementIntentError::UnsupportedVersion
        ))
    ));
    assert!(matches!(
        MutationIntent::decode(&wire, &mut ResourceBudget::new(0, 0, 0), &|| false),
        Err(Cause::QueryDefinitionReplacementIntent(Error::Inspect(_)))
    ));
    assert!(matches!(
        MutationIntent::decode(&wire, &mut budget(), &|| true),
        Err(Cause::QueryDefinitionReplacementIntent(Error::Inspect(_)))
    ));
}

#[test]
fn journal_only_tcqr2_cannot_reconstruct_or_write_an_actual_pending_v3() {
    let (source, wire) = literal();
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("replacement.accdb");
    let bundle = directory.path().join("journal");
    fs::write(&path, &source.before).unwrap();
    let mut owner =
        OfflineWriteSession::open(&path, CatalogScope::new(62052), &mut budget(), &|| false)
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
        Ok(_) => panic!("decoded data cannot grant unavailable replacement authority"),
    };
    assert!(matches!(
        failure.cause(),
        Cause::QueryDefinitionReplacementIntent(Error::UnsupportedSource)
    ));
    failure.into_session().release().unwrap();
    assert_eq!(fs::read(&path).unwrap(), source.before);
    assert!(bundle.exists());
}
