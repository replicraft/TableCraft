//! Exact new-version dispatch is terminal before any legacy family decoder.
use super::{Cause, MutationIntent};
use sha2::{Digest, Sha256};
use tablecraft_ace::{RelationalSelectQueryCreationIntentError, SelectQueryCreationIntentError};
use tablecraft_core::{limits::ResourceBudget, values::LegacyDateTime};
use tablecraft_testkit::fixtures::access::saved_queries::creation::relational_select as raw;

fn budget() -> ResourceBudget {
    ResourceBudget::new(512 * 1024 * 1024, 2_000_000, 500_000_000)
}

#[test]
fn malformed_literal_tcqc6_stays_in_its_typed_decoder_and_legacy_tcqc3_stays_separate() {
    for literal in [b"TCQC0006".as_slice(), b"TCQC0006\0\0\0\0".as_slice()] {
        assert!(matches!(
            MutationIntent::decode(literal, &mut budget(), &|| false),
            Err(Cause::RelationalSelectQueryCreationIntent(
                RelationalSelectQueryCreationIntentError::InvalidRecord
            ))
        ));
    }
    assert!(matches!(
        MutationIntent::decode(b"TCQC0003", &mut budget(), &|| false),
        Err(Cause::SelectQueryCreationIntent(
            SelectQueryCreationIntentError::InvalidRecord
        ))
    ));
}

fn literal() -> (raw::Source, Vec<u8>, Vec<u8>) {
    let source = raw::source(raw::Case::DistinctTables);
    let date = LegacyDateTime::from_ole_days(45000.5).unwrap();
    let mut digest = Sha256::new();
    digest.update(b"TCNI0001:BEFORE\0");
    digest.update((source.before.len() as u64).to_le_bytes());
    digest.update(&source.before);
    let wire = raw::original::frame(&source, "Joined", date, digest.finalize().into());
    let expected = raw::original::expected(&source, "Joined", date);
    (source, wire, expected)
}

#[test]
fn independent_complete_literal_tcqc6_dispatches_without_constructive_support() {
    let (source, wire, _) = literal();
    let intent = MutationIntent::decode(&wire, &mut budget(), &|| false).unwrap();
    let MutationIntent::RelationalSelectQueryCreation(intent) = intent else {
        panic!("actual literal TCQC6 must retain its nominal original");
    };
    assert_eq!(intent.name(), "Joined");
    assert_eq!(intent.native_query_id(), source.native_query_id);
    assert_eq!(intent.source_occurrences().len(), 2);
    for (actual, (native_id, definition)) in
        intent.source_occurrences().iter().zip(source.identities)
    {
        assert_eq!(
            (actual.native_id(), actual.definition_page()),
            (native_id, definition)
        );
    }
    intent
        .verify_before(&source.before, &mut budget(), &|| false)
        .unwrap();
}

#[cfg(all(
    not(feature = "ace16-create"),
    any(target_os = "macos", target_os = "linux", windows)
))]
#[test]
fn journal_only_real_tcqc6_cannot_change_target_or_retained_namespace() {
    use crate::editing::offline::{OfflineWriteSession, SessionState};
    use std::fs;
    use tablecraft_io::journal::{self, filesystem::OfflineJournalPair};
    use tablecraft_model::CatalogScope;

    let (source, wire, expected) = literal();
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("relational.accdb");
    let bundle = directory.path().join("journal");
    fs::write(&path, &source.before).unwrap();
    let mut owner =
        OfflineWriteSession::open(&path, CatalogScope::new(62713), &mut budget(), &|| false)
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
                &expected,
                &mut budget(),
                &|| false,
            )
            .unwrap(),
        );
    }
    let retained: Vec<_> = ["binding", "intent", "journal"]
        .into_iter()
        .map(|name| (name, fs::read(bundle.join(name)).unwrap()))
        .collect();
    slot.pair = Some(pair);
    slot.state = SessionState::RetainedJournal;
    let failure = match owner.recover_pending(&mut budget(), &|| false) {
        Err(failure) => failure,
        Ok(_) => panic!("decoded data alone cannot grant native reconstruction"),
    };
    assert!(matches!(
        failure.cause(),
        Cause::RelationalSelectQueryCreationIntent(
            RelationalSelectQueryCreationIntentError::UnsupportedSource
        )
    ));
    failure.into_session().release().unwrap();
    assert_eq!(fs::read(&path).unwrap(), source.before);
    for (name, bytes) in retained {
        assert_eq!(fs::read(bundle.join(name)).unwrap(), bytes);
    }
}
