//! Occurrence-local block stroke properties. No geometry expansion or tessellation.
//! Resolution follows render/props.rs and render/blocks.rs; plot styles, viewport
//! overrides and clipping remain manual checks, not certified printed appearance.
use super::{Drafting, LAYERS, MAX_FINDINGS};
use cadcraft_doc::{Drawing, Entity, EntityKind, Handle, Lineweight};
use serde_json::{Value, json};

const MAX_VISITS: usize = 20_000;

pub(super) fn check_override(d: &Drawing, entity: &Entity, policy: &Drafting, findings: &mut Vec<Value>) {
    check_treatment_endpoint(d, entity, findings);
    let common = &entity.common;
    let Some(&(_, expected_type, thick)) = LAYERS.iter().find(|(name, _, _)| common.layer.eq_ignore_ascii_case(name)) else { return };
    let width = thick.mm100(policy);
    if (common.linetype.eq_ignore_ascii_case("ByLayer") || common.linetype.eq_ignore_ascii_case(expected_type))
        && (common.lineweight == Lineweight::ByLayer || common.lineweight == Lineweight::Mm100(width))
        && common.ltscale == 1.0
    {
        return;
    }
    // Definitions must be checked in their occurrence context, not in isolation.
    let space = if d.model.contains(entity.handle) {
        Some("Model")
    } else {
        d.layouts.iter().find(|layout| layout.entities.contains(entity.handle)).map(|layout| layout.name.as_str())
    };
    let Some(space) = space else { return };
    findings.push(json!({
        "severity":"warning","code":"entity.lineOverrides","location":format!("entity:{}",entity.handle.hex()),
        "message":"Entity overrides differ from its named GOST layer convention. Review effective printed width and dash lengths; this is not a semantic classification of the line.",
        "actual":{"linetype":common.linetype,"lineweight":common.lineweight,"ltscale":common.ltscale},
        "expected":{"linetype":expected_type,"lineweightMm100":width,"ltscale":1},
        "space":space,"handles":[entity.handle.hex()]
    }));
}

// Deliberately limited to direct planar LINEs on fixed paper-mm layouts.
// No assumption about viewport scale, nested transforms or semantic surface ownership.
fn check_treatment_endpoint(d: &Drawing, entity: &Entity, findings: &mut Vec<Value>) {
    let common = &entity.common;
    if findings.len() >= MAX_FINDINGS || !common.layer.eq_ignore_ascii_case("GOST-TREATMENT") {
        return;
    }
    let EntityKind::Line(line) = &entity.kind else { return };
    let Some(layout) = d.layouts.iter().find(|layout| layout.entities.contains(entity.handle)) else { return };
    let page = &layout.page;
    if !page.paper_mm || page.scale_to_fit || page.scale != 1.0 || (line.a.z - line.b.z).abs() > 1e-9 {
        return;
    }
    let name = if common.linetype.eq_ignore_ascii_case("ByLayer") {
        d.layer(&common.layer).map(|layer| layer.linetype.as_str()).unwrap_or("")
    } else {
        common.linetype.as_str()
    };
    if !name.eq_ignore_ascii_case("GOST-TREATMENT") {
        return;
    }
    let Some(pattern) = d.linetype(name) else { return };
    if pattern.pattern.len() != 4 || pattern.pattern.iter().any(|dash| dash.text.is_some() || dash.shape.is_some()) {
        return;
    }
    if pattern.pattern[0].length <= 0.0 || pattern.pattern[1].length >= 0.0 || pattern.pattern[2].length != 0.0 || pattern.pattern[3].length >= 0.0 {
        return;
    }
    let scale = common.ltscale * d.header.f64("LTSCALE", 1.0);
    let period = pattern.pattern_length() * scale;
    let length = line.a.xy().dist(line.b.xy());
    if !scale.is_finite()
        || scale <= 0.0
        || !period.is_finite()
        || period <= 1e-12
        || !length.is_finite()
        || length <= 1e-12
        || length / period > 50_000.0
    {
        return;
    }
    let mut phase = length % period;
    // Exactly one period ends after the final gap, not inside the next dash:
    // the renderer emits no positive-length run starting at the endpoint.
    if phase <= 1e-9 {
        phase = period;
    }
    let dash = pattern.pattern[0].length * scale;
    if dash > 0.0 && phase <= dash + 1e-9 {
        return;
    }
    findings.push(json!({
        "severity":"warning","code":"line.treatmentEndpoint","location":format!("entity:{}",entity.handle.hex()),
        "space":layout.name,"handles":[entity.handle.hex()],
        "message":"The treatment boundary ends outside a dash of its current pattern. Adjust the endpoint or pattern and review the final PDF; intersections and other curve types are not checked here.",
        "actual":{"lengthMm":length,"patternPeriodMm":period,"endPhaseMm":phase},
        "expected":{"endpoint":"inside a nonzero dash","scope":"direct planar LINE on fixed paper-mm layout"}
    }));
}

