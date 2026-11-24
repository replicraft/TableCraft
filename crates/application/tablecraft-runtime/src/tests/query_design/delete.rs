//! Actual DELETE design Build/Import reads metadata, not corrupt user records.
use super::{opened, request};
use crate::{Command, Error, QueryDesignTarget, Response};
use std::sync::Arc;
use tablecraft_builders::query::{
    DesignColumn, DesignDeleteRole, DesignDeleteTargetMode, DesignOperation, DesignSource,
    QueryDesignDraft,
};
use tablecraft_testkit::fixtures::access::mutation_fixture;

#[test]
fn real_delete_design_build_import_and_stale_refusal_preserve_corrupt_unread_user_data() {
    let mut bytes = mutation_fixture::database();
    bytes[12 * 4096] = 0xff;
    let (_directory, path, worker, revision) = opened(&bytes);
    let target = QueryDesignTarget {
        document_revision: revision,
    };
    let mut column = DesignColumn::field(1, "Id".into());
    column.criteria.push("Is Null".into());
    let draft = QueryDesignDraft {
        operation: DesignOperation::Delete,
        sources: vec![DesignSource {
            id: 1,
            table: "Items".into(),
            alias: None,
        }],
        columns: vec![column],
        ..QueryDesignDraft::default()
    };
    let Response::QueryDesignBuilt { built, .. } = request(
        &worker,
        Command::BuildQueryDesign {
            target: target.clone(),
            draft: Arc::new(draft),
        },
    )
    .unwrap() else {
        panic!("actual metadata-only DELETE builder");
    };
    assert_eq!(
        built.sql,
        "DELETE FROM [Items] WHERE ([Items].[Id] IS NULL);"
    );
    assert_eq!(built.draft.operation, DesignOperation::Delete);
    assert_eq!(
        built.draft.delete_target_mode,
        DesignDeleteTargetMode::Global
    );
    assert!(
        built
            .draft
            .columns
            .iter()
            .all(|column| column.delete_role == DesignDeleteRole::Where)
    );
    let Response::QueryDesignBuilt {
        built: imported, ..
    } = request(
        &worker,
        Command::ImportQueryDesign {
            target: target.clone(),
            sql: "DELETE * FROM [Items] WHERE [Items].[Id] IS NULL".into(),
        },
    )
    .unwrap()
    else {
        panic!("actual metadata-only global DELETE importer");
    };
    assert_eq!(
        imported.sql,
        "DELETE FROM [Items] WHERE ([Items].[Id] IS NULL);"
    );
    assert_eq!(
        imported.draft.delete_target_mode,
        DesignDeleteTargetMode::Global
    );
    assert!(matches!(
        request(
            &worker,
            Command::BuildQueryDesign {
                target: QueryDesignTarget {
                    document_revision: revision + 1
                },
                draft: Arc::new(imported.draft),
            }
        ),
        Err(Error::StaleDocument)
    ));
    assert_eq!(std::fs::read(&path).unwrap(), bytes);
}
