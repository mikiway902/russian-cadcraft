//! ГОСТ 2.301-68 tables 1–2. Rounded tabulated dimensions are authoritative,
//! not short-side multiplication (for example A1x3 is 841×1783, not 1782).
use crate::{
    Result, Session,
    cmd::{CommandSpec, bad},
};
use serde_json::{Value, json};

// Compile the existing evidence catalog, rather than maintaining a second table.
include!(concat!(env!("OUT_DIR"), "/gost_formats.rs"));

pub(super) fn named(name: &str) -> Option<&'static (&'static str, f64, f64)> {
    if name.len() > 32 {
        return None;
    }
    let normalized = || {
        name.chars().filter(|c| *c != ' ').map(|c| match c {
            'А' | 'а' => 'a',
            '×' | 'Х' | 'х' => 'x',
            _ => c.to_ascii_lowercase(),
        })
    };
    FORMATS.iter().find(|(code, _, _)| code.chars().map(|c| c.to_ascii_lowercase()).eq(normalized()))
}

pub(super) fn dimensions(width: f64, height: f64) -> Option<&'static (&'static str, f64, f64)> {
    FORMATS.iter().find(|(_, w, h)| (width - w).abs() < 1e-6 && (height - h).abs() < 1e-6)
}

pub(super) fn specs() -> Vec<CommandSpec> {
    vec![
        CommandSpec::new("gost.sheet.formats", "GOST Sheet Formats", list)
            .params("{} → {standard,formats:[{format,width,height,landscape_allowed}]}; tabulated paper millimetres before orientation")
            .noundo(),
    ]
}
fn list(_: &mut Session, p: &Value) -> Result<Value> {
    if !p.as_object().is_some_and(|p| p.is_empty()) {
        return Err(bad("gost.sheet.formats", "parameters must be an empty object"));
    }
    Ok(json!({"standard":"ГОСТ 2.301-68, tables 1–2","formats":FORMATS.iter().map(|(code,w,h)|json!({
        "format":code,"width":w,"height":h,"landscape_allowed":*code!="A4"
    })).collect::<Vec<_>>()}))
}
