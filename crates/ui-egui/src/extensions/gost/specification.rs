//! Specification properties and manual rows; extraction, pagination and numbering stay in the engine.
use super::Editor;
use crate::CadApp;
use crate::managers::{Action, no_drawing, set_temp, temp};
use serde_json::{Value, json};
use std::collections::BTreeMap;
const SECTIONS: [&str; 9] = [
    "Документация",
    "Комплексы",
    "Сборочные единицы",
    "Детали",
    "Программные изделия и базы данных",
    "Стандартные изделия",
    "Прочие изделия",
    "Материалы",
    "Комплекты",
];
const TITLE_FIELDS: [&str; 8] = ["TITLE", "DESIGNATION", "ORG", "DEVELOPER", "CHECKER", "NORM_CONTROL", "APPROVER", "VERSION"];
#[derive(Clone, PartialEq)]
struct State {
    uid: u64,
    handle: String,
    layout: String,
    sources: String,
    replace_sources: bool,
    manual: Vec<Value>,
    fields: BTreeMap<String, String>,
    result: Option<Value>,
    error: Option<String>,
}
fn read(app: &mut CadApp, st: &mut State) {
    match app.run("gost.specification.inspect", json!({"handle":st.handle})) {
        Ok(v) => {
            let r = &v["record"];
            st.layout = r["layout"].as_str().unwrap_or("").into();
            st.manual = r["manual"].as_array().cloned().unwrap_or_default();
            st.fields = serde_json::from_value(r["fields"].clone()).unwrap_or_default();
            for key in TITLE_FIELDS {
                st.fields.entry(key.into()).or_default();
            }
            st.sources = r["linked"]
                .as_array()
                .into_iter()
                .flatten()
                .flat_map(|l| l["sources"].as_array().into_iter().flatten())
                .filter_map(Value::as_u64)
                .map(|n| format!("{n:X}"))
                .collect::<Vec<_>>()
                .join(" ");
            st.replace_sources = false;
            st.error = None;
            st.result = Some(v);
        }
        Err(e) => st.error = Some(e),
    }
}
fn field(ui: &mut egui::Ui, row: &mut Value, key: &str) {
    let mut value = row[key].as_str().unwrap_or("").to_string();
    if ui.add(egui::TextEdit::singleline(&mut value).desired_width(160.0).char_limit(255)).changed() {
        row[key] = json!(value);
    }
}
fn editor_state(app: &mut CadApp, ctx: &egui::Context) -> Option<(State, Editor<State>)> {
    let doc = app.session.state().ok()?;
    let (uid, revision) = (doc.uid, doc.revision);
    let pass = ctx.cumulative_pass_nr();
    let selection = app.session.selection().first().map(|h| h.hex()).unwrap_or_default();
    let cached = temp::<Editor<State>>(ctx, "gost_specification_editor");
    let mut st = temp::<State>(ctx, "gost_specification_state")
        .filter(|s| s.uid == uid && cached.as_ref().is_some_and(|e| !e.reopened(pass)))
        .unwrap_or_else(|| {
            let selected = selection.clone();
            let mut fields: BTreeMap<String, String> =
                app.run("gost.document", json!({})).ok().and_then(|r| serde_json::from_value(r["fields"].clone()).ok()).unwrap_or_default();
            for key in TITLE_FIELDS {
                fields.entry(key.into()).or_default();
            }
            let mut st = State {
                uid,
                handle: selected,
                layout: "Спецификация".into(),
                sources: String::new(),
                replace_sources: false,
                manual: Vec::new(),
                fields,
                result: None,
                error: None,
            };
            if !st.handle.is_empty() {
                read(app, &mut st);
                if st.error.is_some() {
                    st.handle.clear();
                    st.error = None;
                }
            }
            st
        });
    let mut editor =
        cached.filter(|e| e.baseline().uid == uid && !e.reopened(pass)).unwrap_or_else(|| Editor::new(pass, revision, selection.clone(), &st));
    let candidate = if editor.selection != selection && !selection.is_empty() {
        app.run("gost.specification.inspect", json!({"handle":selection})).ok().map(|_| selection.clone())
    } else {
        None
    };
    let owner_changed = candidate.as_ref().is_some_and(|h| h != &st.handle);
    editor.selection = selection;
    if editor.observe(pass, revision, owner_changed, &st) {
        if let Some(handle) = candidate {
            st.handle = handle;
        }
        if st.handle.is_empty() {
            match app.run("gost.document", json!({})) {
                Ok(v) => {
                    st.fields = serde_json::from_value(v["fields"].clone()).unwrap_or_default();
                    for key in TITLE_FIELDS {
                        st.fields.entry(key.into()).or_default();
                    }
                }
                Err(e) => st.error = Some(e),
            }
        } else {
            read(app, &mut st);
        }
        editor.accept(revision, &st);
    }
    Some((st, editor))
}

