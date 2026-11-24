//! Export deterministic shared UI frames, without opening an OS window or database.
#[path = "render_preview/database_options.rs"]
mod database_options;
#[path = "render_preview/date_residue.rs"]
mod date_residue;
#[path = "render_preview/field_addition.rs"]
mod field_addition;
#[path = "render_preview/field_drop.rs"]
mod field_drop;
#[path = "render_preview/field_rename.rs"]
mod field_rename;
#[path = "render_preview/initial_numbers.rs"]
mod initial_numbers;
#[path = "render_preview/initial_properties.rs"]
mod initial_properties;
#[path = "render_preview/initial_wide.rs"]
mod initial_wide;
#[path = "render_preview/navigation.rs"]
mod navigation;
#[path = "render_preview/query_collections.rs"]
mod query_collections;
#[path = "render_preview/query_declarations.rs"]
mod query_declarations;
#[path = "render_preview/query_delete.rs"]
mod query_delete;
#[path = "render_preview/query_limits.rs"]
mod query_limits;
#[path = "render_preview/query_predicate.rs"]
mod query_predicate;
#[path = "render_preview/query_sources.rs"]
mod query_sources;
#[path = "render_preview/saved_sql.rs"]
mod saved_sql;
#[path = "render_preview/table_creation.rs"]
mod table_creation;
#[path = "render_preview/table_rename.rs"]
mod table_rename;
#[path = "render_preview/updates.rs"]
mod updates;

use egui_kittest::{Harness, kittest::Queryable};
use image::ImageFormat;
use std::{env, error::Error, fs, io, path::PathBuf};
use tablecraft_ui::{
    FluentArgs, Locale, Localizer, Theme,
    preview::{Preview, Scene},
};

const ANIMATED_SCENE_STEPS: usize = 3;
const LAYOUT_SETTLE_STEPS: usize = 2;
const MIN_SCALE: f32 = 1.0;
const MAX_SCALE: f32 = 2.0;
const MAX_F6_STEPS: u8 = 5;
const INITIAL_FIELD_NAME: &str = "Name";
const INITIAL_RECORD_TEXT: &str = "Ada";
const INITIAL_BOOLEAN_FIELD: &str = "Enabled";

