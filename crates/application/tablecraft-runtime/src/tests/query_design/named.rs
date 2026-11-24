//! Real worker metadata admission over independently authored named definitions.
use super::super::{open, request, stored::opened};
use crate::{
    Command, Error, QueryDesignSource, QueryDesignSourceAvailability, QueryDesignSourceUnavailable,
    QueryDesignTarget, Response, SavedQueryTarget,
};
use std::sync::Arc;
use tablecraft_builders::query::{DesignColumn, DesignSource, QueryDesignDraft};
use tablecraft_core::values::LegacyDateTime;
use tablecraft_schema::ScalarType;
use tablecraft_testkit::fixtures::access::saved_queries::{
    EMPTY_ID, Fragment,
    creation::{local_select, replacement::bystanders},
    writable,
};

const PAGE: usize = 4096;
const FIRST_ID: i32 = EMPTY_ID + 1;
const FIRST: [u8; 4] = [0, 0, 0, 1];
const SECOND: [u8; 4] = [0, 0, 0, 2];
const THIRD: [u8; 4] = [0, 0, 0, 3];

fn row(object: i32, attribute: u8) -> Fragment<'static> {
    Fragment {
        object: Some(object),
        attribute: Some(attribute),
        order: Some(&FIRST),
        ..Default::default()
    }
}

fn source() -> Vec<u8> {
    let before = writable::source().before;
    let mut bytes = local_select::after_retained(
        &before,
        FIRST_ID,
        local_select::Request {
            destination: "Static",
            table: "Items",
            source_alias: None,
            projections: &[
                local_select::Projection {
                    expression: "[Id]",
                    alias: Some("Identifier"),
                },
                local_select::Projection {
                    expression: "[Score] + 1",
                    alias: Some("Adjusted"),
                },
            ],
            captured_at: LegacyDateTime::from_ole_days(45000.5).unwrap(),
        },
    );
    let id = FIRST_ID + 1;
    bytes = bystanders::append(
        &bytes,
        id,
        "Combined",
        0x80,
        &[
            Fragment {
                flag: Some(9),
                ..row(id, 1)
            },
            Fragment {
                flag: Some(0),
                ..row(id, 3)
            },
            Fragment {
                expression: Some("SELECT [Id] AS Identifier FROM [Items]"),
                name2: Some("X7YZ_____1"),
                ..row(id, 5)
            },
            Fragment {
                expression: Some("SELECT [Score] AS Other FROM [Items]"),
                name2: Some("X7YZ_____2"),
                order: Some(&SECOND),
                ..row(id, 5)
            },
        ],
    );
    for (offset, name, pivot) in [
        (2, "Fixed", "[Score] IN (10,20)"),
        (3, "Dynamic", "[Score]"),
    ] {
        let id = FIRST_ID + offset;
        bytes = bystanders::append(
            &bytes,
            id,
            name,
            0x10,
            &[
                Fragment {
                    flag: Some(6),
                    ..row(id, 1)
                },
                Fragment {
                    flag: Some(0),
                    ..row(id, 3)
                },
                Fragment {
                    name1: Some("Items"),
                    ..row(id, 5)
                },
                Fragment {
                    expression: Some("[Id]"),
                    name1: Some("Bucket"),
                    flag: Some(2),
                    ..row(id, 6)
                },
                Fragment {
                    expression: Some("Count(*)"),
                    name1: Some("Counted"),
                    flag: Some(0),
                    order: Some(&SECOND),
                    ..row(id, 6)
                },
                Fragment {
                    expression: Some(pivot),
                    flag: Some(1),
                    order: Some(&THIRD),
                    ..row(id, 6)
                },
                Fragment {
                    expression: Some("[Id]"),
                    flag: Some(2),
                    ..row(id, 9)
                },
            ],
        );
    }
    local_select::after_retained(
        &bytes,
        FIRST_ID + 4,
        local_select::Request {
            destination: "Duplicate",
            table: "Items",
            source_alias: None,
            projections: &[
                local_select::Projection {
                    expression: "[Id]",
                    alias: Some("Same"),
                },
                local_select::Projection {
                    expression: "[Score]",
                    alias: Some("Same"),
                },
            ],
            captured_at: LegacyDateTime::from_ole_days(45000.5).unwrap(),
        },
    )
}

fn selected(queries: &[crate::SavedQuery], revision: u64, name: &str) -> SavedQueryTarget {
    let actual = queries.iter().find(|query| query.name == name).unwrap();
    SavedQueryTarget {
        document_revision: revision,
        object_id: actual.object_id,
        name: actual.name.clone(),
    }
}

fn describe(worker: &crate::Worker, target: SavedQueryTarget) -> Result<Response, Error> {
    request(
        worker,
        Command::DescribeQueryDesign {
            target: QueryDesignTarget {
                document_revision: target.document_revision,
            },
            source: QueryDesignSource::SavedQuery(target),
        },
    )
}

