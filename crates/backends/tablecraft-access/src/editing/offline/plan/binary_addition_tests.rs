//! Binary ADD has a terminal decoder boundary even without constructive authority.
use super::{Cause, MutationIntent};
use tablecraft_ace::BinaryFieldAdditionIntentError;
use tablecraft_core::limits::ResourceBudget;

#[cfg(not(feature = "ace16-create"))]
#[test]
fn binary_prefix_cannot_fall_through_to_an_older_add_decoder() {
    for raw in [b"TCAC0015".as_slice(), b"TCAC0015invalid".as_slice()] {
        assert!(matches!(
            MutationIntent::decode(raw, &mut ResourceBudget::new(0, 0, 0), &|| false),
            Err(Cause::BinaryFieldAdditionIntent(
                BinaryFieldAdditionIntentError::UnsupportedSource
            ))
        ));
    }
}

#[cfg(feature = "ace16-create")]
#[test]
fn malformed_binary_prefix_keeps_its_exact_decoder_error() {
    assert!(matches!(
        MutationIntent::decode(
            b"TCAC0015invalid",
            &mut ResourceBudget::new(u64::MAX, u64::MAX, u64::MAX),
            &|| false,
        ),
        Err(Cause::BinaryFieldAdditionIntent(
            BinaryFieldAdditionIntentError::InvalidRecord
        ))
    ));
}

#[cfg(all(
    not(feature = "ace16-create"),
    any(target_os = "macos", target_os = "linux", windows)
))]
#[test]
fn no_create_binary_recovery_retains_target_and_exact_v3_namespace() {
    use crate::editing::offline::{OfflineWriteSession, SessionState};
    use std::fs;
    use tablecraft_io::journal::{self, filesystem::OfflineJournalPair};
    use tablecraft_model::CatalogScope;
    use tablecraft_testkit::fixtures::access::canonical_retained_add_table::{
        fields, unadorned_fields as raw,
    };

    fn budget() -> ResourceBudget {
        ResourceBudget::new(u64::MAX, u64::MAX, u64::MAX)
    }

    let source = fields::source(fields::Case::FirstNumber);
    let expected = raw::binary_after(&source.bytes, source.definition, "Payload", 37);
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("binary.accdb");
    let bundle = directory.path().join("journal");
    fs::write(&path, &source.bytes).unwrap();
    let mut owner =
        OfflineWriteSession::open(&path, CatalogScope::new(17313), &mut budget(), &|| false)
            .unwrap();
    let slot = owner.slot_mut().unwrap();
    let mut pair = OfflineJournalPair::create(
        slot.target.take().unwrap(),
        &bundle,
        b"TCAC0015invalid".to_vec(),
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
                &source.bytes,
                &expected,
                &mut budget(),
                &|| false,
            )
            .unwrap(),
        );
    }
    let retained =
        ["binding", "intent", "journal"].map(|name| (name, fs::read(bundle.join(name)).unwrap()));
    slot.pair = Some(pair);
    slot.state = SessionState::RetainedJournal;
    let failure = match owner.recover_pending(&mut budget(), &|| false) {
        Err(failure) => failure,
        Ok(_) => panic!("missing constructive authority cannot recover a Binary ADD"),
    };
    assert!(matches!(
        failure.cause(),
        Cause::BinaryFieldAdditionIntent(BinaryFieldAdditionIntentError::UnsupportedSource)
    ));
    failure.into_session().release().unwrap();
    assert_eq!(fs::read(&path).unwrap(), source.bytes);
    for (name, bytes) in retained {
        assert_eq!(fs::read(bundle.join(name)).unwrap(), bytes);
    }
}
