//! Bounded nominal cap-height checks, without shaping or expanding block geometry.
//! GOST 2.304-81 1.1–1.2 measures height perpendicular to the baseline, not
//! along a sheared glyph's side. Aligned TEXT needs font shaping and stays manual.
use super::MAX_FINDINGS;
use cadcraft_doc::{Drawing, Entity, EntityKind, HAlign, Handle};
use cadcraft_geom::{Mat3, Vec2, Vec3};
use serde_json::{Value, json};

const MAX_VISITS: usize = 20_000;
const MAX_TEXT_BYTES: usize = 8 * 1024 * 1024;

struct Sizes<'a> {
    regular: &'a [Value],
    conditional: f64,
}

fn sizes(d: &Drawing) -> Option<Sizes<'static>> {
    let profile = super::super::standards::selected(d).ok()?.unwrap_or_else(super::super::standards::default_profile);
    let standard = profile.standards.iter().find(|standard| standard.id == "gost-2-304")?;
    let catalog = super::super::standards::catalog().ok()?;
    let entry = catalog["standards"].as_array()?.iter().find(|entry| entry["designation"].as_str() == Some(standard.designation.as_str()))?;
    let rule = entry["rules"].as_array()?.iter().find(|rule| rule["id"] == "gost-2-304.font-sizes")?;
    let parameters = &rule["parameters"];
    let regular = parameters["regular"].as_array()?;
    if regular.is_empty() || regular.iter().any(|height| !height.as_f64().is_some_and(|height| height.is_finite() && height > 0.0)) {
        return None;
    }
    if parameters["units"] != "paper_mm" || parameters["conditional"]["only_type"] != "B" {
        return None;
    }
    let conditional = parameters["conditional"]["height"].as_f64().filter(|height| height.is_finite() && *height > 0.0)?;
    Some(Sizes { regular, conditional })
}

/// `true` means a traversal budget or an unsupported occurrence prevented a
/// complete check *within the paper TEXT/MTEXT scope*. Model-space annotations,
/// dimensions, tables, attributes and viewport contents are explicitly excluded.
pub(super) fn inspect(d: &Drawing, findings: &mut Vec<Value>) -> bool {
    if findings.len() >= MAX_FINDINGS {
        return true;
    }
    findings.push(json!({
        "severity":"info", "code":"text.scope", "location":"drawing",
        "message":"Checks stored nominal cap heights of ordinary TEXT and uniform-height MTEXT on fixed 1:1 millimetre paper layouts, including nested inserts. Model-space text and viewport contents have no inferred paper height; dimensions, tables and attributes are not inspected here. Font substitution, glyph geometry, spacing, distortion, visibility and final printed conformance require manual review. This is not GOST certification.",
        "rules":["gost-2-304.font-height-definition","gost-2-304.font-sizes"],
        "evidence":"Bundled catalog: GOST 2.304-81 1.1–1.2, 2.2; secondary text verified, primary clause text unavailable. The ±0.5 mm glyph-size tolerance is not a nominal TEXT-height rounding rule.",
        "limits":{"visits":MAX_VISITS,"textBytes":MAX_TEXT_BYTES,"blockDepth":cadcraft_doc::MAX_BLOCK_DEPTH,"findings":MAX_FINDINGS}
    }));
    let Some(sizes) = sizes(d) else {
        if findings.len() < MAX_FINDINGS {
            findings.push(json!({"severity":"warning","code":"text.height.unverified","location":"drawing","message":"The selected GOST lettering edition or its height rule could not be resolved; no fallback edition was applied."}));
        }
        return true;
    };
    let mut check = Check { d, findings, sizes, remaining: MAX_VISITS, text_bytes: MAX_TEXT_BYTES, incomplete: false };
    for layout in &d.layouts {
        if check.exhausted() {
            return true;
        }
        check.remaining -= 1;
        // Paper units belong to the layout, not INSUNITS (which describes model
        // geometry). Unknown fit/extents/window plotting cannot prove paper mm.
        let native_mm = layout.page.paper_mm || d.header.i64("MEASUREMENT", -1) == 1;
        if !native_mm || layout.page.plot_area != "layout" || layout.page.scale_to_fit || layout.page.scale != 1.0 {
            check.incomplete = true;
            check.findings.push(json!({
                "severity":"warning","code":"text.height.unverified","location":format!("layout:{}",layout.name),"space":layout.name,
                "message":"Paper text heights were not evaluated: this layout does not establish fixed 1:1 millimetre plotting. Review its units, plot area and scale; model INSUNITS does not establish paper units.",
                "actual":{"paperMm":layout.page.paper_mm,"plotArea":layout.page.plot_area,"scaleToFit":layout.page.scale_to_fit,"scale":layout.page.scale}
            }));
            continue;
        }
        for entity in layout.entities.iter() {
            if check.exhausted() {
                return true;
            }
            check.visit(entity, Mat3::IDENTITY, &layout.name, entity.handle, 0);
        }
    }
    check.incomplete
}

