//! Manual local-treatment callouts only: GOST 2.310-2022 §5.1, table 3 item 4,
//! https://meganorm.ru/Data/791/79159.pdf . Area boundaries and their dimensions
//! remain user-drawn; no surface detection or material-property inference.
use crate::cmd::{CommandSpec, bad, targets};
use crate::{Accept, Input, Interactive, Prompt, Result, Session, Step};
use cadcraft_doc::{Block, Common, Drawing, Entity, EntityKind, HAlign, Handle, Insert, Line, Solid, Text, VAlign};
use cadcraft_geom::{Vec2, Vec3};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::sync::Arc as Shared;

const CMD: &str = "gost.treatment";
const META: &str = "treatment";
const SOURCE: &str = "https://meganorm.ru/Data/791/79159.pdf";
const LIMITATION: &str = "Manual local-treatment indication: explicit user text on a leader shelf only. Treatment areas, boundaries and defining dimensions must be drawn and checked manually. No surface detection, inferred treatment properties, manufacturing verification or full GOST conformity.";

pub(super) fn specs() -> Vec<CommandSpec> {
    vec![CommandSpec::new(CMD, "GOST Local Treatment", run)
        .menu(&["Format", "GOST", "GOST Local Treatment"])
        .params("{action:create,at:[x,y]:shelf junction,rotation?:degrees,scale?:model units/paper mm (1),parameters:{text:explicit single-line user text (1..512 UTF-8 bytes),leader:[dx,dy]:arrow-tip offset in paper mm, length 0.001..10000}} | {action:edit,handle?:hex (else one selected INSERT),patch:{text?,leader?}} | {action:inspect,handle?:hex}; edit preserves INSERT handle and transform; area boundaries and dimensions remain manual; GOST 2.310-2022 §5.1 table 3 item 4")
        .interactive(|_| Ok(Box::new(JsonM)))]
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
struct Parameters {
    text: String,
    leader: [f64; 2],
}
impl Parameters {
    fn validate(&self) -> Result<()> {
        if self.text.trim().is_empty() || self.text.len() > 512 || self.text.chars().any(char::is_control) {
            return Err(bad(CMD, "text must be nonempty single-line text of at most 512 UTF-8 bytes"));
        }
        // Native DXF TEXT interprets %% escapes; require literal Unicode so the shelf
        // is measured from the same glyphs that are displayed and exported.
        if self.text.contains("%%") {
            return Err(bad(CMD, "DXF %% text escapes are not supported; use literal Unicode symbols"));
        }
        for (name, value) in [("leader.x", self.leader[0]), ("leader.y", self.leader[1])] {
            number(name, value, -10000.0, 10000.0)?;
        }
        number("leader length", self.leader[0].hypot(self.leader[1]), 0.001, 10000.0)
    }
}
fn one() -> f64 {
    1.0
}
#[derive(Deserialize)]
#[serde(tag = "action", rename_all = "lowercase", deny_unknown_fields)]
enum Request {
    Create {
        at: [f64; 2],
        #[serde(default)]
        rotation: f64,
        #[serde(default = "one")]
        scale: f64,
        parameters: Parameters,
    },
    Edit {
        handle: Option<String>,
        patch: serde_json::Map<String, Value>,
    },
    Inspect {
        handle: Option<String>,
    },
}
fn number(name: &str, value: f64, min: f64, max: f64) -> Result<()> {
    if !value.is_finite() || value < min || value > max {
        return Err(bad(CMD, format!("{name} must be finite and in [{min},{max}]")));
    }
    Ok(())
}
fn bounded(value: &Value, depth: usize) -> Result<()> {
    if depth > 3 {
        return Err(bad(CMD, "parameter nesting exceeds three levels"));
    }
    match value {
        Value::Object(fields) => {
            if fields.len() > 6 || fields.keys().any(|k| k.len() > 32) {
                return Err(bad(CMD, "too many or oversized fields"));
            }
            for v in fields.values() {
                bounded(v, depth + 1)?;
            }
        }
        Value::Array(values) => {
            if values.len() > 2 {
                return Err(bad(CMD, "arrays must have at most two coordinates"));
            }
            for v in values {
                bounded(v, depth + 1)?;
            }
        }
        Value::String(text) if text.len() > 512 => return Err(bad(CMD, "string exceeds 512 UTF-8 bytes")),
        _ => {}
    }
    Ok(())
}
fn ready(s: &Session) -> Result<()> {
    let d = s.doc()?;
    let paper_mm = s.space().layout().and_then(|n| d.layout(n)).is_some_and(|l| cadcraft_render::paper::page_unit_mm(d, &l.page) == 1.0);
    if (!paper_mm && d.header.i64("INSUNITS", 0) != 4) || d.text_style("GOST").is_none() || d.dim_style("GOST").is_none() {
        return Err(bad(CMD, "apply gost.setup to a millimetre drawing first"));
    }
    for name in ["GOST-THIN", "GOST-TEXT", "GOST-DIM"] {
        if d.layer(name).is_none_or(|l| l.locked || !l.visible() || !l.plot) {
            return Err(bad(CMD, format!("{name} must exist and be unlocked, visible and printable")));
        }
    }
    Ok(())
}

struct Geometry([(Common, EntityKind); 4]);
impl Geometry {
    fn build(s: &Session, p: &Parameters) -> Result<Self> {
        let d = s.doc()?;
        let style = d.text_style("GOST").ok_or_else(|| bad(CMD, "GOST text style missing"))?;
        let height = d.dim_style("GOST").ok_or_else(|| bad(CMD, "GOST dimension style missing"))?.text_height;
        number("GOST text height", height, 0.5, 100.0)?;
        number("GOST text width factor", style.width_factor, 0.01, 100.0)?;
        let font = cadcraft_render::style_font(style);
        let width = cadcraft_fonts::text_width(&font, &p.text, height, style.width_factor);
        number("text width", width, 0.0, 1e6)?;
        let tip = Vec2::new(p.leader[0], p.leader[1]);
        let length = tip.len();
        let u = -tip / length;
        let n = Vec2::new(-u.y, u.x);
        let size = (height * 0.7).min(length * 0.4);
        let a = tip + u * size + n * (size * 0.18);
        let b = tip + u * size - n * (size * 0.18);
        let thin = || Common { layer: "GOST-THIN".into(), ..Common::default() };
        Ok(Self([
            (thin(), EntityKind::Line(Line { a: Vec3::ZERO, b: tip.to3(0.0) })),
            (thin(), EntityKind::Solid(Solid { corners: [tip.to3(0.0), a.to3(0.0), b.to3(0.0), b.to3(0.0)] })),
            (thin(), EntityKind::Line(Line { a: Vec3::ZERO, b: Vec3::new(width + height * 0.8, 0.0, 0.0) })),
            (
                Common { layer: "GOST-TEXT".into(), ..Common::default() },
                EntityKind::Text(Text {
                    insert: Vec3::new(height * 0.4, height * 0.35, 0.0),
                    align_pt: None,
                    height,
                    value: p.text.clone(),
                    rotation: 0.0,
                    width_factor: style.width_factor,
                    oblique: 0.0,
                    style: "GOST".into(),
                    halign: HAlign::Left,
                    valign: VAlign::Baseline,
                }),
            ),
        ]))
    }
    fn block(self, d: &mut Drawing, name: &str) -> Block {
        let mut block = Block::new(name);
        block.anonymous = true;
        block.units = 4;
        block.description = "Manual local-treatment leader shelf; user-drawn area boundaries are separate".into();
        for (common, kind) in self.0 {
            block.entities.push(Entity { handle: d.new_handle(), common, kind });
        }
        block
    }
}
fn block_name(d: &Drawing) -> Result<String> {
    (0..=d.blocks.len()).map(|i| format!("GOST-TREATMENT-{i:X}")).find(|n| d.block(n).is_none()).ok_or_else(|| bad(CMD, "no block name available"))
}
fn selected(s: &Session, handle: Option<String>) -> Result<Handle> {
    let p = handle.map_or_else(|| json!({}), |h| json!({"handle":h}));
    let handles = targets(s, &p)?;
    if let [h] = handles.as_slice() { Ok(*h) } else { Err(bad(CMD, "provide one treatment handle or select one INSERT")) }
}
fn load(s: &Session, h: Handle) -> Result<(&Common, &Insert, Parameters)> {
    let e = s.doc()?.entity(h).ok_or_else(|| bad(CMD, "no such entity"))?;
    let EntityKind::Insert(insert) = &e.kind else {
        return Err(bad(CMD, "treatment must be a native INSERT"));
    };
    let parameters = super::data::load::<Parameters>(&e.common, META)?.ok_or_else(|| bad(CMD, "no supported treatment metadata"))?;
    parameters.validate()?;
    if s.doc()?.block(&insert.block).is_none() {
        return Err(bad(CMD, "treatment block missing"));
    }
    Ok((&e.common, insert, parameters))
}
fn shared(d: &Drawing, h: Handle, name: &str) -> bool {
    d.model
        .iter()
        .chain(d.layouts.iter().flat_map(|l| l.entities.iter()))
        .any(|e| e.handle != h && matches!(&e.kind, EntityKind::Insert(i) if i.block.eq_ignore_ascii_case(name)))
        || d.blocks.values().flat_map(|b| b.entities.iter()).any(|e| matches!(&e.kind, EntityKind::Insert(i) if i.block.eq_ignore_ascii_case(name)))
}
fn report(s: &Session, h: Handle) -> Result<Value> {
    let (_, insert, parameters) = load(s, h)?;
    let count = s.doc()?.block(&insert.block).ok_or_else(|| bad(CMD, "treatment block missing"))?.entities.len();
    Ok(json!({"handle":h.hex(),"block":insert.block,"kind":"treatment","parameters":parameters,
        "transform":{"at":[insert.insert.x,insert.insert.y,insert.insert.z],"rotation":insert.rotation.to_degrees(),"scale":[insert.scale.x,insert.scale.y,insert.scale.z]},
        "geometryCount":count,"space":s.doc()?.space_of(h),"representation":"manual-native-2d-treatment",
        "limitations":[LIMITATION],"sources":[SOURCE]}))
}
fn run(s: &mut Session, value: &Value) -> Result<Value> {
    bounded(value, 0)?;
    let request = Request::deserialize(value).map_err(|e| bad(CMD, e.to_string()))?;
    match request {
        Request::Inspect { handle } => report(s, selected(s, handle)?),
        Request::Create { at, rotation, scale, parameters } => {
            ready(s)?;
            parameters.validate()?;
            number("at.x", at[0], -1e9, 1e9)?;
            number("at.y", at[1], -1e9, 1e9)?;
            number("rotation", rotation, -36000.0, 36000.0)?;
            number("scale", scale, 1e-6, 1e6)?;
            let space = s.space();
            if s.doc()?.space(&space).is_none() {
                return Err(bad(CMD, "current drawing space missing"));
            }
            let name = block_name(s.doc()?)?;
            let mut common = Common { layer: "GOST-DIM".into(), ..Common::default() };
            super::data::save(&mut common, META, &parameters)?;
            let geometry = Geometry::build(s, &parameters)?;
            let d = s.doc_mut()?;
            let block = geometry.block(d, &name);
            let h = d.add(
                &space,
                common,
                EntityKind::Insert(Insert {
                    block: name.clone(),
                    insert: Vec2::new(at[0], at[1]).to3(0.0),
                    rotation: rotation.to_radians(),
                    scale: Vec3::new(scale, scale, scale),
                    ..Insert::default()
                }),
            )?;
            d.blocks.insert(name, Shared::new(block));
            report(s, h)
        }
        Request::Edit { handle, patch } => {
            ready(s)?;
            let h = selected(s, handle)?;
            let (common, insert, old) = load(s, h)?;
            let (mut common, mut insert) = (common.clone(), insert.clone());
            if s.doc()?.layer(&common.layer).is_some_and(|l| l.locked) {
                return Err(bad(CMD, "treatment layer locked"));
            }
            if patch.is_empty() {
                return Err(bad(CMD, "patch must contain text or leader"));
            }
            let mut p = serde_json::to_value(&old).map_err(|e| bad(CMD, e.to_string()))?;
            p.as_object_mut().ok_or_else(|| bad(CMD, "invalid treatment metadata"))?.extend(patch);
            let parameters: Parameters = serde_json::from_value(p).map_err(|e| bad(CMD, e.to_string()))?;
            parameters.validate()?;
            let geometry = Geometry::build(s, &parameters)?;
            super::data::save(&mut common, META, &parameters)?;
            let name = if insert.block.starts_with("GOST-TREATMENT-") && !shared(s.doc()?, h, &insert.block) {
                insert.block.clone()
            } else {
                block_name(s.doc()?)?
            };
            insert.block = name.clone();
            let d = s.doc_mut()?;
            let block = geometry.block(d, &name);
            d.modify_entity(h, |e| {
                e.common = common;
                e.kind = EntityKind::Insert(insert);
            })?;
            d.blocks.insert(name, Shared::new(block));
            report(s, h)
        }
    }
}
struct JsonM;
impl Interactive for JsonM {
    fn name(&self) -> &'static str {
        "GOST.TREATMENT"
    }
    fn prompt(&self, _: &Session) -> Prompt {
        Prompt::new("Enter treatment JSON: {action:create|edit|inspect,...}", Accept::TEXT)
    }
    fn input(&mut self, s: &mut Session, input: Input) -> Result<Step> {
        if let Input::Text(text) = input {
            if text.len() > 4096 {
                return Err(bad(CMD, "treatment request exceeds 4096 bytes"));
            }
            let p = serde_json::from_str(&text).map_err(|e| bad(CMD, e.to_string()))?;
            let result = run(s, &p)?;
            s.echo(result.to_string());
            return Ok(Step::Done);
        }
        Ok(Step::Continue)
    }
}
#[cfg(test)]
#[path = "treatment_tests.rs"]
mod tests;