fn main() -> Result<(), Box<dyn Error>> {
    let directory = env::var_os("TABLECRAFT_PREVIEW_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(".cache/ui-previews"));
    let locale = setting("TABLECRAFT_PREVIEW_LOCALE", "en-US")?.parse::<Locale>()?;
    let regional_locale = setting("TABLECRAFT_PREVIEW_REGIONAL_LOCALE", "en-US")?;
    regional_locale.parse::<icu_locale_core::Locale>()?;
    let theme_name = setting("TABLECRAFT_PREVIEW_THEME", "light")?;
    let theme = match theme_name.as_str() {
        "light" => Theme::Light,
        "dark" => Theme::Dark,
        _ => return Err(io::Error::other("preview theme must be light or dark").into()),
    };
    let scenes = match env::var("TABLECRAFT_PREVIEW_SCENE") {
        Ok(scene) => vec![scene.parse::<Scene>()?],
        Err(env::VarError::NotPresent) => Scene::ALL.to_vec(),
        Err(error) => return Err(error.into()),
    };
    let host = setting("TABLECRAFT_PREVIEW_HOST", "synthetic")?;
    if !matches!(host.as_str(), "synthetic" | "normal") {
        return Err(io::Error::other("preview host must be synthetic or normal").into());
    }
    let mut font_search = match env::var("TABLECRAFT_PREVIEW_FONT_SEARCH") {
        Ok(query) => Some(query),
        Err(env::VarError::NotPresent) => None,
        Err(error) => return Err(error.into()),
    };
    let query_collection_mode = setting("TABLECRAFT_PREVIEW_QUERY_COLLECTIONS", "none")?;
    if !query_collections::is_mode(&query_collection_mode) {
        return Err(io::Error::other("unknown query collection preview mode").into());
    }
    if query_collection_mode != "none" && scenes != [Scene::Query] {
        return Err(io::Error::other("query collection rendering requires the query scene").into());
    }
    let query_collection_suffix = if query_collection_mode == "none" {
        String::new()
    } else {
        format!("-query-collections-{query_collection_mode}")
    };
    let query_sources = setting("TABLECRAFT_PREVIEW_QUERY_SOURCES", "none")?;
    if !query_sources::is_mode(&query_sources) {
        return Err(io::Error::other("unknown query source preview tab").into());
    }
    if query_sources != "none" && scenes != [Scene::QueryDesignTables] {
        return Err(io::Error::other("query source tabs require query-design-tables").into());
    }
    let sources_suffix = if query_sources == "none" {
        String::new()
    } else {
        format!("-sources-{query_sources}")
    };
    let query_declarations = setting("TABLECRAFT_PREVIEW_QUERY_PARAMETERS", "none")?;
    if !query_declarations::is_mode(&query_declarations) {
        return Err(io::Error::other("unknown query declaration preview mode").into());
    }
    if query_declarations != "none" && scenes != [Scene::QueryDesign] {
        return Err(io::Error::other("query declaration rendering requires query-design").into());
    }
    let declarations_suffix = if query_declarations == "none" {
        String::new()
    } else {
        format!("-parameters-{query_declarations}")
    };
    let query_predicate = setting("TABLECRAFT_PREVIEW_QUERY_PREDICATE", "none")?;
    if !query_predicate::is_mode(&query_predicate) {
        return Err(io::Error::other("unknown query predicate preview mode").into());
    }
    if query_predicate != "none" && scenes != [Scene::QueryDesign] {
        return Err(io::Error::other("query predicate rendering requires query-design").into());
    }
    let predicate_suffix = if query_predicate == "none" {
        String::new()
    } else {
        format!("-return-{query_predicate}")
    };
    let query_delete = match setting("TABLECRAFT_PREVIEW_QUERY_DELETE", "false")?.as_str() {
        "false" => false,
        "true" => true,
        _ => return Err(io::Error::other("query-delete setting must be true or false").into()),
    };
    if query_delete && scenes != [Scene::QueryDesign] {
        return Err(io::Error::other("query-delete rendering requires query-design").into());
    }
    let delete_suffix = if query_delete { "-delete" } else { "" };
    let query_limits = match setting("TABLECRAFT_PREVIEW_QUERY_LIMITS", "false")?.as_str() {
        "false" => false,
        "true" => true,
        _ => return Err(io::Error::other("query-limits setting must be true or false").into()),
    };
    if query_limits && scenes != [Scene::Query] {
        return Err(io::Error::other("query-limits rendering requires the query scene").into());
    }
    let query_limits_suffix = if query_limits { "-limits" } else { "" };
    let update_mode = setting("TABLECRAFT_PREVIEW_UPDATES", "none")?;
    if !updates::is_mode(&update_mode) {
        return Err(io::Error::other("unknown update preview mode").into());
    }
    if update_mode != "none" && scenes != [Scene::About] {
        return Err(io::Error::other("update rendering requires the About scene").into());
    }
    let update_suffix = if update_mode == "none" {
        String::new()
    } else {
        format!("-updates-{update_mode}")
    };

    if font_search.is_some() && scenes != [Scene::Datasheet] {
        return Err(io::Error::other("font-search rendering requires the datasheet scene").into());
    }
    let search_suffix = if font_search.is_some() {
        "-font-search"
    } else {
        ""
    };
    let field_gallery = match setting("TABLECRAFT_PREVIEW_FIELD_GALLERY", "false")?.as_str() {
        "false" => false,
        "true" => true,
        _ => return Err(io::Error::other("field-gallery setting must be true or false").into()),
    };
    if field_gallery && scenes != [Scene::InitialTableDraft] {
        return Err(
            io::Error::other("field-gallery rendering requires initial-table-draft").into(),
        );
    }
    let gallery_suffix = if field_gallery { "-field-gallery" } else { "" };
    let navigation_collapsed =
        match setting("TABLECRAFT_PREVIEW_NAVIGATION_COLLAPSED", "false")?.as_str() {
            "false" => false,
            "true" => true,
            _ => {
                return Err(
                    io::Error::other("navigation-collapsed setting must be true or false").into(),
                );
            }
        };
    if navigation_collapsed && scenes != [Scene::Datasheet] {
        return Err(io::Error::other("collapsed navigation rendering requires datasheet").into());
    }
    let navigation_suffix = if navigation_collapsed {
        "-navigation-collapsed"
    } else {
        ""
    };
    let legacy_number = setting("TABLECRAFT_PREVIEW_NUMBER_COLUMN", "none")?;
    let field_mode = setting("TABLECRAFT_PREVIEW_FIELD_ADDITION", "none")?;
    if legacy_number != "none" && field_mode != "none" {
        return Err(io::Error::other("choose one field-addition preview setting").into());
    }
    let legacy = field_mode == "none";
    let field_addition = if legacy { legacy_number } else { field_mode };
    if !field_addition::is_mode(&field_addition) {
        return Err(io::Error::other("unknown field-addition preview mode").into());
    }
    let field_scene = if field_addition.starts_with("design-") {
        Scene::Design
    } else {
        Scene::Datasheet
    };
    if field_addition != "none" && scenes != [field_scene] {
        return Err(io::Error::other(
            "field-addition preview requires its Design or datasheet scene",
        )
        .into());
    }
    let field_addition_suffix = if field_addition == "none" {
        String::new()
    } else if legacy {
        format!("-number-{field_addition}")
    } else {
        format!("-field-addition-{field_addition}")
    };
    let field_drop = setting("TABLECRAFT_PREVIEW_FIELD_DROP", "none")?;
    if !field_drop::is_mode(&field_drop) {
        return Err(io::Error::other("unknown field deletion preview mode").into());
    }
    if field_drop != "none" && scenes != [Scene::Datasheet] {
        return Err(io::Error::other("field deletion preview requires datasheet").into());
    }
    let field_drop_suffix = if field_drop == "none" {
        String::new()
    } else {
        format!("-field-drop-{field_drop}")
    };
    let field_rename = setting("TABLECRAFT_PREVIEW_FIELD_RENAME", "none")?;
    if !field_rename::is_mode(&field_rename) {
        return Err(io::Error::other("unknown field rename preview mode").into());
    }
    if field_rename != "none" && scenes != [Scene::Datasheet] {
        return Err(io::Error::other("field rename preview requires datasheet").into());
    }
    let field_rename_suffix = if field_rename == "none" {
        String::new()
    } else {
        format!("-field-rename-{field_rename}")
    };
    let database_options = setting("TABLECRAFT_PREVIEW_DATABASE_OPTIONS", "none")?;
    if !database_options::is_mode(&database_options) {
        return Err(io::Error::other("unknown database Options preview mode").into());
    }
    if database_options != "none" && scenes != [Scene::Datasheet] {
        return Err(io::Error::other("database Options preview requires datasheet").into());
    }
    let database_options_suffix = if database_options == "none" {
        String::new()
    } else {
        format!("-database-options-{database_options}")
    };
    let saved_sql = setting("TABLECRAFT_PREVIEW_SAVED_SQL", "none")?;
    if !saved_sql::is_mode(&saved_sql) {
        return Err(io::Error::other("unknown saved SQL preview mode").into());
    }
    if saved_sql != "none" && scenes != [Scene::SavedQuery] {
        return Err(io::Error::other("saved SQL preview requires saved-query scene").into());
    }
    let saved_sql_suffix = if saved_sql == "none" {
        String::new()
    } else {
        format!("-sql-{saved_sql}")
    };
    let table_rename = match setting("TABLECRAFT_PREVIEW_TABLE_RENAME", "false")?.as_str() {
        "false" => false,
        "true" => true,
        _ => return Err(io::Error::other("table-rename setting must be true or false").into()),
    };
    if table_rename && scenes != [Scene::Datasheet] {
        return Err(io::Error::other("table-rename rendering requires the datasheet scene").into());
    }
    let rename_suffix = if table_rename { "-table-rename" } else { "" };
    let initial_edit = setting("TABLECRAFT_PREVIEW_INITIAL_EDIT", "none")?;
    let initial_suffix = match initial_edit.as_str() {
        "none" => "",
        "wide-first" => "-initial-wide-first",
        "wide-last" => "-initial-wide-last",
        "rename" => "-initial-rename",
        "record" => "-initial-record",
        "boolean" => "-initial-boolean",
        "boolean-omitted" => "-initial-boolean-omitted",
        "field-menu" => "-initial-field-menu",
        "delete-field" => "-initial-delete-field",
        "design" => "-initial-design",
        "design-type" => "-initial-design-type",
        "design-properties" => "-initial-design-properties",
        "design-description" => "-initial-design-description",
        "design-default" => "-initial-design-default",
        "design-number-size" => "-initial-design-number-size",
        "design-decimal" => "-initial-design-decimal",
        _ => {
            return Err(io::Error::other(
                "initial edit must be none, wide-first, wide-last, rename, record, boolean, boolean-omitted, field-menu, delete-field, design, design-type, design-properties, design-description, design-default, design-number-size or design-decimal",
            )
            .into());
        }
    };
    if !initial_suffix.is_empty() && scenes != [Scene::InitialTableDraft] {
        return Err(io::Error::other("initial editing requires initial-table-draft").into());
    }
    let table_command = setting("TABLECRAFT_PREVIEW_TABLE_COMMAND", "none")?;
    let date_residue = setting("TABLECRAFT_PREVIEW_DATE_RESIDUE", "none")?;
    if !matches!(
        date_residue.as_str(),
        "none" | "seconds" | "fractional" | "raw"
    ) {
        return Err(
            io::Error::other("date residue must be none, seconds, fractional or raw").into(),
        );
    }
    if date_residue != "none" && scenes != [Scene::Datasheet] {
        return Err(io::Error::other("date residue requires the datasheet scene").into());
    }
    let date_suffix = if date_residue == "none" {
        String::new()
    } else {
        format!("-date-residue-{date_residue}")
    };
    let table_suffix = match table_command.as_str() {
        "none" => "",
        "create" => "-create-table",
        "save-name" => "-table-save-name",
        "create-design" => "-create-design",
        "design-key" => "-design-key",
        "design-new-row" => "-design-new-row",
        "design-type-menu" => "-design-type-menu",
        "design-existing-pending" => "-design-existing-pending",
        "design-existing-selected" => "-design-existing-selected",
        "design-delete-ready" => "-design-delete-ready",
        "design-delete-field" => "-design-delete-field",
        "design-keyless-prompt" => "-design-keyless-prompt",
        "design-keyless-only-prompt" => "-design-keyless-only-prompt",
        _ => {
            return Err(io::Error::other("table command must be none, create, save-name, create-design, design-key, design-new-row, design-type-menu, design-existing-pending, design-existing-selected, design-delete-ready, design-delete-field, design-keyless-prompt or design-keyless-only-prompt").into());
        }
    };
    if !table_suffix.is_empty()
        && !matches!(
            scenes.as_slice(),
            [Scene::FirstTableReady | Scene::AdditionalTableReady]
        )
    {
        return Err(io::Error::other("table command requires a table-ready scene").into());
    }
    let width = dimension("TABLECRAFT_PREVIEW_WIDTH", "1280")?;
    let height = dimension("TABLECRAFT_PREVIEW_HEIGHT", "820")?;
    let scale = setting("TABLECRAFT_PREVIEW_SCALE", "1")?.parse::<f32>()?;
    if !(MIN_SCALE..=MAX_SCALE).contains(&scale) {
        return Err(io::Error::other("preview scale must be finite and between 1 and 2").into());
    }
    let scale_suffix = if scale == MIN_SCALE {
        String::new()
    } else {
        format!("@{scale}x")
    };
    let focus_steps = setting("TABLECRAFT_PREVIEW_F6_STEPS", "0")?.parse::<u8>()?;
    if focus_steps > MAX_F6_STEPS {
        return Err(io::Error::other("preview F6 steps must be between 0 and 5").into());
    }
    let ribbon_focus = setting("TABLECRAFT_PREVIEW_RIBBON_FOCUS", "none")?;
    let ribbon_suffix = match ribbon_focus.as_str() {
        "none" => "",
        "tab" => "-ribbon-tab",
        "commands" => "-ribbon-commands",
        _ => {
            return Err(
                io::Error::other("preview Ribbon focus must be none, tab or commands").into(),
            );
        }
    };
    let interaction_count = usize::from(!ribbon_suffix.is_empty())
        + usize::from(navigation_collapsed)
        + usize::from(focus_steps != 0)
        + usize::from(font_search.is_some())
        + usize::from(field_gallery)
        + usize::from(!table_suffix.is_empty())
        + usize::from(date_residue != "none")
        + usize::from(!initial_suffix.is_empty())
        + usize::from(table_rename)
        + usize::from(saved_sql != "none")
        + usize::from(field_addition != "none")
        + usize::from(field_drop != "none")
        + usize::from(field_rename != "none")
        + usize::from(database_options != "none")
        + usize::from(query_limits)
        + usize::from(query_delete)
        + usize::from(query_predicate != "none")
        + usize::from(query_declarations != "none")
        + usize::from(update_mode != "none");
    if interaction_count > 1 {
        return Err(io::Error::other("choose one preview interaction workflow").into());
    }
    let focus_suffix = if focus_steps == 0 {
        String::new()
    } else {
        format!("-f6-{focus_steps}")
    };
    fs::create_dir_all(&directory)?;

    let mut preview = Preview::new(Scene::Datasheet);
    preview.state_mut().localizer = Localizer::new(locale)?;
    preview.state_mut().theme = theme;
    preview.state_mut().formatting.system_locale = Some(regional_locale);
    let mut harness = Harness::builder()
        .with_size(egui::vec2(width, height))
        .with_pixels_per_point(scale)
        .with_os(egui::os::OperatingSystem::Windows)
        .with_max_steps(32)
        .build_ui_state(
            |ui, preview: &mut Preview| {
                // kittest adds an eight-point demonstration frame around UiState.
                // The real desktop receives a full-viewport root Ui without it.
                let viewport = ui.ctx().viewport_rect();
                // NO_CLONE: Ui::new needs an owned Context handle while the harness and
                // original root Ui retain the same context; clone shares egui state, not
                // widget/database payloads.
                let mut root = egui::Ui::new(
                    ui.ctx().clone(),
                    egui::Id::new("tablecraft_preview_root"),
                    egui::UiBuilder::new()
                        .layer_id(egui::LayerId::background())
                        .max_rect(viewport),
                );
                root.set_clip_rect(viewport);
                preview.show(&mut root);
            },
            preview,
        );
    tablecraft_ui::configure(&harness.ctx);
    assert_eq!(
        harness.ctx.viewport_rect().size(),
        egui::vec2(width, height)
    );
    assert_eq!(harness.ctx.pixels_per_point(), scale);

    for scene in scenes {
        harness.state_mut().set_scene(scene);
        // Retain synthetic data and the resource-free host while exercising
        // normal presentation gates explicitly.
        harness.state_mut().state_mut().mock_preview = host == "synthetic";
        if update_mode != "none" {
            updates::apply(harness.state_mut(), &update_mode);
        }
        let animated = scene.is_animated() || updates::is_animated(&update_mode);

        if date_residue != "none" {
            date_residue::apply(harness.state_mut(), &date_residue);
        }
        // Layout captures should not acquire a tooltip from the harness cursor.
        // Interaction tests choose their pointer position explicitly.
        harness.remove_cursor();
        if animated {
            // Lifecycle spinners deliberately request repaints while pending.
            // Advance a fixed number of frames instead of waiting for idle.
            harness.run_steps(ANIMATED_SCENE_STEPS);
        } else {
            // A changed scene can alter an auto-sized footer's previous-frame
            // height. Capture the settled layout, as interaction tests do.
            harness.run_steps(LAYOUT_SETTLE_STEPS);
            harness.run();
        }
        for _ in 0..focus_steps {
            harness.key_press(egui::Key::F6);
            if animated {
                harness.run_steps(ANIMATED_SCENE_STEPS);
            } else {
                harness.run();
            }
        }
        if !ribbon_suffix.is_empty() {
            harness.key_press(egui::Key::F10);
            harness.run_steps(LAYOUT_SETTLE_STEPS);
            if ribbon_focus == "commands" {
                harness.key_press(egui::Key::ArrowDown);
                harness.run_steps(LAYOUT_SETTLE_STEPS);
            }
        }
        if let Some(query) = font_search.take() {
            let label = harness.state().state().localizer.text("ribbon-font");
            harness
                .get_by_role_and_label(egui::accesskit::Role::ComboBox, &label)
                .click_accesskit();
            harness.run_steps(LAYOUT_SETTLE_STEPS);
            harness.event(egui::Event::Text(query));
            harness.run_steps(LAYOUT_SETTLE_STEPS);
        }
        if field_gallery {
            let label = harness
                .state()
                .state()
                .localizer
                .text("datasheet-click-to-add");
            harness
                .get_by_role_and_label(egui::accesskit::Role::Button, &label)
                .click_accesskit();
            harness.run_steps(LAYOUT_SETTLE_STEPS);
        }
        if !initial_suffix.is_empty() {
            edit_initial_table(&mut harness, &initial_edit);
        }
        if !table_suffix.is_empty() {
            if matches!(
                table_command.as_str(),
                "create-design"
                    | "design-key"
                    | "design-new-row"
                    | "design-type-menu"
                    | "design-existing-pending"
                    | "design-existing-selected"
                    | "design-delete-ready"
                    | "design-delete-field"
                    | "design-keyless-prompt"
                    | "design-keyless-only-prompt"
            ) {
                table_creation::design(&mut harness, &table_command);
            } else {
                table_creation::create(&mut harness, table_command == "save-name");
            }
        }
        if navigation_collapsed {
            navigation::collapse(&mut harness);
        }
        if date_residue != "none" {
            date_residue::reveal(&mut harness);
        }
        if table_rename {
            table_rename::open(&mut harness);
        }
        if saved_sql != "none" {
            saved_sql::prepare(&mut harness, &saved_sql);
        }
        if field_addition != "none" {
            field_addition::prepare(&mut harness, &field_addition);
        }
        if field_drop != "none" {
            field_drop::prepare(&mut harness, &field_drop);
        }
        if field_rename != "none" {
            field_rename::prepare(&mut harness, &field_rename);
        }
        if database_options != "none" {
            database_options::prepare(&mut harness, &database_options);
        }
        if query_limits {
            query_limits::prepare(&mut harness);
        }
        if query_delete {
            query_delete::prepare(&mut harness);
        }
        if query_predicate != "none" {
            query_predicate::prepare(&mut harness, &query_predicate);
        }
        if query_declarations != "none" {
            query_declarations::prepare(&mut harness, &query_declarations);
        }
        if query_collection_mode != "none" {
            query_collections::prepare(&mut harness, &query_collection_mode);
        }
        if query_sources != "none" {
            query_sources::prepare(&mut harness, &query_sources);
        }
        let image = harness.render().map_err(io::Error::other)?;
        let path = directory.join(format!(
            "{}-{}-{}{}{}{ribbon_suffix}{gallery_suffix}{initial_suffix}{table_suffix}{navigation_suffix}{date_suffix}{rename_suffix}{saved_sql_suffix}{field_addition_suffix}{field_drop_suffix}{field_rename_suffix}{database_options_suffix}{query_limits_suffix}{delete_suffix}{predicate_suffix}{declarations_suffix}{sources_suffix}{query_collection_suffix}{update_suffix}{}.png",
            locale.as_str(),
            theme_name,
            scene.as_str(),
            focus_suffix,
            search_suffix,
            scale_suffix,
        ));
        image.save_with_format(&path, ImageFormat::Png)?;
        println!("{}", path.display());
    }
    Ok(())
}

fn edit_initial_table(harness: &mut Harness<'_, Preview>, mode: &str) {
    if matches!(mode, "wide-first" | "wide-last") {
        initial_wide::show(harness, mode == "wide-last");
        return;
    }
    // NO_CLONE: Retain one shared locale handle while repeatedly mutating harness frames and
    // resolving field/type/record/delete/design labels. No Fluent catalog duplication.
    let localizer = harness.state().state().localizer.clone();
    let boolean = matches!(mode, "boolean" | "boolean-omitted");
    let number = matches!(mode, "design-number-size" | "design-decimal");
    let field = if boolean {
        INITIAL_BOOLEAN_FIELD
    } else if number {
        initial_numbers::FIELD_NAME
    } else {
        INITIAL_FIELD_NAME
    };
    let add = localizer.text("datasheet-click-to-add");
    harness
        .get_by_role_and_label(egui::accesskit::Role::Button, &add)
        .click_accesskit();
    harness.run_steps(LAYOUT_SETTLE_STEPS);
    let field_type = localizer.text(if boolean {
        "table-draft-yes-no"
    } else if number {
        "table-draft-number"
    } else {
        "table-draft-short-text"
    });
    harness
        .get_by_role_and_label(egui::accesskit::Role::Button, &field_type)
        .click_accesskit();
    harness.run_steps(LAYOUT_SETTLE_STEPS);
    let field_name = localizer.text("table-draft-field-name");
    harness
        .get_by_role_and_label(egui::accesskit::Role::TextInput, &field_name)
        .type_text(field);
    harness.run_steps(LAYOUT_SETTLE_STEPS);
    if mode != "rename" {
        harness.key_press(egui::Key::Enter);
        harness.run_steps(LAYOUT_SETTLE_STEPS);
        let mut arguments = FluentArgs::new();
        arguments.set("field", field);
        let row_name = localizer.format("table-draft-record-field", &arguments);
        if boolean {
            if mode == "boolean" {
                harness
                    .get_by_role_and_label(egui::accesskit::Role::CheckBox, &row_name)
                    .click_accesskit();
                harness.run_steps(LAYOUT_SETTLE_STEPS);
            }
        } else {
            harness
                .get_by_role_and_label(egui::accesskit::Role::TextInput, &row_name)
                .focus();
            harness.run_steps(LAYOUT_SETTLE_STEPS);
            harness
                .get_by_role_and_label(egui::accesskit::Role::TextInput, &row_name)
                .type_text(if number {
                    initial_numbers::RECORD_TEXT
                } else {
                    INITIAL_RECORD_TEXT
                });
            harness.run_steps(LAYOUT_SETTLE_STEPS);
        }
    }
    if matches!(mode, "field-menu" | "delete-field") {
        harness
            .get_by_role_and_label(egui::accesskit::Role::ColumnHeader, field)
            .focus();
        harness.run_steps(LAYOUT_SETTLE_STEPS);
        harness.key_press_modifiers(egui::Modifiers::SHIFT, egui::Key::F10);
        harness.run_steps(LAYOUT_SETTLE_STEPS);
        if mode == "delete-field" {
            let label = localizer.text("table-draft-delete-field");
            harness
                .get_by_role_and_label(egui::accesskit::Role::Button, &label)
                .click_accesskit();
            harness.run_steps(LAYOUT_SETTLE_STEPS);
        }
    }
    if matches!(
        mode,
        "design"
            | "design-type"
            | "design-properties"
            | "design-description"
            | "design-default"
            | "design-number-size"
            | "design-decimal"
    ) {
        harness
            .get_by_role_and_label(egui::accesskit::Role::Tab, &localizer.text("ribbon-home"))
            .click_accesskit();
        harness.run_steps(LAYOUT_SETTLE_STEPS);
        harness
            .get_by_role_and_label(
                egui::accesskit::Role::Button,
                &localizer.text("ribbon-view"),
            )
            .click_accesskit();
        harness.run_steps(LAYOUT_SETTLE_STEPS);
        harness
            .get_by_role_and_label(
                egui::accesskit::Role::Button,
                &localizer.text("ribbon-table-design"),
            )
            .click_accesskit();
        harness.run_steps(LAYOUT_SETTLE_STEPS);
        harness
            .get_by_role_and_label(egui::accesskit::Role::Button, field)
            .click_accesskit();
        harness.run_steps(LAYOUT_SETTLE_STEPS);
        if mode == "design-type" {
            let mut arguments = FluentArgs::new();
            arguments.set("field", field);
            let selector = localizer.format("table-draft-design-type", &arguments);
            harness
                .get_by_role_and_label(egui::accesskit::Role::ComboBox, &selector)
                .click_accesskit();
            harness.run_steps(LAYOUT_SETTLE_STEPS);
        }
        if matches!(mode, "design-properties" | "design-default") {
            initial_properties::edit(harness, mode == "design-default");
        }
        if mode == "design-description" {
            initial_properties::description(harness);
        }
        if number {
            initial_numbers::edit(harness, mode == "design-number-size");
        }
    }
}

fn setting(name: &str, default: &str) -> Result<String, env::VarError> {
    match env::var(name) {
        Ok(value) => Ok(value),
        Err(env::VarError::NotPresent) => Ok(default.into()),
        Err(error) => Err(error),
    }
}

fn dimension(name: &str, default: &str) -> Result<f32, Box<dyn Error>> {
    let value = setting(name, default)?.parse::<u16>()?;
    if !(320..=3840).contains(&value) {
        return Err(io::Error::other("preview dimensions must be between 320 and 3840").into());
    }
    Ok(f32::from(value))
}
