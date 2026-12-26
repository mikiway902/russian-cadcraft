//! GOST 2.305 §7.9: convention contours, separate from physical material.
use super::*;
use solidcore_ops::axial_section::{Revolved, holds_axis};
use solidcore_record::brep::{Shell, Surface};
use solidcraft_kernel::{
    BoolOp, UntrimHoles,
    history::{EdgeOrigin, History},
};

pub(super) struct Outline {
    pub source_body: usize,
    pub result_body: usize,
    pub source_face: usize,
    pub component: usize,
    pub closed: bool,
    pub segs: Vec<Seg2>,
    pub entries: Vec<usize>,
    pub selected: usize,
    pub retained: usize,
    pub tolerance: f64,
}

impl Outline {
    pub fn wire(&self) -> Value {
        json!({"source_body":self.source_body,"source_placement":self.source_body,"result_body":self.result_body,
            "source_face":self.source_face,"component":self.component,"closed":self.closed,"segs":self.segs,
            "provenance":{"kind":"native_axial_cavity_entry_restore","entry_faces":self.entries,
                "selected_entry_loops":self.selected,"retained_inner_loops":self.retained,
                "planar_read_tolerance_mm":self.tolerance,
                "curve_contract":"upstream_exact_native_planar_read_with_reported_recognition_tolerance_not_symbolic_certificate"}})
    }
}

fn failure(what: impl std::fmt::Display) -> Error {
    Error::Geometry(format!("native axial contour: {what}"))
}

fn checked_history<'a>(out: &'a Body, inputs: &[&Body]) -> Result<&'a History, Error> {
    let h = out.history().ok_or_else(|| failure("operation has no native ancestry"))?;
    let r = out.record();
    if r.faces.len().saturating_add(r.edges.len()).saturating_add(r.vertices.len()).saturating_add(r.shells.len()) > MAX_TOPOLOGY {
        return Err(Error::Limit("section native contour intermediate topology"));
    }
    if inputs.len() > 2 {
        return Err(failure("operation ancestry input count"));
    }
    let mut counts = [(0, 0); 2];
    for (slot, input) in counts.iter_mut().zip(inputs) {
        *slot = (input.face_count(), input.edge_count());
    }
    h.check_counts((out.face_count(), out.edge_count()), &counts[..inputs.len()]).map_err(failure)?;
    if h.operands != inputs.len() {
        return Err(failure("operation ancestry operand count"));
    }
    Ok(h)
}

fn original_edges(h: &History) -> BTreeSet<usize> {
    h.edges
        .iter()
        .flat_map(|p| &p.origins)
        .filter_map(|o| match o {
            EdgeOrigin::Edge { operand: 0, edge } => Some(*edge),
            _ => None,
        })
        .collect()
}

fn axis(frame: &solidcore_record::brep::Frame) -> [f64; 3] {
    let x = Vec3::new(frame.x_axis[0], frame.x_axis[1], frame.x_axis[2]);
    let y = Vec3::new(frame.y_axis[0], frame.y_axis[1], frame.y_axis[2]);
    let z = x.cross(y);
    [z.x, z.y, z.z]
}

fn revolved(surface: &Surface) -> Option<Revolved> {
    match surface {
        Surface::Cylinder { frame, radius } => Some(Revolved::Cylinder { origin: frame.origin, axis: axis(frame), radius: *radius }),
        Surface::Cone { frame, radius_at_origin, half_angle } => {
            let [x, y, z] = axis(frame);
            let z = Vec3::new(x, y, z);
            let o = Vec3::new(frame.origin[0], frame.origin[1], frame.origin[2]) - z * (*radius_at_origin / half_angle.tan());
            let axis = z * half_angle.signum();
            Some(Revolved::Cone { apex: [o.x, o.y, o.z], axis: [axis.x, axis.y, axis.z], half_angle: half_angle.abs() })
        }
        Surface::Sphere { frame, radius } => Some(Revolved::Sphere { centre: frame.origin, radius: *radius }),
        Surface::BallPatch { center, radius } => Some(Revolved::Sphere { centre: *center, radius: *radius }),
        Surface::Torus { frame, major_radius, minor_radius, .. } => {
            Some(Revolved::Torus { centre: frame.origin, axis: axis(frame), major: *major_radius, minor: *minor_radius })
        }
        _ => None,
    }
}

