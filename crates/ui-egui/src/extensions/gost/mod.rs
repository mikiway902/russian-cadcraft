//! Thin UI for the same GOST commands exposed to scripts, CLI and MCP.

use egui::vec2;
use serde_json::{Value, json};

use crate::CadApp;
use crate::extensions::{DialogSpec, ExtensionDescriptor};
use crate::managers::{Action, no_drawing, set_temp, temp};

mod book;
mod fasteners;
mod marks;
mod materials;
mod position;
mod projection;
mod requirements;
mod specification;
mod standards;
mod treatment;

pub(super) const TOOLS: &[super::ToolGroup] = &[
    (
        "GOST Sheets",
        &[],
        &[
            (crate::icons::Icon::Rectangle, "gost.sheet", "GOST Drawing Sheet"),
            (crate::icons::Icon::AttDef, "gost.sheet.set", "GOST Sheet Properties"),
            (crate::icons::Icon::Table, "gost.document", "GOST Document Properties"),
            (crate::icons::Icon::Gear, "gost.setup", "GOST Drawing Setup"),
            (crate::icons::Icon::Parameters, "gost.profile", "GOST Normative Profile"),
        ],
    ),
    (
        "GOST Annotations",
        &[],
        &[
            (crate::icons::Icon::XLine, "gost.center", "GOST Center Axes"),
            (crate::icons::Icon::Line, "gost.section", "GOST Cutting Plane"),
            (crate::icons::Icon::Text, "gost.view", "GOST View Designation"),
            (crate::icons::Icon::Hatch, "gost.hatch", "GOST Metal Hatch"),
            (crate::icons::Icon::DimLinear, "gost.tolerance", "GOST Geometric Tolerance"),
            (crate::icons::Icon::MLeader, "gost.roughness", "GOST Roughness"),
            (crate::icons::Icon::Line, "gost.weld", "GOST Weld"),
            (crate::icons::Icon::Circle, "gost.thread", "GOST Symbolic Thread"),
            (crate::icons::Icon::MLeader, "gost.treatment", "GOST Local Treatment"),
            (crate::icons::Icon::BlockEdit, "gost.symbol.edit", "Edit GOST Engineering Symbol"),
        ],
    ),
    (
        "GOST Documentation",
        &[],
        &[
            (crate::icons::Icon::MText, "gost.requirements", "GOST Technical Requirements"),
            (crate::icons::Icon::Table, "gost.specification", "GOST Specification"),
            (crate::icons::Icon::MLeader, "gost.position", "GOST Position"),
            (crate::icons::Icon::BlockCreate, "gost.fastener", "GOST Fastener"),
            (crate::icons::Icon::Parameters, "gost.materials", "GOST Materials Catalog"),
            (crate::icons::Icon::Search, "gost.check", "GOST Drawing Check"),
        ],
    ),
];

pub(super) const DESCRIPTOR: ExtensionDescriptor = ExtensionDescriptor {
    id: "gost",
    dialogs: &[
        DialogSpec { commands: &["gost.setup"], name: "gostsetup", render: dialog },
        DialogSpec { commands: &["gost.profile"], name: "gostprofile", render: standards::dialog },
        DialogSpec { commands: &["gost.sheet"], name: "gostsheet", render: dialog },
        DialogSpec { commands: &["gost.check"], name: "gostcheck", render: dialog },
        DialogSpec { commands: &["gost.document"], name: "gostdocument", render: book::dialog },
        DialogSpec { commands: &["gost.sheet.set"], name: "gostsheetproperties", render: book::dialog },
        DialogSpec { commands: &["gost.roughness"], name: "gostroughness", render: marks::dialog },
        DialogSpec { commands: &["gost.weld"], name: "gostweld", render: marks::dialog },
        DialogSpec { commands: &["gost.thread"], name: "gostthread", render: marks::dialog },
        DialogSpec { commands: &["gost.symbol.edit"], name: "gostsymboledit", render: marks::dialog },
        DialogSpec { commands: &["gost.tolerance"], name: "gosttolerance", render: marks::dialog },
        DialogSpec { commands: &["gost.materials"], name: "gostmaterials", render: materials::dialog },
        DialogSpec { commands: &["gost.fastener"], name: "gostfastener", render: fasteners::dialog },
        DialogSpec { commands: &["gost.treatment"], name: "gosttreatment", render: treatment::dialog },
        DialogSpec {
            commands: &["gost.requirements", "gost.requirements.templates"],
            name: "gostrequirements",
            render: |app, ctx, _, open| requirements::dialog(app, ctx, open),
        },
        DialogSpec {
            commands: &["gost.specification", "gost.specification.edit"],
            name: "gostspecification",
            render: |app, ctx, _, open| specification::dialog(app, ctx, open),
        },
        DialogSpec { commands: &["gost.position"], name: "gostposition", render: position::dialog },
        DialogSpec { commands: &["gost.position.edit"], name: "gostpositionedit", render: position::dialog },
        DialogSpec { commands: &["gost.solid"], name: "gostsolid", render: projection::dialog },
        DialogSpec { commands: &["gost.projection"], name: "gostprojection", render: projection::dialog },
        DialogSpec { commands: &["gost.section.view"], name: "gostsectionview", render: projection::dialog },
        DialogSpec { commands: &["gost.projection.dimension"], name: "gostviewdimension", render: projection::dialog },
    ],
};

