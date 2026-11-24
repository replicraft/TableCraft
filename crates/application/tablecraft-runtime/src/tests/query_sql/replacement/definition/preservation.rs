//! Mixed native QueryDefs use the same normal Save worker and full-image witness.
use super::{SavedQueryBodyKind, date, save_source};
use tablecraft_testkit::fixtures::access::saved_queries::creation::{
    delete,
    local_select::Case,
    replacement::{Source, bystanders, definition as raw},
};

#[test]
fn normal_save_grows_and_shrinks_selected_body_while_known_bystanders_remain_inert() {
    let targets = ["[Items].*"];
    let long_selection = format!("(Len('{}') > 0)", "Opaque selected text ".repeat(260));
    let after_delete = raw::Body::Delete(delete::Request {
        destination: "Target",
        table: "Items",
        source_alias: None,
        parameters: &[],
        targets: Some(&targets),
        distinct_row: false,
        selection: Some(&long_selection),
        captured_at: date(-2.5),
    });
    let constant = raw::Body::Constant {
        destination: "Target",
        alias: "Answer",
        value: -17,
        captured_at: date(-2.5),
    };
    let long_sql = format!("DELETE [Items].* FROM [Items] WHERE {long_selection}");
    let opaque = "SELECT [Id] FROM [Items] /* literal bystander */ ".repeat(130);

    for (previous, next, sql, before_kind, after_kind) in [
        (
            constant,
            after_delete,
            long_sql.as_str(),
            SavedQueryBodyKind::Read,
            SavedQueryBodyKind::Delete,
        ),
        (
            after_delete,
            constant,
            "SELECT -17 AS [Answer]",
            SavedQueryBodyKind::Delete,
            SavedQueryBodyKind::Read,
        ),
    ] {
        let source = raw::source(Case::Ordinary, previous, next, date(45000.5));
        let before = bystanders::known_cohort(&source.before, source.native_query_id + 1, &opaque);
        let expected = raw::after(&before, source.native_query_id, next, date(45000.5));
        save_source(
            Source {
                before,
                expected,
                native_query_id: source.native_query_id,
            },
            sql,
            before_kind,
            after_kind,
        );
    }
}
