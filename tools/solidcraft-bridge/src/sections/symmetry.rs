//! Native-curve reflection comparison. No sampled outlines or fitted shape recognition.
use super::{Budget, Error, Loop2, MAX_COORD, Region2, Seg2, Seg2Geom, Vec2, watch};
use serde::{Deserialize, Serialize};
use solidcraft_geom::{ArcMap, Loop2Geom, Vec2Geom};
use std::{cell::Cell, sync::Arc};

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Report {
    axis: [f64; 2],
    center: [f64; 2],
    symmetric: bool,
    tolerance_mm: f64,
}

pub(super) fn validate_axis(axis: [f64; 2]) -> Result<(), Error> {
    if axis.iter().any(|v| !v.is_finite()) || (axis[0].hypot(axis[1]) - 1.).abs() > 1e-9 {
        return Err(Error::Parameters("symmetry_axis must be a finite unit direction in native cap XY (length tolerance 1e-9)".into()));
    }
    Ok(())
}

pub(super) fn classify_group(
    regions: &[Region2],
    outlines: &[super::contours::Outline],
    axis: [f64; 2],
    budget: &Arc<Budget>,
) -> Result<(Report, [f64; 2]), Error> {
    // Directional extrema, not the world-XY bbox midpoint: the latter need not
    // lie on an oblique symmetry axis of a non-centrally-symmetric figure.
    let length = axis[0].hypot(axis[1]);
    let along = Vec2::new(axis[0] / length, axis[1] / length);
    let normal = Vec2::new(-along.y, along.x);
    let mut min = Vec2::new(f64::INFINITY, f64::INFINITY);
    let mut max = Vec2::new(f64::NEG_INFINITY, f64::NEG_INFINITY);
    for segs in regions.iter().map(|r| r.outer.segs.as_slice()).chain(outlines.iter().map(|o| o.segs.as_slice())) {
        let (lo, hi) = outer_bounds(segs, budget, along)?;
        min.x = min.x.min(lo.x);
        min.y = min.y.min(lo.y);
        max.x = max.x.max(hi.x);
        max.y = max.y.max(hi.y);
    }
    let local_center = (min + max) * 0.5;
    let center = along * local_center.x + normal * local_center.y;
    if [center.x, center.y].iter().any(|v| !v.is_finite() || v.abs() > MAX_COORD) {
        return Err(Error::Geometry("section symmetry center is outside finite native cap coordinates".into()));
    }
    let scale = Cell::new(0_f64);
    let reflect = |p: Vec2| {
        let q = p - normal * (2. * (p - center).dot(normal));
        scale.set(scale.get().max(p.x.abs()).max(p.y.abs()).max(q.x.abs()).max(q.y.abs()));
        q
    };
    let arc = ArcMap { angle: 2. * axis[1].atan2(axis[0]), mirrored: true, scale: 1. };
    let mut reflect_loop = |ring: &Loop2| -> Result<Loop2, Error> {
        let mut segs = Vec::with_capacity(ring.segs.len());
        // Reflection reverses winding; reverse both loop order and each segment's
        // traversal to keep the original outer-CCW / hole-CW material convention.
        for segment in ring.segs.iter().rev() {
            budget.check()?;
            if let Seg2::Arc { center, radius, .. } = segment {
                scale.set(scale.get().max(center.x.abs() + radius).max(center.y.abs() + radius));
            }
            let reflected = segment.mapped(reflect, arc).reversed();
            // Reflected controls may legitimately lie outside the source's +/-1e6
            // box. They must still be finite before entering the exact boolean.
            reflected.check(f64::MAX).map_err(|why| Error::Geometry(format!("invalid reflected cap segment: {why}")))?;
            segs.push(reflected);
        }
        Ok(Loop2 { segs })
    };
    let reflected = regions
        .iter()
        .map(|r| Ok(Region2 { outer: reflect_loop(&r.outer)?, holes: r.holes.iter().map(&mut reflect_loop).collect::<Result<_, Error>>()? }))
        .collect::<Result<Vec<_>, Error>>()?;
    let reflected_lines = outlines
        .iter()
        .map(|o| {
            o.segs
                .iter()
                .map(|s| {
                    budget.check()?;
                    let mapped = s.mapped(reflect, arc);
                    mapped.check(f64::MAX).map_err(|e| Error::Geometry(format!("invalid reflected section contour: {e}")))?;
                    Ok(mapped)
                })
                .collect::<Result<Vec<_>, Error>>()
        })
        .collect::<Result<Vec<_>, Error>>()?;
    let tolerance_mm = (32. * f64::EPSILON * scale.get()).max(1e-9);
    if !tolerance_mm.is_finite() || tolerance_mm > 1e-6 {
        return Err(Error::Limit("section symmetry comparison tolerance"));
    }
    budget.check()?;
    let loops = || regions.iter().chain(&reflected).flat_map(|r| std::iter::once(&r.outer).chain(&r.holes));
    let has_native_gaps = loops().any(|ring| !ring.is_closed(10. * tolerance_mm));
    // Cap loops carry native B-Rep topology, but independently trimmed native
    // curves can have endpoint gaps beyond the planar Boolean's closure contract.
    // Do not close those gaps, or use their read tolerance as a symmetry epsilon.
    // A bijection of the complete boundaries, preserving component and hole roles,
    // instead certifies the same material at the unchanged comparison tolerance.
    let can_compare_boundaries =
        loops().all(|ring| !ring.segs.is_empty()) && loops().map(|ring| ring.segs.len()).sum::<usize>() <= solidcore::prism::profile::MAX_SEGMENTS;
    let mut symmetric = if has_native_gaps && can_compare_boundaries {
        bijective_match(regions.len(), reflected.len(), budget, |a, b| {
            let (a, b) = (&regions[a], &reflected[b]);
            if !boundary_match(&a.outer, &b.outer, tolerance_mm, budget)? {
                return Ok(false);
            }
            bijective_match(a.holes.len(), b.holes.len(), budget, |i, j| boundary_match(&a.holes[i], &b.holes[j], tolerance_mm, budget))
        })?
    } else {
        let difference = watch::watching(budget.clone(), || {
            solidcraft_kernel::planar_regions_boolean(regions, &reflected, solidcraft_kernel::BoolOp::Cut, tolerance_mm)
        })
        .map_err(|e| {
            if budget.check().is_err() {
                Error::Limit("section symmetry boolean work/deadline")
            } else {
                Error::Geometry(format!("section cap reflection difference: {e}"))
            }
        })?;
        difference.is_empty()
    };
    budget.check()?;
    if symmetric && !outlines.is_empty() {
        // All linework, not filled contour areas: an asymmetric interior line is visible.
        // Omitted material spans are covered by the added chains, so this union is exactly
        // the displayed set even though the immutable physical boundaries are included.
        let original: Vec<_> = regions
            .iter()
            .flat_map(|r| std::iter::once(&r.outer).chain(&r.holes))
            .flat_map(|r| r.segs.iter().copied())
            .chain(outlines.iter().flat_map(|o| o.segs.iter().copied()))
            .collect();
        let mirrored: Vec<_> = reflected
            .iter()
            .flat_map(|r| std::iter::once(&r.outer).chain(&r.holes))
            .flat_map(|r| r.segs.iter().copied())
            .chain(reflected_lines.iter().flat_map(|s| s.iter().copied()))
            .collect();
        for outline in outlines {
            if outline.closed
                && closed_match(&outline.segs, outlines.iter().zip(&reflected_lines).map(|(o, s)| (o.closed, s.as_slice())), tolerance_mm, budget)?
            {
                continue;
            }
            if !covered(&outline.segs, &mirrored, tolerance_mm, budget)? {
                symmetric = false;
                break;
            }
        }
        if symmetric {
            for (outline, segs) in outlines.iter().zip(&reflected_lines) {
                if outline.closed && closed_match(segs, outlines.iter().map(|o| (o.closed, o.segs.as_slice())), tolerance_mm, budget)? {
                    continue;
                }
                if !covered(segs, &original, tolerance_mm, budget)? {
                    symmetric = false;
                    break;
                }
            }
        }
    }
    Ok((Report { axis, center: [center.x, center.y], symmetric, tolerance_mm }, [min.x, max.x]))
}

