//! User-dimensioned paired native 2D views, not a fastener catalogue or manufacturing model.
//! Drafting evidence: GOST 2.315-68 §§1–3 (simplified fasteners),
//! https://dnaop.com/html/41972/doc-%D0%93%D0%9E%D0%A1%D0%A2_2.315-68_
//! and GOST 2.420-69 §§1–2 (generic crossed bearing axial sections),
//! https://meganorm.ru/Data/375/37573.pdf . No catalogue dimensions are inferred.
use crate::cmd::{CommandSpec, bad, targets};
use crate::{Accept, Input, Interactive, Prompt, Result, Session, Step};
use cadcraft_doc::{Arc, Block, Circle, Common, Drawing, Entity, EntityKind, Handle, Insert, Line};
use cadcraft_geom::{Vec2, Vec3};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::sync::Arc as Shared;

const CMD: &str = "gost.fastener";
const META: &str = "fastener";
const LIMITATION: &str = "Simplified paired 2D drafting views from user-supplied millimetre dimensions; not manufacturing geometry, a catalogue selection, thread-fit verification or full GOST conformity. Bearing crosses indicate a generic bearing, not its type or internal construction. View spacing is layout only. INSERT scale scales the entire drawing, not the recorded physical dimensions.";

pub(super) fn specs() -> Vec<CommandSpec> {
    vec![CommandSpec::new(CMD, "GOST Fastener", run)
        .menu(&["Format", "GOST", "GOST Fastener"])
        .params("{action:create,at:[x,y],rotation?:degrees,scale?:positive uniform drawing scale (1),parameters:{kind:bolt,diameter,length,headWidth,headHeight,threadLength,rootDiameter}|{kind:nut,acrossFlats,thickness,boreDiameter,threadDiameter}|{kind:washer,outerDiameter,innerDiameter,thickness}|{kind:bearing,outerDiameter,innerDiameter,width}} | {action:edit,handle?:hex (else one selected INSERT),patch:{dimension:value,...}} | {action:inspect,handle?:hex}; all dimensions mm, 0.001..1e6; paired axial/end views; edit preserves INSERT handle and transform, copy-on-write block; inspect read-only")
        .interactive(|_| Ok(Box::new(JsonM)))]
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(tag = "kind", rename_all = "lowercase", deny_unknown_fields)]
enum Fastener {
    #[serde(rename_all = "camelCase")]
    Bolt { diameter: f64, length: f64, head_width: f64, head_height: f64, thread_length: f64, root_diameter: f64 },
    #[serde(rename_all = "camelCase")]
    Nut { across_flats: f64, thickness: f64, bore_diameter: f64, thread_diameter: f64 },
    #[serde(rename_all = "camelCase")]
    Washer { outer_diameter: f64, inner_diameter: f64, thickness: f64 },
    #[serde(rename_all = "camelCase")]
    Bearing { outer_diameter: f64, inner_diameter: f64, width: f64 },
}
impl Fastener {
    fn validate(&self) -> Result<()> {
        let dimensions: &[(&str, f64)] = match self {
            Self::Bolt { diameter, length, head_width, head_height, thread_length, root_diameter } => &[
                ("diameter", *diameter),
                ("length", *length),
                ("headWidth", *head_width),
                ("headHeight", *head_height),
                ("threadLength", *thread_length),
                ("rootDiameter", *root_diameter),
            ],
            Self::Nut { across_flats, thickness, bore_diameter, thread_diameter } => {
                &[("acrossFlats", *across_flats), ("thickness", *thickness), ("boreDiameter", *bore_diameter), ("threadDiameter", *thread_diameter)]
            }
            Self::Washer { outer_diameter, inner_diameter, thickness } => {
                &[("outerDiameter", *outer_diameter), ("innerDiameter", *inner_diameter), ("thickness", *thickness)]
            }
            Self::Bearing { outer_diameter, inner_diameter, width } => {
                &[("outerDiameter", *outer_diameter), ("innerDiameter", *inner_diameter), ("width", *width)]
            }
        };
        for &(name, value) in dimensions {
            number(name, value, 0.001, 1e6)?;
        }
        let valid = match self {
            Self::Bolt { diameter, length, head_width, thread_length, root_diameter, .. } => {
                head_width > diameter && root_diameter < diameter && thread_length <= length
            }
            Self::Nut { across_flats, bore_diameter, thread_diameter, .. } => bore_diameter < thread_diameter && thread_diameter < across_flats,
            Self::Washer { outer_diameter, inner_diameter, .. } | Self::Bearing { outer_diameter, inner_diameter, .. } => {
                inner_diameter < outer_diameter
            }
        };
        if !valid {
            return Err(bad(
                CMD,
                "require bolt headWidth > diameter > rootDiameter and threadLength <= length; nut acrossFlats > threadDiameter > boreDiameter; washer/bearing outerDiameter > innerDiameter",
            ));
        }
        Ok(())
    }
    fn kind(&self) -> &'static str {
        match self {
            Self::Bolt { .. } => "bolt",
            Self::Nut { .. } => "nut",
            Self::Washer { .. } => "washer",
            Self::Bearing { .. } => "bearing",
        }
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
        parameters: Fastener,
    },
    Edit {
        handle: Option<String>,
        patch: serde_json::Map<String, Value>,
    },
    Inspect {
        handle: Option<String>,
    },
}
fn number(name: &str, v: f64, min: f64, max: f64) -> Result<()> {
    if !v.is_finite() || v < min || v > max {
        return Err(bad(CMD, format!("{name} must be finite and in [{min},{max}]")));
    }
    Ok(())
}
fn bounded(v: &Value, depth: usize) -> Result<()> {
    if depth > 3 {
        return Err(bad(CMD, "parameter nesting exceeds three levels"));
    }
    match v {
        Value::Object(m) => {
            if m.len() > 10 || m.keys().any(|k| k.len() > 32) {
                return Err(bad(CMD, "too many or oversized fields"));
            }
            for v in m.values() {
                bounded(v, depth + 1)?;
            }
        }
        Value::Array(a) => {
            if a.len() > 2 {
                return Err(bad(CMD, "arrays must have at most two coordinates"));
            }
            for v in a {
                bounded(v, depth + 1)?;
            }
        }
        Value::String(s) if s.len() > 64 => return Err(bad(CMD, "string exceeds 64 bytes")),
        _ => {}
    }
    Ok(())
}
fn ready(s: &Session) -> Result<()> {
    let d = s.doc()?;
    let paper_mm = s.space().layout().and_then(|n| d.layout(n)).is_some_and(|l| cadcraft_render::paper::page_unit_mm(d, &l.page) == 1.0);
    if !paper_mm && d.header.i64("INSUNITS", 0) != 4 {
        return Err(bad(CMD, "millimetre drawing required; apply gost.setup first"));
    }
    for name in ["GOST-OUTLINE", "GOST-THIN", "GOST-DIM"] {
        if d.layer(name).is_none_or(|l| l.locked || !l.visible() || !l.plot) {
            return Err(bad(CMD, format!("{name} must exist and be unlocked, visible and printable")));
        }
    }
    Ok(())
}