struct Check<'a, 'b> {
    d: &'a Drawing,
    findings: &'b mut Vec<Value>,
    sizes: Sizes<'static>,
    remaining: usize,
    text_bytes: usize,
    incomplete: bool,
}

impl<'a> Check<'a, '_> {
    fn exhausted(&self) -> bool {
        self.remaining == 0 || self.findings.len() >= MAX_FINDINGS
    }

    fn manual(&mut self, entity: &Entity, space: &str, top: Handle, message: &str) {
        self.incomplete = true;
        if self.findings.len() < MAX_FINDINGS {
            self.report(entity, space, top, "text.height.unverified", message, Value::Null);
        }
    }

    fn report(&mut self, entity: &Entity, space: &str, top: Handle, code: &str, message: &str, actual: Value) {
        let mut finding = json!({
            "severity":"warning","code":code,"location":format!("entity:{}",top.hex()),
            "space":space,"handles":[top.hex()],"message":message,"actual":actual,
            "expected":{"regularPaperHeightsMm":self.sizes.regular,"conditionalTypeBHeightMm":self.sizes.conditional}
        });
        if top != entity.handle {
            finding["memberHandle"] = json!(entity.handle.hex());
            finding["location"] = json!(format!("entity:{}:member:{}", top.hex(), entity.handle.hex()));
        }
        self.findings.push(finding);
    }

    fn visit(&mut self, entity: &'a Entity, parent: Mat3, space: &str, top: Handle, depth: usize) {
        if self.exhausted() {
            self.incomplete = true;
            return;
        }
        self.remaining -= 1;
        if !matches!(&entity.kind, EntityKind::Insert(_) | EntityKind::Text(_) | EntityKind::MText(_)) {
            return;
        }
        if entity.common.extrusion != Vec3::Z || !entity.common.anno_scales.is_empty() || entity.common.matches_layout_orientation() {
            self.manual(
                entity,
                space,
                top,
                "Non-default extrusion, annotative scaling or layout-orientation contexts are not evaluated by the paper text-height check.",
            );
            return;
        }
        if let EntityKind::Insert(insert) = &entity.kind {
            if depth >= cadcraft_doc::MAX_BLOCK_DEPTH {
                self.manual(entity, space, top, "The nested block depth limit was reached; a cycle or deeper text occurrence remains unchecked.");
                return;
            }
            let Some(block) = self.d.block(&insert.block) else {
                self.manual(entity, space, top, "The insert's block definition is missing; its text heights cannot be evaluated.");
                return;
            };
            if block.annotative || block.xref_path.is_some() || block.array.is_some() || insert.clip.is_some() {
                self.manual(
                    entity,
                    space,
                    top,
                    "Annotative, external, associative-array or clipped block occurrences need manual text-height review.",
                );
                return;
            }
            if !insert.rotation.is_finite() || !insert.scale.x.is_finite() || !insert.scale.y.is_finite() {
                self.manual(entity, space, top, "The insert has a non-finite transform; its paper text height is unverified.");
                return;
            }
            // Translation, block base and MINSERT row/column offsets do not change
            // height. Visit identical array members once, never expand copies.
            let child = parent.then_before(Mat3::rotate(insert.rotation)).then_before(Mat3::scale(insert.scale.x, insert.scale.y));
            for member in block.entities.iter() {
                if self.exhausted() {
                    self.incomplete = true;
                    return;
                }
                self.visit(member, child, space, top, depth + 1);
            }
            return;
        }
        let (height, mut rotation, style, contents) = match &entity.kind {
            EntityKind::Text(text) => {
                if text.halign == HAlign::Aligned {
                    self.manual(entity, space, top, "Aligned TEXT derives its rendered height from font-dependent fitted width; nominal height alone is insufficient without shaping.");
                    return;
                }
                let rotation = if text.halign == HAlign::Fit {
                    text.align_pt.map_or(text.rotation, |point| text.insert.xy().angle_to(point.xy()))
                } else {
                    text.rotation
                };
                (text.height, rotation, text.style.as_str(), text.value.as_str())
            }
            EntityKind::MText(text) => (text.height, text.rotation, text.style.as_str(), text.contents.as_str()),
            _ => return,
        };
        let Some(bytes) = self.text_bytes.checked_sub(contents.len()) else {
            self.manual(entity, space, top, "The aggregate text-byte budget was reached; this text was not scanned or measured.");
            self.remaining = 0;
            return;
        };
        self.text_bytes = bytes;
        if contents.contains("%<") || matches!(&entity.kind, EntityKind::MText(_)) && !uniform_mtext(contents) {
            self.manual(entity, space, top, "MTEXT inline height/font changes, stacked text, fields or unsupported formatting need run-level font review; the base height is not treated as the rendered height.");
            return;
        }
        let Some(style) = self.d.text_style(style) else {
            self.manual(entity, space, top, "The text references a missing style; its font-height semantics are unverified.");
            return;
        };
        if style.annotative
            || style.vertical
            || style.font.rsplit_once('.').is_some_and(|(_, extension)| extension.eq_ignore_ascii_case("shx"))
            || !style.big_font.is_empty()
        {
            self.manual(entity, space, top, "Annotative, vertical and SHX/big-font text require font/context-specific cap-height review.");
            return;
        }
        if !height.is_finite() || height <= 0.0 || !rotation.is_finite() {
            self.manual(
                entity,
                space,
                top,
                "Invalid nominal text height or rotation is not replaced with the renderer's fallback value for norm control.",
            );
            return;
        }
        // Upside-down/backwards generation flags change signs, not the magnitude
        // of the perpendicular distance. Oblique shear likewise preserves it.
        rotation = rotation.rem_euclid(std::f64::consts::TAU);
        let baseline = parent.apply_vec(Vec2::new(rotation.cos(), rotation.sin()));
        let height_mm = height * parent.det().abs() / baseline.x.hypot(baseline.y);
        if !height_mm.is_finite() || height_mm <= 0.0 {
            self.manual(entity, space, top, "A singular, underflowing or non-finite accumulated insert transform prevents paper-height measurement.");
            return;
        }
        let close = |expected: f64| (height_mm - expected).abs() <= 1e-6 * expected.max(1.0);
        if self.sizes.regular.iter().filter_map(Value::as_f64).any(close) {
            return;
        }
        if close(self.sizes.conditional) {
            if style.font != cadcraft_fonts::GOST_FONT {
                self.manual(
                    entity,
                    space,
                    top,
                    "The 1.8 mm size is conditional on Type B lettering (not recommended); this font's Type B identity was not established.",
                );
            }
            return;
        }
        self.report(entity, space, top, "text.height", "Effective nominal paper text height differs from the selected GOST 2.304 size series. Review the intended alternative and printed lettering; this warning is not a finding of full standards nonconformity.", json!({"heightMm":height_mm,"nominalHeight":height}));
    }
}