pub(super) fn restore(
    source: &Body,
    plane: &Plane,
    basis: &Plane,
    source_body: usize,
    result_body: usize,
    count: &mut usize,
    budget: &Arc<Budget>,
) -> Result<Vec<Outline>, Error> {
    let record = source.record();
    let bounds = source.exact_bounds().map_err(failure)?;
    let extent = [[bounds.min.x, bounds.min.y, bounds.min.z], [bounds.max.x, bounds.max.y, bounds.max.z]];
    let mut cavities = BTreeSet::new();
    for (i, face) in record.faces.iter().enumerate() {
        budget.check()?;
        let on = if let Some(on) = revolved(&face.surface) {
            Some(on)
        } else if matches!(face.surface, Surface::Blend { .. }) {
            let exact = native_analysis(budget, |_| solidcore_ops::face_surface::FaceSurface::of(record, i).map_err(failure))?;
            match exact.exact() {
                solidcore_ops::face_surface::Exact::Torus { centre, axis, major, minor } => {
                    Some(Revolved::Torus { centre: *centre, axis: *axis, major: *major, minor: *minor })
                }
                _ => None,
            }
        } else {
            None
        };
        let Some(on) = on else {
            continue;
        };
        let forward = record
            .shells
            .iter()
            .filter_map(|s| match s {
                Shell::Faces { faces, .. } => Some(faces),
                _ => None,
            })
            .flatten()
            .find(|f| f.face as usize == i)
            .ok_or_else(|| failure("source face has no closed-shell orientation"))?
            .forward;
        let turns = solidcore_ops::label::form_turns(face).ok_or_else(|| failure("named/form surface orientation cannot be evaluated"))?;
        if forward == turns
            && holds_axis(
                &on,
                [plane.origin.x, plane.origin.y, plane.origin.z],
                [plane.normal().x, plane.normal().y, plane.normal().z],
                &extent,
                record.tolerance,
            )
        {
            cavities.insert(i);
        }
    }
    if cavities.is_empty() {
        return Ok(Vec::new());
    }
    let mut result = Vec::new();
    for (face_id, face) in record.faces.iter().enumerate() {
        budget.check()?;
        if cavities.contains(&face_id) || face.loops.len() < 2 {
            continue;
        }
        // Native kernel records follow SMLib's outer-first face convention; cap output below
        // independently normalizes arbitrary loop order and direction.
        let mut selected = BTreeSet::new();
        let mut entries = BTreeSet::new();
        let mut picks = Vec::new();
        for (li, ring) in face.loops.iter().enumerate().skip(1) {
            let Loop::Edges { edges } = ring else {
                continue;
            };
            let mut adjacent = BTreeSet::new();
            let eligible = !edges.is_empty()
                && edges.iter().all(|u| {
                    let mut neighbors = record.edges[u.edge as usize].uses.iter().map(|u| u.face as usize).filter(|f| *f != face_id).peekable();
                    neighbors.peek().is_some()
                        && neighbors.all(|f| {
                            adjacent.insert(f);
                            cavities.contains(&f)
                        })
                });
            if eligible {
                selected.insert(li);
                entries.extend(adjacent);
                let edge = &record.edges[edges[0].edge as usize];
                let p = record.vertices[edge.vertices[0] as usize].point;
                picks.push(Vec3::new(p[0], p[1], p[2]));
            }
        }
        if selected.is_empty() {
            continue;
        }
        if result.len().saturating_add(face.loops.len()) > MAX_CAP_SEGMENTS {
            return Err(Error::Limit("section restored components"));
        }
        let holes = if selected.len() == face.loops.len() - 1 { UntrimHoles::All } else { UntrimHoles::At(&picks) };
        let sheet = watch::watching(budget.clone(), || solidcraft_kernel::untrim(source, face_id, holes, false, false)).map_err(failure)?;
        let history = checked_history(&sheet, &[source])?;
        if sheet.face_count() != 1
            || sheet.record().faces[0].loops.len() != face.loops.len() - selected.len()
            || history.faces.iter().any(|p| p.origins != [FaceOrigin::Face { operand: 0, face: face_id }])
        {
            return Err(failure("untrim did not preserve the selected original face"));
        }
        let surviving = original_edges(history);
        for (li, ring) in face.loops.iter().enumerate() {
            if let Loop::Edges { edges } = ring {
                for u in edges {
                    if surviving.contains(&(u.edge as usize)) == selected.contains(&li) {
                        return Err(failure("selective untrim removed a preserved edge or retained a selected entry edge"));
                    }
                }
            }
        }
        let (clipped, tool) = watch::watching(budget.clone(), || solidcraft_kernel::half_space(&sheet, plane, true)).map_err(failure)?;
        let Some(clipped) = clipped else {
            continue;
        };
        let h = checked_history(&clipped, &[&sheet, &tool])?;
        let tolerances = [clipped.planar_edges_tolerance(), sheet.planar_edges_tolerance()];
        if tolerances.iter().any(|t| !t.is_finite() || *t <= 0. || *t > 1e-3) {
            return Err(Error::Limit("section restored planar read tolerance"));
        }
        let tolerance = tolerances[0].max(tolerances[1]);
        if h.faces.iter().any(|p| p.origins != [FaceOrigin::Face { operand: 0, face: 0 }]) {
            return Err(failure("clipped sheet contains a face without restored source-face ancestry"));
        }
        let r = clipped.record();
        let mut active = vec![false; r.edges.len()];
        let mut runs = Vec::new();
        let mut adjacency = vec![([0usize; 2], 0usize); r.vertices.len()];
        for f in &r.faces {
            for ring in &f.loops {
                let Loop::Edges { edges } = ring else {
                    continue;
                };
                for used in edges {
                    budget.check()?;
                    let ei = used.edge as usize;
                    if active[ei] {
                        continue;
                    }
                    active[ei] = true;
                    let edge = &r.edges[ei];
                    let preserved = match h.edges[ei].origins.as_slice() {
                        [EdgeOrigin::Edge { operand: 0, edge: original }] => {
                            let original_edge = &sheet.record().edges[*original];
                            // Identical native parameterization makes interval containment
                            // a whole-edge proof, including nonplanar preserved perimeter.
                            if edge.curve == original_edge.curve
                                && edge.nurbs == original_edge.nurbs
                                && edge.interval[0] >= original_edge.interval[0]
                                && edge.interval[1] <= original_edge.interval[1]
                            {
                                continue;
                            }
                            Some(*original)
                        }
                        [EdgeOrigin::Meet { a, b }]
                            if [(a, b), (b, a)].iter().any(|(a, b)| {
                                a.origins() == [FaceOrigin::Face { operand: 0, face: 0 }]
                                    && !b.origins().is_empty()
                                    && b.origins().iter().all(|o| matches!(o, FaceOrigin::Face { operand: 1, .. }))
                            }) =>
                        {
                            None
                        }
                        _ => return Err(failure("ambiguous restored clipping-edge ancestry")),
                    };
                    let mut full = Vec::new();
                    let mut read_count = *count;
                    read_edge(&clipped, ei, true, basis, &mut full, &mut read_count, budget)?;
                    check_chain(&full, tolerance)?;
                    let remaining = if let Some(original) = preserved {
                        let mut old = Vec::new();
                        read_edge(&sheet, original, true, basis, &mut old, &mut read_count, budget)?;
                        symmetry::subtract_preserved_indexed(&full, &old, tolerance, budget, MAX_CAP_SEGMENTS.saturating_sub(*count))?
                    } else {
                        vec![(full, [true; 2])]
                    };
                    for (segs, original_ends) in remaining {
                        check_chain(&segs, tolerance)?;
                        if segs.len() > MAX_CAP_SEGMENTS.saturating_sub(*count) {
                            return Err(Error::Limit("section cap segments"));
                        }
                        *count += segs.len();
                        let mut vertices = [0; 2];
                        for (side, original_end) in original_ends.into_iter().enumerate() {
                            vertices[side] = if original_end {
                                edge.vertices[side] as usize
                            } else {
                                // An exact subtraction cut is its own terminal identity.
                                // Never join it to another cut or native vertex by proximity.
                                adjacency.push(([0; 2], 0));
                                adjacency.len() - 1
                            };
                        }
                        let index = runs.len();
                        for vertex in vertices {
                            let (incident, degree) = &mut adjacency[vertex];
                            if *degree == 2 {
                                return Err(failure("fresh native clipping boundary branches"));
                            }
                            incident[*degree] = index;
                            *degree += 1;
                        }
                        runs.push((vertices, segs));
                    }
                }
            }
        }
        let mut seen = vec![false; runs.len()];
        let mut component = 0;
        // Native vertices join complete edge endpoints; synthetic interval cuts
        // terminate paths even when another retained run is geometrically nearby.
        for phase in 0..2 {
            for seed in 0..if phase == 0 { adjacency.len() } else { runs.len() } {
                budget.check()?;
                let start = if phase == 0 {
                    if adjacency[seed].1 != 1 || seen[adjacency[seed].0[0]] {
                        continue;
                    }
                    seed
                } else {
                    if seen[seed] {
                        continue;
                    }
                    runs[seed].0[0]
                };
                let mut vertex = start;
                let mut chain = Vec::new();
                loop {
                    let (edges, degree) = adjacency[vertex];
                    let Some(ei) = edges[..degree].iter().copied().find(|e| !seen[*e]) else {
                        break;
                    };
                    seen[ei] = true;
                    let (vertices, segs) = &mut runs[ei];
                    let forward = vertices[0] == vertex;
                    if !forward {
                        segs.reverse();
                        for segment in segs.iter_mut() {
                            *segment = segment.reversed();
                        }
                    }
                    if chain.is_empty() {
                        chain = std::mem::take(segs);
                    } else {
                        check_join(chain.last().ok_or_else(|| failure("empty fresh native chain"))?, &segs[0], tolerance)?;
                        chain.try_reserve(segs.len()).map_err(|_| Error::Limit("section restored chain allocation"))?;
                        chain.append(segs);
                    }
                    vertex = vertices[usize::from(forward)];
                }
                if chain.is_empty() {
                    return Err(failure("empty fresh native chain"));
                }
                if vertex == start {
                    check_join(chain.last().ok_or_else(|| failure("empty fresh native chain"))?, &chain[0], tolerance)?;
                }
                result.push(Outline {
                    source_body,
                    result_body,
                    source_face: face_id,
                    component,
                    closed: vertex == start,
                    segs: chain,
                    entries: entries.iter().copied().collect(),
                    selected: selected.len(),
                    retained: face.loops.len() - 1 - selected.len(),
                    tolerance,
                });
                component += 1;
            }
        }
    }
    Ok(result)
}

