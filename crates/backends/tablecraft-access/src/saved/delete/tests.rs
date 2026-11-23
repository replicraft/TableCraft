//! Actual raw DELETE fragments reconstruct owned syntax without binding or execution.
use super::reconstruct_saved_delete;
use crate::{
    SavedQueryInspection, SavedReadError, reconstruct_saved_query_inspection,
    reconstruct_saved_read,
};
use std::io::Cursor;
use tablecraft_ace::{SavedQueryDefinition, read_saved_query_definition};
use tablecraft_core::{limits::ResourceBudget, values::LegacyDateTime};
use tablecraft_model::CatalogScope;
use tablecraft_sql::{ParseLimits, parse_query, query::Statement};
use tablecraft_testkit::fixtures::access::saved_queries::creation::{
    delete as raw, local_select::Case, select,
};

fn budget() -> ResourceBudget {
    ResourceBudget::new(512 * 1024 * 1024, 2_000_000, 500_000_000)
}

fn definition(source: &raw::Source) -> SavedQueryDefinition {
    read_saved_query_definition(
        &mut Cursor::new(&source.expected),
        CatalogScope::new(62480),
        "StoredDelete",
        &mut budget(),
        &|| false,
    )
    .unwrap()
}

fn request<'a>(targets: Option<&'a [&'a str]>) -> raw::Request<'a> {
    raw::Request {
        destination: "StoredDelete",
        table: "Items",
        source_alias: None,
        parameters: &[],
        targets,
        distinct_row: false,
        selection: None,
        captured_at: LegacyDateTime::from_ole_days(-2.5).unwrap(),
    }
}

#[test]
fn actual_global_star_and_ordered_qualified_targets_keep_distinct_owned_models() {
    let parameters = [select::Parameter {
        name: "Floor",
        native_type: 4,
        length: None,
    }];
    let targets = ["[src].*", "[Unbound].*"];
    for (mode, sql) in [
        (
            None,
            "PARAMETERS [Floor] LONG; DELETE DISTINCTROW FROM [Items] AS [src] WHERE NeverRunMe([Floor]) > 0",
        ),
        (
            Some(targets.as_slice()),
            "PARAMETERS [Floor] LONG; DELETE DISTINCTROW [src].*, [Unbound].* FROM [Items] AS [src] WHERE NeverRunMe([Floor]) > 0",
        ),
    ] {
        let source = raw::source(
            Case::Ordinary,
            raw::Request {
                source_alias: Some("src"),
                parameters: &parameters,
                distinct_row: true,
                selection: Some("NeverRunMe([Floor]) > 0"),
                ..request(mode)
            },
        );
        let inspected = reconstruct_saved_query_inspection(
            definition(&source),
            ParseLimits::default(),
            &mut budget(),
            &|| false,
        )
        .unwrap();
        let SavedQueryInspection::Delete(saved) = inspected else {
            panic!("actual DELETE family was not selected");
        };
        assert_eq!(
            saved.query(),
            parse_query(sql, ParseLimits::default()).unwrap().query()
        );
        assert_eq!(
            saved.definition().origin().native_id(),
            source.native_query_id
        );
        assert_eq!(saved.definition().origin().flags(), 0x20);
        assert_eq!(
            saved.definition().rows().len(),
            if mode.is_some() { 9 } else { 7 }
        );
        assert!(matches!(saved.query().statement, Statement::Delete(_)));
        assert_eq!(
            reconstruct_saved_read(
                definition(&source),
                ParseLimits::default(),
                &mut budget(),
                &|| false
            )
            .err(),
            Some(SavedReadError::Unsupported)
        );
    }
}

#[test]
fn actual_native_field_lists_refuse_instead_of_becoming_table_wildcards() {
    for targets in [
        &["Table1.col1", "Table1.col2", "Table1.col3"][..],
        &["[Items].[Id]"][..],
        &["*"][..],
        &["[Items].*", "[Items].[Score]"][..],
    ] {
        let source = raw::source(Case::Ordinary, request(Some(targets)));
        assert_eq!(
            reconstruct_saved_delete(
                definition(&source),
                ParseLimits::default(),
                &mut budget(),
                &|| false
            )
            .err(),
            Some(SavedReadError::Unsupported)
        );
        assert_eq!(
            reconstruct_saved_query_inspection(
                definition(&source),
                ParseLimits::default(),
                &mut budget(),
                &|| false
            )
            .err(),
            Some(SavedReadError::Unsupported)
        );
    }
}

#[test]
fn reconstruction_retains_typed_cancellation_and_syntax_pool_refusals() {
    let source = raw::source(Case::Ordinary, request(None));
    assert_eq!(
        reconstruct_saved_delete(
            definition(&source),
            ParseLimits::default(),
            &mut budget(),
            &|| true
        )
        .err(),
        Some(SavedReadError::Cancelled)
    );
    assert!(matches!(
        reconstruct_saved_delete(
            definition(&source),
            ParseLimits::default(),
            &mut ResourceBudget::new(0, 0, 0),
            &|| false
        ),
        Err(SavedReadError::Limit(_))
    ));
}