fn boundary_match(a: &Loop2, b: &Loop2, tolerance: f64, budget: &Arc<Budget>) -> Result<bool, Error> {
    Ok(covered(&a.segs, &b.segs, tolerance, budget)? && covered(&b.segs, &a.segs, tolerance, budget)?)
}

/// Maximum bipartite matching, rather than greedy pairing: tolerance matches need
/// not be transitive, and native loops may use entirely different subdivisions.
fn bijective_match(
    sources: usize,
    targets: usize,
    budget: &Arc<Budget>,
    mut matches: impl FnMut(usize, usize) -> Result<bool, Error>,
) -> Result<bool, Error> {
    if sources != targets {
        return Ok(false);
    }
    if sources == 0 {
        return Ok(true);
    }
    if sources == 1 {
        return matches(0, 0);
    }
    if sources.saturating_mul(targets) > 1_000_000 {
        return Err(Error::Limit("section material boundary certificate pairs"));
    }
    let mut edges = Vec::with_capacity(sources);
    for source in 0..sources {
        let mut candidates = Vec::new();
        for target in 0..targets {
            budget.check()?;
            if matches(source, target)? {
                candidates.push(target);
            }
        }
        if candidates.is_empty() {
            return Ok(false);
        }
        edges.push(candidates);
    }
    let mut owners = vec![None; targets];
    let mut assignments = vec![None; sources];
    let mut via = vec![None; targets];
    let mut queue = Vec::with_capacity(sources);
    for source in 0..sources {
        via.fill(None);
        queue.clear();
        queue.push(source);
        let mut cursor = 0;
        let mut free = None;
        while cursor < queue.len() && free.is_none() {
            budget.check()?;
            let candidate = queue[cursor];
            cursor += 1;
            for &target in &edges[candidate] {
                if via[target].is_some() {
                    continue;
                }
                via[target] = Some(candidate);
                if let Some(owner) = owners[target] {
                    queue.push(owner);
                } else {
                    free = Some(target);
                    break;
                }
            }
        }
        let Some(mut target) = free else {
            return Ok(false);
        };
        loop {
            let owner = via[target].ok_or_else(|| Error::Geometry("section material boundary matching path missing".into()))?;
            let previous = assignments[owner];
            assignments[owner] = Some(target);
            owners[target] = Some(owner);
            match previous {
                Some(previous) => target = previous,
                None => break,
            }
        }
    }
    Ok(true)
}

fn closed_match<'a>(segs: &[Seg2], targets: impl Iterator<Item = (bool, &'a [Seg2])>, tolerance: f64, budget: &Arc<Budget>) -> Result<bool, Error> {
    let source = Region2 { outer: Loop2 { segs: segs.to_vec() }.ccw(), holes: Vec::new() };
    for (closed, target) in targets {
        if !closed {
            continue;
        }
        budget.check()?;
        let target = Region2 { outer: Loop2 { segs: target.to_vec() }.ccw(), holes: Vec::new() };
        if (!source.outer.is_closed(10. * tolerance) || !target.outer.is_closed(10. * tolerance))
            && !source.outer.segs.is_empty()
            && !target.outer.segs.is_empty()
            && source.outer.segs.len().saturating_add(target.outer.segs.len()) <= solidcore::prism::profile::MAX_SEGMENTS
        {
            if boundary_match(&source.outer, &target.outer, tolerance, budget)? {
                return Ok(true);
            }
            continue;
        }
        let equal = watch::watching(budget.clone(), || {
            let a = solidcraft_kernel::planar_regions_boolean(
                std::slice::from_ref(&source),
                std::slice::from_ref(&target),
                solidcraft_kernel::BoolOp::Cut,
                tolerance,
            )?;
            if !a.is_empty() {
                return Ok(false);
            }
            let b = solidcraft_kernel::planar_regions_boolean(
                std::slice::from_ref(&target),
                std::slice::from_ref(&source),
                solidcraft_kernel::BoolOp::Cut,
                tolerance,
            )?;
            Ok::<_, solidcraft_kernel::KernelError>(b.is_empty())
        })
        .map_err(|e| Error::Geometry(format!("section closed native contour reflection: {e}")))?;
        if equal {
            return Ok(true);
        }
    }
    Ok(false)
}

/// Bidirectional Hausdorff runs proved by the native positive-weight hull solver.
/// Union the *entire directed parameter intervals*, not endpoints or sampled stations.
pub(super) fn covered(source: &[Seg2], target: &[Seg2], tolerance: f64, budget: &Arc<Budget>) -> Result<bool, Error> {
    check_comparison(source, target, tolerance, budget)?;
    if source.is_empty() {
        return Ok(true);
    }
    if target.is_empty() {
        return Ok(false);
    }
    super::native_analysis(budget, |token| {
        let mut coverage = CurveCoverage::new(target, tolerance, budget, token);
        for segment in source {
            let intervals = coverage.intervals(segment)?;
            let mut end = 0_f64;
            for [a, b] in intervals {
                if a > end {
                    return Ok(false);
                }
                end = end.max(b);
            }
            if end < 1. {
                return Ok(false);
            }
        }
        Ok(true)
    })
}