fn check_join(a: &Seg2, b: &Seg2, tolerance: f64) -> Result<(), Error> {
    let delta = a.end() - b.start();
    if delta.x.hypot(delta.y) > tolerance {
        return Err(failure("native restored chain has a gap beyond its reported read tolerance"));
    }
    Ok(())
}

fn check_chain(segs: &[Seg2], tolerance: f64) -> Result<(), Error> {
    if segs.is_empty() {
        return Err(failure("empty restored native chain"));
    }
    for pair in segs.windows(2) {
        check_join(&pair[0], &pair[1], tolerance)?;
    }
    Ok(())
}

fn read_edge(body: &Body, edge: usize, forward: bool, basis: &Plane, segs: &mut Vec<Seg2>, count: &mut usize, budget: &Budget) -> Result<(), Error> {
    budget.check()?;
    let pieces = body
        .planar_edges(basis, &[edge])
        .pop()
        .flatten()
        .ok_or_else(|| failure(format!("fresh edge {edge} is not readable in the section plane")))?;
    let start = segs.len();
    for piece in pieces {
        match piece {
            PlanarPiece::Seg(s) => cap_segment(s, segs, count)?,
            PlanarPiece::Spline(s) => cap_spline(s, segs, count, budget)?,
        }
    }
    if !forward {
        segs[start..].reverse();
        for s in &mut segs[start..] {
            *s = s.reversed();
        }
    }
    Ok(())
}

