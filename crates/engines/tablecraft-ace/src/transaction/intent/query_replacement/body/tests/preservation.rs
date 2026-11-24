//! Actual TCQR3 source choice and cold reconstruction retain complete opaque cohorts.
use super::recovery::{cold_case, equal_image, image, read};
use super::{Intent, budget, date, literal};
use crate::{
    DeleteQuerySpec, DeleteQueryTargets, QueryAttribute,
    QueryDefinitionReplacementDefinition as Definition, read_saved_query_definition,
};
use std::io::Cursor;
use tablecraft_io::journal;
use tablecraft_model::CatalogScope;
use tablecraft_testkit::{
    fixtures::access::saved_queries::{
        Fragment,
        creation::{
            delete,
            local_select::Case,
            replacement,
            replacement::{bystanders, definition as raw, metadata},
            select,
        },
    },
    support::io::journal::MemoryStorage,
};

fn constant(value: i32, alias: &str) -> raw::Body<'_> {
    raw::Body::Constant {
        destination: "Target",
        alias,
        value,
        captured_at: date(),
    }
}

fn mixed_case(shrink: bool) -> (replacement::Source, Vec<u8>, Definition) {
    let expression = format!("NeverRunMe('{}')", "Memo".repeat(700));
    let old = [select::Projection {
        expression: &expression,
        alias: Some("Before"),
    }];
    let request = delete::Request {
        destination: "Target",
        table: "Items",
        source_alias: None,
        parameters: &[],
        targets: None,
        distinct_row: false,
        selection: Some(&expression),
        captured_at: date(),
    };
    let (previous, next, kind) = if shrink {
        (raw::Body::Select(read(&old)), constant(-17, "Answer"), 4)
    } else {
        (constant(42, "Before"), raw::Body::Delete(request), 3)
    };
    let initial = raw::source(Case::Ordinary, previous, next, date());
    let opaque = "SELECT [Id] FROM [Items] /* literal-only */ ".repeat(130);
    let before = bystanders::known_cohort(&initial.before, initial.native_query_id + 1, &opaque);
    let expected = raw::after(&before, initial.native_query_id, next, date());
    let wire = literal(&before, kind, initial.native_query_id, &expression);
    let definition = if shrink {
        Definition::capture_constant("Target", "Answer", -17, date(), &mut budget(), &|| false)
    } else {
        Definition::capture_delete(
            "Target",
            DeleteQuerySpec {
                table: "Items",
                source_alias: None,
                parameters: &[],
                targets: DeleteQueryTargets::All,
                distinct_row: false,
                selection: Some(&expression),
            },
            date(),
            &mut budget(),
            &|| false,
        )
    }
    .unwrap();
    (
        replacement::Source {
            before,
            expected,
            native_query_id: initial.native_query_id,
        },
        wire,
        definition,
    )
}

#[test]
fn derived_mixed_cohort_growth_and_shrink_use_the_real_cold_checked_v3_journey() {
    for shrink in [false, true] {
        for committed in [false, true] {
            let (source, wire, definition) = mixed_case(shrink);
            assert_eq!(
                image(&source.before)
                    .inspect_recoverable_query_body_replacement_source(
                        "Target",
                        &mut budget(),
                        &|| false,
                    )
                    .unwrap(),
                source.native_query_id,
            );
            if shrink {
                assert_eq!(source.expected.len(), source.before.len());
            }
            assert!(
                image(&source.before)
                    .inspect_query_body_replacement_source("Target", &mut budget(), &|| false)
                    .is_err()
            );
            cold_case(source, wire, definition, committed, !shrink);
        }
    }
}

fn row(id: i32, attribute: u8) -> Fragment<'static> {
    Fragment {
        object: Some(id),
        attribute: Some(attribute),
        ..Default::default()
    }
}

