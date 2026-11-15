//! Actual worker builds/imports UPDATE from metadata without reading or mutating rows.
use super::super::{request, stored::opened};
use crate::{Command, QueryDesignTarget, Response};
use std::sync::Arc;
use tablecraft_builders::query::{DesignColumn, DesignOperation, DesignSource, QueryDesignDraft};
use tablecraft_testkit::fixtures::access::mutation_fixture;

#[test]
fn update_design_build_import_is_metadata_only_even_when_record_page_is_corrupt() {
    let mut before = mutation_fixture::database();
    before[12 * 4096] = 0xff;
    let (_directory, path, worker, revision) = opened(&before);
    let mut value = DesignColumn::field(1, "Score".into());
    value.update_to = "[Score] + 7".into();
    let mut filter = DesignColumn::field(1, "Id".into());
    filter.criteria.push(">=2".into());
    let draft = QueryDesignDraft {
        operation: DesignOperation::Update,
        sources: vec![DesignSource {
            id: 1,
            table: "Items".into(),
            alias: None,
        }],
        columns: vec![value, filter],
        ..QueryDesignDraft::default()
    };
    let Response::QueryDesignBuilt { built, .. } = request(
        &worker,
        Command::BuildQueryDesign {
            target: QueryDesignTarget {
                document_revision: revision,
            },
            draft: Arc::new(draft),
        },
    )
    .unwrap() else {
        panic!("real metadata-only UPDATE builder response");
    };
    let expected = built.sql;
    let Response::QueryDesignBuilt { built, .. } = request(
        &worker,
        Command::ImportQueryDesign {
            target: QueryDesignTarget {
                document_revision: revision,
            },
            // NO_CLONE: Preserve an independent expected canonical statement while
            // the worker consumes its own import input across the thread boundary.
            sql: expected.clone(),
        },
    )
    .unwrap() else {
        panic!("real metadata-only UPDATE import response");
    };
    assert_eq!(built.sql, expected);
    assert_eq!(built.draft.operation, DesignOperation::Update);
    // Import renders the parsed RHS with the SQL expression owner; binary
    // expressions retain its canonical grouping rather than authored spacing.
    assert_eq!(built.draft.columns[0].update_to, "([Score] + 7)");
    assert_eq!(std::fs::read(path).unwrap(), before);
}