/// Only a newly intersected original face/section-cap meeting can replace a physical border.
fn restored_face(edge: usize, source: &Body, raw: &Body, tool: &Body, plane: &Plane) -> Result<Option<usize>, Error> {
    // The raw half-space history was checked once for the entire body by section().
    let h = raw.history().ok_or_else(|| failure("raw cap history unavailable"))?;
    let origins = &h.edges.get(edge).ok_or_else(|| failure("raw edge ancestry index"))?.origins;
    if origins.iter().any(|o| matches!(o, EdgeOrigin::Edge { operand: 0, .. })) {
        let [EdgeOrigin::Edge { operand: 0, edge: original }] = origins.as_slice() else {
            return Ok(None);
        };
        let cut_edge = &raw.record().edges[edge];
        let original = source.record().edges.get(*original).ok_or_else(|| failure("original cap edge ancestry index"))?;
        // A coplanar Boolean can EXTEND a source edge and still report only Edge ancestry.
        // Equal authoritative parameter curves (including the optional NURBS form) make
        // interval containment meaningful for every native curve type, not just lines.
        if cut_edge.curve != original.curve || cut_edge.nurbs != original.nurbs {
            return Err(failure("source-edge cap extension changed its native parameterization"));
        }
        if cut_edge.interval[0] >= original.interval[0] && cut_edge.interval[1] <= original.interval[1] {
            return Ok(None);
        }
        let mut exterior = None;
        let mut cap = false;
        for used in &cut_edge.uses {
            let index = used.face as usize;
            let provenance = h.faces.get(index).ok_or_else(|| failure("extended cap edge incident face history"))?;
            if facing_out_on(raw, index, plane) {
                cap = true;
            } else if let [FaceOrigin::Face { operand: 0, face }] = provenance.origins.as_slice() {
                if exterior.replace(*face).is_some_and(|previous| previous != *face) {
                    return Err(failure("ambiguous extended cap edge exterior"));
                }
            } else {
                return Err(failure("extended cap edge exterior ancestry unavailable"));
            }
        }
        // This is only a candidate. omissions() must still prove the ENTIRE displayed
        // subspan belongs to a fresh restored-sheet intersection chain. The unchanged
        // original interval and empty-origin sheet-difference borders are never omitted.
        return Ok(if cap { exterior } else { None });
    }
    let mut source_face = None;
    for origin in origins {
        let EdgeOrigin::Meet { a, b } = origin else {
            continue;
        };
        for (a, b) in [(a, b), (b, a)] {
            if let [FaceOrigin::Face { operand: 0, face }] = a.origins() {
                // A half-space cap can merge with an original coplanar source face. Its
                // meeting side then names that source face (possibly without the cutter),
                // not just the tool. Prove the side by its actual incident native cap face,
                // rather than discarding fresh borders of the merged cap. The original-edge
                // guard above still preserves old source borders; sheet-difference edges
                // without raw ancestry never reach this function.
                let cap_side = b.origins().iter().all(|o| match o {
                    FaceOrigin::Face { operand: 0, .. } => true,
                    FaceOrigin::Face { operand: 1, face } => facing_out_on(tool, *face, plane),
                    _ => false,
                }) && raw.record().edges[edge].uses.iter().any(|u| {
                    let cap = u.face as usize;
                    h.faces.get(cap).is_some_and(|p| p.origins == b.origins()) && facing_out_on(raw, cap, plane)
                });
                if cap_side && source_face.replace(*face).is_some_and(|f| f != *face) {
                    return Err(failure("ambiguous fresh cap face ancestry"));
                }
            }
        }
    }
    Ok(source_face)
}

