//! Manual local-treatment indications; the engine owns native 2D geometry and validation.
use super::Editor;
use crate::CadApp;
use crate::managers::{Action, no_drawing, set_temp, temp};
use serde::Deserialize;
use serde_json::{Value, json};

const STATE: &str = "gost_treatment_state";
const EDITOR: &str = "gost_treatment_editor";

#[derive(Clone, Default, Deserialize, PartialEq)]
struct Parameters {
    text: String,
    leader: [f64; 2],
}

#[derive(Deserialize)]
struct Inspection {
    handle: String,
    parameters: Parameters,
}

#[derive(Clone, PartialEq)]
struct State {
    uid: u64,
    space: String,
    handle: String,
    input_handle: String,
    parameters: Parameters,
    at: [f64; 2],
    rotation: f64,
    scale: f64,
    error: Option<String>,
}

fn initial(app: &CadApp, uid: u64) -> State {
    State {
        uid,
        space: app.session.space().tab_name().to_owned(),
        handle: String::new(),
        input_handle: String::new(),
        parameters: Parameters::default(),
        at: [app.session.cursor.x, app.session.cursor.y],
        rotation: 0.0,
        scale: 1.0,
        error: None,
    }
}

fn inspect(app: &mut CadApp, handle: &str) -> Result<Inspection, String> {
    let value = app.run("gost.treatment", json!({"action":"inspect","handle":handle}))?;
    serde_json::from_value(value).map_err(|e| e.to_string())
}

fn loaded(st: &mut State, value: Inspection) {
    st.handle = value.handle;
    st.input_handle = st.handle.clone();
    st.parameters = value.parameters;
    st.error = None;
}

fn read(app: &mut CadApp, st: &mut State) -> bool {
    match inspect(app, &st.input_handle) {
        Ok(value) => {
            loaded(st, value);
            true
        }
        Err(error) => {
            st.error = Some(error);
            false
        }
    }
}

fn editor_state(app: &mut CadApp, ctx: &egui::Context) -> Option<(State, Editor<State>)> {
    let doc = app.session.state().ok()?;
    let (uid, revision) = (doc.uid, doc.revision);
    let pass = ctx.cumulative_pass_nr();
    let space = app.session.space().tab_name().to_owned();
    let selection = app.session.selection().first().map(|h| h.hex()).unwrap_or_default();
    let cached = temp::<Editor<State>>(ctx, EDITOR).filter(|e| e.baseline().uid == uid && !e.reopened(pass));
    let mut st = temp::<State>(ctx, STATE).filter(|s| s.uid == uid && cached.is_some()).unwrap_or_else(|| {
        let mut st = initial(app, uid);
        if !selection.is_empty() && let Ok(value) = inspect(app, &selection) {
            loaded(&mut st, value);
        }
        st
    });
    let mut editor = cached.unwrap_or_else(|| Editor::new(pass, revision, selection.clone(), &st));
    let candidate = if editor.selection != selection && !selection.is_empty() {
        inspect(app, &selection).ok()
    } else {
        None
    };
    let space_changed = st.space != space;
    let owner_changed = space_changed || candidate.as_ref().is_some_and(|value| value.handle != st.handle);
    editor.selection = selection;
    if editor.observe(pass, revision, owner_changed, &st) {
        if space_changed {
            st = initial(app, uid);
        }
        if let Some(value) = candidate {
            loaded(&mut st, value);
        } else if !st.handle.is_empty() {
            st.input_handle = st.handle.clone();
            read(app, &mut st);
        }
        editor.accept(revision, &st);
    }
    Some((st, editor))
}

fn request(st: &State) -> Value {
    let parameters = json!({"text":st.parameters.text,"leader":st.parameters.leader});
    if st.handle.is_empty() {
        json!({"action":"create","at":st.at,"rotation":st.rotation,"scale":st.scale,"parameters":parameters})
    } else {
        // Deliberately omit placement: native INSERT transforms must survive property edits.
        json!({"action":"edit","handle":st.handle,"patch":parameters})
    }
}