/// Like the text editor, a manager cache belongs to consecutive UI passes only.
/// The accepted snapshot distinguishes an intentional draft from a stale clean editor.
#[derive(Clone)]
struct Editor<T> {
    pub pass: u64,
    pub selection: String,
    revision: u64,
    baseline: std::sync::Arc<T>,
    pub conflict: bool,
}

impl<T: Clone + PartialEq> Editor<T> {
    pub fn new(pass: u64, revision: u64, selection: String, state: &T) -> Self {
        Self { pass, revision, selection, baseline: std::sync::Arc::new(state.clone()), conflict: false }
    }

    pub fn baseline(&self) -> &T {
        &self.baseline
    }

    pub fn reopened(&self, pass: u64) -> bool {
        self.pass.saturating_add(1) < pass
    }

    pub fn observe(&mut self, pass: u64, revision: u64, owner_changed: bool, state: &T) -> bool {
        self.pass = pass;
        if revision == self.revision && !owner_changed {
            return false;
        }
        if self.conflict || state != self.baseline.as_ref() {
            self.conflict = true;
            return false;
        }
        true
    }

    pub fn accept(&mut self, revision: u64, state: &T) {
        self.revision = revision;
        self.baseline = std::sync::Arc::new(state.clone());
        self.conflict = false;
    }

    pub fn warning(&self, ui: &mut egui::Ui) {
        if self.conflict {
            ui.colored_label(ui.visuals().error_fg_color, crate::tl!("The drawing changed. Close the window and open it again."));
        }
    }
}

struct SheetFormat {
    format: String,
    landscape_allowed: bool,
}

type SheetFormats = Result<Vec<SheetFormat>, String>;

fn sheet_formats(app: &mut CadApp, ctx: &egui::Context) -> std::sync::Arc<SheetFormats> {
    const KEY: &str = "gost_sheet_formats";
    if let Some(formats) = temp::<std::sync::Arc<SheetFormats>>(ctx, KEY) {
        return formats;
    }
    let formats = std::sync::Arc::new(load_sheet_formats(app));
    set_temp(ctx, KEY, formats.clone());
    formats
}

fn load_sheet_formats(app: &mut CadApp) -> SheetFormats {
    const COMMAND: &str = "gost.sheet.formats";
    let malformed = || format!("{}: {COMMAND}", crate::tl!("Malformed engine response"));
    let report = app.run(COMMAND, json!({})).map_err(|e| format!("{COMMAND}: {e}"))?;
    let rows = report["formats"].as_array().filter(|rows| !rows.is_empty()).ok_or_else(malformed)?;
    rows.iter()
        .map(|row| {
            Ok(SheetFormat {
                format: row["format"].as_str().filter(|s| !s.is_empty()).ok_or_else(malformed)?.to_owned(),
                landscape_allowed: row["landscape_allowed"].as_bool().ok_or_else(malformed)?,
            })
        })
        .collect()
}