pub(super) type FreshRun = (Vec<Seg2>, [bool; 2]);

/// Subtract certified preserved intervals from one ordered native source chain.
/// Removed spans separate runs; all returned controls come from exact source subdivision.
/// Endpoint flags identify surviving original chain ends, never coordinate matches.
/// Inputs plus returned segments must fit the caller's remaining aggregate capacity.
pub(super) fn subtract_preserved_indexed(
    source: &[Seg2],
    preserved: &[Seg2],
    tolerance: f64,
    budget: &Arc<Budget>,
    remaining: usize,
) -> Result<Vec<FreshRun>, Error> {
    check_comparison(source, preserved, tolerance, budget)?;
    let limit = remaining.min(super::MAX_CAP_SEGMENTS);
    let inputs = source.len().saturating_add(preserved.len());
    if inputs > limit {
        return Err(Error::Limit("section fresh curve segments"));
    }
    if source.is_empty() {
        return Ok(Vec::new());
    }
    if preserved.is_empty() {
        if inputs.saturating_add(source.len()) > limit {
            return Err(Error::Limit("section fresh curve segments"));
        }
        return Ok(vec![(source.to_vec(), [true, true])]);
    }
    super::native_analysis(budget, |token| {
        let mut coverage = CurveCoverage::new(preserved, tolerance, budget, token);
        let mut runs = Vec::new();
        let mut run = Vec::new();
        let mut original_start = false;
        let mut count = inputs;
        for (index, segment) in source.iter().enumerate() {
            let mut end = 0_f64;
            for [a, b] in coverage.intervals(segment)? {
                if a > end {
                    if run.is_empty() {
                        original_start = index == 0 && end == 0.;
                    }
                    push_source_part(&mut run, &mut count, segment, [end, a], budget, limit)?;
                }
                if b > end {
                    if !run.is_empty() {
                        runs.push((std::mem::take(&mut run), [original_start, false]));
                    }
                    end = b;
                }
            }
            if end < 1. {
                if run.is_empty() {
                    original_start = index == 0 && end == 0.;
                }
                push_source_part(&mut run, &mut count, segment, [end, 1.], budget, limit)?;
            }
        }
        if !run.is_empty() {
            runs.push((run, [original_start, true]));
        }
        Ok(runs)
    })
}

fn check_comparison(source: &[Seg2], target: &[Seg2], tolerance: f64, budget: &Arc<Budget>) -> Result<(), Error> {
    budget.check()?;
    if source.len().saturating_add(target.len()) > 2 * super::MAX_CAP_SEGMENTS {
        return Err(Error::Limit("section whole-curve comparison segments"));
    }
    if !tolerance.is_finite() || tolerance <= 0. {
        return Err(Error::Geometry("section whole-curve tolerance must be finite and positive".into()));
    }
    Ok(())
}

fn push_source_part(
    run: &mut Vec<Seg2>,
    count: &mut usize,
    segment: &Seg2,
    [lo, hi]: [f64; 2],
    budget: &Arc<Budget>,
    limit: usize,
) -> Result<(), Error> {
    budget.check()?;
    if *count >= limit {
        return Err(Error::Limit("section fresh curve segments"));
    }
    // Seg2Geom::part uses exact split_at subdivision, but split_at clamps very
    // small parameters. Refuse those rather than move a certified boundary.
    let can_split = |t: f64| t.is_finite() && (Seg2::MIN_SPLIT..=1. - Seg2::MIN_SPLIT).contains(&t);
    if lo > 0. && !can_split(lo) {
        return Err(Error::Geometry("section fresh curve split is below the exact subdivision range".into()));
    }
    if hi < 1. {
        let u = (hi - lo) / (1. - lo);
        let local = match *segment {
            Seg2::Conic { w, .. } if lo > 0. => {
                let c = ((1. - lo) * (1. - lo) + 2. * w * lo * (1. - lo) + lo * lo).sqrt();
                u / (u + c * (1. - u))
            }
            _ => u,
        };
        if !can_split(local) {
            return Err(Error::Geometry("section fresh curve split is below the exact subdivision range".into()));
        }
    }
    let part = if lo == 0. && hi == 1. { *segment } else { segment.part(lo, hi) };
    // split_at canonicalizes low-degree Beziers into line/conic/cubic variants.
    // Preserve the source variant without changing those exact native controls.
    let part = match *segment {
        Seg2::Bezier { n, .. } if !matches!(part, Seg2::Bezier { .. }) => {
            let mut p = [Vec2::ZERO; solidcore_record::MAX_BEZIER_CTRL];
            match part {
                Seg2::Line { a, b } => p[..2].copy_from_slice(&[a, b]),
                Seg2::Conic { a, apex, b, .. } => p[..3].copy_from_slice(&[a, apex, b]),
                Seg2::Cubic { p0, p1, p2, p3 } => p[..4].copy_from_slice(&[p0, p1, p2, p3]),
                _ => return Err(Error::Geometry("section exact Bezier subdivision changed curve class unexpectedly".into())),
            }
            Seg2::Bezier { n, p }
        }
        _ => part,
    };
    run.push(part);
    *count += 1;
    Ok(())
}

struct CurveCoverage<'a> {
    kernel: solidcore::kernel::Kernel,
    target: &'a [Seg2],
    targets: Vec<Option<solidcore::curve::from_parameters::EdgeCurve>>,
    tolerance: f64,
    budget: &'a Arc<Budget>,
    pairs: usize,
}

impl<'a> CurveCoverage<'a> {
    fn new(target: &'a [Seg2], tolerance: f64, budget: &'a Arc<Budget>, token: &solidcore::kernel::CancelToken) -> Self {
        let mut kernel = solidcore::kernel::Kernel::default();
        kernel.set_cancel_token(token.clone());
        Self { kernel, target, targets: vec![None; target.len()], tolerance, budget, pairs: 0 }
    }

