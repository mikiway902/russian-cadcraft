//! Standalone document materials editor; the engine owns validation and application.
use super::Editor;
use crate::CadApp;
use crate::managers::{Action, no_drawing, set_temp, temp};
use serde_json::{Value, json};
use std::collections::BTreeMap;

#[derive(Clone, Default, PartialEq)]
struct Draft {
    id: String,
    name: String,
    designation: String,
    standard: String,
    source: String,
    properties: Vec<(String, String)>,
}

#[derive(Clone, PartialEq)]
struct State {
    uid: u64,
    entries: Vec<Value>,
    sheets: Vec<Value>,
    selected: String,
    layout: String,
    draft: Draft,
    error: Option<String>,
}

fn load_draft(st: &mut State) {
    st.draft = st
        .entries
        .iter()
        .find(|e| e["id"].as_str() == Some(st.selected.as_str()))
        .map(|entry| Draft {
            id: entry["id"].as_str().unwrap_or_default().into(),
            name: entry["name"].as_str().unwrap_or_default().into(),
            designation: entry["designation"].as_str().unwrap_or_default().into(),
            standard: entry["standard"].as_str().unwrap_or_default().into(),
            source: entry["source"].as_str().unwrap_or_default().into(),
            properties: entry["properties"]
                .as_object()
                .map(|p| p.iter().filter_map(|(k, v)| v.as_str().map(|v| (k.clone(), v.into()))).collect())
                .unwrap_or_default(),
        })
        .unwrap_or_default();
}

fn refresh(app: &mut CadApp, st: &mut State) {
    let result = app.run("gost.materials", json!({})).and_then(|catalog| app.run("gost.document", json!({})).map(|book| (catalog, book)));
    match result {
        Ok((catalog, book)) => {
            st.entries = catalog["entries"].as_array().cloned().unwrap_or_default();
            st.sheets = book["sheets"].as_array().cloned().unwrap_or_default();
            if !st.selected.is_empty() && !st.entries.iter().any(|e| e["id"].as_str() == Some(st.selected.as_str())) {
                st.selected.clear();
            }
            if !st.sheets.iter().any(|s| s["layout"].as_str() == Some(st.layout.as_str())) {
                st.layout = st.sheets.first().and_then(|s| s["layout"].as_str()).unwrap_or_default().into();
            }
            load_draft(st);
            st.error = None;
        }
        Err(e) => st.error = Some(e),
    }
}

fn entry_params(draft: &Draft) -> Result<Value, String> {
    let mut properties = BTreeMap::new();
    for (key, value) in &draft.properties {
        if properties.insert(key, value).is_some() {
            return Err(crate::tl!("Material property names must be unique.").to_string());
        }
    }
    Ok(
        json!({"id":draft.id,"name":draft.name,"designation":draft.designation,"standard":draft.standard,"source":draft.source,"properties":properties}),
    )
}

fn saved(st: &State) -> bool {
    entry_params(&st.draft).is_ok_and(|entry| st.entries.iter().any(|e| e == &entry && e["id"].as_str() == Some(st.selected.as_str())))
}

fn editor_state(app: &mut CadApp, ctx: &egui::Context, name: &str) -> Option<(State, Editor<State>)> {
    let doc = app.session.state().ok()?;
    let (uid, revision) = (doc.uid, doc.revision);
    let pass = ctx.cumulative_pass_nr();
    let selection = app.session.space().layout().unwrap_or_default().to_string();
    let cached = temp::<Editor<State>>(ctx, &format!("{name}_editor"));
    let mut st = match temp::<State>(ctx, &format!("{name}_state")).filter(|s| s.uid == uid && cached.as_ref().is_some_and(|e| !e.reopened(pass))) {
        Some(st) => st,
        None => {
            let mut st = State {
                uid,
                entries: Vec::new(),
                sheets: Vec::new(),
                selected: String::new(),
                layout: selection.clone(),
                draft: Draft::default(),
                error: None,
            };
            refresh(app, &mut st);
            st
        }
    };
    let mut editor =
        cached.filter(|e| e.baseline().uid == uid && !e.reopened(pass)).unwrap_or_else(|| Editor::new(pass, revision, selection.clone(), &st));
    let owner_changed = selection != editor.selection;
    editor.selection = selection.clone();
    if editor.observe(pass, revision, owner_changed, &st) {
        if owner_changed {
            st.layout = selection;
        }
        refresh(app, &mut st);
        editor.accept(revision, &st);
    }
    Some((st, editor))
}

fn change_entry(app: &CadApp, ctx: &egui::Context, st: &mut State, editor: &mut Editor<State>, id: String) {
    if editor.observe(ctx.cumulative_pass_nr(), app.session.state().map_or(0, |s| s.revision), true, st) {
        st.selected = id;
        load_draft(st);
        editor.accept(app.session.state().map_or(0, |s| s.revision), st);
    }
}

