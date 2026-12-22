//! Typed controls for user-dimensioned native paired 2D views; engine owns geometry.
use super::Editor;
use crate::CadApp;
use crate::managers::{Action, no_drawing, set_temp, temp};
use serde_json::{Value, json};
const STATE: &str = "gost_fastener_state";
const EDITOR: &str = "gost_fastener_editor";
#[derive(Clone, PartialEq)]
struct State {
    uid: u64,
    space: String,
    handle: String,
    parameters: Value,
    input_handle: String,
    at: [f64; 2],
    rotation: f64,
    scale: f64,
    error: Option<String>,
    result: Option<Value>,
}
fn dimensions(kind: &str) -> Value {
    // Zero is deliberately invalid: the engineer must supply actual dimensions, not catalogue guesses.
    match kind {
        "nut" => json!({"kind":"nut","acrossFlats":0.0,"thickness":0.0,"boreDiameter":0.0,"threadDiameter":0.0}),
        "washer" => json!({"kind":"washer","outerDiameter":0.0,"innerDiameter":0.0,"thickness":0.0}),
        "bearing" => json!({"kind":"bearing","outerDiameter":0.0,"innerDiameter":0.0,"width":0.0}),
        _ => json!({"kind":"bolt","diameter":0.0,"length":0.0,"headWidth":0.0,"headHeight":0.0,"threadLength":0.0,"rootDiameter":0.0}),
    }
}
fn initial(uid: u64, space: String) -> State {
    State {
        uid,
        space,
        handle: String::new(),
        input_handle: String::new(),
        parameters: dimensions("bolt"),
        at: [0.0, 0.0],
        rotation: 0.0,
        scale: 1.0,
        error: None,
        result: None,
    }
}
fn read(app: &mut CadApp, st: &mut State) {
    match app.run("gost.fastener", json!({"action":"inspect","handle":st.input_handle})) {
        Ok(v) => {
            st.parameters = v["parameters"].clone();
            st.handle = st.input_handle.clone();
            st.at = [v["transform"]["at"][0].as_f64().unwrap_or(0.0), v["transform"]["at"][1].as_f64().unwrap_or(0.0)];
            st.rotation = v["transform"]["rotation"].as_f64().unwrap_or(0.0);
            st.scale = v["transform"]["scale"][0].as_f64().unwrap_or(1.0);
            st.result = Some(v);
            st.error = None;
        }
        Err(e) => st.error = Some(e),
    }
}
fn editor_state(app: &mut CadApp, ctx: &egui::Context) -> Option<(State, Editor<State>)> {
    let doc = app.session.state().ok()?;
    let (uid, revision) = (doc.uid, doc.revision);
    let pass = ctx.cumulative_pass_nr();
    let space = app.session.space().tab_name().to_owned();
    let selection = app.session.selection().first().map(|h| h.hex()).unwrap_or_default();
    let cached = temp::<Editor<State>>(ctx, EDITOR);
    let mut st = temp::<State>(ctx, STATE).filter(|s| s.uid == uid && cached.as_ref().is_some_and(|e| !e.reopened(pass))).unwrap_or_else(|| {
        let mut st = initial(uid, space.clone());
        if !selection.is_empty() && app.run("gost.fastener", json!({"action":"inspect","handle":selection})).is_ok() {
            st.input_handle = selection.clone();
            read(app, &mut st);
        }
        st
    });
    let mut editor =
        cached.filter(|e| e.baseline().uid == uid && !e.reopened(pass)).unwrap_or_else(|| Editor::new(pass, revision, selection.clone(), &st));
    let candidate = if editor.selection != selection && !selection.is_empty() {
        app.run("gost.fastener", json!({"action":"inspect","handle":selection})).ok().map(|_| selection.clone())
    } else {
        None
    };
    let changed = st.space != space || candidate.as_ref().is_some_and(|h| h != &st.handle);
    editor.selection = selection;
    if editor.observe(pass, revision, changed, &st) {
        st.space = space;
        if let Some(h) = candidate {
            st.input_handle = h;
        }
        if !st.input_handle.is_empty() {
            read(app, &mut st);
        }
        editor.accept(revision, &st);
    }
    Some((st, editor))
}
fn number(ui: &mut egui::Ui, p: &mut Value, key: &str, label: &str) {
    ui.label(label);
    let mut n = p[key].as_f64().unwrap_or(0.0);
    if ui.add(egui::DragValue::new(&mut n).speed(0.1).range(0.0..=1e6).suffix(" mm")).changed() {
        p[key] = json!(n);
    }
    ui.end_row();
}
fn request(st: &State) -> Value {
    if st.handle.is_empty() {
        json!({"action":"create","at":st.at,"rotation":st.rotation,"scale":st.scale,"parameters":st.parameters})
    } else {
        let mut patch = st.parameters.clone();
        if let Some(p) = patch.as_object_mut() {
            p.remove("kind");
        }
        json!({"action":"edit","handle":st.handle,"patch":patch})
    }
}
pub(super) fn dialog(app: &mut CadApp, ctx: &egui::Context, name: &str, open: &mut bool) -> Action {
    let Some((mut st, mut editor)) = editor_state(app, ctx) else {
        no_drawing(ctx, crate::tl!("GOST / ESKD"), open);
        return None;
    };
    let mut load = false;
    let mut new = false;
    let mut apply = false;
    let mut close = false;
    egui::Window::new(crate::tl!("GOST Fastener")).id(egui::Id::unique(name)).open(open).default_size(egui::vec2(570.0, 600.0)).show(ctx, |ui| {
        egui::ScrollArea::vertical().max_height(ctx.content_rect().height() * 0.8).show(ui, |ui| {
            editor.warning(ui);
            ui.label(crate::tl!(
                "Simplified paired 2D views only. Enter actual dimensions; no catalogue sizes or manufacturing conformity are implied."
            ));
            ui.horizontal(|ui| {
                ui.label(crate::tl!("Existing object handle"));
                ui.add(egui::TextEdit::singleline(&mut st.input_handle).char_limit(32));
                if ui.add_enabled(!editor.conflict, egui::Button::new(crate::tl!("Load"))).clicked() {
                    load = true;
                }
                if ui.button(crate::tl!("New")).clicked() {
                    new = true;
                }
            });
            let mut kind = st.parameters["kind"].as_str().unwrap_or("bolt").to_owned();
            let before = kind.clone();
            ui.add_enabled_ui(st.handle.is_empty(), |ui| {
                craft_ui::ComboBox::from_id_salt("gost_fastener_kind")
                    .selected_text(match kind.as_str() {
                        "nut" => crate::tl!("Nut"),
                        "washer" => crate::tl!("Washer"),
                        "bearing" => crate::tl!("Bearing"),
                        _ => crate::tl!("Bolt"),
                    })
                    .show_ui(ui, |ui| {
                        ui.selectable_value(&mut kind, "bolt".into(), crate::tl!("Bolt"));
                        ui.selectable_value(&mut kind, "nut".into(), crate::tl!("Nut"));
                        ui.selectable_value(&mut kind, "washer".into(), crate::tl!("Washer"));
                        ui.selectable_value(&mut kind, "bearing".into(), crate::tl!("Bearing"));
                    });
            });
            if kind != before {
                st.parameters = dimensions(&kind);
            }
            egui::Grid::new("gost_fastener_dimensions").num_columns(2).show(ui, |ui| match kind.as_str() {
                "bolt" => {
                    number(ui, &mut st.parameters, "diameter", crate::tl!("Shank diameter"));
                    number(ui, &mut st.parameters, "length", crate::tl!("Length under head"));
                    number(ui, &mut st.parameters, "headWidth", crate::tl!("Head across flats"));
                    number(ui, &mut st.parameters, "headHeight", crate::tl!("Head height"));
                    number(ui, &mut st.parameters, "threadLength", crate::tl!("Threaded length"));
                    number(ui, &mut st.parameters, "rootDiameter", crate::tl!("External thread root diameter"));
                }
                "nut" => {
                    number(ui, &mut st.parameters, "acrossFlats", crate::tl!("Across flats"));
                    number(ui, &mut st.parameters, "thickness", crate::tl!("Fastener thickness"));
                    number(ui, &mut st.parameters, "boreDiameter", crate::tl!("Internal thread minor diameter"));
                    number(ui, &mut st.parameters, "threadDiameter", crate::tl!("Internal thread major diameter"));
                }
                "washer" | "bearing" => {
                    number(ui, &mut st.parameters, "outerDiameter", crate::tl!("Outer diameter"));
                    number(ui, &mut st.parameters, "innerDiameter", crate::tl!("Inner diameter"));
                    if kind == "washer" {
                        number(ui, &mut st.parameters, "thickness", crate::tl!("Fastener thickness"));
                    } else {
                        number(ui, &mut st.parameters, "width", crate::tl!("Bearing width"));
                    }
                }
                _ => {}
            });
            ui.add_enabled_ui(st.handle.is_empty(), |ui| {
                ui.horizontal(|ui| {
                    ui.label(crate::tl!("Insertion point"));
                    ui.add(egui::DragValue::new(&mut st.at[0]).speed(1.0).range(-1e9..=1e9).prefix("X "));
                    ui.add(egui::DragValue::new(&mut st.at[1]).speed(1.0).range(-1e9..=1e9).prefix("Y "));
                });
                ui.horizontal(|ui| {
                    ui.label(crate::tl!("Rotation"));
                    ui.add(egui::DragValue::new(&mut st.rotation).range(-36000.0..=36000.0).suffix("°"));
                    ui.label(crate::tl!("Drawing scale factor"));
                    ui.add(egui::DragValue::new(&mut st.scale).speed(0.01).range(1e-6..=1e6));
                });
            });
            ui.label(crate::tl!("Editing preserves the existing INSERT placement, scale and rotation. Use native transform tools to move it."));
            ui.label(crate::tl!("Bearing crosses indicate a generic bearing, not its internal construction."));
            ui.hyperlink_to("GOST 2.315-68", "https://dnaop.com/html/41972/doc-%D0%93%D0%9E%D0%A1%D0%A2_2.315-68_");
            ui.hyperlink_to("GOST 2.420-69", "https://meganorm.ru/Data/375/37573.pdf");
            if let Some(e) = &st.error {
                ui.colored_label(ui.visuals().error_fg_color, e);
            }
            if let Some(v) = &st.result {
                ui.label(format!("{}: {}", crate::tl!("Handle"), v["handle"].as_str().unwrap_or("")));
            }
            ui.horizontal(|ui| {
                if ui.add_enabled(!editor.conflict && st.input_handle == st.handle, egui::Button::new(crate::tl!("Apply"))).clicked() {
                    apply = true;
                }
                if ui.button(crate::tl!("Close")).clicked() {
                    close = true;
                }
            });
        });
    });
    if new {
        st = initial(st.uid, app.session.space().tab_name().to_owned());
        editor.accept(app.session.state().map_or(0, |s| s.revision), &st);
    }
    if load {
        read(app, &mut st);
        editor.accept(app.session.state().map_or(0, |s| s.revision), &st);
    }
    if apply {
        match app.run("gost.fastener", request(&st)) {
            Ok(v) => {
                st.handle = v["handle"].as_str().unwrap_or("").into();
                st.input_handle = st.handle.clone();
                st.error = None;
                st.result = Some(v);
                editor.accept(app.session.state().map_or(0, |s| s.revision), &st);
            }
            Err(e) => st.error = Some(e),
        }
    }
    if close {
        *open = false;
    }
    if *open {
        set_temp(ctx, STATE, st);
        set_temp(ctx, EDITOR, editor);
    } else {
        ctx.data_mut(|d| {
            d.remove::<State>(egui::Id::unique(STATE));
            d.remove::<Editor<State>>(egui::Id::unique(EDITOR));
        });
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    fn app() -> CadApp {
        CadApp::new(cadcraft_engine::extensions::new_session(), crate::Services::default())
    }
    fn washer(app: &mut CadApp) -> String {
        app.run(
            "gost.fastener",
            json!({"action":"create","at":[0,0],"parameters":{"kind":"washer","outerDiameter":20,"innerDiameter":10,"thickness":2}}),
        )
        .unwrap()["handle"]
            .as_str()
            .unwrap()
            .into()
    }
    fn cache(ctx: &egui::Context, st: State, ed: Editor<State>) {
        set_temp(ctx, STATE, st);
        set_temp(ctx, EDITOR, ed);
    }
    #[test]
    fn clean_editor_refreshes_but_dirty_external_change_conflicts() {
        let mut app = app();
        let h = washer(&mut app);
        let ctx = egui::Context::default();
        app.session.set_selection(vec![cadcraft_doc::Handle::parse_hex(&h).unwrap()]);
        let (st, ed) = editor_state(&mut app, &ctx).unwrap();
        cache(&ctx, st, ed);
        app.run("gost.fastener", json!({"action":"edit","handle":h,"patch":{"thickness":3}})).unwrap();
        let (mut st, ed) = editor_state(&mut app, &ctx).unwrap();
        assert!(!ed.conflict);
        assert_eq!(st.parameters["thickness"], 3.0);
        st.parameters["thickness"] = json!(4.0);
        cache(&ctx, st, ed);
        app.run("gost.fastener", json!({"action":"edit","handle":h,"patch":{"thickness":5}})).unwrap();
        let (st, ed) = editor_state(&mut app, &ctx).unwrap();
        assert!(ed.conflict);
        assert_eq!(st.parameters["thickness"], 4.0);
    }
    #[test]
    fn all_four_forms_produce_the_typed_engine_request_and_require_dimensions() {
        let mut app = app();
        for kind in ["bolt", "nut", "washer", "bearing"] {
            let mut st = initial(app.session.state().unwrap().uid, "Model".into());
            st.parameters = dimensions(kind);
            assert!(app.run("gost.fastener", request(&st)).is_err());
            assert_eq!(request(&st)["parameters"]["kind"], kind);
            st.parameters = match kind {
                "bolt" => json!({"kind":"bolt","diameter":10,"length":40,"headWidth":17,"headHeight":6,"threadLength":20,"rootDiameter":8}),
                "nut" => json!({"kind":"nut","acrossFlats":17,"thickness":8,"boreDiameter":8.5,"threadDiameter":10}),
                "washer" => json!({"kind":"washer","outerDiameter":20,"innerDiameter":10.5,"thickness":2}),
                _ => json!({"kind":"bearing","outerDiameter":35,"innerDiameter":15,"width":11}),
            };
            let r = app.run("gost.fastener", request(&st)).unwrap();
            st.handle = r["handle"].as_str().unwrap().into();
            st.input_handle = st.handle.clone();
            let key = match kind {
                "bolt" => "length",
                "bearing" => "width",
                _ => "thickness",
            };
            st.parameters[key] = json!(50.0);
            let p = request(&st);
            assert_eq!(p["action"], "edit");
            assert!(p["patch"].get("kind").is_none());
            let edited = app.run("gost.fastener", p).unwrap();
            assert_eq!(edited["handle"], r["handle"]);
            assert_eq!(edited["parameters"][key], 50.0);
        }
    }
    #[test]
    fn selection_change_conflicts_with_draft_and_close_discards_cache() {
        let mut app = app();
        let a = washer(&mut app);
        let b = washer(&mut app);
        let ctx = egui::Context::default();
        app.session.set_selection(vec![cadcraft_doc::Handle::parse_hex(&a).unwrap()]);
        let (mut st, ed) = editor_state(&mut app, &ctx).unwrap();
        st.parameters["thickness"] = json!(7.0);
        cache(&ctx, st, ed);
        app.session.set_selection(vec![cadcraft_doc::Handle::parse_hex(&b).unwrap()]);
        let (st, ed) = editor_state(&mut app, &ctx).unwrap();
        assert!(ed.conflict);
        assert_eq!(st.handle, a);
        cache(&ctx, st, ed);
        let mut output = ctx.run_ui(egui::RawInput::default(), |ui| {
            dialog(&mut app, ui.ctx(), "gostfastener", &mut false);
        });
        output.textures_delta.clear();
        let (st, ed) = editor_state(&mut app, &ctx).unwrap();
        assert!(!ed.conflict);
        assert_eq!(st.handle, b);
    }
}