    fn intervals(&mut self, segment: &Seg2) -> Result<Vec<[f64; 2]>, Error> {
        use solidcore::curve::proximity::Overlap;
        self.budget.check()?;
        let mut native = None;
        let mut intervals = Vec::new();
        // Native circles use increasing angle intervals even for negative sweeps.
        let reversed = matches!(segment, Seg2::Arc { sweep, .. } if *sweep < 0.);
        for (segment_target, cached) in self.target.iter().zip(&mut self.targets) {
            self.pairs += 1;
            if self.pairs > 1_000_000 {
                return Err(Error::Limit("section whole-curve certificate pairs"));
            }
            self.budget.check()?;
            if let Some(run) = bernstein_run(segment, segment_target, self.tolerance, self.budget)? {
                push_coverage(&mut intervals, run, false)?;
                continue;
            }
            if native.is_none() {
                native = Some(make_native_curve(&self.kernel, segment)?);
            }
            if cached.is_none() {
                *cached = Some(make_native_curve(&self.kernel, segment_target)?);
            }
            let native = native.as_ref().ok_or_else(|| Error::Geometry("section native source certificate construction missing".into()))?;
            let other = cached.as_ref().ok_or_else(|| Error::Geometry("section native target certificate construction missing".into()))?;
            let partitions = match native
                .curve
                .proved_overlap(&self.kernel, &native.interval, &other.curve, &other.interval, self.tolerance)
                .map_err(|e| Error::Geometry(format!("section whole-curve overlap certificate: {e}")))?
            {
                Overlap::Apart => continue,
                Overlap::Proved(run) => {
                    push_coverage(&mut intervals, run.fractions[0], reversed)?;
                    continue;
                }
                Overlap::Unproved(_) if matches!(segment, Seg2::Line { .. }) || self.tolerance >= 1e-7 => {
                    return Err(Error::Geometry("section whole-curve overlap remains unproved by the native hull certificate".into()));
                }
                // Exact parameter partition, never geometry samples: every part
                // still requires a complete native overlap certificate.
                Overlap::Unproved(_) => 128,
            };
            for k in 0..partitions {
                self.pairs += 1;
                if self.pairs > 1_000_000 {
                    return Err(Error::Limit("section whole-curve certificate subintervals"));
                }
                self.budget.check()?;
                let lo = native.interval.min() + (native.interval.max() - native.interval.min()) * (k as f64 / partitions as f64);
                let hi = native.interval.min() + (native.interval.max() - native.interval.min()) * ((k + 1) as f64 / partitions as f64);
                let interval = solidcore::geom::extent1d::Extent1d::from_min_max(lo, hi);
                match native
                    .curve
                    .proved_overlap(&self.kernel, &interval, &other.curve, &other.interval, self.tolerance)
                    .map_err(|e| Error::Geometry(format!("section whole-curve overlap certificate: {e}")))?
                {
                    Overlap::Apart => {}
                    Overlap::Unproved(_) => {
                        return Err(Error::Geometry("section whole-curve overlap remains unproved by the native hull certificate".into()));
                    }
                    Overlap::Proved(run) => {
                        let [a, b] = checked_coverage(run.fractions[0])?;
                        push_coverage(&mut intervals, [(k as f64 + a) / partitions as f64, (k as f64 + b) / partitions as f64], reversed)?;
                    }
                }
            }
        }
        intervals.sort_unstable_by(|a, b| a[0].total_cmp(&b[0]));
        Ok(intervals)
    }
}

fn make_native_curve(kernel: &solidcore::kernel::Kernel, segment: &Seg2) -> Result<solidcore::curve::from_parameters::EdgeCurve, Error> {
    let (record, interval) = native_curve(segment);
    let record = solidcore_convert::curve(&record).map_err(|e| Error::Geometry(format!("section curve certificate conversion: {e}")))?;
    solidcore::curve::from_parameters::from_parameters(kernel, &record, interval)
        .map_err(|e| Error::Geometry(format!("section curve certificate construction: {e}")))
}

fn checked_coverage([a, b]: [f64; 2]) -> Result<[f64; 2], Error> {
    if !a.is_finite() || !b.is_finite() || a < 0. || b > 1. || a > b {
        return Err(Error::Geometry("section native overlap returned invalid parameter coverage".into()));
    }
    Ok([a, b])
}

fn push_coverage(intervals: &mut Vec<[f64; 2]>, run: [f64; 2], reversed: bool) -> Result<(), Error> {
    let [a, b] = checked_coverage(run)?;
    if a == b {
        return Ok(());
    }
    if intervals.len() >= super::MAX_CAP_SEGMENTS {
        return Err(Error::Limit("section whole-curve coverage intervals"));
    }
    intervals.push(if reversed { [1. - b, 1. - a] } else { [a, b] });
    Ok(())
}

/// Whole positive-weight homogeneous Bernstein distance certificate. Native point
/// drops locate candidate intervals only; the complete control hull proves them.
fn bernstein_run(a: &Seg2, b: &Seg2, tolerance: f64, budget: &Arc<Budget>) -> Result<Option<[f64; 2]>, Error> {
    if matches!(a, Seg2::Arc { .. }) || matches!(b, Seg2::Arc { .. }) {
        return Ok(None);
    }
    if net_bound(a, [0., 1.], b, [0., 1.], false, tolerance) || net_bound(a, [0., 1.], b, [0., 1.], true, tolerance) {
        return Ok(Some([0., 1.]));
    }
    let mut ends = Vec::with_capacity(4);
    for (source, target, swapped) in [(a, b, false), (b, a, true)] {
        let (record, _) = native_curve(target);
        for (t, p) in [(0., source.start()), (1., source.end())] {
            budget.check()?;
            let found = watch::watching(budget.clone(), || solidcore_ops::curve::closest_point(&record, [p.x, p.y, 0.], tolerance))
                .map_err(|e| Error::Geometry(format!("section native candidate parameter query: {e}")))?;
            if let Some(found) = found.filter(|p| p.distance <= tolerance && (0. ..=1.).contains(&p.parameter)) {
                ends.push(if swapped { (found.parameter, t) } else { (t, found.parameter) });
            }
        }
    }
    let Some(&(a0, b0)) = ends.iter().min_by(|a, b| a.0.total_cmp(&b.0)) else {
        return Ok(None);
    };
    let Some(&(a1, b1)) = ends.iter().max_by(|a, b| a.0.total_cmp(&b.0)) else {
        return Ok(None);
    };
    if a0 >= a1 || b0 == b1 {
        return Ok(None);
    }
    Ok(net_bound(a, [a0, a1], b, [b0.min(b1), b0.max(b1)], b1 < b0, tolerance).then_some([a0, a1]))
}

