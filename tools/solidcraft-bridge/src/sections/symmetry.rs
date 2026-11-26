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
    let difference = watch::watching(budget.clone(), || {
        solidcraft_kernel::planar_regions_boolean(
            std::slice::from_ref(region),
            std::slice::from_ref(&reflected),
            solidcraft_kernel::BoolOp::Cut,
            tolerance_mm,
        )
    })
    .map_err(|e| {
        if budget.check().is_err() {
            Error::Limit("section symmetry boolean work/deadline")
        } else {
            Error::Geometry(format!("section cap reflection difference: {e}"))
        }
    })?;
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
