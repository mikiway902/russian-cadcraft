//! Native virtual contours have separate provenance; material hatch loops stay untouched.
use super::{Common, EntityKind, Result, Value, err, sections};
use cadcraft_doc::model_section::{BodyStatus, Section, SectionCap, SectionRequest};

pub(super) fn validate(section: &Section, request: &SectionRequest, metadata: &Value, budget: &mut usize) -> Result<usize> {
    section.validate_outline_graph(request.restore_axial_cavities).map_err(err)?;
    if section.outlines.len() > sections::MAX_CAP_EDGES {
        return Err(err("section restored contour limit"));
    }
    let mut omitted = 0_usize;
    for cap in &section.caps {
        for range in &cap.outline_omissions {
            omitted = omitted.checked_add(range.end - range.start).ok_or_else(|| err("section omitted outline limit"))?;
        }
    }
    for contour in &section.outlines {
        let body = section.bodies.get(contour.source_body).ok_or_else(|| err("restored contour source body missing"))?;
        if body.status != BodyStatus::Cut || contour.source_placement != body.source_placement || Some(contour.result_body) != body.result_body {
            return Err(err("restored contour body mapping differs from material"));
        }
        let faces = metadata["bodies"][contour.source_body]["topology"]["faces"]
            .as_u64()
            .ok_or_else(|| err("restored contour original source topology missing"))?;
        if contour.source_face as u64 >= faces {
            return Err(err("restored contour source face outside original topology"));
        }
        let provenance = &contour.provenance;
        super::keys(
            provenance,
            &["kind", "entry_faces", "selected_entry_loops", "retained_inner_loops", "planar_read_tolerance_mm", "curve_contract"],
        )?;
        let tolerance = provenance["planar_read_tolerance_mm"]
            .as_f64()
            .filter(|t| t.is_finite() && *t > 0. && *t <= 1e-3)
            .ok_or_else(|| err("restored contour native recognition tolerance missing"))?;
        let selected = provenance["selected_entry_loops"].as_u64().and_then(|n| usize::try_from(n).ok()).filter(|n| *n > 0);
        let retained = provenance["retained_inner_loops"].as_u64().and_then(|n| usize::try_from(n).ok());
        if provenance["kind"] != "native_axial_cavity_entry_restore"
            || provenance["curve_contract"] != "upstream_exact_native_planar_read_with_reported_recognition_tolerance_not_symbolic_certificate"
            || selected.zip(retained).is_none_or(|(a, b)| a.checked_add(b).is_none())
        {
            return Err(err("restored contour lacks native cavity restoration provenance"));
        }
        let entries = provenance["entry_faces"].as_array().filter(|v| !v.is_empty()).ok_or_else(|| err("restored contour cavity faces missing"))?;
        let mut previous = None;
        for entry in entries {
            let face = entry
                .as_u64()
                .filter(|f| *f < faces && *f != contour.source_face as u64)
                .ok_or_else(|| err("restored contour cavity face outside original topology"))?;
            if previous.is_some_and(|p| p >= face) {
                return Err(err("restored contour cavity faces must be sorted and unique"));
            }
            previous = Some(face);
        }
        *budget = budget.checked_add(contour.edges.len()).ok_or_else(|| err("section contour edge limit"))?;
        if *budget > sections::MAX_CAP_EDGES || contour.edges.is_empty() {
            return Err(err("section contour edge limit"));
        }
        let mut first = None;
        let mut last = None;
        for edge in &contour.edges {
            if !edge.is_valid() {
                return Err(err("invalid restored native contour edge"));
            }
            let [a, b] = sections::ends(edge);
            if !a.is_finite() || !b.is_finite() || last.is_some_and(|p: cadcraft_geom::Vec2| (p - a).len() > tolerance) {
                return Err(err("disconnected or nonfinite restored native contour"));
            }
            first.get_or_insert(a);
            last = Some(b);
        }
        let (a, b) = first.zip(last).ok_or_else(|| err("empty restored contour"))?;
        if (contour.closed && (a - b).len() > tolerance) || (!contour.closed && a == b) {
            return Err(err("restored contour closure differs from native chain"));
        }
        let bounds = contour.conservative_bounds().ok_or_else(|| err("restored contour native bounds unavailable"))?;
        if [bounds.min.x, bounds.min.y, bounds.max.x, bounds.max.y].iter().any(|v| v.abs() > 2. * sections::MAX_COORD) {
            return Err(err("restored contour coordinate limit"));
        }
    }
    Ok(omitted)
}

pub(super) fn append_material(entities: &mut Vec<(Common, EntityKind)>, cap: &SectionCap, layer: &str) {
    let mut omissions = cap.outline_omissions.iter().peekable();
    for (loop_index, ring) in cap.loops.iter().enumerate() {
        for (index, edge) in ring.edges.iter().enumerate() {
            while omissions.peek().is_some_and(|range| range.loop_index < loop_index || (range.loop_index == loop_index && range.end <= index)) {
                omissions.next();
            }
            if omissions.peek().is_some_and(|range| range.loop_index == loop_index && range.start <= index && index < range.end) {
                continue;
            }
            entities.push((Common { layer: layer.into(), ..Default::default() }, sections::outline(edge)));
        }
    }
}

pub(super) fn audit(section: &Section) -> Vec<Value> {
    section
        .outlines
        .iter()
        .enumerate()
        .map(|(index, contour)| {
            super::json!({
                "outline":index,"source_body":contour.source_body,"source_placement":contour.source_placement,
                "result_body":contour.result_body,"source_face":contour.source_face,"component":contour.component,
                "closed":contour.closed,"edges":contour.edges.len(),"provenance":&contour.provenance
            })
        })
        .collect()
}

pub(super) fn append_restored(entities: &mut Vec<(Common, EntityKind)>, contours: Vec<cadcraft_doc::model_section::SectionOutline>, layer: &str) {
    for contour in contours {
        for edge in contour.edges {
            // These edges are not shared with material HATCH; move spline controls once.
            let kind = if let cadcraft_doc::HatchEdge::Spline(spline) = edge { EntityKind::Spline(spline) } else { sections::outline(&edge) };
            entities.push((Common { layer: layer.into(), ..Default::default() }, kind));
        }
    }
}