/// No shaping, decoding or allocation: admit only controls that preserve cap
/// height and font. Escaped backslashes/braces are literal, not inline commands.
fn uniform_mtext(contents: &str) -> bool {
    let mut bytes = contents.bytes();
    while let Some(byte) = bytes.next() {
        if byte == b'\\' && !matches!(bytes.next(), Some(b'P' | b'N' | b'~' | b'L' | b'l' | b'O' | b'o' | b'\\' | b'{' | b'}')) {
            return false;
        }
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use cadcraft_doc::{Block, Common, Insert, Layout, MText, Space, Text, VAlign};
    use std::sync::Arc;

    fn paper() -> Drawing {
        let mut d = Drawing::new_metric();
        let mut layout = Layout::new("Paper", 1);
        layout.page.paper_mm = true;
        d.layouts.push(layout);
        d
    }

    fn text(height: f64) -> EntityKind {
        EntityKind::Text(Text {
            insert: Vec3::ZERO,
            align_pt: None,
            height,
            value: "АБВ".into(),
            rotation: 0.0,
            width_factor: 1.0,
            oblique: 0.0,
            style: "Standard".into(),
            halign: HAlign::Left,
            valign: VAlign::Baseline,
        })
    }

    fn warnings(findings: &[Value]) -> Vec<&Value> {
        findings.iter().filter(|finding| finding["code"] == "text.height").collect()
    }

    #[test]
    fn standard_heights_pass_and_alternative_is_warning_without_mutation() {
        let mut d = paper();
        for height in [2.5, 3.5, 5.0, 7.0, 10.0, 14.0, 20.0, 28.0, 40.0] {
            d.add(&Space::Paper("Paper".into()), Common::default(), text(height)).unwrap();
        }
        let bad = d.add(&Space::Paper("Paper".into()), Common::default(), text(4.0)).unwrap();
        let before = d.clone();
        let mut findings = Vec::new();
        assert!(!inspect(&d, &mut findings));
        let warnings = warnings(&findings);
        assert_eq!(warnings.len(), 1);
        assert_eq!(warnings[0]["severity"], "warning");
        assert_eq!(warnings[0]["space"], "Paper");
        assert_eq!(warnings[0]["handles"], json!([bad.hex()]));
        assert!(warnings[0].get("memberHandle").is_none());
        assert_eq!(warnings[0]["actual"]["heightMm"], 4.0);
        assert_eq!(d, before);
    }

    #[test]
    fn scaled_block_occurrences_use_paper_height_and_navigate_outer_insert_read_only() {
        let mut d = paper();
        let mut block = Block::new("Label");
        let member = d.new_handle();
        block.entities.push(Entity { handle: member, common: Common::default(), kind: text(2.5) });
        d.blocks.insert("Label".into(), Arc::new(block));
        let mut handles = Vec::new();
        for scale in [2.0, 1.6] {
            handles.push(
                d.add(
                    &Space::Paper("Paper".into()),
                    Common::default(),
                    EntityKind::Insert(Insert { block: "Label".into(), scale: Vec3::new(scale, scale, 1.0), ..Insert::default() }),
                )
                .unwrap(),
            );
        }
        let before = d.clone();
        let mut findings = Vec::new();
        assert!(!inspect(&d, &mut findings));
        let warnings = warnings(&findings);
        assert_eq!(warnings.len(), 1);
        assert_eq!(warnings[0]["handles"], json!([handles[1].hex()]));
        assert_eq!(warnings[0]["memberHandle"], member.hex());
        assert!((warnings[0]["actual"]["heightMm"].as_f64().unwrap() - 4.0).abs() < 1e-9);
        assert_eq!(d, before);
    }

    #[test]
    fn rotated_nonuniform_nested_transform_measures_perpendicular_not_axis_length() {
        let mut d = paper();
        let mut leaf = Block::new("Leaf");
        let mut kind = text(2.5);
        if let EntityKind::Text(text) = &mut kind {
            text.rotation = std::f64::consts::FRAC_PI_4;
        }
        let member = d.new_handle();
        leaf.entities.push(Entity { handle: member, common: Common::default(), kind });
        d.blocks.insert("Leaf".into(), Arc::new(leaf));
        let mut wrapper = Block::new("Wrapper");
        wrapper.entities.push(Entity {
            handle: d.new_handle(),
            common: Common::default(),
            kind: EntityKind::Insert(Insert {
                block: "Leaf".into(),
                rotation: std::f64::consts::FRAC_PI_4,
                scale: Vec3::new(2.0, 1.0, 1.0),
                ..Insert::default()
            }),
        });
        d.blocks.insert("Wrapper".into(), Arc::new(wrapper));
        d.add(
            &Space::Paper("Paper".into()),
            Common::default(),
            EntityKind::Insert(Insert { block: "Wrapper".into(), scale: Vec3::new(3.0, 2.0, 1.0), ..Insert::default() }),
        )
        .unwrap();
        let mut findings = Vec::new();
        assert!(!inspect(&d, &mut findings));
        let warnings = warnings(&findings);
        assert_eq!(warnings.len(), 1);
        // A = diag(3,2) R(45°) diag(2,1); rotated baseline = (1.5,3).
        let expected = 2.5 * 12.0 / 1.5_f64.hypot(3.0);
        assert!((warnings[0]["actual"]["heightMm"].as_f64().unwrap() - expected).abs() < 1e-10);
    }

    #[test]
    fn model_mm_is_not_paper_mm_and_unsupported_plotting_is_incomplete() {
        let mut d = paper();
        d.add(&Space::Model, Common::default(), text(400.0)).unwrap();
        let before = d.clone();
        let mut findings = Vec::new();
        assert!(!inspect(&d, &mut findings));
        assert!(warnings(&findings).is_empty());
        assert_eq!(d, before);
        d.layouts.iter_mut().find(|layout| layout.name == "Paper").unwrap().page.scale_to_fit = true;
        d.add(&Space::Paper("Paper".into()), Common::default(), text(4.0)).unwrap();
        findings.clear();
        assert!(inspect(&d, &mut findings));
        assert!(warnings(&findings).is_empty());
        assert!(findings.iter().any(|finding| finding["code"] == "text.height.unverified"));
    }

    #[test]
    fn mtext_base_height_is_not_claimed_for_inline_height_overrides() {
        let mut d = paper();
        for (height, contents) in [(3.5, "A\\PB"), (4.0, "АБВ"), (3.5, "{\\H2x;АБВ}")] {
            let kind = EntityKind::MText(MText {
                insert: Vec3::ZERO,
                height,
                width: 0.0,
                attach: 1,
                rotation: 0.0,
                style: "Standard".into(),
                contents: contents.into(),
                line_spacing: 1.0,
                line_spacing_exact: false,
                columns: None,
            });
            d.add(&Space::Paper("Paper".into()), Common::default(), kind).unwrap();
        }
        let before = d.clone();
        let mut findings = Vec::new();
        assert!(inspect(&d, &mut findings));
        assert_eq!(warnings(&findings).len(), 1);
        assert_eq!(findings.iter().filter(|finding| finding["code"] == "text.height.unverified").count(), 1);
        assert_eq!(d, before);
    }

    #[test]
    fn cyclic_blocks_and_finding_budget_are_bounded() {
        let mut d = paper();
        let mut block = Block::new("Cycle");
        block.entities.push(Entity {
            handle: d.new_handle(),
            common: Common::default(),
            kind: EntityKind::Insert(Insert { block: "Cycle".into(), ..Insert::default() }),
        });
        d.blocks.insert("Cycle".into(), Arc::new(block));
        d.add(&Space::Paper("Paper".into()), Common::default(), EntityKind::Insert(Insert { block: "Cycle".into(), ..Insert::default() })).unwrap();
        let before = d.clone();
        let mut findings = Vec::new();
        assert!(inspect(&d, &mut findings));
        assert_eq!(findings.iter().filter(|finding| finding["code"] == "text.height.unverified").count(), 1);
        assert_eq!(d, before);
        let mut full = vec![Value::Null; MAX_FINDINGS];
        assert!(inspect(&d, &mut full));
        assert_eq!(full.len(), MAX_FINDINGS);
    }

    #[test]
    fn type_b_small_height_is_conditional_not_a_blanket_violation() {
        let mut d = paper();
        d.text_styles[0].font = cadcraft_fonts::GOST_FONT.into();
        d.add(&Space::Paper("Paper".into()), Common::default(), text(1.8)).unwrap();
        let mut findings = Vec::new();
        assert!(!inspect(&d, &mut findings));
        assert!(findings.iter().all(|finding| finding["severity"] != "warning"));
        d.text_styles[0].font = "Unverified font".into();
        findings.clear();
        assert!(inspect(&d, &mut findings));
        assert!(warnings(&findings).is_empty());
        assert!(findings.iter().any(|finding| finding["code"] == "text.height.unverified"));
    }

    #[test]
    fn fit_baseline_direction_and_reflection_affect_nested_height_correctly() {
        let mut d = paper();
        let mut block = Block::new("Fit");
        let mut kind = text(2.5);
        if let EntityKind::Text(text) = &mut kind {
            text.halign = HAlign::Fit;
            text.align_pt = Some(Vec3::new(0.0, 20.0, 0.0));
            text.rotation = 0.0; // Fit uses the two-point baseline, not this angle.
        }
        block.entities.push(Entity { handle: d.new_handle(), common: Common::default(), kind });
        d.blocks.insert("Fit".into(), Arc::new(block));
        d.add(
            &Space::Paper("Paper".into()),
            Common::default(),
            EntityKind::Insert(Insert { block: "Fit".into(), scale: Vec3::new(-2.0, 1.6, 1.0), ..Insert::default() }),
        )
        .unwrap();
        let mut findings = Vec::new();
        assert!(!inspect(&d, &mut findings));
        // Vertical baseline: perpendicular height is scaled by |scale.x|,
        // yielding 5 mm, not the invalid 4 mm from scale.y.
        assert!(warnings(&findings).is_empty());
    }

    #[test]
    fn entity_visit_budget_exhaustion_does_not_expand_minsert_copies() {
        let mut d = paper();
        let mut block = Block::new("Many");
        for _ in 0..MAX_VISITS {
            block.entities.push(Entity { handle: d.new_handle(), common: Common::default(), kind: text(3.5) });
        }
        d.blocks.insert("Many".into(), Arc::new(block));
        d.add(
            &Space::Paper("Paper".into()),
            Common::default(),
            EntityKind::Insert(Insert { block: "Many".into(), cols: u32::MAX, rows: u32::MAX, ..Insert::default() }),
        )
        .unwrap();
        let mut findings = Vec::new();
        assert!(inspect(&d, &mut findings));
        assert!(warnings(&findings).is_empty());
        assert_eq!(findings.len(), 1);
    }
}
