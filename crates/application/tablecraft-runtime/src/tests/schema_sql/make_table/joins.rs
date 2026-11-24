//! Joined SELECT INTO uses the real issued schema review and one populated native save.
use super::{assert_image, inspect, review};
use crate::tests::{request, stored::opened, terminal};
use crate::{Command, Error, QueryOperation, Response, SaveOutcome, SaveSchemaChange, SaveWorker};
use std::fs;
use tablecraft_testkit::fixtures::access::canonical_retained_add_table::populated::{
    self, joined_sources,
};

#[test]
fn reviewed_join_materializes_once_saves_complete_native_rows_and_reopens_the_new_table() {
    let source = joined_sources::source();
    let expected = populated::numbers(&source.before, "Archive", &[Some(3), Some(1)]);
    let (_directory, path, worker, revision) = opened(&source.before);
    let target = inspect(
        &worker,
        revision,
        "SELECT l.CopiedScore INTO Archive FROM LeftValues AS l INNER JOIN RightValues AS r ON l.CopiedScore=r.CopiedScore ORDER BY l.CopiedScore DESC",
    );
    assert_eq!(target.operation(), QueryOperation::Schema);
    let Response::TableCreationReviewed { capability } = review(&worker, &target).unwrap() else {
        panic!("joined materialization must issue the existing populated-table capability");
    };
    let witness = capability.reopen_witness();
    assert_eq!(witness.inserted_rows(), Some(2));
    assert_eq!(witness.column_count(), 1);
    assert_eq!(witness.draft_revision(), None);
    assert_image(witness.expected_bytes(), &expected);
    assert_image(&fs::read(&path).unwrap(), &source.before);
    let bundle = crate::journal_path(&path);
    assert!(!bundle.exists());
    let saves = SaveWorker::new(|| {});
    let id = saves
        .start_table_creation(capability, bundle.clone())
        .unwrap();
    let report = terminal(&saves);
    assert_eq!(report.id, id);
    assert!(matches!(
        report.outcome,
        SaveOutcome::Saved { receipt }
            if receipt.matched_rows.is_none()
                && receipt.changed_rows == Some(2)
                && receipt.schema_change == Some(SaveSchemaChange::TableAdded { column_count: 1 })
    ));
    assert!(saves.acknowledge(id));
    assert_image(&fs::read(&path).unwrap(), &expected);
    let Response::Opened {
        document_revision: fresh,
        tables,
        ..
    } = request(&worker, Command::OpenTableCreated { witness }).unwrap()
    else {
        panic!("the actual saved-table witness must reopen its matching complete image");
    };
    assert!(fresh > revision);
    assert!(tables.iter().any(|table| table.name == "Archive"));
    assert!(matches!(review(&worker, &target), Err(Error::StaleQuery)));
    let Response::Data { rows, .. } = request(
        &worker,
        Command::Page {
            table: "Archive".into(),
            offset: 0,
        },
    )
    .unwrap() else {
        panic!("newly reopened native table must expose its saved records");
    };
    let actual: Vec<_> = rows
        .iter()
        .map(|row| {
            row.iter()
                .map(|cell| cell.text.as_str())
                .collect::<Vec<_>>()
        })
        .collect();
    assert_eq!(actual, [["3"], ["1"]]);
    assert_image(&fs::read(&path).unwrap(), &expected);
    assert!(!bundle.exists());
}