pub(super) fn check_plot(d: &Drawing, layout: &cadcraft_doc::Layout, findings: &mut Vec<Value>) {
    let name = layout.page.plot_style_table.trim();
    if cadcraft_doc::no_plot_style_table(name) || findings.len() >= MAX_FINDINGS {
        return;
    }
    // Borrow embedded tables; only builtin construction needs an owned table.
    let builtin;
    let table = if let Some(table) = d.plot_style_tables.iter().find(|table| table.name.eq_ignore_ascii_case(name)) {
        Some(table)
    } else {
        builtin = cadcraft_doc::PlotStyleTable::builtin(name);
        builtin.as_ref()
    };
    let (code, message, actual) = if let Some(table) = table {
        let changes_strokes = |style: &&cadcraft_doc::PlotStyle| style.lineweight.is_some() || style.linetype.is_some();
        let count = table.styles.iter().filter(changes_strokes).count();
        if count == 0 {
            return;
        }
        let styles: Vec<_> = table
            .styles
            .iter()
            .filter(changes_strokes)
            .take(16)
            .map(|style| json!({"name":style.name,"lineweightMm100":style.lineweight,"linetype":style.linetype}))
            .collect();
        (
            "sheet.plotStyleStrokeOverrides",
            "The selected plot table contains stroke overrides. Layer/entity property checks do not prove the final widths or dash types. Verify which styles apply, including viewport colour overrides, on the exported PDF.",
            json!({"table":name,"styles":styles,"overrideStyles":count,"stylesTruncated":count>16}),
        )
    } else {
        (
            "sheet.plotStyleUnavailable",
            "The selected plot table cannot be resolved. Final printed widths and dash types are not verified; load the intended table or explicitly remove the selection.",
            json!({"table":name}),
        )
    };
    findings.push(json!({"severity":"warning","code":code,"location":format!("layout:{}",layout.name),
        "message":message,"actual":actual,"expected":"verified final printed stroke properties"}));
}

#[derive(Clone, Copy)]
struct Context<'a> {
    layer: &'a str,
    weight: Lineweight,
    linetype: &'a str,
    scale: f64,
}

pub(super) fn inspect(d: &Drawing, policy: &Drafting, findings: &mut Vec<Value>) -> bool {
    let mut check = Check { d, policy, findings, remaining: MAX_VISITS, incomplete: false };
    let root = Context { layer: "0", weight: Lineweight::Default, linetype: "Continuous", scale: 1.0 };
    for (space, entities) in std::iter::once(("Model", &d.model)).chain(d.layouts.iter().map(|layout| (layout.name.as_str(), &layout.entities))) {
        for entity in entities.iter() {
            if check.remaining == 0 || check.findings.len() >= MAX_FINDINGS {
                return true;
            }
            check.visit(entity, root, space, entity.handle, 0);
        }
    }
    check.incomplete
}

struct Check<'a, 'b> {
    d: &'a Drawing,
    policy: &'a Drafting,
    findings: &'b mut Vec<Value>,
    remaining: usize,
    incomplete: bool,
}

