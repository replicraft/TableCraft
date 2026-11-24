//! Exact native dimensions are shown from captured declaration data.
use super::show;
use crate::{FluentArgs, Locale, Localizer};
use egui::accesskit::Role;
use egui_kittest::{Harness, kittest::Queryable};
use std::num::NonZeroU8;
use tablecraft_builders::table::{SqlFieldAdditionDeclaration, TypedFieldAdditionDeclaration};

#[test]
fn unadorned_summary_keeps_native_text_units_and_decimal_parameters_in_both_locales() {
    for locale in [Locale::EnUs, Locale::De] {
        for declaration in [
            TypedFieldAdditionDeclaration::short_text(NonZeroU8::new(80).unwrap(), false),
            TypedFieldAdditionDeclaration::decimal(28, 4).unwrap(),
        ] {
            let localizer = Localizer::new(locale).unwrap();
            let mut harness = Harness::builder().build_ui_state(
                |ui, state: &mut (Localizer, TypedFieldAdditionDeclaration)| {
                    crate::localization::install(ui.ctx(), &state.0);
                    show(ui, "ExactValue", state.1.into());
                },
                (localizer, declaration),
            );
            crate::configure(&harness.ctx);
            harness.run_steps(3);
            harness.get_by_role_and_label(Role::Label, "ExactValue");
            if declaration.short_text_units().is_some() {
                harness.get_by_role_and_label(Role::Label, "80");
                let label = harness.state().0.text("design-type-short-text");
                harness.get_by_role_and_label(Role::Label, &label);
                let gallery_default = harness.state().0.text("table-draft-short-text");
                assert!(
                    harness
                        .query_by_role_and_label(Role::Label, &gallery_default)
                        .is_none(),
                    "SQL TEXT(80) must not display the gallery's default size of 255"
                );
            } else {
                let label = harness.state().0.text("table-draft-number-decimal");
                harness.get_by_role_and_label(Role::Label, &label);
                let mut arguments = FluentArgs::new();
                arguments.set("precision", "28");
                arguments.set("scale", "4");
                let label = harness
                    .state()
                    .0
                    .format("design-precision-value", &arguments);
                harness.get_by_role_and_label(Role::Label, &label);
            }
        }
    }
}

#[test]
fn binary_byte_capacity_uses_numeric_locale_plural_rules() {
    for (locale, bytes, expected) in [
        (Locale::EnUs, 1, "\u{2068}1\u{2069} byte"),
        (Locale::EnUs, 16, "\u{2068}16\u{2069} bytes"),
        (Locale::De, 1, "\u{2068}1\u{2069} Byte"),
        (Locale::De, 2, "\u{2068}2\u{2069} Bytes"),
        (Locale::De, 5, "\u{2068}5\u{2069} Bytes"),
        (Locale::Ru, 1, "\u{2068}1\u{2069} байт"),
        (Locale::Ru, 2, "\u{2068}2\u{2069} байта"),
        (Locale::Ru, 5, "\u{2068}5\u{2069} байт"),
    ] {
        let localizer = Localizer::new(locale).unwrap();
        let declaration = SqlFieldAdditionDeclaration::Binary(NonZeroU8::new(bytes).unwrap());
        let mut harness = Harness::builder().build_ui_state(
            |ui, state: &mut (Localizer, SqlFieldAdditionDeclaration)| {
                crate::localization::install(ui.ctx(), &state.0);
                show(ui, "Payload", state.1);
            },
            (localizer, declaration),
        );
        crate::configure(&harness.ctx);
        harness.run_steps(3);
        harness.get_by_role_and_label(Role::Label, "Payload");
        harness.get_by_role_and_label(Role::Label, expected);
    }
}