fn action_bystander(
    before: &[u8],
    id: i32,
    delete: bool,
    with_join: bool,
    multiple_tables: bool,
) -> Vec<u8> {
    let mut rows = vec![
        row(id, 0),
        Fragment {
            flag: Some(if delete { 5 } else { 4 }),
            ..row(id, 1)
        },
        Fragment {
            flag: Some(0),
            ..row(id, 3)
        },
        Fragment {
            name1: Some("Items"),
            name2: Some("left_source"),
            ..row(id, 5)
        },
        Fragment {
            expression: Some(if delete { "[left_source].*" } else { "17" }),
            flag: Some(0),
            name2: (!delete).then_some("[left_source].[Score]"),
            ..row(id, 6)
        },
    ];
    if multiple_tables {
        rows.insert(
            4,
            Fragment {
                name1: Some("Items"),
                name2: Some("right_source"),
                ..row(id, 5)
            },
        );
    }
    if with_join {
        rows.push(Fragment {
            expression: Some("[left_source].[Id] = [right_source].[Id]"),
            flag: Some(1),
            name1: Some("left_source"),
            name2: Some("right_source"),
            ..row(id, 7)
        });
    }
    rows.push(row(id, 255));
    bystanders::append(
        before,
        id,
        "ActionBystander",
        if delete { 0x20 } else { 0x30 },
        &rows,
    )
}

#[test]
fn legacy_joined_select_update_and_opaque_select_type_carriers_keep_the_old_positive_route() {
    let initial = raw::source(
        Case::Ordinary,
        constant(42, "Before"),
        constant(-17, "Answer"),
        date(),
    );
    let id = initial.native_query_id + 1;
    // The old bystander certificate is deliberately more permissive than a
    // SQL reconstructor or the new exact-Type cohort: no Type row is inferred.
    let opaque = [
        row(id, 0),
        Fragment {
            flag: Some(32767),
            extra: Some(-99),
            name1: Some("Opaque parameter"),
            ..row(id, 2)
        },
        Fragment {
            name1: Some("Items"),
            name2: Some("a"),
            ..row(id, 5)
        },
        Fragment {
            name1: Some("Items"),
            name2: Some("b"),
            ..row(id, 5)
        },
        Fragment {
            flag: Some(99),
            expression: None,
            ..row(id, 7)
        },
        row(id, 255),
    ];
    let before = bystanders::append(&initial.before, id, "OpaqueSelect", 0, &opaque);
    let before = action_bystander(&before, id + 1, false, true, true);
    let expected = raw::after(
        &before,
        initial.native_query_id,
        constant(-17, "Answer"),
        date(),
    );
    assert_eq!(
        image(&before)
            .inspect_query_body_replacement_source("Target", &mut budget(), &|| false)
            .unwrap(),
        initial.native_query_id
    );
    assert_eq!(
        image(&before)
            .inspect_recoverable_query_body_replacement_source("Target", &mut budget(), &|| false)
            .unwrap(),
        initial.native_query_id
    );
    let candidate = image(&before)
        .prepare_query_body_replacement(
            Definition::capture_constant("Target", "Answer", -17, date(), &mut budget(), &|| false)
                .unwrap(),
            &mut budget(),
            &|| false,
        )
        .unwrap();
    equal_image(candidate.candidate_bytes(), &expected);
    let plan = image(&before)
        .plan_recoverable_query_body_replacement(
            Definition::capture_constant("Target", "Answer", -17, date(), &mut budget(), &|| false)
                .unwrap(),
            &mut budget(),
            &|| false,
        )
        .unwrap();
    equal_image(plan.after_bytes(), &expected);
    assert_eq!(
        plan.intent().encode(&mut budget(), &|| false).unwrap(),
        literal(&before, 4, initial.native_query_id, "unused")
    );
}