pub(super) fn dialog(app: &mut CadApp, ctx: &egui::Context, name: &str, open: &mut bool) -> Action {
    let Some((mut st, mut editor)) = editor_state(app, ctx) else {
        no_drawing(ctx, crate::tl!("GOST Local Treatment"), open);
        return None;
    };
    let mut load = false;
    let mut new = false;
    let mut apply = false;
    let mut close = false;
    egui::Window::new(crate::tl!("GOST Local Treatment")).id(egui::Id::unique(name)).open(open).default_size(egui::vec2(570.0, 430.0)).show(
        ctx,
        |ui| {
            egui::ScrollArea::vertical().max_height(ctx.content_rect().height() * 0.8).show(ui, |ui| {
                editor.warning(ui);
                ui.label(crate::tl!(
                    "Manual 2D indication only. Enter treatment properties explicitly and draw area boundaries yourself; no surfaces or properties are inferred."
                ));
                ui.horizontal(|ui| {
                    ui.label(crate::tl!("Existing object handle"));
                    ui.add(egui::TextEdit::singleline(&mut st.input_handle).char_limit(32));
                    if ui.add_enabled(!editor.conflict && !st.input_handle.is_empty(), egui::Button::new(crate::tl!("Load"))).clicked() {
                        load = true;
                    }
                    if ui.button(crate::tl!("New")).clicked() {
                        new = true;
                    }
                });
                let label = ui.label(crate::tl!("Treatment properties (explicit text)"));
                ui.add(egui::TextEdit::singleline(&mut st.parameters.text).desired_width(f32::INFINITY)).labelled_by(label.id);
                ui.horizontal(|ui| {
                    ui.label(crate::tl!("Leader offset from shelf junction (paper mm)"));
                    ui.add(egui::DragValue::new(&mut st.parameters.leader[0]).speed(0.1).range(-1e6..=1e6).prefix("dX ").suffix(" mm"));
                    ui.add(egui::DragValue::new(&mut st.parameters.leader[1]).speed(0.1).range(-1e6..=1e6).prefix("dY ").suffix(" mm"));
                });
                if st.handle.is_empty() {
                    ui.horizontal(|ui| {
                        ui.label(crate::tl!("Shelf junction"));
                        ui.add(egui::DragValue::new(&mut st.at[0]).speed(1.0).range(-1e9..=1e9).prefix("X "));
                        ui.add(egui::DragValue::new(&mut st.at[1]).speed(1.0).range(-1e9..=1e9).prefix("Y "));
                        if ui.button(crate::tl!("Use cursor position")).clicked() {
                            st.at = [app.session.cursor.x, app.session.cursor.y];
                        }
                    });
                    ui.horizontal(|ui| {
                        ui.label(crate::tl!("Rotation"));
                        ui.add(egui::DragValue::new(&mut st.rotation).range(-36000.0..=36000.0).suffix("°"));
                        ui.label(crate::tl!("Drawing scale factor"));
                        ui.add(egui::DragValue::new(&mut st.scale).speed(0.01).range(1e-6..=1e6));
                    });
                } else {
                    ui.label(crate::tl!("Editing preserves the existing INSERT placement, scale and rotation. Use native transform tools to move it."));
                    ui.label(format!("{}: {}", crate::tl!("Handle"), st.handle));
                }
                ui.hyperlink_to("GOST 2.310-2022 §5.1, table 3, item 4", "https://meganorm.ru/Data/791/79159.pdf");
                if let Some(error) = &st.error {
                    ui.colored_label(ui.visuals().error_fg_color, error);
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
        },
    );
    if new {
        st = initial(app, st.uid);
        editor.accept(app.session.state().map_or(0, |s| s.revision), &st);
    }
    if load && read(app, &mut st) {
        editor.accept(app.session.state().map_or(0, |s| s.revision), &st);
    }
    if apply {
        match app.run("gost.treatment", request(&st)).and_then(|value| serde_json::from_value::<Inspection>(value).map_err(|e| e.to_string())) {
            Ok(value) => {
                loaded(&mut st, value);
                editor.accept(app.session.state().map_or(0, |s| s.revision), &st);
            }
            Err(error) => st.error = Some(error),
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

    fn treatment(app: &mut CadApp) -> String {
        app.run("gost.treatment", json!({"action":"create","at":[4,7],"parameters":{"text":"User-specified treatment","leader":[-12,-8]}}))
            .unwrap()["handle"]
            .as_str()
            .unwrap()
            .into()
    }

    fn cache(ctx: &egui::Context, st: State, editor: Editor<State>) {
        set_temp(ctx, STATE, st);
        set_temp(ctx, EDITOR, editor);
    }

    #[test]
    fn new_draft_uses_cursor_and_requires_explicit_properties() {
        let mut app = app();
        app.session.cursor.x = 42.0;
        app.session.cursor.y = 17.0;
        let st = initial(&app, app.session.state().unwrap().uid);
        assert_eq!(st.at, [42.0, 17.0]);
        assert!(st.parameters.text.is_empty());
        assert_eq!(request(&st)["action"], "create");
        assert_eq!(request(&st)["parameters"], json!({"text":"","leader":[0.0,0.0]}));
        assert!(app.run("gost.treatment", request(&st)).is_err());
    }

    #[test]
    fn selected_indication_loads_and_edit_omits_native_transform() {
        let mut app = app();
        let handle = treatment(&mut app);
        app.session.set_selection(vec![cadcraft_doc::Handle::parse_hex(&handle).unwrap()]);
        let ctx = egui::Context::default();
        let (mut st, _) = editor_state(&mut app, &ctx).unwrap();
        assert_eq!(st.handle, handle);
        assert_eq!(st.parameters.text, "User-specified treatment");
        st.parameters.text = "Revised explicit properties".into();
        st.parameters.leader = [-18.0, 9.0];
        let before = app.run("gost.treatment", json!({"action":"inspect","handle":handle})).unwrap();
        let params = request(&st);
        assert_eq!(params["action"], "edit");
        assert!(params.get("at").is_none());
        assert!(params.get("rotation").is_none());
        assert!(params.get("scale").is_none());
        assert_eq!(params["patch"], json!({"text":"Revised explicit properties","leader":[-18.0,9.0]}));
        let after = app.run("gost.treatment", params).unwrap();
        assert_eq!(after["handle"], before["handle"]);
        assert_eq!(after["transform"], before["transform"]);
    }

    #[test]
    fn clean_revision_refreshes_but_dirty_revision_conflicts() {
        let mut app = app();
        let handle = treatment(&mut app);
        app.session.set_selection(vec![cadcraft_doc::Handle::parse_hex(&handle).unwrap()]);
        let ctx = egui::Context::default();
        let (st, editor) = editor_state(&mut app, &ctx).unwrap();
        cache(&ctx, st, editor);
        app.run("gost.treatment", json!({"action":"edit","handle":handle,"patch":{"text":"External text"}})).unwrap();
        let (mut st, editor) = editor_state(&mut app, &ctx).unwrap();
        assert!(!editor.conflict);
        assert_eq!(st.parameters.text, "External text");
        st.parameters.text = "Unsaved text".into();
        cache(&ctx, st, editor);
        app.run("gost.treatment", json!({"action":"edit","handle":handle,"patch":{"text":"Another external text"}})).unwrap();
        let (st, editor) = editor_state(&mut app, &ctx).unwrap();
        assert!(editor.conflict);
        assert_eq!(st.parameters.text, "Unsaved text");
    }

    #[test]
    fn dirty_selection_change_conflicts_and_close_discards_cache() {
        let mut app = app();
        let a = treatment(&mut app);
        let b = treatment(&mut app);
        app.session.set_selection(vec![cadcraft_doc::Handle::parse_hex(&a).unwrap()]);
        let ctx = egui::Context::default();
        let (mut st, editor) = editor_state(&mut app, &ctx).unwrap();
        st.parameters.leader = [5.0, 11.0];
        cache(&ctx, st, editor);
        app.session.set_selection(vec![cadcraft_doc::Handle::parse_hex(&b).unwrap()]);
        let (st, editor) = editor_state(&mut app, &ctx).unwrap();
        assert!(editor.conflict);
        assert_eq!(st.handle, a);
        cache(&ctx, st, editor);
        let mut output = ctx.run_ui(egui::RawInput::default(), |ui| {
            dialog(&mut app, ui.ctx(), "gosttreatment", &mut false);
        });
        output.textures_delta.clear();
        let (st, editor) = editor_state(&mut app, &ctx).unwrap();
        assert!(!editor.conflict);
        assert_eq!(st.handle, b);
    }
}