#[derive(Default)]
struct Geometry(Vec<(Common, EntityKind)>);
impl Geometry {
    fn push(&mut self, thick: bool, kind: EntityKind) {
        self.0.push((Common { layer: if thick { "GOST-OUTLINE" } else { "GOST-THIN" }.into(), ..Common::default() }, kind));
    }
    fn line(&mut self, a: [f64; 2], b: [f64; 2], thick: bool) {
        self.push(thick, EntityKind::Line(Line { a: Vec3::new(a[0], a[1], 0.0), b: Vec3::new(b[0], b[1], 0.0) }));
    }
    fn rect(&mut self, x0: f64, y0: f64, x1: f64, y1: f64) {
        self.line([x0, y0], [x1, y0], true);
        self.line([x1, y0], [x1, y1], true);
        self.line([x1, y1], [x0, y1], true);
        self.line([x0, y1], [x0, y0], true);
    }
    fn circle(&mut self, x: f64, radius: f64) {
        self.push(true, EntityKind::Circle(Circle { center: Vec3::new(x, 0.0, 0.0), radius }));
    }
    fn thread_arc(&mut self, x: f64, radius: f64) {
        self.push(false, EntityKind::Arc(Arc { center: Vec3::new(x, 0.0, 0.0), radius, start: 0.0, end: std::f64::consts::PI * 1.5 }));
    }
    fn hexagon(&mut self, x: f64, flats: f64) {
        // Exact regular hexagon geometry from the supplied across-flats size, not a catalogue ratio.
        let radius = flats / 3.0_f64.sqrt();
        for i in 0..6 {
            let a = i as f64 * std::f64::consts::PI / 3.0;
            let b = (i + 1) as f64 * std::f64::consts::PI / 3.0;
            self.line([x + radius * a.cos(), radius * a.sin()], [x + radius * b.cos(), radius * b.sin()], true);
        }
    }
    fn annular_side(&mut self, length: f64, outer: f64, inner: f64, cross: bool) {
        for sign in [-1.0, 1.0] {
            let a = sign * inner / 2.0;
            let b = sign * outer / 2.0;
            self.rect(0.0, a, length, b);
            if cross {
                self.line([0.0, a], [length, b], false);
                self.line([0.0, b], [length, a], false);
            }
        }
    }
    fn build(p: &Fastener) -> Self {
        let mut g = Self::default();
        match *p {
            Fastener::Bolt { diameter: d, length: l, head_width: w, head_height: h, thread_length: t, root_diameter: r } => {
                g.rect(-h, -w / 2.0, 0.0, w / 2.0);
                g.rect(0.0, -d / 2.0, l, d / 2.0);
                for sign in [-1.0, 1.0] {
                    g.line([l - t, sign * r / 2.0], [l, sign * r / 2.0], false);
                }
                g.line([l - t, -d / 2.0], [l - t, d / 2.0], true);
                let end = l + w * 1.5;
                g.hexagon(end, w);
                g.circle(end, d / 2.0);
                g.thread_arc(end, r / 2.0);
            }
            Fastener::Nut { across_flats: w, thickness: t, bore_diameter: b, thread_diameter: d } => {
                g.annular_side(t, w, b, false);
                for sign in [-1.0, 1.0] {
                    g.line([0.0, sign * d / 2.0], [t, sign * d / 2.0], false);
                }
                let end = t + w * 1.5;
                g.hexagon(end, w);
                g.circle(end, b / 2.0);
                g.thread_arc(end, d / 2.0);
            }
            Fastener::Washer { outer_diameter: o, inner_diameter: i, thickness: t } => {
                g.annular_side(t, o, i, false);
                let end = t + o * 1.5;
                g.circle(end, o / 2.0);
                g.circle(end, i / 2.0);
            }
            Fastener::Bearing { outer_diameter: o, inner_diameter: i, width: w } => {
                // GOST 2.420-69 §2: contour with a cross, without inventing balls/race dimensions.
                g.annular_side(w, o, i, true);
                let end = w + o * 1.5;
                g.circle(end, o / 2.0);
                g.circle(end, i / 2.0);
            }
        }
        g
    }
    fn block(self, d: &mut Drawing, name: &str, kind: &str) -> Block {
        let mut b = Block::new(name);
        b.anonymous = true;
        b.units = 4;
        b.description = format!("User-dimensioned simplified 2D {kind}; paired axial/end views");
        for (common, kind) in self.0 {
            b.entities.push(Entity { handle: d.new_handle(), common, kind });
        }
        b
    }
}
fn block_name(d: &Drawing) -> Result<String> {
    (0..=d.blocks.len()).map(|i| format!("GOST-FASTENER-{i:X}")).find(|n| d.block(n).is_none()).ok_or_else(|| bad(CMD, "no block name available"))
}
fn selected(s: &Session, h: Option<String>) -> Result<Handle> {
    let p = h.map_or_else(|| json!({}), |h| json!({"handle":h}));
    let hs = targets(s, &p)?;
    if let [h] = hs.as_slice() { Ok(*h) } else { Err(bad(CMD, "provide one fastener handle or select one INSERT")) }
}
fn load(s: &Session, h: Handle) -> Result<(&Common, &Insert, Fastener)> {
    let e = s.doc()?.entity(h).ok_or_else(|| bad(CMD, "no such entity"))?;
    let EntityKind::Insert(i) = &e.kind else {
        return Err(bad(CMD, "fastener must be a native INSERT"));
    };
    let p = super::data::load::<Fastener>(&e.common, META)?.ok_or_else(|| bad(CMD, "no supported fastener metadata"))?;
    p.validate()?;
    if s.doc()?.block(&i.block).is_none() {
        return Err(bad(CMD, "fastener block missing"));
    }
    Ok((&e.common, i, p))
}
fn shared(d: &Drawing, h: Handle, name: &str) -> bool {
    d.model
        .iter()
        .chain(d.layouts.iter().flat_map(|l| l.entities.iter()))
        .any(|e| e.handle != h && matches!(&e.kind, EntityKind::Insert(i) if i.block.eq_ignore_ascii_case(name)))
        || d.blocks.values().flat_map(|b| b.entities.iter()).any(|e| matches!(&e.kind, EntityKind::Insert(i) if i.block.eq_ignore_ascii_case(name)))
}
fn report(s: &Session, h: Handle) -> Result<Value> {
    let (_, i, p) = load(s, h)?;
    let count = s.doc()?.block(&i.block).ok_or_else(|| bad(CMD, "fastener block missing"))?.entities.len();
    Ok(
        json!({"handle":h.hex(),"block":i.block,"kind":p.kind(),"parameters":p,"transform":{"at":[i.insert.x,i.insert.y,i.insert.z],"rotation":i.rotation.to_degrees(),"scale":[i.scale.x,i.scale.y,i.scale.z]},"geometryCount":count,"space":s.doc()?.space_of(h),"representation":"simplified-native-2d-paired-views","limitations":[LIMITATION],"sources":["https://dnaop.com/html/41972/doc-%D0%93%D0%9E%D0%A1%D0%A2_2.315-68_","https://meganorm.ru/Data/375/37573.pdf"]}),
    )
}
fn run(s: &mut Session, value: &Value) -> Result<Value> {
    bounded(value, 0)?;
    let req = Request::deserialize(value).map_err(|e| bad(CMD, e.to_string()))?;
    match req {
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
                return Err(bad(CMD, "current space missing"));
            }
            let name = block_name(s.doc()?)?;
            let mut common = Common { layer: "GOST-DIM".into(), ..Common::default() };
            super::data::save(&mut common, META, &parameters)?;
            let geometry = Geometry::build(&parameters);
            let d = s.doc_mut()?;
            let b = geometry.block(d, &name, parameters.kind());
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
            d.blocks.insert(name, Shared::new(b));
            report(s, h)
        }
        Request::Edit { handle, patch } => {
            ready(s)?;
            let h = selected(s, handle)?;
            let (common, insert, old) = load(s, h)?;
            let (mut common, mut insert) = (common.clone(), insert.clone());
            if s.doc()?.layer(&common.layer).is_some_and(|l| l.locked) {
                return Err(bad(CMD, "fastener layer locked"));
            }
            if patch.is_empty() || patch.contains_key("kind") {
                return Err(bad(CMD, "patch must contain dimensions only; kind cannot change"));
            }
            let mut p = serde_json::to_value(&old).map_err(|e| bad(CMD, e.to_string()))?;
            let fields = p.as_object_mut().ok_or_else(|| bad(CMD, "invalid metadata"))?;
            fields.extend(patch);
            let p: Fastener = serde_json::from_value(p).map_err(|e| bad(CMD, e.to_string()))?;
            p.validate()?;
            let g = Geometry::build(&p);
            super::data::save(&mut common, META, &p)?;
            let name = if insert.block.starts_with("GOST-FASTENER-") && !shared(s.doc()?, h, &insert.block) {
                insert.block.clone()
            } else {
                block_name(s.doc()?)?
            };
            insert.block = name.clone();
            let d = s.doc_mut()?;
            let b = g.block(d, &name, p.kind());
            d.modify_entity(h, |e| {
                e.common = common;
                e.kind = EntityKind::Insert(insert);
            })?;
            d.blocks.insert(name, Shared::new(b));
            report(s, h)
        }
    }
}
struct JsonM;
impl Interactive for JsonM {
    fn name(&self) -> &'static str {
        "GOST.FASTENER"
    }
    fn prompt(&self, _: &Session) -> Prompt {
        Prompt::new("Enter fastener JSON: {action:create|edit|inspect,...}", Accept::TEXT)
    }
    fn input(&mut self, s: &mut Session, input: Input) -> Result<Step> {
        if let Input::Text(text) = input {
            if text.len() > 4096 {
                return Err(bad(CMD, "fastener request exceeds 4096 bytes"));
            }
            let p = serde_json::from_str(&text).map_err(|e| bad(CMD, e.to_string()))?;
            let r = run(s, &p)?;
            s.echo(r.to_string());
            return Ok(Step::Done);
        }
        Ok(Step::Continue)
    }
}
#[cfg(test)]
#[path = "fasteners_tests.rs"]
mod tests;