pub(super) fn dialog(app: &mut CadApp, ctx: &egui::Context, open: &mut bool) -> Action {
    let Some((mut st, mut editor)) = editor_state(app, ctx) else {
        no_drawing(ctx, crate::tl!("GOST / ESKD"), open);
        return None;
    };
    let mut load = false;
    let mut apply = false;
    let mut close = false;
    let mut export_path = temp::<String>(ctx, "gost_specification_export_path").unwrap_or_else(|| "specification.xlsx".into());
    let mut export = false;
    egui::Window::new(crate::tl!("GOST Specification"))
        .id(egui::Id::unique("gostspecification"))
        .open(open)
        .default_size(egui::vec2(780.0, 650.0))
        .show(ctx, |ui| {
            egui::ScrollArea::vertical().max_height(ctx.content_rect().height() * 0.8).show(ui, |ui| {
                editor.warning(ui);
                ui.horizontal(|ui| {
                    ui.label(crate::tl!("Existing object handle"));
                    ui.text_edit_singleline(&mut st.handle);
                    if ui.button(crate::tl!("Load")).clicked() {
                        load = true;
                    }
                    if ui.button(crate::tl!("New")).clicked() {
                        st.handle.clear();
                        st.result = None;
                    }
                });
                ui.horizontal(|ui| {
                    ui.label(crate::tl!("Report file"));
                    ui.text_edit_singleline(&mut export_path);
                    if ui.add_enabled(!st.handle.is_empty() && !editor.conflict, egui::Button::new(crate::tl!("Export CSV / XLSX"))).clicked() {
                        export = true;
                    }
                });
                ui.small(crate::tl!("Export uses saved specification rows. Apply edits before exporting."));
                ui.horizontal(|ui| {
                    ui.label(crate::tl!("Layout name"));
                    ui.add_enabled(st.handle.is_empty(), egui::TextEdit::singleline(&mut st.layout));
                });
                ui.label(crate::tl!("Source block handles (space-separated). Attributes: DESIGNATION, NAME, SECTION, MATERIAL."));
                if ui.text_edit_singleline(&mut st.sources).changed() {
                    st.replace_sources = true;
                }
                if ui.button(crate::tl!("Use selected source blocks")).clicked() {
                    st.sources = app.session.selection().iter().map(|h| h.hex()).collect::<Vec<_>>().join(" ");
                    st.replace_sources = true;
                }
                ui.collapsing(crate::tl!("Title block fields"), |ui| {
                    egui::Grid::new("spec_fields").show(ui, |ui| {
                        for key in TITLE_FIELDS {
                            ui.label(key);
                            ui.text_edit_singleline(st.fields.entry(key.into()).or_default());
                            ui.end_row();
                        }
                    });
                });
                ui.heading(crate::tl!("Manual specification rows"));
                let mut remove = None;
                for (index, row) in st.manual.iter_mut().enumerate() {
                    ui.push_id(index, |ui| {
                        ui.group(|ui| {
                            ui.horizontal(|ui| {
                                ui.label(format!("{} {}", crate::tl!("Row"), index + 1));
                                craft_ui::ComboBox::from_id_salt("section").selected_text(row["section"].as_str().unwrap_or("Детали")).show_ui(
                                    ui,
                                    |ui| {
                                        for section in SECTIONS {
                                            if ui.selectable_label(row["section"].as_str() == Some(section), section).clicked() {
                                                row["section"] = json!(section);
                                            }
                                        }
                                    },
                                );
                                if ui.button(crate::tl!("Delete row")).clicked() {
                                    remove = Some(index);
                                }
                            });
                            egui::Grid::new("fields").num_columns(4).show(ui, |ui| {
                                for (key, label) in [
                                    ("designation", crate::tl!("Designation")),
                                    ("name", crate::tl!("Name")),
                                    ("material", crate::tl!("Material")),
                                    ("note", crate::tl!("Note")),
                                    ("format", crate::tl!("Format")),
                                    ("zone", crate::tl!("Zone")),
                                ] {
                                    ui.label(label);
                                    field(ui, row, key);
                                    if matches!(key, "name" | "note" | "zone") {
                                        ui.end_row();
                                    }
                                }
                                ui.label(crate::tl!("Quantity"));
                                let mut amount = row["quantity"].as_str().map(str::to_owned).unwrap_or_else(|| row["quantity"].to_string());
                                if ui.add(egui::TextEdit::singleline(&mut amount).desired_width(100.0).char_limit(24)).changed() {
                                    row["quantity"] =
                                        amount.replace(',', ".").parse::<serde_json::Number>().map(Value::Number).unwrap_or_else(|_| json!(amount));
                                }
                                ui.label(crate::tl!("Units"));
                                field(ui, row, "unit");
                                ui.end_row();
                            });
                        });
                    });
                }
                if let Some(i) = remove {
                    st.manual.remove(i);
                }
                if ui.add_enabled(st.manual.len() < 128, egui::Button::new(crate::tl!("Add row"))).clicked()
                    && let Some(id) = (1..10000).map(|n| format!("manual-{n}")).find(|id| !st.manual.iter().any(|r| r["id"].as_str() == Some(id)))
                {
                    st.manual.push(json!({"id":id,"section":"Детали","designation":"","name":"","material":"","note":"","quantity":1}));
                }
                if ui.add_enabled(!editor.conflict, egui::Button::new(crate::tl!("Apply specification"))).clicked() {
                    apply = true;
                }
                if let Some(v) = &st.result {
                    if let Some(rows) = v["rows"].as_array() {
                        ui.label(format!(
                            "{}: {} / {}: {}",
                            crate::tl!("Rows"),
                            rows.len(),
                            crate::tl!("Sheets"),
                            v["pages"].as_array().map_or(0, Vec::len)
                        ));
                        egui::Grid::new("spec_preview").striped(true).show(ui, |ui| {
                            for row in rows {
                                ui.label(row["position"].as_u64().map(|n| n.to_string()).unwrap_or_default());
                                ui.label(row["fields"]["designation"].as_str().unwrap_or(""));
                                ui.label(row["fields"]["name"].as_str().unwrap_or(""));
                                if let Some(text) = row["quantity"].as_str() {
                                    ui.label(text);
                                } else {
                                    ui.label(row["quantity"].to_string());
                                }
                                ui.end_row();
                            }
                        });
                    }
                    if let Some(a) = v["findings"].as_array() {
                        for f in a {
                            ui.colored_label(ui.visuals().warn_fg_color, f.as_str().unwrap_or(""));
                        }
                    }
                }
                if let Some(e) = &st.error {
                    ui.colored_label(ui.visuals().error_fg_color, e);
                }
                if ui.button(crate::tl!("Close")).clicked() {
                    close = true;
                }
            });
        });
    if load {
        read(app, &mut st);
        editor.accept(app.session.state().map_or(0, |s| s.revision), &st);
    }
    if apply {
        let mut p = json!({"manual":st.manual,"fields":st.fields});
        let command = if st.handle.is_empty() {
            p["layout"] = json!(st.layout);
            "gost.specification"
        } else {
            p["handle"] = json!(st.handle);
            "gost.specification.edit"
        };
        if st.handle.is_empty() || st.replace_sources {
            p["sources"] = json!(st.sources.split_whitespace().collect::<Vec<_>>());
        }
        match app.run(command, p) {
            Ok(v) => {
                st.handle = v["handle"].as_str().unwrap_or("").into();
                st.error = None;
                st.result = Some(v);
                st.replace_sources = false;
                editor.accept(app.session.state().map_or(0, |s| s.revision), &st);
            }
            Err(e) => st.error = Some(e),
        }
    }
    if export {
        match app.run("gost.specification.export", json!({"handle":st.handle,"path":export_path})) {
            Ok(_) => st.error = None,
            Err(e) => st.error = Some(e),
        }
    }
    set_temp(ctx, "gost_specification_export_path", export_path);
    if close {
        *open = false;
    }
    if *open {
        set_temp(ctx, "gost_specification_state", st);
        set_temp(ctx, "gost_specification_editor", editor);
    } else {
        ctx.data_mut(|d| {
            d.remove::<State>(egui::Id::unique("gost_specification_state"));
            d.remove::<Editor<State>>(egui::Id::unique("gost_specification_editor"));
        });
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    fn specification(app: &mut CadApp, layout: &str) -> String {
        app.run(
            "gost.specification",
            json!({"layout":layout,"fields":{"TITLE":layout},
            "manual":[{"id":"row","section":"Детали","designation":"АБВГ.001","name":layout,"quantity":1}]}),
        )
        .unwrap()["handle"]
            .as_str()
            .unwrap()
            .into()
    }

    fn cache(ctx: &egui::Context, state: State, editor: Editor<State>) {
        set_temp(ctx, "gost_specification_state", state);
        set_temp(ctx, "gost_specification_editor", editor);
    }

    #[test]
    fn selected_specification_and_external_fields_refresh_a_clean_editor() {
        let mut app = CadApp::new(cadcraft_engine::extensions::new_session(), crate::Services::default());
        let a = specification(&mut app, "Состав А");
        let b = specification(&mut app, "Состав Б");
        let ctx = egui::Context::default();
        app.session.set_selection(vec![cadcraft_doc::Handle::parse_hex(&a).unwrap()]);
        let (st, editor) = editor_state(&mut app, &ctx).unwrap();
        assert_eq!(st.handle, a);
        cache(&ctx, st, editor);
        app.session.set_selection(vec![cadcraft_doc::Handle::parse_hex(&b).unwrap()]);
        let (st, editor) = editor_state(&mut app, &ctx).unwrap();
        assert_eq!(st.handle, b);
        assert_eq!(st.manual[0]["name"], "Состав Б");
        cache(&ctx, st, editor);
        app.run("gost.specification.edit", json!({"handle":b,"fields":{"TITLE":"Новая редакция"}})).unwrap();
        let (st, editor) = editor_state(&mut app, &ctx).unwrap();
        assert!(!editor.conflict);
        assert_eq!(st.fields["TITLE"], "Новая редакция");
    }

    #[test]
    fn an_external_edit_conflicts_with_a_draft_instead_of_overwriting_it() {
        let mut app = CadApp::new(cadcraft_engine::extensions::new_session(), crate::Services::default());
        let handle = specification(&mut app, "Состав");
        let ctx = egui::Context::default();
        app.session.set_selection(vec![cadcraft_doc::Handle::parse_hex(&handle).unwrap()]);
        let (mut st, editor) = editor_state(&mut app, &ctx).unwrap();
        st.fields.insert("TITLE".into(), "Черновик".into());
        cache(&ctx, st, editor);
        app.run("gost.specification.edit", json!({"handle":handle,"fields":{"TITLE":"Изменено извне"}})).unwrap();
        let (st, editor) = editor_state(&mut app, &ctx).unwrap();
        assert!(editor.conflict);
        assert_eq!(st.fields["TITLE"], "Черновик");
        assert_eq!(app.run("gost.specification.inspect", json!({"handle":handle})).unwrap()["record"]["fields"]["TITLE"], "Изменено извне");
    }

    #[test]
    fn closing_and_reopening_discards_the_old_target_and_draft() {
        let mut app = CadApp::new(cadcraft_engine::extensions::new_session(), crate::Services::default());
        let a = specification(&mut app, "Состав А");
        let b = specification(&mut app, "Состав Б");
        let ctx = egui::Context::default();
        app.session.set_selection(vec![cadcraft_doc::Handle::parse_hex(&a).unwrap()]);
        let (mut st, editor) = editor_state(&mut app, &ctx).unwrap();
        st.fields.insert("TITLE".into(), "Не сохранять".into());
        cache(&ctx, st, editor);
        let mut output = ctx.run_ui(egui::RawInput::default(), |ui| {
            dialog(&mut app, ui.ctx(), &mut false);
        });
        output.textures_delta.clear();
        app.session.set_selection(vec![cadcraft_doc::Handle::parse_hex(&b).unwrap()]);
        let (st, editor) = editor_state(&mut app, &ctx).unwrap();
        assert_eq!(st.handle, b);
        assert_eq!(st.fields["TITLE"], "Состав Б");
        assert!(!editor.conflict);
    }
}