#[derive(Clone)]
struct State {
    uid: u64,
    revision: u64,
    automatic_continuation: Option<bool>,
    layout: String,
    format: String,
    landscape: bool,
    form: String,
    automatic: bool,
    font: String,
    scale: f64,
    fields: Vec<(&'static str, String)>,
    result: Option<Value>,
    error: Option<String>,
}

fn initial(app: &mut CadApp) -> State {
    let book = app.run("gost.document", json!({}));
    let d = app.session.doc().ok();
    let layout = (1..=10_000).map(|i| format!("Лист {i}")).find(|n| d.is_none_or(|d| d.layout(n).is_none())).unwrap_or_default();
    State {
        uid: app.session.state().map_or(0, |s| s.uid),
        revision: app.session.state().map_or(0, |s| s.revision),
        automatic_continuation: book.as_ref().ok().map(managed_continuation),
        layout,
        format: "A4".into(),
        landscape: false,
        form: "1".into(),
        automatic: true,
        font: d.and_then(|d| d.text_style("GOST")).map_or_else(|| cadcraft_fonts::GOST_FONT.into(), |s| s.font.clone()),
        scale: d.and_then(|d| d.dim_style("GOST")).map_or(1.0, |s| s.scale),
        fields: [
            "DESIGNATION",
            "TITLE",
            "MATERIAL",
            "MASS",
            "SCALE",
            "SHEET",
            "SHEETS",
            "ORG",
            "DEVELOPER",
            "CHECKER",
            "NORM_CONTROL",
            "APPROVER",
            "VERSION",
        ]
        .into_iter()
        .map(|tag| (tag, String::new()))
        .collect(),
        result: None,
        error: book.err(),
    }
}

fn managed_continuation(report: &Value) -> bool {
    report["sheets"].as_array().is_some_and(|sheets| sheets.iter().any(|s| s["automatic"].as_bool() == Some(true)))
}

fn sheet_params(st: &State, continuation: bool) -> Value {
    let fields: serde_json::Map<String, Value> = st
        .fields
        .iter()
        .filter(|(k, v)| {
            !v.trim().is_empty()
                && (!continuation || matches!(*k, "DESIGNATION" | "VERSION" | "SHEET"))
                && (!st.automatic || !matches!(*k, "SHEET" | "SHEETS"))
                && (st.automatic || st.form != "2" || !matches!(*k, "MATERIAL" | "MASS" | "SCALE"))
        })
        .map(|(k, v)| ((*k).into(), json!(v.trim())))
        .collect();
    let mut params = json!({"layout":st.layout.trim(),"format":st.format,"landscape":st.landscape,
        "automatic":st.automatic,"font":st.font.trim(),"fields":fields});
    if !st.automatic {
        params["form"] = json!(st.form);
    }
    params
}

fn form_selector(ui: &mut egui::Ui, id: &str, form: &mut String) {
    craft_ui::ComboBox::from_id_salt(id).selected_text(form.as_str()).show_ui(ui, |ui| {
        for (code, label) in [
            ("1", crate::tl!("First drawing sheet: form 1, 185 × 55 mm")),
            ("2", crate::tl!("First text-document sheet: form 2, 185 × 40 mm")),
            ("2a", crate::tl!("Continuation sheet: form 2a, 185 × 15 mm")),
        ] {
            ui.selectable_value(form, code.to_string(), label);
        }
    });
}

fn field_label(tag: &str) -> &str {
    match tag {
        "DESIGNATION" => crate::tl!("Designation"),
        "TITLE" => crate::tl!("Drawing title"),
        "MATERIAL" => crate::tl!("Material"),
        "MASS" => crate::tl!("Mass"),
        "SCALE" => crate::tl!("Drawing scale"),
        "SHEET" => crate::tl!("Sheet number"),
        "SHEETS" => crate::tl!("Number of sheets"),
        "ORG" => crate::tl!("Organization"),
        "DEVELOPER" => crate::tl!("Developed by"),
        "CHECKER" => crate::tl!("Checked by"),
        "NORM_CONTROL" => crate::tl!("Standards control"),
        "APPROVER" => crate::tl!("Approved by"),
        "VERSION" => crate::tl!("Document version"),
        _ => tag,
    }
}

fn dialog(app: &mut CadApp, ctx: &egui::Context, name: &str, open: &mut bool) -> Action {
    let Ok(doc) = app.session.state() else {
        no_drawing(ctx, crate::tl!("GOST / ESKD"), open);
        return None;
    };
    let uid = doc.uid;
    let key = format!("{name}_state");
    let mut st = temp::<State>(ctx, &key).filter(|s| s.uid == uid).unwrap_or_else(|| initial(app));
    let revision = app.session.state().map_or(0, |s| s.revision);
    if name == "gostsheet" && st.revision != revision {
        match app.run("gost.document", json!({})) {
            Ok(report) => {
                st.automatic_continuation = Some(managed_continuation(&report));
                st.error = None;
            }
            Err(e) => {
                st.automatic_continuation = None;
                st.error = Some(e);
            }
        }
        st.revision = revision;
    }
    let mut action = None;
    let mut close = false;
    let mut report_path = temp::<String>(ctx, "gost_report_path").unwrap_or_else(|| "gost-check.json".into());
    if name == "gostcheck" && st.result.is_none() && st.error.is_none() {
        action = Some(("gost.check", json!({})));
    }
    let report_stale = name == "gostcheck" && st.result.is_some() && st.revision != revision;
    let title = match name {
        "gostsheet" => crate::tl!("GOST Drawing Sheet"),
        "gostcheck" => crate::tl!("GOST Drawing Check"),
        _ => crate::tl!("GOST Drawing Setup"),
    };
    egui::Window::new(title).id(egui::Id::unique(name)).open(open).default_size(vec2(540.0, 560.0)).resizable(true).show(ctx, |ui| {
        egui::ScrollArea::vertical().max_height(ctx.content_rect().height() * 0.75).show(ui, |ui| {
            ui.label(crate::tl!("ESKD profile for millimetre mechanical drawings. This is not a conformity certificate."));
            if name != "gostcheck" {
                ui.separator();
                let l = ui.label(crate::tl!("Drawing font family or file"));
                ui.text_edit_singleline(&mut st.font).labelled_by(l.id);
                ui.label(crate::tl!("OpenGost Type B is included for offline GOST lettering. Verify final printed output."));
            }
            if name == "gostsetup" {
                ui.horizontal(|ui| {
                    let l = ui.label(crate::tl!("Model units per paper millimetre"));
                    ui.add(egui::DragValue::new(&mut st.scale).range(0.0001..=10_000.0).speed(0.1)).labelled_by(l.id);
                });
                ui.label(crate::tl!("Use 2 for a 1:2 model view; use 1 in paper space. Existing geometry is never rescaled."));
                if ui.button(crate::tl!("Apply GOST Profile")).clicked() {
                    action = Some(("gost.setup", json!({"font": st.font.trim(), "scale": st.scale})));
                }
            } else if name == "gostsheet" {
                let formats = sheet_formats(app, ctx);
                egui::Grid::new("gost_sheet_options").num_columns(2).show(ui, |ui| {
                    let l = ui.label(crate::tl!("Layout name"));
                    ui.text_edit_singleline(&mut st.layout).labelled_by(l.id);
                    ui.end_row();
                    let l = ui.label(crate::tl!("Paper format"));
                    ui.add_enabled_ui(formats.is_ok(), |ui| {
                        craft_ui::ComboBox::from_id_salt("gost_paper")
                            .selected_text(&st.format)
                            .show_ui(ui, |ui| {
                                if let Ok(formats) = formats.as_ref() {
                                    for f in formats {
                                        if ui.selectable_label(st.format == f.format, &f.format).clicked() {
                                            st.format.clone_from(&f.format);
                                        }
                                    }
                                }
                            })
                            .response
                            .labelled_by(l.id);
                    });
                    ui.end_row();
                });
                if let Err(e) = formats.as_ref() {
                    ui.colored_label(ui.visuals().error_fg_color, e);
                }
                if st.format == "A4" {
                    st.landscape = false;
                }
                let landscape_allowed = st.format != "A4"
                    && formats.as_ref().as_ref().is_ok_and(|formats| formats.iter().any(|f| f.format == st.format && f.landscape_allowed));
                ui.add_enabled_ui(landscape_allowed, |ui| {
                    ui.checkbox(&mut st.landscape, crate::tl!("Landscape"));
                });
                ui.checkbox(&mut st.automatic, crate::tl!("Automatic drawing-book sheet"));
                ui.add_enabled_ui(!st.automatic, |ui| {
                    form_selector(ui, "gost_new_form", &mut st.form);
                });
                let continuation = if st.automatic { st.automatic_continuation.unwrap_or(false) } else { st.form == "2a" };
                ui.label(crate::tl!("Independent text-document sheets use form 2, 185 × 40 mm."));
                ui.separator();
                egui::Grid::new("gost_title_fields").num_columns(2).show(ui, |ui| {
                    for (tag, value) in &mut st.fields {
                        if st.automatic && matches!(*tag, "SHEET" | "SHEETS") {
                            continue;
                        }
                        if continuation && !matches!(*tag, "DESIGNATION" | "VERSION" | "SHEET") {
                            continue;
                        }
                        if !st.automatic && st.form == "2" && matches!(*tag, "MATERIAL" | "MASS" | "SCALE") {
                            continue;
                        }
                        let l = ui.label(field_label(tag));
                        ui.text_edit_singleline(value).labelled_by(l.id);
                        ui.end_row();
                    }
                });
                ui.label(crate::tl!("Empty approval and signature fields remain empty. Edit block attributes for additional fields."));
                if ui
                    .add_enabled(
                        formats.is_ok() && (!st.automatic || st.automatic_continuation.is_some()),
                        egui::Button::new(crate::tl!("Create GOST Sheet")),
                    )
                    .clicked()
                {
                    action = Some(("gost.sheet", sheet_params(&st, continuation)));
                }
            } else if ui.button(crate::tl!("Run GOST Check")).clicked() {
                action = Some(("gost.check", json!({})));
            }
            if name == "gostcheck" {
                ui.horizontal(|ui| {
                    ui.label(crate::tl!("Report file"));
                    ui.text_edit_singleline(&mut report_path);
                    if ui.button(crate::tl!("Export JSON report")).clicked() {
                        action = Some(("gost.check.export", json!({"path":report_path})));
                    }
                });
            }
            if let Some(e) = &st.error {
                ui.colored_label(egui::Color32::from_rgb(220, 80, 70), e);
            }
            if let Some(result) = &st.result {
                ui.separator();
                ui.label(crate::tl!("Command report (includes unverified and manual requirements)"));
                if name == "gostcheck"
                    && let Some(findings) = result.get("findings").and_then(Value::as_array)
                {
                    if report_stale {
                        ui.colored_label(
                            ui.visuals().warn_fg_color,
                            crate::tl!("The drawing changed after this report. Run the check again before navigating to findings; JSON export always runs a fresh check."),
                        );
                    }
                    if let (Some(errors), Some(warnings)) = (result["errors"].as_u64(), result["warnings"].as_u64()) {
                        ui.label(crate::tf!("Errors: {errors}; warnings: {warnings}", errors = errors, warnings = warnings));
                    }
                    if result["findingsTruncated"].as_bool() == Some(true) {
                        ui.colored_label(
                            ui.visuals().warn_fg_color,
                            crate::tl!("Inspection is incomplete: analysis or report limits were reached. Review the unchecked geometry manually."),
                        );
                    }
                    for (index, finding) in findings.iter().enumerate() {
                        ui.push_id(index, |ui| {
                            ui.group(|ui| {
                                let severity = finding["severity"].as_str().unwrap_or("");
                                let severity = match severity {
                                    "error" => crate::tl!("Error"),
                                    "warning" => crate::tl!("Warning"),
                                    "info" => crate::tl!("Information"),
                                    _ => severity,
                                };
                                ui.label(format!("{} · {}", severity, finding["code"].as_str().unwrap_or("")));
                                ui.label(crate::i18n::t(finding["message"].as_str().unwrap_or("")));
                                if let Some(location) = finding["location"].as_str() {
                                    ui.label(location);
                                }
                                ui.collapsing(crate::tl!("Details"), |ui| {
                                    if let Ok(details) = serde_json::to_string_pretty(finding) {
                                        ui.add(egui::Label::new(egui::RichText::new(details).monospace()).wrap());
                                    }
                                });
                                if finding.get("handles").and_then(Value::as_array).is_some_and(|a| !a.is_empty())
                                    && ui.add_enabled(!report_stale, egui::Button::new(crate::tl!("Show finding"))).clicked()
                                {
                                    action = Some(("gost.check.show", json!({"space":finding["space"],"handles":finding["handles"]})));
                                }
                            });
                        });
                    }
                    if let Some(checks) = result["manualChecks"].as_array() {
                        ui.separator();
                        ui.heading(crate::tl!("Required manual review"));
                        for (index, check) in checks.iter().enumerate() {
                            ui.push_id(("manual", index), |ui| {
                                ui.group(|ui| {
                                    let status = match check["status"].as_str().unwrap_or("") {
                                        "manual" => crate::tl!("Manual review"),
                                        "unverified" => crate::tl!("Not verified"),
                                        other => other,
                                    };
                                    ui.label(format!("{} · {}", status, check["code"].as_str().unwrap_or("")));
                                    ui.label(crate::i18n::t(check["message"].as_str().unwrap_or("")));
                                });
                            });
                        }
                    }
                    if let Some(message) = result["message"].as_str() {
                        ui.label(crate::i18n::t(message));
                    }
                }
                if let Ok(t) = serde_json::to_string_pretty(result) {
                    ui.add(egui::Label::new(egui::RichText::new(t).monospace()).wrap());
                }
            }
            ui.separator();
            if ui.button(crate::tl!("Close")).clicked() {
                close = true;
            }
        });
    });
    if let Some((cmd, params)) = action {
        match app.run(cmd, params) {
            Ok(v) => {
                if cmd == "gost.check.export" {
                    st.result = Some(v["report"].clone());
                } else if cmd != "gost.check.show" {
                    st.result = Some(v);
                }
                // Navigation changes selection/view revision, not the inspected geometry.
                st.revision = app.session.state().map_or(0, |s| s.revision);
                st.error = None;
                // Keep the sheet report visible: it includes limitations and font warnings.
            }
            Err(e) => st.error = Some(e),
        }
    }
    set_temp(ctx, &key, st);
    set_temp(ctx, "gost_report_path", report_path);
    if close {
        *open = false;
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn independent_frames_do_not_hide_first_automatic_sheet_fields() {
        let mut app = CadApp::new(cadcraft_engine::Session::new(), crate::Services::default());
        app.run("gost.sheet", json!({"layout":"Независимый","automatic":false,"form":"2a"})).unwrap();
        let mut st = initial(&mut app);
        assert_eq!(st.automatic_continuation, Some(false));
        st.layout = "Первый".into();
        for (tag, value) in &mut st.fields {
            if matches!(*tag, "TITLE" | "MATERIAL" | "ORG") {
                *value = format!("Значение {tag}");
            }
        }
        let request = sheet_params(&st, st.automatic_continuation.unwrap());
        app.run("gost.sheet", request).unwrap();
        let report = app.run("gost.document", json!({})).unwrap();
        let first = report["sheets"].as_array().unwrap().iter().find(|s| s["layout"] == "Первый").unwrap();
        assert_eq!(first["form"], "1");
        for tag in ["TITLE", "MATERIAL", "ORG"] {
            assert_eq!(first["fields"][tag], format!("Значение {tag}"));
        }
        assert_eq!(initial(&mut app).automatic_continuation, Some(true));
    }

    #[test]
    fn text_first_sheet_creation_exposes_editable_text_document_fields() {
        let mut app = CadApp::new(cadcraft_engine::Session::new(), crate::Services::default());
        let mut st = initial(&mut app);
        st.layout = "Записка".into();
        st.automatic = false;
        st.form = "2".into();
        for (tag, value) in &mut st.fields {
            *value = match *tag {
                "TITLE" => "Пояснительная записка",
                "DESIGNATION" => "АБВГ.001 ПЗ",
                "SHEETS" => "3",
                "MATERIAL" | "MASS" | "SCALE" => "не для формы 2",
                _ => "",
            }
            .into();
        }
        let result = app.run("gost.sheet", sheet_params(&st, false)).unwrap();
        assert_eq!(result["form"], "2");
        let report = app.run("gost.document", json!({})).unwrap();
        let sheet = report["sheets"].as_array().unwrap().iter().find(|s| s["layout"] == "Записка").unwrap();
        assert_eq!(sheet["form"], "2");
        assert_eq!(sheet["automatic"], false);
        assert_eq!(sheet["fields"]["TITLE"], "Пояснительная записка");
        assert_eq!(sheet["fields"]["SHEETS"], "3");
        for tag in ["MATERIAL", "MASS", "SCALE", "DESIGNATION_TOP"] {
            assert!(sheet["fields"].get(tag).is_none());
        }
        assert_eq!(initial(&mut app).automatic_continuation, Some(false));
    }
}