pub(super) fn dialog(app: &mut CadApp, ctx: &egui::Context, name: &str, open: &mut bool) -> Action {
    let Some((mut st, mut editor)) = editor_state(app, ctx, name) else {
        no_drawing(ctx, crate::tl!("GOST Materials Catalog"), open);
        return None;
    };
    let mut action: Option<Value> = None;
    let mut close = false;
    egui::Window::new(crate::tl!("GOST Materials Catalog")).id(egui::Id::unique(name)).open(open).default_size(egui::vec2(650.0, 650.0)).show(
        ctx,
        |ui| {
            egui::ScrollArea::vertical().max_height(ctx.content_rect().height() * 0.75).show(ui, |ui| {
                ui.label(crate::tl!("User-supplied materials only. Include units and provenance; no engineering constants or mass are calculated."));
                editor.warning(ui);
                let mut choice = st.selected.clone();
                craft_ui::ComboBox::from_id_salt("gost_material_entry")
                    .selected_text(if choice.is_empty() { crate::tl!("New material") } else { choice.as_str() })
                    .show_ui(ui, |ui| {
                        for entry in &st.entries {
                            if let Some(id) = entry["id"].as_str() {
                                let label = format!("{} — {}", id, entry["name"].as_str().unwrap_or_default());
                                ui.selectable_value(&mut choice, id.to_string(), label);
                            }
                        }
                    });
                if choice != st.selected {
                    change_entry(app, ctx, &mut st, &mut editor, choice);
                }
                if ui.add_enabled(!editor.conflict, egui::Button::new(crate::tl!("New material"))).clicked() {
                    change_entry(app, ctx, &mut st, &mut editor, String::new());
                }
                egui::Grid::new("gost_material_fields").num_columns(2).show(ui, |ui| {
                    ui.label(crate::tl!("Stable material ID"));
                    ui.add_enabled(st.selected.is_empty(), egui::TextEdit::singleline(&mut st.draft.id).char_limit(64));
                    ui.end_row();
                    for (label, value) in [
                        (crate::tl!("Material name"), &mut st.draft.name),
                        (crate::tl!("Material designation"), &mut st.draft.designation),
                        (crate::tl!("Material standard"), &mut st.draft.standard),
                        (crate::tl!("Material source"), &mut st.draft.source),
                    ] {
                        let label = ui.label(label);
                        ui.add(egui::TextEdit::singleline(value).char_limit(255)).labelled_by(label.id);
                        ui.end_row();
                    }
                });
                ui.label(crate::tl!("Explicit material properties (include units)"));
                let mut remove = None;
                egui::Grid::new("gost_material_properties").num_columns(3).show(ui, |ui| {
                    for (i, (key, value)) in st.draft.properties.iter_mut().enumerate() {
                        ui.add(egui::TextEdit::singleline(key).char_limit(64));
                        ui.add(egui::TextEdit::singleline(value).char_limit(255));
                        if ui.button(crate::tl!("Remove property")).clicked() {
                            remove = Some(i);
                        }
                        ui.end_row();
                    }
                });
                if let Some(index) = remove {
                    st.draft.properties.remove(index);
                }
                if ui.add_enabled(st.draft.properties.len() < 32, egui::Button::new(crate::tl!("Add property"))).clicked() {
                    st.draft.properties.push((String::new(), String::new()));
                }
                ui.horizontal(|ui| {
                    if ui.add_enabled(!editor.conflict, egui::Button::new(crate::tl!("Save material"))).clicked() {
                        match entry_params(&st.draft) {
                            Ok(entry) => action = Some(json!({"action":"upsert","entry":entry})),
                            Err(e) => st.error = Some(e),
                        }
                    }
                    if ui.add_enabled(!editor.conflict && !st.selected.is_empty(), egui::Button::new(crate::tl!("Delete material"))).clicked() {
                        action = Some(json!({"action":"delete","id":st.selected}));
                    }
                });
                ui.separator();
                ui.label(crate::tl!("Apply saved designation to sheet MATERIAL"));
                craft_ui::ComboBox::from_id_salt("gost_material_sheet").selected_text(&st.layout).show_ui(ui, |ui| {
                    for sheet in &st.sheets {
                        if let Some(layout) = sheet["layout"].as_str() {
                            ui.selectable_value(&mut st.layout, layout.to_string(), layout);
                        }
                    }
                });
                let managed = st
                    .sheets
                    .iter()
                    .find(|sheet| sheet["layout"].as_str() == Some(st.layout.as_str()))
                    .is_some_and(|sheet| sheet["automatic"] == true);
                ui.label(if managed {
                    crate::tl!("Managed target: MATERIAL changes throughout the managed book; independent sheets are unchanged.")
                } else {
                    crate::tl!("Independent target: only this sheet changes; the managed book is unchanged.")
                });
                ui.label(crate::tl!(
                    "Save edits before applying. Catalog edits or deletion never change previously applied text, quantities, mass or source data."
                ));
                if ui
                    .add_enabled(!editor.conflict && !st.layout.is_empty() && saved(&st), egui::Button::new(crate::tl!("Apply material to sheet")))
                    .clicked()
                {
                    action = Some(json!({"action":"apply","id":st.selected,"layout":st.layout}));
                }
                if ui.button(crate::tl!("Reload materials")).clicked() {
                    refresh(app, &mut st);
                    editor.accept(app.session.state().map_or(0, |s| s.revision), &st);
                }
                if let Some(error) = &st.error {
                    ui.colored_label(ui.visuals().error_fg_color, error);
                }
                if ui.button(crate::tl!("Close")).clicked() {
                    close = true;
                }
            });
        },
    );
    if let Some(params) = action {
        let saved_id = (params["action"] == "upsert").then(|| st.draft.id.clone());
        match app.run("gost.materials", params) {
            Ok(_) => {
                if let Some(id) = saved_id {
                    st.selected = id;
                }
                refresh(app, &mut st);
                editor.accept(app.session.state().map_or(0, |s| s.revision), &st);
            }
            Err(e) => st.error = Some(e),
        }
    }
    if close {
        *open = false;
    }
    let key = format!("{name}_state");
    let editor_key = format!("{name}_editor");
    if *open {
        set_temp(ctx, &key, st);
        set_temp(ctx, &editor_key, editor);
    } else {
        ctx.data_mut(|d| {
            d.remove::<State>(egui::Id::unique(&key));
            d.remove::<Editor<State>>(egui::Id::unique(&editor_key));
        });
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cache(ctx: &egui::Context, st: State, editor: Editor<State>) {
        set_temp(ctx, "gostmaterials_state", st);
        set_temp(ctx, "gostmaterials_editor", editor);
    }

    #[test]
    fn external_catalog_changes_refresh_clean_editors_but_preserve_conflicting_drafts() {
        let mut app = CadApp::new(cadcraft_engine::extensions::new_session(), crate::Services::default());
        let ctx = egui::Context::default();
        app.run("gost.materials", json!({"action":"upsert","entry":{"id":"custom","name":"Original","designation":"A"}})).unwrap();
        let (mut st, mut editor) = editor_state(&mut app, &ctx, "gostmaterials").unwrap();
        st.selected = "custom".into();
        load_draft(&mut st);
        editor.accept(app.session.state().unwrap().revision, &st);
        cache(&ctx, st, editor);
        app.run("gost.materials", json!({"action":"upsert","entry":{"id":"custom","name":"External","designation":"B"}})).unwrap();
        let (mut st, editor) = editor_state(&mut app, &ctx, "gostmaterials").unwrap();
        assert_eq!(st.draft.designation, "B");
        assert!(!editor.conflict);
        st.draft.designation = "Draft".into();
        cache(&ctx, st, editor);
        app.run("gost.materials", json!({"action":"delete","id":"custom"})).unwrap();
        let (st, editor) = editor_state(&mut app, &ctx, "gostmaterials").unwrap();
        assert_eq!(st.draft.designation, "Draft");
        assert!(editor.conflict);
        cache(&ctx, st, editor);
        let mut output = ctx.run_ui(egui::RawInput::default(), |ui| {
            dialog(&mut app, ui.ctx(), "gostmaterials", &mut false);
        });
        output.textures_delta.clear();
        let (st, editor) = editor_state(&mut app, &ctx, "gostmaterials").unwrap();
        assert!(st.selected.is_empty());
        assert!(!editor.conflict);
    }

    #[test]
    fn gui_material_fields_create_and_apply_without_a_model_or_mass_calculation() {
        let mut app = CadApp::new(cadcraft_engine::Session::new(), crate::Services::default());
        app.run("gost.sheet", json!({"layout":"Manual","automatic":false,"form":"1","fields":{"MASS":"0,75"}})).unwrap();
        let ctx = egui::Context::default();
        let (mut st, _) = editor_state(&mut app, &ctx, "gostmaterials").unwrap();
        st.draft = Draft {
            id: "custom".into(),
            name: "Supplier material".into(),
            designation: "Supplier designation".into(),
            source: "Certificate".into(),
            properties: vec![("User property".into(), "User value with unit".into())],
            ..Default::default()
        };
        app.run("gost.materials", json!({"action":"upsert","entry":entry_params(&st.draft).unwrap()})).unwrap();
        st.selected = "custom".into();
        refresh(&mut app, &mut st);
        assert!(saved(&st));
        let result = app.run("gost.materials", json!({"action":"apply","id":st.selected,"layout":st.layout})).unwrap();
        assert_eq!(result["scope"], "independent_sheet");
        let sheet = result["document"]["sheets"].as_array().unwrap().iter().find(|sheet| sheet["layout"] == "Manual").unwrap();
        assert_eq!(sheet["fields"]["MATERIAL"], "Supplier designation");
        assert_eq!(sheet["fields"]["MASS"], "0,75");
        st.draft.properties.push(("User property".into(), "Duplicate".into()));
        assert!(entry_params(&st.draft).is_err());
        assert!(!saved(&st));
    }
}