impl<'a> Check<'a, '_> {
    fn visit(&mut self, entity: &'a Entity, parent: Context<'a>, space: &str, top: Handle, depth: usize) {
        if self.remaining == 0 || self.findings.len() >= MAX_FINDINGS {
            self.incomplete = true;
            return;
        }
        self.remaining -= 1;
        let common = &entity.common;
        let layer_name = if common.layer == "0" { parent.layer } else { common.layer.as_str() };
        let layer = self.d.layer(layer_name);
        let weight = match common.lineweight {
            Lineweight::ByLayer => layer.map_or(Lineweight::Default, |layer| layer.lineweight),
            Lineweight::ByBlock => parent.weight,
            weight => weight,
        };
        let linetype = if common.linetype.eq_ignore_ascii_case("ByLayer") {
            layer.map_or("Continuous", |layer| layer.linetype.as_str())
        } else if common.linetype.eq_ignore_ascii_case("ByBlock") {
            parent.linetype
        } else {
            common.linetype.as_str()
        };
        if let EntityKind::Insert(insert) = &entity.kind {
            if depth >= cadcraft_doc::MAX_BLOCK_DEPTH {
                self.incomplete = true;
                return;
            }
            let Some(block) = self.d.block(&insert.block) else {
                self.incomplete = true;
                return;
            };
            // Renderer normalises an invalid INSERT scale factor to 1, independently
            // of its geometric transform. Invalid own properties are reported separately.
            let scale = parent.scale * if common.ltscale.is_finite() && common.ltscale > 0.0 { common.ltscale } else { 1.0 };
            let child = Context { layer: layer_name, weight, linetype, scale };
            for member in block.entities.iter() {
                self.visit(member, child, space, top, depth + 1);
                if self.remaining == 0 || self.findings.len() >= MAX_FINDINGS {
                    self.incomplete = true;
                    break;
                }
            }
            return;
        }
        // Direct objects already have property findings. Here only ordinary curve
        // strokes in block occurrences are inspected; text/dimensions/hatches have
        // their own style-dependent rendering and must not be inferred from Common.
        if depth == 0
            || !matches!(
                entity.kind,
                EntityKind::Line(_)
                    | EntityKind::Arc(_)
                    | EntityKind::Circle(_)
                    | EntityKind::Ellipse(_)
                    | EntityKind::LwPolyline(_)
                    | EntityKind::Polyline3d(_)
                    | EntityKind::Spline(_)
                    | EntityKind::Ray(_)
                    | EntityKind::XLine(_)
            )
        {
            return;
        }
        let Some(&(_, expected_type, thick)) = LAYERS.iter().find(|(name, _, _)| name.eq_ignore_ascii_case(layer_name)) else { return };
        let expected_width = thick.mm100(self.policy);
        let width = match weight {
            Lineweight::Mm100(width) => width,
            _ => match self.d.header.i64("LWDEFAULT", 25) {
                value @ 0..=211 => value as u16,
                _ => 25,
            },
        };
        let scale = parent.scale * common.ltscale * self.d.header.f64("LTSCALE", 1.0);
        // Continuous strokes have no dash lengths to rescale.
        let dash_scale_wrong = expected_type != "Continuous" && (!scale.is_finite() || (scale - 1.0).abs() > 1e-9);
        if width == expected_width && linetype.eq_ignore_ascii_case(expected_type) && !dash_scale_wrong {
            return;
        }
        self.findings.push(json!({
            "severity":"warning", "code":"entity.blockLineProperties",
            "location":format!("entity:{}:member:{}",top.hex(),entity.handle.hex()),
            "space":space,"handles":[top.hex()],"memberHandle":entity.handle.hex(),
            "message":"Effective block curve properties differ from the named GOST layer convention. Navigation selects the containing insert. Review plot styles, viewport overrides, clipping and semantic line purpose separately.",
            "actual":{"layer":layer_name,"linetype":linetype,"lineweightMm100":width,"ltscale":scale},
            "expected":{"linetype":expected_type,"lineweightMm100":expected_width,"ltscale":1}
        }));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use cadcraft_doc::{Block, Common, Insert, Line, Space};
    use cadcraft_geom::Vec3;
    use std::sync::Arc;

    #[test]
    fn nested_occurrences_resolve_layer_zero_byblock_and_accumulated_dash_scale() {
        let mut s = crate::Session::empty();
        s.new_drawing(false);
        super::super::install(&mut s, &json!({})).unwrap();
        let d = s.doc_mut().unwrap();
        let mut leaf = Block::new("Leaf");
        let member = d.new_handle();
        leaf.entities.push(Entity {
            handle: member,
            common: Common { layer: "0".into(), lineweight: Lineweight::ByBlock, linetype: "ByBlock".into(), ..Common::default() },
            kind: EntityKind::Line(Line { a: Vec3::ZERO, b: Vec3::new(10.0, 0.0, 0.0) }),
        });
        d.blocks.insert("Leaf".into(), Arc::new(leaf));
        let mut wrapper = Block::new("Wrapper");
        wrapper.entities.push(Entity {
            handle: d.new_handle(),
            common: Common { layer: "0".into(), lineweight: Lineweight::ByBlock, linetype: "ByBlock".into(), ltscale: 0.5, ..Common::default() },
            kind: EntityKind::Insert(Insert { block: "Leaf".into(), ..Insert::default() }),
        });
        d.blocks.insert("Wrapper".into(), Arc::new(wrapper));
        let good = d
            .add(
                &Space::Model,
                Common { layer: "GOST-HIDDEN".into(), ltscale: 2.0, ..Common::default() },
                EntityKind::Insert(Insert { block: "Wrapper".into(), ..Insert::default() }),
            )
            .unwrap();
        let bad = d
            .add(
                &Space::Model,
                Common {
                    layer: "GOST-HIDDEN".into(),
                    linetype: "Continuous".into(),
                    lineweight: Lineweight::Mm100(70),
                    ltscale: 4.0,
                    ..Common::default()
                },
                EntityKind::Insert(Insert { block: "Wrapper".into(), ..Insert::default() }),
            )
            .unwrap();
        let before = d.clone();
        let report = super::super::run_check(&mut s, &json!({})).unwrap();
        let findings: Vec<_> = report["findings"].as_array().unwrap().iter().filter(|f| f["code"] == "entity.blockLineProperties").collect();
        assert_eq!(findings.len(), 1);
        let finding = findings[0];
        assert_eq!(finding["handles"], json!([bad.hex()]));
        assert_ne!(finding["handles"], json!([good.hex()]));
        assert_eq!(finding["memberHandle"], member.hex());
        assert_eq!(finding["actual"], json!({"layer":"GOST-HIDDEN","linetype":"Continuous","lineweightMm100":70,"ltscale":2.0}));
        assert_eq!(s.doc().unwrap(), &before);
        s.execute("gost.check.show", &json!({"space":finding["space"],"handles":finding["handles"]})).unwrap();
        assert_eq!(s.selection(), &[bad]);
        assert_eq!(s.doc().unwrap(), &before);
    }

    #[test]
    fn recursive_blocks_report_incomplete_instead_of_silently_passing() {
        let mut s = crate::Session::empty();
        s.new_drawing(false);
        super::super::install(&mut s, &json!({})).unwrap();
        let d = s.doc_mut().unwrap();
        let mut block = Block::new("Cycle");
        block.entities.push(Entity {
            handle: d.new_handle(),
            common: Common::default(),
            kind: EntityKind::Insert(Insert { block: "Cycle".into(), ..Insert::default() }),
        });
        d.blocks.insert("Cycle".into(), Arc::new(block));
        d.add(&Space::Model, Common::default(), EntityKind::Insert(Insert { block: "Cycle".into(), ..Insert::default() })).unwrap();
        let before = d.clone();
        let report = super::super::run_check(&mut s, &json!({})).unwrap();
        assert_eq!(report["findingsTruncated"], true);
        assert_eq!(report["automaticChecksPassed"], false);
        assert_eq!(s.doc().unwrap(), &before);
    }

    #[test]
    fn treatment_endpoints_report_gaps_and_dots_without_mutation() {
        let mut s = crate::extensions::new_session();
        s.execute("layout.set", &json!({"name":"GOST1"})).unwrap();
        let result = s.execute("line", &json!({"points":[[20,100],[80,100]]})).unwrap();
        let h = Handle::parse_hex(result["handles"][0].as_str().unwrap()).unwrap();
        for (length, scale, expected) in [(60.0, 1.0, true), (53.0, 1.0, false), (56.5, 1.0, true), (5.0, 1.0, false), (26.5, 0.5, false)] {
            s.doc_mut()
                .unwrap()
                .modify_entity(h, |e| {
                    e.common.layer = "GOST-TREATMENT".into();
                    e.common.ltscale = scale;
                    let EntityKind::Line(line) = &mut e.kind else { panic!("line required") };
                    line.b.x = line.a.x + length;
                })
                .unwrap();
            let before = s.doc().unwrap().clone();
            let report = super::super::run_check(&mut s, &json!({})).unwrap();
            let found = report["findings"].as_array().unwrap().iter().find(|f| f["code"] == "line.treatmentEndpoint");
            assert_eq!(found.is_some(), expected, "length={length}, scale={scale}");
            if let Some(finding) = found {
                assert_eq!(finding["handles"], json!([h.hex()]));
                assert_eq!(finding["space"], "GOST1");
            }
            assert_eq!(s.doc().unwrap(), &before);
        }
    }
}