pub(super) fn omissions(
    region: &Region2,
    tags: &[Vec<Option<usize>>],
    operands: (&Body, &Body, &Body, &Plane),
    outlines: &[Outline],
    offset: usize,
    budget: &Arc<Budget>,
) -> Result<Vec<Value>, Error> {
    let (source, raw, tool, plane) = operands;
    if outlines.is_empty() {
        return Ok(Vec::new());
    }
    let mut result = Vec::new();
    for (li, ring) in std::iter::once(&region.outer).chain(&region.holes).enumerate() {
        for (i, s) in ring.segs.iter().enumerate() {
            let Some(edge) = tags.get(li).and_then(|t| t.get(i)).copied().flatten() else {
                continue;
            };
            let Some(face) = restored_face(edge, source, raw, tool, plane)? else {
                continue;
            };
            let mut owner = None;
            for (oi, outline) in outlines.iter().enumerate().filter(|(_, o)| o.source_face == face) {
                if symmetry::covered(std::slice::from_ref(s), &outline.segs, outline.tolerance, budget)? && owner.replace(oi + offset).is_some() {
                    return Err(failure("fresh cap span belongs to multiple restored chains"));
                }
            }
            if owner.is_none() && outlines.iter().any(|o| o.source_face == face) {
                return Err(failure("fresh cap span has no fully proved restored-chain owner"));
            }
            if let Some(owner) = owner {
                if let Some(last) = result.last_mut().filter(|v: &&mut Value| {
                    v["loop"].as_u64() == Some(li as u64) && v["end"].as_u64() == Some(i as u64) && v["outline"].as_u64() == Some(owner as u64)
                }) {
                    last["end"] = json!(i + 1);
                } else {
                    result.push(json!({"loop":li,"start":i,"end":i+1,"outline":owner}));
                }
            }
        }
    }
    Ok(result)
}