fn net(segment: &Seg2, interval: [f64; 2], reverse: bool) -> Option<([[f64; 3]; solidcore_record::MAX_BEZIER_CTRL], usize)> {
    let mut points = [[0.; 3]; solidcore_record::MAX_BEZIER_CTRL];
    let mut put = |i: usize, p: Vec2, w: f64| {
        points[i] = [p.x * w, p.y * w, w];
    };
    let degree = match *segment {
        Seg2::Line { a, b } => {
            put(0, a, 1.);
            put(1, b, 1.);
            1
        }
        Seg2::Conic { a, apex, b, w } => {
            put(0, a, 1.);
            put(1, apex, w);
            put(2, b, 1.);
            2
        }
        Seg2::Cubic { p0, p1, p2, p3 } => {
            for (i, p) in [p0, p1, p2, p3].into_iter().enumerate() {
                put(i, p, 1.);
            }
            3
        }
        Seg2::Bezier { n, p } => {
            for (i, p) in p[..=usize::from(n)].iter().enumerate() {
                put(i, *p, 1.);
            }
            usize::from(n)
        }
        Seg2::Arc { .. } => return None,
    };
    let split = |points: [[f64; 3]; solidcore_record::MAX_BEZIER_CTRL], t: f64| {
        let mut work = points;
        let mut left = points;
        let mut right = points;
        for row in 1..=degree {
            for i in 0..=degree - row {
                let next = work[i + 1];
                for (component, next) in work[i].iter_mut().zip(next) {
                    *component = *component * (1. - t) + next * t;
                }
            }
            left[row] = work[0];
            right[degree - row] = work[degree - row];
        }
        (left, right)
    };
    let [lo, hi] = interval;
    if hi < 1. {
        points = split(points, hi).0;
    }
    if lo > 0. {
        points = split(points, lo / hi).1;
    }
    if degree == 2 && matches!(segment, Seg2::Conic { .. }) {
        // Unique endpoint-unit-weight projective quadratic parameterization.
        let middle = points[1][2] / points[0][2].sqrt() / points[2][2].sqrt();
        for (i, w) in [1., middle, 1.].into_iter().enumerate() {
            points[i] = [points[i][0] / points[i][2] * w, points[i][1] / points[i][2] * w, w];
        }
    }
    if reverse {
        points[..=degree].reverse();
    }
    Some((points, degree))
}

fn net_bound(a: &Seg2, ar: [f64; 2], b: &Seg2, br: [f64; 2], reversed: bool, tolerance: f64) -> bool {
    let Some((a, n)) = net(a, ar, false) else { return false };
    let Some((b, m)) = net(b, br, reversed) else { return false };
    let wa = a[..=n].iter().map(|p| p[2]).fold(f64::INFINITY, f64::min);
    let wb = b[..=m].iter().map(|p| p[2]).fold(f64::INFINITY, f64::min);
    let max_weight = a[..=n].iter().chain(&b[..=m]).map(|p| p[2].abs()).fold(1., f64::max);
    let scale = a[..=n].iter().chain(&b[..=m]).flat_map(|p| [p[0].abs() / p[2], p[1].abs() / p[2]]).fold(1., f64::max);
    let binomial = |n: usize, k: usize| (0..k.min(n - k)).fold(1., |v, i| v * (n - i) as f64 / (i + 1) as f64);
    let mut bound = 0_f64;
    for k in 0..=n + m {
        let mut numerator = [0.; 2];
        for (i, ai) in a.iter().enumerate().take(k.min(n) + 1).skip(k.saturating_sub(m)) {
            let j = k - i;
            let factor = binomial(n, i) * binomial(m, j) / binomial(n + m, k);
            for (c, value) in numerator.iter_mut().enumerate() {
                *value += factor * (ai[c] * b[j][2] - b[j][c] * ai[2]);
            }
        }
        bound = bound.max(numerator[0].hypot(numerator[1]));
    }
    // Outward allowance for <=9-degree subdivision, normalization, Bernstein
    // products/sums, division and norm. A failed bound delegates to native proof.
    let rounding = 512. * f64::EPSILON * scale * max_weight * max_weight * ((n + m + 1) * (n + m + 1)) as f64;
    let bound = (bound + rounding) / (wa * wb);
    wa > 0. && wb > 0. && bound.is_finite() && bound <= tolerance
}

fn native_curve(segment: &Seg2) -> (solidcore_record::brep::Curve, [f64; 2]) {
    use solidcore_record::brep::{Curve, Frame};
    let point = |p: Vec2| [p.x, p.y, 0.];
    let spline = |points: &[Vec2], weights: Option<&[f64]>| {
        let n = points.len();
        let mut knots = vec![0.; n];
        knots.resize(2 * n, 1.);
        match weights {
            Some(w) => Curve::RationalSpline { knots, homogeneous: points.iter().zip(w).map(|(p, w)| [p.x * w, p.y * w, 0., *w]).collect() },
            None => Curve::Spline { knots, points: points.iter().copied().map(point).collect() },
        }
    };
    match *segment {
        Seg2::Line { a, b } => (Curve::Line { start: point(a), end: point(b) }, [0., 1.]),
        Seg2::Arc { center, radius, start, sweep } => {
            let end = start + sweep;
            (
                Curve::Circle { frame: Frame { origin: point(center), x_axis: [1., 0., 0.], y_axis: [0., 1., 0.] }, radius },
                [start.min(end), start.max(end)],
            )
        }
        Seg2::Conic { a, apex, b, w } => (spline(&[a, apex, b], Some(&[1., w, 1.])), [0., 1.]),
        Seg2::Cubic { p0, p1, p2, p3 } => (spline(&[p0, p1, p2, p3], None), [0., 1.]),
        Seg2::Bezier { n, p } => (spline(&p[..=usize::from(n)], None), [0., 1.]),
    }
}