#[cfg(test)]
mod plot_tests {
    use super::*;

    #[test]
    fn plot_stroke_overrides_and_missing_tables_cannot_silently_pass() {
        let mut s = crate::extensions::new_session();
        super::super::install(&mut s, &json!({})).unwrap();
        let mut table = cadcraft_doc::PlotStyleTable::builtin("monochrome.ctb").unwrap();
        table.name = "Workshop.ctb".into();
        table.styles[6].lineweight = Some(13);
        table.styles[6].linetype = Some("Continuous".into());
        s.doc_mut().unwrap().plot_style_tables.push(table);
        for (name, expected) in [
            ("Workshop.ctb", Some("sheet.plotStyleStrokeOverrides")),
            ("Missing.ctb", Some("sheet.plotStyleUnavailable")),
            ("monochrome.ctb", None),
            ("None", None),
        ] {
            s.doc_mut().unwrap().layouts.iter_mut().find(|layout| layout.name == "GOST1").unwrap().page.plot_style_table = name.into();
            let before = s.doc().unwrap().clone();
            let report = super::super::run_check(&mut s, &json!({})).unwrap();
            let findings: Vec<_> = report["findings"]
                .as_array()
                .unwrap()
                .iter()
                .filter(|finding| finding["code"].as_str().unwrap().starts_with("sheet.plotStyle"))
                .collect();
            assert_eq!(findings.len(), usize::from(expected.is_some()), "{name}");
            if let Some(code) = expected {
                assert_eq!(findings[0]["code"], code);
                assert_eq!(findings[0]["actual"]["table"], name);
            }
            assert_eq!(s.doc().unwrap(), &before);
        }
    }
}