#[test]
fn delete_only_join_or_multiple_table_facts_trigger_preservation_without_an_extra_family() {
    // Isolate each structural trigger. A single-table Join is opaque stored
    // metadata here; this does not assert executable relational semantics.
    for (with_join, multiple_tables) in [(false, true), (true, false)] {
        let initial = raw::source(
            Case::Ordinary,
            constant(42, "Before"),
            constant(-17, "Answer"),
            date(),
        );
        let id = initial.native_query_id + 1;
        let before = action_bystander(&initial.before, id, true, with_join, multiple_tables);
        let stored = read_saved_query_definition(
            &mut Cursor::new(&before),
            CatalogScope::new(62741),
            "ActionBystander",
            &mut budget(),
            &|| false,
        )
        .unwrap();
        assert_eq!(
            stored
                .rows()
                .iter()
                .filter(|row| row.attribute() == Some(QueryAttribute::Table))
                .count(),
            if multiple_tables { 2 } else { 1 }
        );
        assert_eq!(
            stored
                .rows()
                .iter()
                .any(|row| row.attribute() == Some(QueryAttribute::Join)),
            with_join
        );
        assert!(
            image(&before)
                .inspect_query_body_replacement_source("Target", &mut budget(), &|| false)
                .is_err()
        );
        assert_eq!(
            image(&before)
                .inspect_recoverable_query_body_replacement_source("Target", &mut budget(), &|| {
                    false
                })
                .unwrap(),
            initial.native_query_id
        );
        assert!(
            image(&before)
                .inspect_recoverable_query_body_replacement_source(
                    "ActionBystander",
                    &mut budget(),
                    &|| false
                )
                .is_err()
        );
        let expected = raw::after(
            &before,
            initial.native_query_id,
            constant(-17, "Answer"),
            date(),
        );
        let plan = image(&before)
            .plan_recoverable_query_body_replacement(
                Definition::capture_constant(
                    "Target",
                    "Answer",
                    -17,
                    date(),
                    &mut budget(),
                    &|| false,
                )
                .unwrap(),
                &mut budget(),
                &|| false,
            )
            .unwrap();
        equal_image(plan.after_bytes(), &expected);
        let selected = Definition::capture_constant(
            "ActionBystander",
            "Answer",
            -17,
            date(),
            &mut budget(),
            &|| false,
        )
        .unwrap();
        assert!(
            image(&before)
                .plan_recoverable_query_body_replacement(selected, &mut budget(), &|| false)
                .is_err()
        );
    }
}

#[test]
fn altered_digest_bound_bystander_or_checksummed_after_never_qualifies_target_effects() {
    let (source, wire, _) = mixed_case(false);
    for changed_before in [false, true] {
        let mut before = source.before.clone();
        let mut after = source.expected.clone();
        let pass_id = source.native_query_id + 5;
        metadata::override_role(
            if changed_before {
                &mut before
            } else {
                &mut after
            },
            pass_id,
            1,
            metadata::Cells {
                name1: Some(Some("ODBC;DRIVER=DifferentUnopenedProvider;")),
                ..Default::default()
            },
        );
        let mut target = MemoryStorage::new(before.clone());
        let mut file = MemoryStorage::new(Vec::new());
        drop(
            journal::prepare_resizable_v3_expected(
                &mut target,
                &mut file,
                &before,
                &after,
                &mut budget(),
                &|| false,
            )
            .unwrap(),
        );
        let original_journal = file.bytes.get_ref().clone();
        let writes = (target.writes, file.writes);
        let checked = journal::inspect_v3(&mut file, &mut budget(), &|| false).unwrap();
        assert!(
            Intent::decode(&wire, &mut budget(), &|| false)
                .unwrap()
                .qualify_retained_recovery(
                    checked,
                    CatalogScope::new(62740),
                    &mut budget(),
                    &|| false
                )
                .is_err()
        );
        assert_eq!((target.writes, file.writes), writes);
        equal_image(target.bytes.get_ref(), &before);
        equal_image(file.bytes.get_ref(), &original_journal);
    }
}