type SubtractedSheet = (Body, Vec<Option<usize>>);

/// Exact indexed extraction; each surviving edge retains its raw cut-body identity.
pub(super) fn subtract(raw: &Body, face: usize, source: &Body, excluded: &[usize], budget: &Arc<Budget>) -> Result<Option<SubtractedSheet>, Error> {
    let remove: Vec<_> = (0..raw.face_count()).filter(|i| *i != face).collect();
    let mut sheet = watch::watching(budget.clone(), || solidcraft_kernel::remove_faces(raw, &remove)).map_err(failure)?;
    let h = checked_history(&sheet, &[raw])?;
    let mut ancestry: Vec<_> = h
        .edges
        .iter()
        .map(|p| match p.origins.as_slice() {
            [EdgeOrigin::Edge { operand: 0, edge }] => Some(*edge),
            _ => None,
        })
        .collect();
    for &excluded_face in excluded {
        budget.check()?;
        let remove: Vec<_> = (0..source.face_count()).filter(|i| *i != excluded_face).collect();
        let subtract = watch::watching(budget.clone(), || solidcraft_kernel::remove_faces(source, &remove)).map_err(failure)?;
        checked_history(&subtract, &[source])?;
        let difference = watch::watching(budget.clone(), || solidcraft_kernel::boolean(&sheet, &subtract, BoolOp::Cut)).map_err(failure)?;
        let Some(next) = difference else {
            return Ok(None);
        };
        let h = checked_history(&next, &[&sheet, &subtract])?;
        let next_ancestry = h
            .edges
            .iter()
            .map(|p| match p.origins.as_slice() {
                [EdgeOrigin::Edge { operand: 0, edge }] => ancestry.get(*edge).copied().flatten(),
                _ => None, // Newly created sheet-difference borders must never be suppressed.
            })
            .collect();
        sheet = next;
        ancestry = next_ancestry;
    }
    Ok(Some((sheet, ancestry)))
}

pub(super) fn graph(caps: &[Value], outlines: &[Outline], offset: usize, budget: &Budget) -> Result<(), Error> {
    if caps.is_empty() {
        if outlines.is_empty() {
            return Ok(());
        }
        return Err(failure("restored chains have no physical cap references"));
    }
    let n = caps.len() + outlines.len();
    let mut parents: Vec<_> = (0..n).collect();
    fn root(parents: &mut [usize], mut node: usize) -> usize {
        while parents[node] != node {
            parents[node] = parents[parents[node]];
            node = parents[node];
        }
        node
    }
    let mut referenced = vec![false; outlines.len()];
    for (ci, cap) in caps.iter().enumerate() {
        budget.check()?;
        for omission in cap["outline_omissions"].as_array().ok_or_else(|| failure("cap omission array"))? {
            let oi = omission["outline"]
                .as_u64()
                .and_then(|v| usize::try_from(v).ok())
                .and_then(|v| v.checked_sub(offset))
                .filter(|v| *v < outlines.len())
                .ok_or_else(|| failure("outline reference outside body group"))?;
            referenced[oi] = true;
            let cap_root = root(&mut parents, ci);
            let outline_root = root(&mut parents, caps.len() + oi);
            parents[cap_root] = outline_root;
        }
    }
    if referenced.iter().any(|v| !v) {
        return Err(failure("restored chain replaces no fresh physical cap border"));
    }
    let connected = root(&mut parents, 0);
    for i in 1..n {
        budget.check()?;
        if root(&mut parents, i) != connected {
            return Err(failure(format!(
                "disconnected section requires cutaway (GOST 2.305 7.10): node {i} of {n}, cap face/omissions {:?}, restored source faces {:?}",
                caps.iter().map(|c| (&c["face"], &c["outline_omissions"])).collect::<Vec<_>>(),
                outlines.iter().map(|o| o.source_face).collect::<Vec<_>>()
            )));
        }
    }
    Ok(())
}