#[test]
fn actual_named_static_families_build_and_import_with_corrupt_user_rows_but_never_run() {
    let mut bytes = source();
    bytes[8 * PAGE] = 0xff;
    let (_directory, path, worker, _) = opened(&bytes);
    let Response::Opened {
        document_revision: revision,
        queries,
        ..
    } = request(&worker, open(&path, "")).unwrap()
    else {
        panic!("actual inventory");
    };
    for (name, names) in [
        ("Static", &["Identifier", "Adjusted"][..]),
        ("Combined", &["Identifier"][..]),
        ("Fixed", &["Bucket", "10", "20"][..]),
    ] {
        let actual = selected(&queries, revision, name);
        let Response::QueryDesignSource {
            source: QueryDesignSource::SavedQuery(verified),
            availability: QueryDesignSourceAvailability::Available(metadata),
            ..
        } = describe(&worker, actual.clone()).unwrap()
        else {
            panic!("static metadata without user rows");
        };
        assert_eq!(verified, actual);
        assert_eq!(metadata.table, name);
        assert_eq!(
            metadata
                .fields
                .iter()
                .map(|field| field.name.as_str())
                .collect::<Vec<_>>(),
            names
        );
        if name == "Static" {
            assert_eq!(metadata.fields[0].scalar_type, Some(ScalarType::Int32));
        }
    }
    let target = QueryDesignTarget {
        document_revision: revision,
    };
    let mut column = DesignColumn::field(1, "Identifier".into());
    column.criteria.push(">1".into());
    let draft = QueryDesignDraft {
        sources: vec![DesignSource {
            id: 1,
            table: "Static".into(),
            alias: Some("q".into()),
        }],
        columns: vec![column],
        ..Default::default()
    };
    let Response::QueryDesignBuilt {
        built, metadata, ..
    } = request(
        &worker,
        Command::BuildQueryDesign {
            target,
            draft: Arc::new(draft),
        },
    )
    .unwrap()
    else {
        panic!("named source build");
    };
    assert_eq!(metadata[0].table, "Static");
    assert_eq!(
        built.sql,
        "SELECT [q].[Identifier] FROM [Static] AS [q] WHERE ([q].[Identifier] > 1);"
    );
    let Response::QueryDesignBuilt {
        built: imported, ..
    } = request(
        &worker,
        Command::ImportQueryDesign {
            target,
            sql: built.sql.clone(),
        },
    )
    .unwrap()
    else {
        panic!("named source import");
    };
    assert_eq!(imported.sql, built.sql);
    assert!(
        request(
            &worker,
            Command::Query {
                options: Default::default(),
                sql: built.sql
            }
        )
        .is_err()
    );
    assert_eq!(std::fs::read(path).unwrap(), bytes);
}

#[test]
fn selected_identity_is_checked_before_parameter_dynamic_or_duplicate_unavailability() {
    let bytes = source();
    let (_directory, path, worker, _) = opened(&bytes);
    let Response::Opened {
        document_revision: revision,
        queries,
        ..
    } = request(&worker, open(&path, "")).unwrap()
    else {
        panic!("actual inventory");
    };
    for (name, reason) in [
        ("Saved", QueryDesignSourceUnavailable::Parameters),
        (
            "Dynamic",
            QueryDesignSourceUnavailable::NeedsSchemaDiscovery,
        ),
        ("Duplicate", QueryDesignSourceUnavailable::Unsupported),
    ] {
        let target = selected(&queries, revision, name);
        let Response::QueryDesignSource {
            source: QueryDesignSource::SavedQuery(verified),
            availability,
            ..
        } = describe(&worker, target.clone()).unwrap()
        else {
            panic!("identity-bound availability");
        };
        assert_eq!(verified, target);
        assert_eq!(
            availability,
            QueryDesignSourceAvailability::Unavailable(reason)
        );
        let mut wrong = target.clone();
        wrong.object_id ^= 1;
        assert!(matches!(
            describe(&worker, wrong),
            Err(Error::StaleSavedQuery)
        ));
        let mut wrong = target.clone();
        wrong.name = "Static".into();
        assert!(matches!(
            describe(&worker, wrong),
            Err(Error::StaleSavedQuery)
        ));
        let mut wrong = target;
        wrong.document_revision = revision + 1;
        assert!(matches!(
            describe(&worker, wrong),
            Err(Error::StaleDocument)
        ));
    }
    assert_eq!(std::fs::read(path).unwrap(), bytes);
}

#[test]
fn corrupted_query_metadata_and_cancelled_service_are_errors_not_shape_availability() {
    let mut bytes = source();
    let fragment = bystanders::row_range(&bytes, FIRST_ID, 1);
    // Keep the known eight-column/four-variable row grammar intact. An
    // offset past the complete record is impossible native geometry, unlike
    // an unsupported historical column-count profile.
    assert_eq!(
        &bytes[fragment.start..fragment.start + 2],
        &8_u16.to_le_bytes()
    );
    assert_eq!(
        &bytes[fragment.end - 3..fragment.end - 1],
        &4_u16.to_le_bytes()
    );
    let first_variable_offset = fragment.end - 5;
    bytes[first_variable_offset..first_variable_offset + 2]
        .copy_from_slice(&u16::MAX.to_le_bytes());
    let (_directory, path, worker, _) = opened(&bytes);
    let Response::Opened {
        document_revision: revision,
        queries,
        ..
    } = request(&worker, open(&path, "")).unwrap()
    else {
        panic!("catalog remains inspectable");
    };
    let target = selected(&queries, revision, "Static");
    assert!(describe(&worker, target.clone()).is_err());
    let (mut document, _) =
        crate::document::Document::open(&path, &mut String::new(), revision, &|| false).unwrap();
    assert!(matches!(
        document.describe_query_design(
            &QueryDesignTarget {
                document_revision: revision
            },
            &QueryDesignSource::SavedQuery(target),
            &|| true
        ),
        Err(Error::Cancelled)
    ));
    assert_eq!(std::fs::read(path).unwrap(), bytes);
}