// Seg2Geom::bounds samples noncircular curves at 1e-3, which can move the axis
// enough to break a real native ellipse. Bound the exact native parameterization
// by its endpoints and derivative roots instead; no polyline or conic fitting.
fn outer_bounds(segs: &[Seg2], budget: &Budget, along: Vec2) -> Result<(Vec2, Vec2), Error> {
    let mut min = Vec2::new(f64::INFINITY, f64::INFINITY);
    let mut max = Vec2::new(f64::NEG_INFINITY, f64::NEG_INFINITY);
    let mut finite = true;
    let mut add = |p: Vec2| {
        finite &= p.x.is_finite() && p.y.is_finite();
        min.x = min.x.min(p.x);
        min.y = min.y.min(p.y);
        max.x = max.x.max(p.x);
        max.y = max.y.max(p.y);
    };
    let normal = Vec2::new(-along.y, along.x);
    let rotation = ArcMap { angle: -along.y.atan2(along.x), mirrored: false, scale: 1. };
    for segment in segs {
        budget.check()?;
        let projected;
        let segment = if along == Vec2::new(1., 0.) {
            segment
        } else {
            projected = segment.mapped(|p| Vec2::new(p.dot(along), p.dot(normal)), rotation);
            &projected
        };
        match segment {
            Seg2::Line { a, b } => {
                add(*a);
                add(*b);
            }
            Seg2::Arc { .. } => {
                let bounds = segment.bounds(); // Analytic cardinal extrema for arcs.
                add(bounds.min);
                add(bounds.max);
            }
            _ => {
                add(segment.start());
                add(segment.end());
                let coordinates: [fn(Vec2) -> f64; 2] = [|p| p.x, |p| p.y];
                for coordinate in coordinates {
                    let mut derivative = [0.; solidcore_record::MAX_BEZIER_CTRL];
                    let degree = match *segment {
                        Seg2::Conic { a, apex, b, w } => {
                            // N'D-ND' in quadratic Bernstein form (constant factor omitted).
                            derivative[0] = w * (coordinate(apex) - coordinate(a));
                            derivative[1] = (coordinate(b) - coordinate(a)) * 0.5;
                            derivative[2] = w * (coordinate(b) - coordinate(apex));
                            2
                        }
                        Seg2::Cubic { p0, p1, p2, p3 } => {
                            derivative[0] = coordinate(p1) - coordinate(p0);
                            derivative[1] = coordinate(p2) - coordinate(p1);
                            derivative[2] = coordinate(p3) - coordinate(p2);
                            2
                        }
                        Seg2::Bezier { n, ref p } => {
                            for (i, pair) in p[..=usize::from(n)].windows(2).enumerate() {
                                derivative[i] = coordinate(pair[1]) - coordinate(pair[0]);
                            }
                            usize::from(n) - 1
                        }
                        Seg2::Line { .. } | Seg2::Arc { .. } => {
                            return Err(Error::Geometry("native line/arc extrema must use their analytic bounds".into()));
                        }
                    };
                    if derivative[..=degree].iter().any(|v| !v.is_finite()) {
                        return Err(Error::Geometry("section symmetry native derivative is not finite".into()));
                    }
                    let mut roots = [0.; solidcore_record::MAX_BEZIER_CTRL];
                    let count = roots_between(&derivative[..=degree], &mut roots);
                    for t in &roots[..count] {
                        add(native_point(segment, *t));
                    }
                }
            }
        }
    }
    if !finite || [min.x, min.y, max.x, max.y].iter().any(|v| !v.is_finite()) {
        return Err(Error::Geometry("section symmetry outer bounds are not finite".into()));
    }
    Ok((min, max))
}

fn native_point(segment: &Seg2, t: f64) -> Vec2 {
    if let Seg2::Bezier { n, p } = segment {
        // Upstream point_at builds subdivision vectors even when only a point is
        // needed. The bounded-degree de Casteljau evaluation needs only this stack.
        let mut work = *p;
        for remaining in (1..=usize::from(*n)).rev() {
            for i in 0..remaining {
                work[i] = work[i] * (1. - t) + work[i + 1] * t;
            }
        }
        work[0]
    } else {
        segment.point_at(t)
    }
}

fn evaluate(coefficients: &[f64], t: f64) -> f64 {
    let mut work = [0.; solidcore_record::MAX_BEZIER_CTRL];
    work[..coefficients.len()].copy_from_slice(coefficients);
    for remaining in (1..coefficients.len()).rev() {
        for i in 0..remaining {
            work[i] = work[i] * (1. - t) + work[i + 1] * t;
        }
    }
    work[0]
}

