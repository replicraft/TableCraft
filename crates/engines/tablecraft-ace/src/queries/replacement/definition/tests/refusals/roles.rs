//! Selected native role cells are checked without interpreting their SQL text.
use super::super::{date, raw_select, select_request};
use super::{accept_read_metadata, refuse_selected_read_metadata};
use tablecraft_testkit::fixtures::access::saved_queries::creation::{
    local_select::Case,
    replacement::metadata::{Cells, override_role},
};

fn request<'a>(
    projections: &'a [raw_select::Projection<'a>],
    sorts: &'a [raw_select::Sort<'a>],
    groups: &'a [&'a str],
) -> raw_select::Request<'a> {
    raw_select::Request {
        selection: Some("[Id] > 0"),
        group_by: groups,
        having: Some("Count(*) > 0"),
        order_by: sorts,
        ..select_request(projections)
    }
}

#[test]
fn both_legacy_profiles_refuse_unknown_selected_read_role_cells_and_preserve_unrelated_cells() {
    let projections = [raw_select::Projection {
        expression: "[Id]",
        alias: Some("Original alias"),
    }];
    let sorts = [raw_select::Sort {
        expression: "[Id]",
        direction: None,
    }];
    let groups = ["[Id]"];
    let original = request(&projections, &sorts, &groups);
    let source = raw_select::source(Case::Ordinary, original);

    for attribute in [6, 8, 9, 10, 11] {
        let mut mutations = vec![
            Cells {
                flag: Some(Some(99)),
                ..Cells::default()
            },
            Cells {
                name2: Some(Some("Unknown Name2")),
                ..Cells::default()
            },
            Cells {
                extra: Some(Some(0)),
                ..Cells::default()
            },
            Cells {
                expression: Some(None),
                ..Cells::default()
            },
            Cells {
                expression: Some(Some("")),
                ..Cells::default()
            },
        ];
        if attribute != 6 {
            mutations.push(Cells {
                name1: Some(Some("Unknown clause metadata")),
                ..Cells::default()
            });
        }

        for cells in mutations {
            let mut selected = source.expected.clone();
            override_role(&mut selected, source.native_query_id, attribute, cells);
            refuse_selected_read_metadata(&selected);

            let unrelated_id = source.native_query_id + 1;
            let unrelated = raw_select::Request {
                destination: "Unrelated",
                captured_at: date(-3.5),
                ..original
            };
            let mut before = raw_select::after(&source.expected, unrelated_id, unrelated);
            override_role(&mut before, unrelated_id, attribute, cells);
            accept_read_metadata(&before, source.native_query_id);
        }
    }
}

#[test]
fn both_legacy_profiles_accept_known_read_flags_sort_spellings_aliases_and_inert_expressions() {
    let projections = [raw_select::Projection {
        expression: "UnboundFunction([Missing])",
        alias: Some("Retained alias"),
    }];
    let groups = ["UnboundGrouping([Missing])"];
    for direction in [None, Some("A"), Some("a"), Some("D"), Some("d")] {
        let sorts = [raw_select::Sort {
            expression: "UnboundSort([Missing])",
            direction,
        }];
        let original = request(&projections, &sorts, &groups);
        let source = raw_select::source(Case::Ordinary, original);
        for flag in [None, Some(0)] {
            let mut before = source.expected.clone();
            for attribute in [6, 8, 9, 10, 11] {
                override_role(
                    &mut before,
                    source.native_query_id,
                    attribute,
                    Cells {
                        flag: Some(flag),
                        ..Cells::default()
                    },
                );
            }
            accept_read_metadata(&before, source.native_query_id);
        }
    }
}
