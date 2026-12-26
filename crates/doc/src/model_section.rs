//! Exact cut results. Result-local topology is never an original model reference.
use crate::{HatchEdge, HatchLoop, model_projection::Projection};
use cadcraft_geom::Bounds2;
use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Clone, Copy, Debug, PartialEq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Plane {
    pub origin: [f64; 3],
    /// Requests may use a nonunit normal; decoded results always use a unit normal.
    pub normal: [f64; 3],
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum KeptSide {
    Positive,
    Negative,
}

#[derive(Clone, Debug, PartialEq)]
pub struct SectionRequest {
    pub plane: Plane,
    pub kept_side: KeptSide,
    /// Sight ray into the retained half-space, perpendicular to the cutting plane.
    pub direction: [f64; 3],
    pub up: [f64; 3],
    /// Optional native cap-XY unit axis for exact material-region symmetry analysis.
    pub symmetry_axis: Option<[f64; 2]>,
    /// Restore proven native axial-cavity entry contours without changing material caps.
    pub restore_axial_cavities: bool,
    /// Original loaded body indices omitted entirely, not uncut assembly exceptions.
    pub exclude_bodies: Vec<usize>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum SectionStatus {
    Empty,
    Nonempty,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum BodyStatus {
    Excluded,
    Removed,
    Retained,
    Cut,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct SectionTopology {
    pub faces: usize,
    pub edges: usize,
    pub vertices: usize,
    pub shells: usize,
}

#[derive(Clone, Debug, PartialEq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct BodyDisposition {
    pub source_body: usize,
    pub source_placement: usize,
    pub result_body: Option<usize>,
    pub status: BodyStatus,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub topology: Option<SectionTopology>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct SectionCap {
    pub source_body: usize,
    pub source_placement: usize,
    pub result_body: usize,
    pub face: usize,
    /// Native directed edge paths: one CCW outer boundary followed by CW holes.
    /// All points share the projection's world-origin screen-millimetre basis.
    pub loops: Vec<HatchLoop>,
    /// Half-open native edge ranges hidden only from the displayed material outline.
    pub outline_omissions: Vec<SectionOutlineOmission>,
    /// Boolean history and planar recognition/subtraction audit, without geometry duplication.
    pub provenance: Value,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SectionOutlineOmission {
    pub loop_index: usize,
    pub start: usize,
    pub end: usize,
    pub outline: usize,
}

#[derive(Clone, Debug, PartialEq)]
pub struct SectionOutline {
    pub source_body: usize,
    pub source_placement: usize,
    pub result_body: usize,
    /// Original source face, never a cut-result-local face index.
    pub source_face: usize,
    pub component: usize,
    pub closed: bool,
    pub edges: Vec<HatchEdge>,
    pub provenance: Value,
}

fn native_edge_bounds(edge: &HatchEdge) -> Option<Bounds2> {
    if !edge.is_valid() {
        return None;
    }
    let bounds = match edge {
        HatchEdge::Segment(segment) => segment.bounds(),
        HatchEdge::Spline(s) => {
            if s.weights.is_empty() || s.weights.iter().all(|w| *w > 0.0) {
                Bounds2::from_points(s.control.iter().copied())
            } else {
                // Negative conic weights invalidate the ordinary control hull.
                // Homogeneous subdivision yields two positive-weight native hulls.
                let [a, p, b] = s.control.as_slice() else { return None };
                let [wa, w, wb] = s.weights.as_slice() else { return None };
                if s.degree != 2
                    || *wa != 1.0
                    || *wb != 1.0
                    || *w <= -1.0
                    || *w > 0.0
                    || s.knots.len() != 6
                    || s.knots[..3].iter().any(|k| *k != s.knots[0])
                    || s.knots[3..].iter().any(|k| *k != s.knots[5])
                {
                    return None;
                }
                let denominator = 1.0 + *w;
                Bounds2::from_points([
                    *a,
                    (*a + *p * *w) / denominator,
                    (*a + *p * (2.0 * *w) + *b) / (2.0 * denominator),
                    (*p * *w + *b) / denominator,
                    *b,
                ])
            }
        }
        _ => return None,
    };
    (!bounds.is_empty() && bounds.min.is_finite() && bounds.max.is_finite()).then_some(bounds)
}

fn native_chain_bounds(edges: &[HatchEdge]) -> Option<Bounds2> {
    if edges.is_empty() {
        return None;
    }
    edges.iter().try_fold(Bounds2::EMPTY, |bounds, edge| Some(bounds.union(&native_edge_bounds(edge)?)))
}

impl SectionCap {
    /// Conservative native bounds, without tessellation or geometry allocation.
    pub fn conservative_bounds(&self) -> Option<Bounds2> {
        if self.loops.is_empty() {
            return None;
        }
        self.loops.iter().enumerate().try_fold(Bounds2::EMPTY, |bounds, (i, ring)| {
            if ring.outer != (i == 0) || !ring.vertices.is_empty() {
                return None;
            }
            Some(bounds.union(&native_chain_bounds(&ring.edges)?))
        })
    }
}

impl SectionOutline {
    pub fn conservative_bounds(&self) -> Option<Bounds2> {
        native_chain_bounds(&self.edges)
    }
}

/// Native numeric comparison of the entire cap, including holes, about the requested axis.
#[derive(Clone, Debug, PartialEq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct SectionSymmetry {
    pub axis: [f64; 2],
    pub center: [f64; 2],
    pub symmetric: bool,
    pub tolerance_mm: f64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Section {
    pub projection: Projection,
    pub plane: Plane,
    pub kept_side: KeptSide,
    pub status: SectionStatus,
    /// One entry per original loaded body, including excluded and removed bodies.
    pub bodies: Vec<BodyDisposition>,
    pub caps: Vec<SectionCap>,
    pub outlines: Vec<SectionOutline>,
    /// Present iff an axis was requested and nonempty caps share one original body.
    pub symmetry: Option<SectionSymmetry>,
    /// Absolute native directional extrema along the reported symmetry axis.
    pub axis_span: Option<[f64; 2]>,
}

impl Section {
    /// Validate display-only omissions and their native contour connectivity witness.
    /// Original source-face bounds and curve geometry remain the decoder's responsibility.
    pub fn validate_outline_graph(&self, requested: bool) -> Result<(), &'static str> {
        let count = self.caps.len().checked_add(self.outlines.len()).filter(|n| *n <= 10_000).ok_or("section native record limit")?;
        if self.bodies.is_empty() || self.bodies.len() > 32 {
            return Err("section original body count");
        }
        if !requested && (!self.outlines.is_empty() || self.caps.iter().any(|cap| !cap.outline_omissions.is_empty())) {
            return Err("unrequested section outlines/omissions");
        }
        let mapping = |source_body: usize, source_placement: usize, result_body: usize| {
            self.bodies.get(source_body).is_some_and(|body| {
                source_body < 32
                    && body.source_body == source_body
                    && body.source_placement == source_placement
                    && source_placement == source_body
                    && body.result_body == Some(result_body)
                    && body.status == BodyStatus::Cut
            })
        };
        let mut cap_bodies = [false; 32];
        for cap in &self.caps {
            if !mapping(cap.source_body, cap.source_placement, cap.result_body) {
                return Err("section cap original body mapping");
            }
            if self.outlines.is_empty() && requested && cap_bodies[cap.source_body] {
                return Err("section disconnected cap/outline graph");
            }
            cap_bodies[cap.source_body] = true;
        }
        if self.outlines.is_empty() {
            return if self.caps.iter().any(|cap| !cap.outline_omissions.is_empty()) { Err("section outline omission index") } else { Ok(()) };
        }
        let mut components = std::collections::BTreeMap::new();
        for outline in &self.outlines {
            if !mapping(outline.source_body, outline.source_placement, outline.result_body) {
                return Err("section outline original body mapping");
            }
            let next = components.entry((outline.source_body, outline.source_face)).or_insert(0);
            if outline.component != *next {
                return Err("section outline component order");
            }
            *next += 1;
        }
        // Roots are always the smallest node index: a referenced outline has a cap root.
        fn root(parents: &mut [usize], mut node: usize) -> usize {
            while parents[node] != node {
                parents[node] = parents[parents[node]];
                node = parents[node];
            }
            node
        }
        let mut parents: Vec<usize> = (0..count).collect();
        let mut omission_count = 0usize;
        for (i, cap) in self.caps.iter().enumerate() {
            omission_count =
                omission_count.checked_add(cap.outline_omissions.len()).filter(|n| *n <= 10_000).ok_or("section outline omission limit")?;
            let mut previous = None;
            for omission in &cap.outline_omissions {
                let outline = self.outlines.get(omission.outline).ok_or("section outline omission index")?;
                if omission.start >= omission.end
                    || cap.loops.get(omission.loop_index).is_none_or(|ring| omission.end > ring.edges.len())
                    || previous.is_some_and(|(l, e)| omission.loop_index < l || (omission.loop_index == l && omission.start < e))
                {
                    return Err("section outline omission range/order");
                }
                if (outline.source_body, outline.source_placement, outline.result_body) != (cap.source_body, cap.source_placement, cap.result_body) {
                    return Err("section cross-body outline omission");
                }
                previous = Some((omission.loop_index, omission.end));
                let a = root(&mut parents, i);
                let b = root(&mut parents, self.caps.len() + omission.outline);
                parents[a.max(b)] = a.min(b);
            }
        }
        for (i, parent) in parents.iter().enumerate().skip(self.caps.len()) {
            if *parent == i {
                return Err("section unreferenced outline");
            }
        }
        if requested {
            let mut body_roots = [None; 32];
            for (i, cap) in self.caps.iter().enumerate() {
                let current = root(&mut parents, i);
                let previous = &mut body_roots[cap.source_body];
                if previous.is_some_and(|r| r != current) {
                    return Err("section disconnected cap/outline graph");
                }
                *previous = Some(current);
            }
        }
        Ok(())
    }

    /// Combined material and restored-contour bounds in native screen millimetres.
    pub fn conservative_bounds(&self) -> Option<Bounds2> {
        let mut bounds = Bounds2::EMPTY;
        for cap in &self.caps {
            bounds = bounds.union(&cap.conservative_bounds()?);
        }
        for outline in &self.outlines {
            bounds = bounds.union(&outline.conservative_bounds()?);
        }
        (!bounds.is_empty()).then_some(bounds)
    }
}
