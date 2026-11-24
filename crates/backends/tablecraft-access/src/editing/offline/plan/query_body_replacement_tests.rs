//! TCQR3 terminal dispatch is independent of constructive native availability.
use super::{Cause, MutationIntent};
use sha2::{Digest, Sha256};
use tablecraft_ace::{
    QueryBodyReplacementIntentError as Error, QueryDefinitionReplacementIntentError,
};
use tablecraft_core::{limits::ResourceBudget, values::LegacyDateTime};
use tablecraft_testkit::fixtures::access::saved_queries::creation::{
    self as creation, replacement, replacement::definition as raw,
};

fn budget() -> ResourceBudget {
    ResourceBudget::new(512 * 1024 * 1024, 2_000_000, 500_000_000)
}

fn literal() -> (replacement::Source, Vec<u8>) {
    let created = LegacyDateTime::from_ole_days(-2.5).unwrap();
    let updated = LegacyDateTime::from_ole_days(45000.5).unwrap();
    let source = creation::source("Target", "Before", 42, created);
    let expected = raw::after(
        &source.expected,
        source.native_query_id,
        raw::Body::Constant {
            destination: "Target",
            alias: "Answer",
            value: -17,
            captured_at: created,
        },
        updated,
    );
    let mut digest = Sha256::new();
    digest.update(b"TCNI0001:BEFORE\0");
    digest.update((source.expected.len() as u64).to_le_bytes());
    digest.update(&source.expected);
    let mut wire = b"TCQR0003".to_vec();
    wire.extend(104_u32.to_le_bytes());
    wire.extend(3_u16.to_le_bytes());
    wire.extend(0_u16.to_le_bytes());
    wire.extend((source.expected.len() as u64).to_le_bytes());
    wire.extend(digest.finalize());
    wire.extend(source.native_query_id.to_le_bytes());
    wire.extend(0_i32.to_le_bytes());
    wire.extend(0_u32.to_le_bytes());
    wire.extend(updated.to_bits().to_le_bytes());
    wire.extend(0_u16.to_le_bytes());
    wire.extend(4_u16.to_le_bytes());
    wire.extend((-17_i32).to_le_bytes());
    wire.extend(6_u16.to_le_bytes());
    wire.extend(6_u16.to_le_bytes());
    wire.extend(0_u32.to_le_bytes());
    wire.extend(b"TargetAnswer");
    assert_eq!(wire.len(), 104);
    (
        replacement::Source {
            before: source.expected,
            expected,
            native_query_id: source.native_query_id,
        },
        wire,
    )
}

#[test]
fn literal_tcqr3_has_terminal_body_decoder_and_cannot_fall_back_to_old_definition_wire() {
    let (_, wire) = literal();
    assert!(matches!(
        MutationIntent::decode(&wire, &mut budget(), &|| false),
        Ok(MutationIntent::QueryBodyReplacement(_))
    ));
    for offset in [60, 76, 78, 88, wire.len() - 1] {
        let mut malformed = wire.clone();
        malformed[offset] = 255;
        assert!(matches!(
            MutationIntent::decode(&malformed, &mut budget(), &|| false),
            Err(Cause::QueryBodyReplacementIntent(Error::InvalidRecord))
        ));
    }
    assert!(matches!(
        MutationIntent::decode(&wire[..8], &mut budget(), &|| false),
        Err(Cause::QueryBodyReplacementIntent(Error::InvalidRecord))
    ));
    let mut old = wire.clone();
    old[..8].copy_from_slice(b"TCQR0002");
    old[12..14].copy_from_slice(&2_u16.to_le_bytes());
    assert!(matches!(
        MutationIntent::decode(&old, &mut budget(), &|| false),
        Err(Cause::QueryDefinitionReplacementIntent(
            QueryDefinitionReplacementIntentError::InvalidRecord
        ))
    ));
    assert!(matches!(
        MutationIntent::decode(&wire, &mut ResourceBudget::new(0, 0, 0), &|| false),
        Err(Cause::QueryBodyReplacementIntent(Error::Inspect(_)))
    ));
    assert!(matches!(
        MutationIntent::decode(&wire, &mut budget(), &|| true),
        Err(Cause::QueryBodyReplacementIntent(Error::Inspect(_)))
    ));
}

#[cfg(all(
    not(feature = "ace16-create"),
    any(target_os = "macos", target_os = "linux", windows)
))]
#[test]
fn journal_only_actual_source_free_tcqr3_keeps_target_and_namespace_bytes_unchanged() {
    use crate::editing::offline::{OfflineWriteSession, SessionState};
    use std::fs;
    use tablecraft_io::journal::{self, filesystem::OfflineJournalPair};
    use tablecraft_model::CatalogScope;

    let (source, wire) = literal();
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("replacement.accdb");
    let bundle = directory.path().join("journal");
    fs::write(&path, &source.before).unwrap();
    let mut owner =
        OfflineWriteSession::open(&path, CatalogScope::new(62712), &mut budget(), &|| false)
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
    let retained: Vec<_> = ["binding", "intent", "journal"]
        .into_iter()
        .map(|name| (name, fs::read(bundle.join(name)).unwrap()))
        .collect();
    slot.pair = Some(pair);
    slot.state = SessionState::RetainedJournal;
    let failure = match owner.recover_pending(&mut budget(), &|| false) {
        Err(failure) => failure,
        Ok(_) => panic!("data-only TCQR3 cannot grant unavailable reconstruction"),
    };
    assert!(matches!(
        failure.cause(),
        Cause::QueryBodyReplacementIntent(Error::UnsupportedSource)
    ));
    failure.into_session().release().unwrap();
    assert_eq!(fs::read(&path).unwrap(), source.before);
    for (name, bytes) in retained {
        assert_eq!(fs::read(bundle.join(name)).unwrap(), bytes);
    }
}
