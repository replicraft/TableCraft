//! General SELECT saves use real Name/review/actor/ACK/reopen and current Run.
use super::{
    accept_name,
    design::design,
    failures,
    local_select::{Expected, assert_result, complete, saved_run},
    name, opened_source, raw, scratch, sql,
};
use crate::workspace::{
    Desktop,
    test_support::{finish_reads, finish_save},
};
use egui::{Event, Key, Modifiers, accesskit::Role};
use egui_kittest::{Harness, kittest::Queryable};
use std::{
    fs,
    time::{Duration, Instant},
};
use tablecraft_builders::query::DesignExpression;
use tablecraft_core::values::LegacyDateTime;
use tablecraft_runtime::{SaveFailureKind, SaveOutcome, journal_path};
use tablecraft_testkit::fixtures::access::saved_queries::creation::{
    local_select::Case, select as native,
};
use tablecraft_ui::{Action, ObjectKind};

fn request<'a>(projections: &'a [native::Projection<'a>]) -> native::Request<'a> {
    native::Request {
        destination: "Created",
        table: "Items",
        source_alias: None,
        flags: 0,
        top: None,
        parameters: &[],
        projections,
        selection: None,
        group_by: &[],
        having: None,
        order_by: &[],
        captured_at: LegacyDateTime::from_ole_days(45000.5).unwrap(),
    }
}

fn source(case: Case, request: native::Request<'_>) -> raw::Source {
    let source = native::source(case, request);
    raw::Source {
        before: source.before,
        expected: source.expected,
        native_query_id: source.native_query_id,
    }
}

fn run_design(harness: &mut Harness<'_, Desktop>) {
    harness
        .get_all_by_role_and_label(Role::Button, "Run query")
        .next()
        .unwrap()
        .click_accesskit();
    harness.run_steps(1);
    finish_reads(harness);
}

fn enter_parameter(harness: &mut Harness<'_, Desktop>, name: &str, value: &str) {
    assert!(harness.state().state.parameter_prompt_open());
    harness.get_by_role_and_label(Role::TextInput, name).focus();
    harness.run_steps(1);
    harness.key_press_modifiers(Modifiers::COMMAND, Key::A);
    harness.event(Event::Paste(value.into()));
    harness.run_steps(1);
    harness
        .get_by_role_and_label(Role::Button, "OK")
        .click_accesskit();
    harness.run_steps(1);
}

fn field(harness: &mut Harness<'_, Desktop>, index: usize, label: &str, text: &str) {
    harness
        .get_all_by_role_and_label(Role::TextInput, label)
        .nth(index)
        .unwrap()
        .focus();
    harness.run_steps(1);
    harness.key_press_modifiers(Modifiers::COMMAND, Key::A);
    harness.event(Event::Paste(text.into()));
    harness.run_steps(2);
}

#[test]
fn authored_grouped_parameter_select_name_cancel_then_full_save_reopen_and_saved_run() {
    let projections = [
        native::Projection {
            expression: "[Id]",
            alias: None,
        },
        native::Projection {
            expression: "Sum([Score])",
            alias: Some("Total"),
        },
    ];
    let mut expected = request(&projections);
    expected.flags = 18;
    expected.top = Some("2");
    expected.parameters = &[native::Parameter {
        name: "Floor",
        native_type: 4,
        length: None,
    }];
    expected.selection = Some("([Score] >= [Floor])");
    expected.group_by = &["[Id]"];
    expected.having = Some("(Sum([Score]) >= 20)");
    expected.order_by = &[native::Sort {
        expression: "[Total]",
        direction: Some("D"),
    }];
    let (_directory, path, source, clock, mut harness) =
        opened_source(source(Case::Ordinary, expected));
    scratch(&mut harness);
    sql(&mut harness, "SELECT 7 AS Previous");
    run_design(&mut harness);
    let previous = harness
        .state()
        .state
        .query_data
        .as_ref()
        .unwrap()
        .rows
        .as_ptr();
    let authored = "PARAMETERS Floor INTEGER; SELECT DISTINCT TOP 2 Id,Sum(Score) AS Total \
         FROM Items WHERE Score>=Floor GROUP BY Id HAVING Sum(Score)>=20 ORDER BY Total DESC;";
    sql(&mut harness, authored);
    let old = harness.state().state.active_object().unwrap();
    name(&mut harness, false);
    harness
        .get_by_role_and_label(Role::Button, "Cancel")
        .click_accesskit();
    harness.run_steps(2);
    assert_eq!(harness.state().state.sql, authored);
    assert_eq!(
        harness
            .state()
            .state
            .query_data
            .as_ref()
            .unwrap()
            .rows
            .as_ptr(),
        previous
    );
    assert_eq!(clock.calls(), 0);
    assert_eq!(fs::read(&path).unwrap(), source.before);
    name(&mut harness, false);
    complete(&mut harness, &path, &source, clock.as_ref(), &old);
    let (original, proposed, _, _) = harness.state().state.saved_query_sql().unwrap();
    assert_eq!(original, authored);
    assert_eq!(proposed, authored);
    harness
        .get_by_role_and_label(Role::Button, "Run saved query")
        .click_accesskit();
    harness.run_steps(2);
    assert!(harness.state().state.parameter_prompt_open());
    harness.get_by_role_and_label(Role::TextInput, "Floor");
    harness
        .get_by_role_and_label(Role::Button, "Cancel")
        .click_accesskit();
    harness.run_steps(2);
    assert!(!harness.state().state.parameter_prompt_open());
    assert_eq!(clock.calls(), 1);
    harness
        .get_by_role_and_label(Role::Button, "Run saved query")
        .click_accesskit();
    harness.run_steps(2);
    enter_parameter(&mut harness, "Floor", "2");
    finish_reads(&mut harness);
    assert_result(
        &mut harness,
        &Expected {
            columns: &["Id", "Total"],
            rows: &[&[Some("3"), Some("30")], &[Some("2"), Some("20")]],
        },
    );
    assert_eq!(clock.calls(), 1);
    assert_eq!(fs::read(&path).unwrap(), source.expected);
    assert!(!journal_path(&path).exists());
}

#[test]
fn real_qbe_computed_criteria_return_and_parameters_save_then_late_run_error_keeps_rows() {
    let projections = [
        native::Projection {
            expression: "([Items].[Id] + 10)",
            alias: Some("Raised"),
        },
        native::Projection {
            expression: "[Score]",
            alias: None,
        },
    ];
    let mut expected = request(&projections);
    expected.flags = 16;
    expected.top = Some("1");
    expected.parameters = &[native::Parameter {
        name: "Minimum",
        native_type: 4,
        length: None,
    }];
    expected.selection = Some("([Score] >= [Minimum])");
    expected.order_by = &[native::Sort {
        expression: "([Items].[Id] + 10)",
        direction: None,
    }];
    let (_directory, path, source, clock, mut harness) =
        opened_source(source(Case::Ordinary, expected));
    scratch(&mut harness);
    sql(
        &mut harness,
        "PARAMETERS Minimum LONG; SELECT Id,Score FROM Items ORDER BY Id",
    );
    design(&mut harness);
    // Import retains the authored unqualified operand as an owned expression.
    // Editing another Field cell must not qualify this untouched Score operand.
    assert!(matches!(
        &harness.state().state.query_design_draft().unwrap().columns[1].expression,
        DesignExpression::Expression(operand) if operand == "[Score]"
    ));
    field(
        &mut harness,
        0,
        "Field expression",
        "Raised: [Items].[Id] + 10",
    );
    field(&mut harness, 1, "Criterion", ">= [Minimum]");
    field(&mut harness, 0, "Return values", "1");
    let old = harness.state().state.active_object().unwrap();
    name(&mut harness, false);
    let named = harness.state().state.query_design_request().unwrap();
    harness
        .get_by_role_and_label(Role::Button, "Cancel")
        .click_accesskit();
    harness.run_steps(2);
    assert_eq!(harness.state().state.query_design_request(), Some(named));
    assert_eq!(clock.calls(), 0);
    assert_eq!(fs::read(&path).unwrap(), source.before);
    name(&mut harness, false);
    complete(&mut harness, &path, &source, clock.as_ref(), &old);
    assert_eq!(
        harness
            .state()
            .state
            .query_design_draft()
            .unwrap()
            .parameters[0]
            .name
            .as_str(),
        "Minimum"
    );
    run_design(&mut harness);
    enter_parameter(&mut harness, "Minimum", "20");
    finish_reads(&mut harness);
    assert_result(
        &mut harness,
        &Expected {
            columns: &["Raised", "Score"],
            rows: &[&[Some("12"), Some("20")]],
        },
    );
    let previous = harness
        .state()
        .state
        .query_data
        .as_ref()
        .unwrap()
        .rows
        .as_ptr();
    design(&mut harness);
    field(
        &mut harness,
        0,
        "Field expression",
        "Raised: 1 / ([Items].[Id] - 3)",
    );
    run_design(&mut harness);
    enter_parameter(&mut harness, "Minimum", "20");
    let deadline = Instant::now() + Duration::from_secs(10);
    while harness.state().state.busy {
        assert!(
            Instant::now() < deadline,
            "late actual Run error must terminate"
        );
        harness.run_steps(1);
        std::thread::yield_now();
    }
    harness.run_steps(2);
    let labels = harness
        .get_all_by_role(Role::Label)
        .filter_map(|node| node.value())
        .collect::<Vec<_>>();
    assert!(
        labels
            .iter()
            .any(|text| text.to_lowercase().contains("division by zero")),
        "visible current-draft failure: {labels:?}"
    );
    assert!(harness.state().state.error.is_some());
    assert_eq!(
        harness
            .state()
            .state
            .query_data
            .as_ref()
            .unwrap()
            .rows
            .as_ptr(),
        previous
    );
    assert!(!harness.state().editing.has_save());
    assert_eq!(clock.calls(), 1);
    assert_eq!(fs::read(&path).unwrap(), source.expected);
    assert!(!journal_path(&path).exists());
}

#[test]
fn first_general_expression_query_initializes_real_storage_and_runs_after_guarded_reopen() {
    let projections = [native::Projection {
        expression: "([Id] + 1)",
        alias: Some("Raised"),
    }];
    let mut expected = request(&projections);
    expected.flags = 16;
    expected.top = Some("1");
    expected.selection = Some("([Score] >= 10)");
    expected.order_by = &[native::Sort {
        expression: "[Raised]",
        direction: Some("D"),
    }];
    let (_directory, path, source, clock, mut harness) =
        opened_source(source(Case::MissingStorage, expected));
    scratch(&mut harness);
    sql(
        &mut harness,
        "SELECT TOP 1 Id+1 AS Raised FROM Items WHERE Score>=10 ORDER BY Raised DESC",
    );
    let old = harness.state().state.active_object().unwrap();
    name(&mut harness, false);
    complete(&mut harness, &path, &source, clock.as_ref(), &old);
    saved_run(
        &mut harness,
        &Expected {
            columns: &["Raised"],
            rows: &[&[Some("2")]],
        },
    );
    assert_eq!(clock.calls(), 1);
    assert_eq!(fs::read(&path).unwrap(), source.expected);
}

#[test]
fn unsupported_derived_join_save_keeps_name_authored_sql_prior_result_and_complete_source() {
    let projections = [native::Projection {
        expression: "[Id]",
        alias: None,
    }];
    let (_directory, path, source, clock, mut harness) =
        opened_source(source(Case::Ordinary, request(&projections)));
    scratch(&mut harness);
    sql(&mut harness, "SELECT 7 AS Previous");
    run_design(&mut harness);
    let previous = harness
        .state()
        .state
        .query_data
        .as_ref()
        .unwrap()
        .rows
        .as_ptr();
    let authored =
        "SELECT p.Id FROM (SELECT Id FROM Items) AS p INNER JOIN Items AS q ON p.Id=q.Id";
    sql(&mut harness, authored);
    let old = harness.state().state.active_object().unwrap();
    name(&mut harness, false);
    accept_name(&mut harness);
    let deadline = Instant::now() + Duration::from_secs(10);
    while harness.state().state.busy || harness.state().editing.has_save() {
        assert!(
            Instant::now() < deadline,
            "unsupported real review must terminate"
        );
        harness.run_steps(1);
        std::thread::yield_now();
    }
    harness.run_steps(2);
    assert!(harness.state().state.query_creation_name_open());
    assert_eq!(
        harness
            .get_by_role_and_label(Role::TextInput, "Query Name")
            .value()
            .as_deref(),
        Some("Created")
    );
    assert_eq!(harness.state().state.active_object().as_ref(), Some(&old));
    assert_eq!(harness.state().state.sql, authored);
    assert_eq!(
        harness
            .state()
            .state
            .query_data
            .as_ref()
            .unwrap()
            .rows
            .as_ptr(),
        previous
    );
    assert!(harness.state().state.error.is_some());
    assert_eq!(clock.calls(), 1);
    assert_eq!(fs::read(&path).unwrap(), source.before);
    assert!(!journal_path(&path).exists());
    harness
        .get_by_role_and_label(Role::Button, "Cancel")
        .click_accesskit();
    harness.run_steps(2);
    assert!(!harness.state().state.query_creation_name_open());
    assert_eq!(harness.state().state.sql, authored);
}

#[test]
fn stale_actual_name_request_cannot_review_or_save_over_newer_authored_sql() {
    let projections = [native::Projection {
        expression: "([Score] + 1)",
        alias: Some("Raised"),
    }];
    let (_directory, path, source, clock, mut harness) =
        opened_source(source(Case::Ordinary, request(&projections)));
    scratch(&mut harness);
    sql(&mut harness, "SELECT 7 AS Previous");
    run_design(&mut harness);
    let previous = harness
        .state()
        .state
        .query_data
        .as_ref()
        .unwrap()
        .rows
        .as_ptr();
    sql(&mut harness, "SELECT Score+1 AS Raised FROM Items");
    name(&mut harness, false);
    let Action::ReviewQueryCreation { request } = harness
        .state_mut()
        .state
        .submit_query_creation_name()
        .unwrap()
    else {
        panic!("actual issued Name request");
    };
    assert!(
        harness
            .state()
            .state
            .query_creation_request_current(&request)
    );
    // Public submission removes Name synchronously; render that removal before
    // directing focus to the newly enabled underlying SQL editor.
    harness.run_steps(2);
    sql(&mut harness, "SELECT Score+2 AS Raised FROM Items");
    assert_eq!(
        harness.state().state.sql,
        "SELECT Score+2 AS Raised FROM Items"
    );
    assert!(
        !harness
            .state()
            .state
            .query_creation_request_current(&request)
    );
    let generation = harness.state().generation;
    harness.state_mut().save_query_creation(request);
    harness.run_steps(2);
    assert_eq!(harness.state().generation, generation);
    assert!(!harness.state().state.busy);
    assert!(!harness.state().editing.has_save());
    assert_eq!(
        harness.state().state.sql,
        "SELECT Score+2 AS Raised FROM Items"
    );
    assert_eq!(
        harness
            .state()
            .state
            .query_data
            .as_ref()
            .unwrap()
            .rows
            .as_ptr(),
        previous
    );
    assert_eq!(clock.calls(), 0);
    assert_eq!(fs::read(&path).unwrap(), source.before);
    assert!(!journal_path(&path).exists());
}

#[test]
fn changed_physical_source_retains_real_select_failure_custody_until_release_and_ack() {
    let projections = [native::Projection {
        expression: "([Score] + 1)",
        alias: Some("Raised"),
    }];
    let (_directory, path, source, clock, mut harness) =
        opened_source(source(Case::Ordinary, request(&projections)));
    scratch(&mut harness);
    let authored = "SELECT Score+1 AS Raised FROM Items";
    sql(&mut harness, authored);
    let old = harness.state().state.active_object().unwrap();
    name(&mut harness, false);
    failures::begin_review(&mut harness);
    let (generation, review, capability) = failures::review(&harness);
    let mut foreign = source.before;
    foreign[3 * 4096 + 3000] ^= 1;
    fs::write(&path, &foreign).unwrap();
    harness
        .state_mut()
        .start_reviewed_query_creation(generation, review, capability);
    let report = finish_save(&mut harness);
    let SaveOutcome::Failed(failure) = report.outcome else {
        panic!("source drift must fail under the real actor: {report:?}");
    };
    assert_eq!(failure.kind, SaveFailureKind::SourceChanged);
    assert!(failure.can_release);
    assert!(!failure.can_recover);
    assert!(harness.state().editing.has_save());
    assert_eq!(harness.state().state.active_object().as_ref(), Some(&old));
    assert_eq!(harness.state().state.sql, authored);
    assert_eq!(clock.calls(), 1);
    assert_eq!(fs::read(&path).unwrap(), foreign);
    assert!(!journal_path(&path).exists());
    let release = harness.state().state.localizer.text("editing-release");
    harness
        .get_by_role_and_label(Role::Button, &release)
        .click_accesskit();
    harness.run_steps(1);
    assert!(matches!(
        finish_save(&mut harness).outcome,
        SaveOutcome::Released {
            current_outcome: None,
            last_completed: None
        }
    ));
    let close = harness.state().state.localizer.text("backstage-close");
    harness
        .get_by_role_and_label(Role::Button, &close)
        .click_accesskit();
    harness.run_steps(2);
    assert!(!harness.state().editing.has_save());
    assert_eq!(harness.state().state.sql, authored);
    assert!(
        !harness
            .state()
            .state
            .database
            .as_ref()
            .unwrap()
            .queries
            .iter()
            .any(|query| query.name == "Created")
    );
    assert!(matches!(
        harness.state().state.active_object().unwrap().target.kind,
        ObjectKind::Sql
    ));
    assert_eq!(clock.calls(), 1);
    assert_eq!(fs::read(&path).unwrap(), foreign);
    assert!(!journal_path(&path).exists());
}

mod unicode;