// Isolate a Bernstein polynomial's roots by its derivative's roots. Each interval
// is monotone; bisection is numerical root solving, not geometry sampling. The
// degree is at most eight, with fixed-size stack storage and bounded work.
fn roots_between(coefficients: &[f64], roots: &mut [f64; solidcore_record::MAX_BEZIER_CTRL]) -> usize {
    if coefficients.len() < 2 || coefficients.iter().all(|c| *c == 0.) {
        return 0;
    }
    let mut derivative = [0.; solidcore_record::MAX_BEZIER_CTRL];
    for (i, pair) in coefficients.windows(2).enumerate() {
        derivative[i] = pair[1] - pair[0];
    }
    let mut critical = [0.; solidcore_record::MAX_BEZIER_CTRL];
    let count = roots_between(&derivative[..coefficients.len() - 1], &mut critical);
    let mut lo = 0.;
    let mut value_lo = coefficients[0];
    let mut found = 0;
    for hi in critical[..count].iter().copied().chain(std::iter::once(1.)) {
        let value_hi = evaluate(coefficients, hi);
        if value_lo != 0. && value_hi != 0. && value_lo.is_sign_negative() != value_hi.is_sign_negative() {
            let (mut left, mut right) = (lo, hi);
            for _ in 0..64 {
                let middle = (left + right) * 0.5;
                if evaluate(coefficients, middle).is_sign_negative() == value_lo.is_sign_negative() {
                    left = middle;
                } else {
                    right = middle;
                }
            }
            roots[found] = (left + right) * 0.5;
            found += 1;
        }
        if value_hi == 0. && hi < 1. {
            roots[found] = hi;
            found += 1;
        }
        lo = hi;
        value_lo = value_hi;
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::f64::consts::TAU;

    #[test]
    fn native_conic_extrema_are_independent_of_asymmetric_segmentation() {
        let center = Vec2::new(13., -4.);
        let mut start = 0.23_f64;
        let mut segs = Vec::new();
        for sweep in [0.7_f64, 1.1, 2., TAU - 3.8] {
            let end = start + sweep;
            let mid = start + sweep * 0.5;
            let w = (sweep * 0.5).cos();
            let point = |t: f64| center + Vec2::new(7. * t.cos(), 3. * t.sin());
            segs.push(Seg2::Conic { a: point(start), apex: center + Vec2::new(7. * mid.cos() / w, 3. * mid.sin() / w), b: point(end), w });
            start = end;
        }
        let (min, max) = outer_bounds(&segs, &Budget::new(), Vec2::new(1., 0.)).unwrap();
        assert!((min.x - 6.).abs() < 1e-12 && (max.x - 20.).abs() < 1e-12, "{min:?} {max:?}");
        assert!((min.y + 7.).abs() < 1e-12 && (max.y + 1.).abs() < 1e-12, "{min:?} {max:?}");
    }

    #[test]
    fn cubic_and_high_degree_native_bounds_use_derivative_extrema() {
        let cubic = Seg2::Cubic { p0: Vec2::ZERO, p1: Vec2::new(1., 2.), p2: Vec2::new(2., 2.), p3: Vec2::new(3., 0.) };
        let mut p = [Vec2::ZERO; solidcore_record::MAX_BEZIER_CTRL];
        for (i, y) in [0., 2., 2., 2., 0.].into_iter().enumerate() {
            p[i] = Vec2::new(i as f64, y);
        }
        for (segment, expected_x, expected_y) in [(cubic, 3., 1.5), (Seg2::Bezier { n: 4, p }, 4., 1.75)] {
            let (min, max) = outer_bounds(&[segment], &Budget::new(), Vec2::new(1., 0.)).unwrap();
            assert_eq!(min, Vec2::ZERO);
            assert!((max.x - expected_x).abs() < 1e-12 && (max.y - expected_y).abs() < 1e-12, "{max:?}");
        }
    }
}

#[cfg(test)]
mod displayed_curve_tests {
    use super::*;

    fn kernel_test(f: impl FnOnce() + Send + 'static) {
        std::thread::Builder::new()
            .stack_size(solidcraft_kernel::KERNEL_STACK)
            .spawn(move || {
                solidcraft_kernel::start();
                f();
            })
            .unwrap()
            .join()
            .unwrap();
    }

    #[test]
    fn extended_native_line_subtracts_only_the_original_parameter_span() {
        kernel_test(|| {
            let source = Seg2::Line { a: Vec2::new(40., 30.), b: Vec2::new(0., 30.) };
            let expected = source.split_at(0.5).1;
            // The same preserved edge can arrive with an opposite native
            // parameterization and a different underlying line interval.
            for preserved in [source.split_at(0.5).0, source.reversed().split_at(0.5).1] {
                let runs = subtract_preserved_indexed(&[source], &[preserved], 1e-9, &Arc::new(Budget::new()), 3).unwrap();
                assert_eq!(runs, vec![(vec![expected], [false, true])]);
            }
        });
    }

    #[test]
    fn preserved_union_handles_different_segmentation_and_keeps_separate_runs() {
        kernel_test(|| {
            let curve = Seg2::Line { a: Vec2::ZERO, b: Vec2::new(10., 0.) };
            let (a, b) = curve.split_at(0.4);
            let (p, q) = curve.part(0.2, 0.8).split_at(0.5);
            let budget = Arc::new(Budget::new());
            let runs = subtract_preserved_indexed(&[a, b], &[q.reversed(), p.reversed()], 1e-9, &budget, 6).unwrap();
            assert_eq!(runs.len(), 2);
            assert_eq!(runs[0].1, [true, false]);
            assert_eq!(runs[1].1, [false, true]);
            for ((run, _), expected) in runs.iter().zip([curve.part(0., 0.2), curve.part(0.8, 1.)]) {
                assert_eq!(run.len(), 1);
                assert!(net_bound(&run[0], [0., 1.], &expected, [0., 1.], false, 1e-9));
            }
            assert!(subtract_preserved_indexed(&[a, b], &[curve.reversed()], 1e-9, &budget, 3).unwrap().is_empty());
            let apart = Seg2::Line { a: Vec2::new(0., 5.), b: Vec2::new(10., 5.) };
            assert_eq!(subtract_preserved_indexed(&[a, b], &[apart], 1e-9, &budget, 5).unwrap(), vec![(vec![a, b], [true, true])]);
        });
    }

    #[test]
    fn exact_curved_subspans_keep_source_controls_and_directed_parameters() {
        kernel_test(|| {
            let mut p = [Vec2::ZERO; solidcore_record::MAX_BEZIER_CTRL];
            for (i, y) in [0., 3., 5., 3., 0.].into_iter().enumerate() {
                p[i] = Vec2::new(i as f64 * 2., y);
            }
            let curves = [
                Seg2::Arc { center: Vec2::new(2., 3.), radius: 5., start: 0.2, sweep: 2. },
                Seg2::Conic { a: Vec2::ZERO, apex: Vec2::new(4., 7.), b: Vec2::new(8., 0.), w: 0.8 },
                Seg2::Cubic { p0: Vec2::ZERO, p1: Vec2::new(2., 5.), p2: Vec2::new(6., 5.), p3: Vec2::new(8., 0.) },
                Seg2::Bezier { n: 4, p },
                Seg2::Bezier { n: 1, p },
                Seg2::Bezier { n: 2, p },
                Seg2::Bezier { n: 3, p },
            ];
            for curve in curves {
                for source in [curve, curve.reversed()] {
                    let preserved = source.part(0.25, 0.75).reversed();
                    let runs = subtract_preserved_indexed(&[source], &[preserved], 1e-8, &Arc::new(Budget::new()), 4).unwrap();
                    assert_eq!(runs.len(), 2, "{source:?}");
                    assert_eq!(runs[0].1, [true, false]);
                    assert_eq!(runs[1].1, [false, true]);
                    for ((run, _), expected) in runs.iter().zip([source.part(0., 0.25), source.part(0.75, 1.)]) {
                        assert_eq!(run.len(), 1);
                        let actual = &run[0];
                        assert_eq!(std::mem::discriminant(actual), std::mem::discriminant(&source));
                        assert!(actual.start().dist(expected.start()) <= 1e-8, "{actual:?} {expected:?}");
                        assert!(actual.end().dist(expected.end()) <= 1e-8, "{actual:?} {expected:?}");
                        if let (Seg2::Arc { center, radius, sweep, .. }, Seg2::Arc { center: c, radius: r, sweep: s, .. }) = (actual, expected) {
                            assert_eq!(*center, c);
                            assert_eq!(*radius, r);
                            assert!((sweep - s).abs() <= 1e-8);
                        } else {
                            assert!(net_bound(actual, [0., 1.], &expected, [0., 1.], false, 1e-8), "{actual:?} {expected:?}");
                        }
                    }
                }
            }
        });
    }

    #[test]
    fn chain_endpoint_flags_do_not_confuse_an_interior_return_to_the_start() {
        kernel_test(|| {
            let source = [Seg2::Line { a: Vec2::ZERO, b: Vec2::new(2., 0.) }, Seg2::Line { a: Vec2::new(2., 0.), b: Vec2::new(-2., 0.) }];
            let preserved = Seg2::Line { a: Vec2::ZERO, b: Vec2::new(1., 0.) };
            let runs = subtract_preserved_indexed(&source, &[preserved], 1e-9, &Arc::new(Budget::new()), 6).unwrap();
            assert_eq!(runs.len(), 2);
            assert_eq!(runs[0].1, [false, false]);
            assert_eq!(runs[1].0[0].start(), source[0].start());
            assert_eq!(runs[1].1, [false, true]);
        });
    }

    #[test]
    fn unproved_preserved_run_is_an_error_not_removed_or_kept_geometry() {
        kernel_test(|| {
            let source = Seg2::Cubic { p0: Vec2::ZERO, p1: Vec2::new(0., 5.), p2: Vec2::new(5., 5.), p3: Vec2::new(5., 0.) };
            let chord = Seg2::Line { a: source.start(), b: source.end() };
            let result = subtract_preserved_indexed(&[source], &[chord], 1e-6, &Arc::new(Budget::new()), 4);
            assert!(matches!(result, Err(Error::Geometry(message)) if message.contains("unproved")));
        });
    }

    #[test]
    fn preserved_subtraction_checks_capacity_cancellation_and_unclamped_splits() {
        let source = Seg2::Line { a: Vec2::ZERO, b: Vec2::new(10., 0.) };
        let budget = Arc::new(Budget::new());
        assert!(matches!(subtract_preserved_indexed(&[source], &[], 1e-9, &budget, 1), Err(Error::Limit(_))));
        assert!(matches!(subtract_preserved_indexed(&[source], &[], f64::NAN, &budget, 2), Err(Error::Geometry(_))));
        let mut run = Vec::new();
        let mut count = 1;
        assert!(matches!(push_source_part(&mut run, &mut count, &source, [0., Seg2::MIN_SPLIT * 0.5], &budget, 2), Err(Error::Geometry(_))));
        assert!(run.is_empty());
        assert_eq!(count, 1);
        assert!(matches!(push_source_part(&mut run, &mut count, &source, [0., 1.], &budget, 1), Err(Error::Limit(_))));
        assert!(run.is_empty());
        kernel_test(move || {
            let budget = Arc::new(Budget::new());
            let preserved = source.part(0.2, 0.8);
            // Both retained runs need space, not just the first allocation.
            assert!(matches!(subtract_preserved_indexed(&[source], &[preserved], 1e-9, &budget, 3), Err(Error::Limit(_))));
            assert_eq!(subtract_preserved_indexed(&[source], &[preserved], 1e-9, &budget, 4).unwrap().len(), 2);
        });
        budget.over_limit.store(true, std::sync::atomic::Ordering::Relaxed);
        assert!(matches!(subtract_preserved_indexed(&[source], &[], 1e-9, &budget, 2), Err(Error::Limit(_))));
    }

    fn outline(segs: Vec<Seg2>, closed: bool) -> super::super::contours::Outline {
        super::super::contours::Outline {
            source_body: 0,
            result_body: 0,
            source_face: 0,
            component: 0,
            closed,
            segs,
            entries: vec![1],
            selected: 1,
            retained: 0,
            tolerance: 1e-5,
        }
    }

    fn material() -> Region2 {
        Region2 {
            outer: Loop2::polygon(&[Vec2::new(-10., -10.), Vec2::new(10., -10.), Vec2::new(10., 10.), Vec2::new(-10., 10.)]),
            holes: Vec::new(),
        }
    }

    fn gapped_material(asymmetric: bool) -> Region2 {
        let gap = 1e-7;
        let mut material = material();
        // The native face topology closes this loop. Its independently trimmed
        // bottom spans retain a read-scale gap, without repairing their controls.
        let left = Seg2::Line { a: Vec2::new(-10., -10.), b: Vec2::new(-gap, -10.) };
        let right = Seg2::Line { a: Vec2::new(if asymmetric { 2. * gap } else { gap }, -10.), b: Vec2::new(10., -10.) };
        material.outer.segs.splice(0..1, [left, right]);
        let (a, b) = material.outer.segs[2].split_at(0.27);
        material.outer.segs.splice(2..3, [a, b]);
        material
    }

    #[test]
    fn gapped_native_material_keeps_strict_whole_boundary_symmetry() {
        kernel_test(|| {
            let material = gapped_material(false);
            assert!(!material.outer.is_closed(1e-8));
            let unchanged = material.outer.segs.clone();
            let (report, _) = classify_group(std::slice::from_ref(&material), &[], [0., 1.], &Arc::new(Budget::new())).unwrap();
            assert!(report.symmetric);
            assert_eq!(report.tolerance_mm, 1e-9);
            assert_eq!(material.outer.segs, unchanged);
        });
    }

    #[test]
    fn asymmetric_native_gap_is_not_hidden_by_read_scale_or_material_fill() {
        kernel_test(|| {
            let material = gapped_material(true);
            let (report, _) = classify_group(&[material], &[], [0., 1.], &Arc::new(Budget::new())).unwrap();
            assert!(!report.symmetric);
            assert_eq!(report.tolerance_mm, 1e-9);
        });
    }

    #[test]
    fn boundary_bijection_reassigns_ambiguous_matches_without_reusing_components() {
        let budget = Arc::new(Budget::new());
        assert!(bijective_match(3, 3, &budget, |a, b| Ok([[true, true, false], [true, false, false], [false, true, true]][a][b])).unwrap());
        assert!(!bijective_match(3, 3, &budget, |a, b| Ok([[true, false, false], [true, false, false], [false, true, true]][a][b])).unwrap());
    }

    #[test]
    fn differently_segmented_open_rational_curve_preserves_display_symmetry() {
        kernel_test(|| {
            let curve = Seg2::Conic { a: Vec2::new(-5., 0.), apex: Vec2::new(0., 7.), b: Vec2::new(5., 0.), w: 0.8 };
            let (a, b) = curve.split_at(0.27);
            let (report, span) = classify_group(&[material()], &[outline(vec![a, b], false)], [0., 1.], &Arc::new(Budget::new())).unwrap();
            assert!(report.symmetric);
            assert_eq!(span, [-10., 10.]);
        });
    }

    #[test]
    fn asymmetric_open_display_line_is_not_hidden_by_symmetric_material_fill() {
        kernel_test(|| {
            let lines = vec![Seg2::Line { a: Vec2::new(2., 2.), b: Vec2::new(4., 3.) }];
            let (report, _) = classify_group(&[material()], &[outline(lines, false)], [0., 1.], &Arc::new(Budget::new())).unwrap();
            assert!(!report.symmetric);
        });
    }

    #[test]
    fn asymmetric_closed_display_contour_is_not_hidden_by_symmetric_material_fill() {
        kernel_test(|| {
            let ring = Loop2::circle(Vec2::new(3., 0.), 1.);
            let (report, _) = classify_group(&[material()], &[outline(ring.segs, true)], [0., 1.], &Arc::new(Budget::new())).unwrap();
            assert!(!report.symmetric);
        });
    }

    #[test]
    fn whole_open_polynomial_certificate_covers_different_native_subdivision() {
        kernel_test(|| {
            let curve = Seg2::Cubic { p0: Vec2::new(-4., 0.), p1: Vec2::new(-2., 5.), p2: Vec2::new(2., 5.), p3: Vec2::new(4., 0.) };
            let (a, b) = curve.split_at(0.37);
            let budget = Arc::new(Budget::new());
            assert!(covered(&[curve], &[b.reversed(), a.reversed()], 1e-9, &budget).unwrap());
            assert!(covered(&[a, b], &[curve.reversed()], 1e-9, &budget).unwrap());
        });
    }
}
