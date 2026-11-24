//! Actual new original dispatch remains terminal in every journal build.
use super::{Cause, MutationIntent};
use sha2::{Digest, Sha256};
use tablecraft_ace::{QueryBodyReplacementIntentError, QueryRelationalReplacementIntentError};
use tablecraft_core::{limits::ResourceBudget, values::LegacyDateTime};
use tablecraft_testkit::fixtures::access::saved_queries::creation::{
    relational_select as relations,
    replacement::original::{self as raw, FrameProfile, OrdinaryKind, OrdinaryRequest},
};

#[cfg(all(
    not(feature = "ace16-create"),
    any(target_os = "macos", target_os = "linux", windows)
))]
use tablecraft_testkit::fixtures::access::saved_queries::creation::replacement::definition as definitions;

fn budget() -> ResourceBudget {
    ResourceBudget::new(512 * 1024 * 1024, 2_000_000, 500_000_000)
}

fn at() -> LegacyDateTime {
    LegacyDateTime::from_ole_days(45000.5).unwrap()
}

fn fixture() -> relations::Source {
    let mut source = relations::source(relations::Case::DistinctTables);
    source.before = relations::original::expected(
        &source,
        "Target",
        LegacyDateTime::from_ole_days(-2.5).unwrap(),
    );
    source
}

fn binding(before: &[u8]) -> [u8; 32] {
    let mut digest = Sha256::new();
    digest.update(b"TCNI0001:BEFORE\0");
    digest.update((before.len() as u64).to_le_bytes());
    digest.update(before);
    digest.finalize().into()
}

fn constant(source: &relations::Source) -> Vec<u8> {
    raw::envelope(
        4,
        raw::ordinary(OrdinaryRequest {
            before_length: source.before.len() as u64,
            before_binding: binding(&source.before),
            query_id: source.native_query_id,
            kind: OrdinaryKind::Constant,
            expression: "88",
            captured_at: at(),
            profile: FrameProfile::RelationalPayload,
        }),
    )
}

#[test]
fn literal_tcqr4_dispatch_is_typed_and_terminal_for_source_free_and_relational_bodies() {
    let source = fixture();
    for wire in [
        constant(&source),
        raw::relational(&source, at(), binding(&source.before)),
    ] {
        let original = MutationIntent::decode(&wire, &mut budget(), &|| false).unwrap();
        let MutationIntent::QueryRelationalReplacement(original) = original else {
            panic!("actual TCQR4 data must keep its own nominal original");
        };
        assert_eq!(original.native_query_id(), source.native_query_id);
        assert_eq!(original.name(), "Target");
        original
            .verify_before(&source.before, &mut budget(), &|| false)
            .unwrap();
    }
    for literal in [b"TCQR0004".as_slice(), b"TCQR0004\0\0\0\0".as_slice()] {
        assert!(matches!(
            MutationIntent::decode(literal, &mut budget(), &|| false),
            Err(Cause::QueryRelationalReplacementIntent(
                QueryRelationalReplacementIntentError::InvalidRecord
            ))
        ));
    }
    assert!(matches!(
        MutationIntent::decode(b"TCQR0003", &mut budget(), &|| false),
        Err(Cause::QueryBodyReplacementIntent(
            QueryBodyReplacementIntentError::InvalidRecord
        ))
    ));
}

#[cfg(all(
    not(feature = "ace16-create"),
    any(target_os = "macos", target_os = "linux", windows)
))]
#[test]
fn journal_only_actual_tcqr4_cannot_change_target_or_retained_namespace() {
    use crate::editing::offline::{OfflineWriteSession, SessionState};
    use std::fs;
    use tablecraft_io::journal::{self, filesystem::OfflineJournalPair};
    use tablecraft_model::CatalogScope;

    let source = fixture();
    let wire = constant(&source);
    let expected = definitions::after(
        &source.before,
        source.native_query_id,
        definitions::Body::Constant {
            destination: "Target",
            alias: "Answer",
            value: -17,
            captured_at: at(),
        },
        at(),
    );
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("replacement.accdb");
    let bundle = directory.path().join("journal");
    fs::write(&path, &source.before).unwrap();
    let mut owner =
        OfflineWriteSession::open(&path, CatalogScope::new(63908), &mut budget(), &|| false)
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
        Ok(_) => panic!("data-only TCQR4 cannot grant unavailable native reconstruction"),
    };
    assert!(matches!(
        failure.cause(),
        Cause::QueryRelationalReplacementIntent(
            QueryRelationalReplacementIntentError::UnsupportedSource
        )
    ));
    failure.into_session().release().unwrap();
    assert_eq!(fs::read(&path).unwrap(), source.before);
    for (name, bytes) in retained {
        assert_eq!(fs::read(bundle.join(name)).unwrap(), bytes);
    }
}
