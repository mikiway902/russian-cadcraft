use cadcraft_model_worker::{Error, Worker};
use serde_json::{Value, json};
use solidcore_record::{Loop2, Plane, Region2, Seg2, Vec2, Vec3};
use solidcraft_geom::{Loop2Geom, Seg2Geom, Vec2Geom, Vec3Geom, hlr};
use solidcraft_kernel::{Body, BoolOp, ExportBody, StepHeader, history::FaceOrigin};
use std::{
    fs,
    path::PathBuf,
    sync::atomic::{AtomicU64, Ordering},
};

static SERIAL: AtomicU64 = AtomicU64::new(0);

struct Fixture(PathBuf);
impl Fixture {
    fn new() -> Self {
        let path = std::env::temp_dir().join(format!("cadcraft-section-{}-{}", std::process::id(), SERIAL.fetch_add(1, Ordering::Relaxed)));
        fs::create_dir(&path).unwrap();
        Self(path)
    }
    fn load(&self, bodies: &[(&str, &Body)]) -> (Worker, Value) {
        let exports: Vec<_> = bodies.iter().map(|(name, body)| ExportBody { name: (*name).into(), body, color: None }).collect();
        let step = solidcraft_kernel::step_export_bodies(&exports, &StepHeader { file_name: "sections.step".into(), ..Default::default() }).unwrap();
        let path = self.0.join("sections.step");
        fs::write(&path, step).unwrap();
        let mut worker = Worker::new(vec![self.0.clone()]).unwrap();
        let loaded = worker.call("v1.load", json!({"path":path})).unwrap();
        (worker, loaded)
    }
}
impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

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

fn query(loaded: &Value, z: f64, side: &str) -> Value {
    json!({"source_sha256":loaded["source"]["sha256"],"plane":{"origin":[0,0,z],"normal":[0,0,1]},
        "kept_side":side,"direction":if side == "positive" { [0,0,1] } else { [0,0,-1] },"up":[0,1,0]})
}

fn assert_symmetry(section: &Value, axis: [f64; 2], symmetric: bool) {
    let report = &section["section"]["symmetry"];
    assert_eq!(report.as_object().unwrap().len(), 4, "{section}");
    assert_eq!(report["axis"], json!(axis));
    assert_eq!(report["symmetric"], symmetric, "{section}");
    assert!(report["center"].as_array().unwrap().iter().all(|v| v.as_f64().is_some_and(|v| v.is_finite() && v.abs() <= 1e6)));
    assert!((1e-9..=1e-6).contains(&report["tolerance_mm"].as_f64().unwrap()));
}

fn ellipse(center: Vec2, rx: f64, ry: f64, split_quadrant: usize) -> Loop2 {
    let cardinals = [Vec2::new(rx, 0.), Vec2::new(0., ry), Vec2::new(-rx, 0.), Vec2::new(0., -ry)];
    let apexes = [Vec2::new(rx, ry), Vec2::new(-rx, ry), Vec2::new(-rx, -ry), Vec2::new(rx, -ry)];
    let mut segs = Vec::new();
    for i in 0..4 {
        let conic = Seg2::Conic { a: center + cardinals[i], apex: center + apexes[i], b: center + cardinals[(i + 1) % 4], w: 0.5_f64.sqrt() };
        if i == split_quadrant {
            let (a, b) = conic.split_at(0.27);
            segs.extend([a, b]);
        } else {
            segs.push(conic);
        }
    }
    Loop2 { segs }
}

fn annulus() -> Body {
    let outer = solidcraft_kernel::cylinder(Vec3::ZERO, Vec3::Z, 5.0, 20.0).unwrap();
    let bore = solidcraft_kernel::cylinder(Vec3::new(0., 0., -1.), Vec3::Z, 2.0, 22.0).unwrap();
    solidcraft_kernel::boolean(&outer, &bore, BoolOp::Cut).unwrap().unwrap()
}

fn geometry_snapshot(worker: &mut Worker, loaded: &Value) -> Value {
    let view = worker.call("v1.view", json!({"source_sha256":loaded["source"]["sha256"],"direction":[1,1,1],"up":[0,0,1]})).unwrap();
    json!({"lines":view["drawing"]["lines"],"unsupported":view["drawing"]["unsupported"],"quality":view["quality"],
        "references":worker.call("v1.references",json!({"source_sha256":loaded["source"]["sha256"]})).unwrap()})
}

#[test]
fn annular_cap_keeps_exact_hole_history_and_source_immutable() {
    kernel_test(|| {
        let fixture = Fixture::new();
        let annulus = annulus();
        let (mut worker, loaded) = fixture.load(&[("annulus", &annulus)]);
        let before = geometry_snapshot(&mut worker, &loaded);
        let section = worker.call("v1.section", query(&loaded, 10., "positive")).unwrap();
        assert_eq!(section["protocol"], "cadcraft-section/3");
        assert!(section["section"].as_object().unwrap().contains_key("symmetry"));
        assert!(section["section"]["symmetry"].is_null());
        assert_eq!(section["section"]["status"], "nonempty");
        assert_eq!(section["section"]["bodies"][0]["source_body"], 0);
        assert_eq!(section["section"]["bodies"][0]["result_body"], 0);
        assert_eq!(section["section"]["bodies"][0]["status"], "cut");
        let caps = section["section"]["caps"].as_array().unwrap();
        assert_eq!(caps.len(), 1, "{section}");
        let region: Region2 = serde_json::from_value(caps[0]["region"].clone()).unwrap();
        assert_eq!(region.holes.len(), 1);
        assert!((region.outer.signed_area() - 25. * std::f64::consts::PI).abs() < 1e-5);
        assert!((region.holes[0].signed_area() + 4. * std::f64::consts::PI).abs() < 1e-5);
        for ring in region.loops() {
            assert!(ring.is_closed(1e-5));
            assert!(ring.segs.iter().all(|seg| matches!(seg, Seg2::Arc { .. } | Seg2::Conic { .. })), "caps must not be polygonized: {region:?}");
        }
        let origins: Vec<FaceOrigin> = serde_json::from_value(caps[0]["provenance"]["face_origins"].clone()).unwrap();
        assert!(!origins.is_empty() && origins.iter().all(|origin| matches!(origin, FaceOrigin::Face { operand: 1, .. })));
        assert_eq!(caps[0]["provenance"]["topology_identity"], "section_result_local_only");
        for axis in [[1., 0.], [0., 1.], [0.6, 0.8]] {
            let mut request = query(&loaded, 10., "positive");
            request["symmetry_axis"] = json!(axis);
            let reflected = worker.call("v1.section", request).unwrap();
            assert_symmetry(&reflected, axis, true);
            assert_eq!(reflected["section"]["caps"], section["section"]["caps"]);
            assert_eq!(reflected["quality"], section["quality"]);
        }
        let mut null_request = query(&loaded, 10., "positive");
        null_request["symmetry_axis"] = Value::Null;
        assert!(worker.call("v1.section", null_request).unwrap()["section"]["symmetry"].is_null());
        // Strict mode must preserve the ordinary HLR acceptance policy, never hide uncertainty.
        let mut strict = query(&loaded, 10., "positive");
        strict["require_analytic"] = json!(true);
        if section["quality"]["analytic_complete"] == true {
            let accepted = worker.call("v1.section", strict).unwrap();
            assert_eq!(accepted["section"]["caps"], section["section"]["caps"]);
        } else {
            assert!(matches!(worker.call("v1.section", strict), Err(Error::Geometry(_))));
        }
        assert_eq!(geometry_snapshot(&mut worker, &loaded), before);
    });
}

#[test]
fn tangent_and_complete_removal_never_reuse_old_caps_or_body() {
    kernel_test(|| {
        let fixture = Fixture::new();
        let body = solidcraft_kernel::cylinder(Vec3::ZERO, Vec3::Z, 5., 20.).unwrap();
        let (mut worker, loaded) = fixture.load(&[("cylinder", &body)]);
        let before = geometry_snapshot(&mut worker, &loaded);
        let actual_cut = worker.call("v1.section", query(&loaded, 10., "positive")).unwrap();
        assert!(!actual_cut["section"]["caps"].as_array().unwrap().is_empty());
        for (z, side) in [(0., "positive"), (20., "negative")] {
            let mut request = query(&loaded, z, side);
            request["symmetry_axis"] = json!([0, 1]);
            let touching = worker.call("v1.section", request).unwrap();
            assert!(touching["section"]["symmetry"].is_null());
            assert_eq!(touching["section"]["status"], "nonempty");
            assert!(touching["section"]["caps"].as_array().unwrap().is_empty(), "original coplanar face is not a cut: {touching}");
            assert_eq!(touching["section"]["bodies"][0]["status"], "retained");
        }
        let mut request = query(&loaded, 21., "positive");
        request["symmetry_axis"] = json!([0, 1]);
        let removed = worker.call("v1.section", request).unwrap();
        assert!(removed["section"]["symmetry"].is_null());
        assert_eq!(removed["section"]["status"], "empty");
        assert_eq!(removed["section"]["bodies"][0]["status"], "removed");
        assert!(removed["section"]["bodies"][0]["result_body"].is_null());
        assert!(removed["section"]["caps"].as_array().unwrap().is_empty());
        assert!(removed["drawing"]["lines"].as_array().unwrap().is_empty());
        assert!(removed["prepare_reports"].as_array().unwrap().is_empty());
        assert_eq!(geometry_snapshot(&mut worker, &loaded), before);
    });
}

#[test]
fn oblique_plane_retains_native_curves_without_fitting_or_source_mutation() {
    kernel_test(|| {
        let fixture = Fixture::new();
        let body = solidcraft_kernel::cylinder(Vec3::ZERO, Vec3::Z, 5., 20.).unwrap();
        let (mut worker, loaded) = fixture.load(&[("cylinder", &body)]);
        let before = geometry_snapshot(&mut worker, &loaded);
        let request = json!({"source_sha256":loaded["source"]["sha256"],"plane":{"origin":[0,0,10],"normal":[1,0,1]},
            "kept_side":"positive","direction":[1,0,1],"up":[0,1,0]});
        let section = worker.call("v1.section", request).unwrap();
        let caps = section["section"]["caps"].as_array().unwrap();
        assert_eq!(caps.len(), 1, "a through-cut cannot silently lose its cap: {section}");
        let region: Region2 = serde_json::from_value(caps[0]["region"].clone()).unwrap();
        let view = hlr::View::new(Vec3::new(1., 0., 1.), Vec3::Y).unwrap();
        let normal = Vec3::new(1., 0., 1.).normalized().unwrap();
        assert!(region.outer.is_closed(1e-6));
        assert!((region.outer.signed_area() - 25. * std::f64::consts::PI * 2_f64.sqrt()).abs() < 1e-4);
        assert!(region.outer.segs.iter().all(|s| !matches!(s, Seg2::Line { .. })), "cap must not be polygonized: {region:?}");
        for segment in &region.outer.segs {
            for t in [0., 0.25, 0.5, 0.75, 1.] {
                let p = segment.point_at(t);
                let world = view.x * p.x + view.y * p.y + normal * (10. / 2_f64.sqrt());
                assert!((world.x * world.x + world.y * world.y - 25.).abs() < 1e-4, "{world:?}");
                assert!((world.x + world.z - 10.).abs() < 1e-8);
            }
        }
        assert_eq!(geometry_snapshot(&mut worker, &loaded), before);
    });
}

#[test]
fn inclined_native_cylinder_cap_preserves_world_profile_for_both_kept_sides() {
    kernel_test(|| {
        let fixture = Fixture::new();
        let path = fixture.0.join("inclined.sc");
        fs::write(&path, include_bytes!("../../../tests/fixtures/models/off-centre-inclined-cylinder.sc")).unwrap();
        let mut worker = Worker::new(vec![fixture.0.clone()]).unwrap();
        let loaded = worker.call("v1.load", json!({"path":path})).unwrap();
        let before = geometry_snapshot(&mut worker, &loaded);
        for side in ["positive", "negative"] {
            let mut request = query(&loaded, 20., side);
            request["symmetry_axis"] = json!([0, 1]);
            let section = worker.call("v1.section", request).unwrap();
            assert_symmetry(&section, [0., 1.], true);
            let caps = section["section"]["caps"].as_array().unwrap();
            assert_eq!(caps.len(), 1);
            let region: Region2 = serde_json::from_value(caps[0]["region"].clone()).unwrap();
            assert!(region.holes.is_empty());
            assert!(region.outer.is_closed(1e-6));
            assert!((region.outer.signed_area() - 31.25 * std::f64::consts::PI).abs() < 1e-4);
            assert!(region.outer.segs.iter().all(|s| !matches!(s, Seg2::Line { .. })), "no tessellated ellipse: {region:?}");
            let direction = if side == "positive" { Vec3::Z } else { -Vec3::Z };
            let view = hlr::View::new(direction, Vec3::Y).unwrap();
            let center: [f64; 2] = serde_json::from_value(section["section"]["symmetry"]["center"].clone()).unwrap();
            assert!((center[0] - view.x.dot(Vec3::new(15., 0., 20.))).abs() < 1e-8);
            assert!((center[1] - view.y.dot(Vec3::new(15., 0., 20.))).abs() < 1e-8);
            for segment in &region.outer.segs {
                for t in [0., 0.25, 0.5, 0.75, 1.] {
                    let p = segment.point_at(t);
                    let world = view.x * p.x + view.y * p.y + Vec3::new(0., 0., 20.);
                    assert!(((0.8 * world.x - 0.6 * world.z).powi(2) + world.y.powi(2) - 25.).abs() < 1e-4, "{world:?}");
                }
            }
            let mut diagonal = query(&loaded, 20., side);
            diagonal["symmetry_axis"] = json!([0.6, 0.8]);
            assert_symmetry(&worker.call("v1.section", diagonal).unwrap(), [0.6, 0.8], false);
        }
        assert_eq!(geometry_snapshot(&mut worker, &loaded), before);
    });
}

#[test]
fn result_mapping_preserves_original_indices_for_removed_retained_and_excluded_bodies() {
    kernel_test(|| {
        let fixture = Fixture::new();
        let removed = solidcraft_kernel::box_solid(Vec3::new(0., 0., -10.), Vec3::new(4., 4., -5.)).unwrap();
        let crossing = solidcraft_kernel::box_solid(Vec3::new(10., 0., -5.), Vec3::new(14., 4., 5.)).unwrap();
        let retained = solidcraft_kernel::box_solid(Vec3::new(20., 0., 5.), Vec3::new(24., 4., 10.)).unwrap();
        let excluded = solidcraft_kernel::box_solid(Vec3::new(30., 0., -5.), Vec3::new(34., 4., 5.)).unwrap();
        let (mut worker, loaded) = fixture.load(&[("removed", &removed), ("crossing", &crossing), ("retained", &retained), ("excluded", &excluded)]);
        let input = loaded["bodies"].as_array().unwrap();
        let index = |name: &str| input.iter().position(|body| body["name"] == name).unwrap();
        let mut request = query(&loaded, 0., "positive");
        request["exclude_bodies"] = json!([index("excluded")]);
        let section = worker.call("v1.section", request).unwrap();
        let dispositions = section["section"]["bodies"].as_array().unwrap();
        assert_eq!(dispositions.len(), input.len());
        for (i, disposition) in dispositions.iter().enumerate() {
            assert_eq!(disposition["source_body"], i);
            assert_eq!(disposition["source_placement"], i);
        }
        assert_eq!(dispositions[index("removed")]["status"], "removed");
        assert_eq!(dispositions[index("excluded")]["status"], "excluded");
        assert!(dispositions[index("removed")]["result_body"].is_null());
        assert!(dispositions[index("excluded")]["result_body"].is_null());
        assert_eq!(dispositions[index("crossing")]["status"], "cut");
        assert_eq!(dispositions[index("retained")]["status"], "retained");
        let results: Vec<_> = dispositions.iter().filter_map(|item| item["result_body"].as_u64()).collect();
        assert_eq!(results, vec![0, 1]);
        assert_eq!(section["section"]["caps"][0]["source_body"], index("crossing"));
        for line in section["drawing"]["lines"].as_array().unwrap() {
            let placement = line["placement"].as_u64().unwrap();
            assert!(results.contains(&placement));
        }
        // Omitting all bodies is an explicit empty scene, not a request for the cached full view.
        let mut all_excluded = query(&loaded, 0., "positive");
        all_excluded["exclude_bodies"] = json!((0..input.len()).collect::<Vec<_>>());
        let empty = worker.call("v1.section", all_excluded).unwrap();
        assert_eq!(empty["section"]["status"], "empty");
        assert!(empty["drawing"]["lines"].as_array().unwrap().is_empty());
        assert!(empty["section"]["bodies"].as_array().unwrap().iter().all(|body| body["status"] == "excluded"));
    });
}

#[test]
fn hostile_section_parameters_and_failed_calls_are_atomic() {
    kernel_test(|| {
        let fixture = Fixture::new();
        let body = annulus();
        let (mut worker, loaded) = fixture.load(&[("annulus", &body)]);
        let before = geometry_snapshot(&mut worker, &loaded);
        let valid = query(&loaded, 10., "positive");
        let mut stale = valid.clone();
        stale["source_sha256"] = json!("0".repeat(64));
        assert!(matches!(worker.call("v1.section", stale), Err(Error::StaleModel)));
        let mut cases = Vec::new();
        for normal in [json!([0, 0, 0]), json!([1e7, 0, 1]), json!([null, 0, 1])] {
            let mut case = valid.clone();
            case["plane"]["normal"] = normal;
            cases.push(case);
        }
        for direction in [json!([0, 0, -1]), json!([1, 0, 1]), json!([0, 0, 0])] {
            let mut case = valid.clone();
            case["direction"] = direction;
            cases.push(case);
        }
        for axis in [json!([0, 0]), json!([0, 2]), json!([1, 1]), json!([null, 1]), json!([0]), json!([0, 1, 0]), json!([1e300, 0])] {
            let mut case = valid.clone();
            case["symmetry_axis"] = axis;
            cases.push(case);
        }
        for indices in [json!([0, 0]), json!([1]), json!([-1])] {
            let mut case = valid.clone();
            case["exclude_bodies"] = indices;
            cases.push(case);
        }
        let mut case = valid.clone();
        case["plane"]["origin"] = json!([0, 0, 1e7]);
        cases.push(case);
        let mut case = valid.clone();
        case["kept_side"] = json!("nearest");
        cases.push(case);
        let mut case = valid.clone();
        case["plane"]["extra"] = json!(true);
        cases.push(case);
        for case in cases {
            assert!(matches!(worker.call("v1.section", case), Err(Error::Parameters(_))));
        }
        assert_eq!(geometry_snapshot(&mut worker, &loaded), before);
        let cap = worker.call("v1.section", valid).unwrap();
        assert_eq!(cap["section"]["caps"][0]["region"]["holes"].as_array().unwrap().len(), 1);
    });
}

#[test]
fn native_suppression_and_world_placements_do_not_renumber_source_bodies() {
    kernel_test(|| {
        use solidcraft_doc::{Dir, Document, FeatureKind, Operation, point_expr, rigid};
        let fixture = Fixture::new();
        let mut doc = Document::new("Native section placement mapping");
        let component = doc.add_component(Some("Part"), 0).unwrap();
        let mut features = Vec::new();
        for name in ["Suppressed producer", "Live cylinder"] {
            let feature = doc
                .add_feature(
                    FeatureKind::Cylinder {
                        base: point_expr(Vec3::ZERO),
                        axis: Dir(Vec3::Z),
                        radius: "5".into(),
                        height: "20".into(),
                        operation: Operation::NewBody,
                        references: vec![],
                    },
                    Some(name),
                )
                .unwrap();
            let item = doc.features.iter_mut().find(|item| item.id == feature).unwrap();
            item.component = component;
            item.body_names = vec![name.into()];
            features.push(feature);
        }
        doc.features.iter_mut().find(|item| item.id == features[0]).unwrap().suppressed = true;
        let first = doc.occurrences.iter_mut().find(|item| item.component == component).unwrap();
        first.transform = rigid(Vec3::new(0., 0., -30.), Vec3::ZERO, Vec3::Z, 0.);
        doc.add_occurrence(component, 0, rigid(Vec3::new(0., 0., 0.), Vec3::ZERO, Vec3::Z, 0.)).unwrap();
        let path = fixture.0.join("placed.sc");
        fs::write(&path, doc.to_json()).unwrap();
        let mut worker = Worker::new(vec![fixture.0.clone()]).unwrap();
        let loaded = worker.call("v1.load", json!({"path":path})).unwrap();
        let bodies = loaded["bodies"].as_array().unwrap();
        assert_eq!(bodies.len(), 2);
        assert!(loaded["features"].as_array().unwrap().iter().any(|item| item["suppressed"] == true));
        assert!(bodies.iter().all(|body| body["native_identity"]["feature"] == features[1]));
        let before = geometry_snapshot(&mut worker, &loaded);
        let section = worker.call("v1.section", query(&loaded, 10., "positive")).unwrap();
        let dispositions = section["section"]["bodies"].as_array().unwrap();
        let removed = dispositions.iter().find(|body| body["status"] == "removed").unwrap();
        let cut = dispositions.iter().find(|body| body["status"] == "cut").unwrap();
        let removed_source = removed["source_body"].as_u64().unwrap() as usize;
        let cut_source = cut["source_body"].as_u64().unwrap() as usize;
        assert_ne!(removed_source, cut_source);
        assert_ne!(bodies[removed_source]["native_identity"]["occurrence_path"], bodies[cut_source]["native_identity"]["occurrence_path"]);
        assert_eq!(cut["result_body"], 0);
        assert!(removed["result_body"].is_null());
        assert_eq!(section["section"]["caps"][0]["source_body"], cut_source);
        assert_eq!(section["section"]["caps"][0]["result_body"], 0);
        assert!(section["drawing"]["lines"].as_array().unwrap().iter().all(|line| line["placement"] == 0));
        assert_eq!(geometry_snapshot(&mut worker, &loaded), before);
    });
}

#[test]
fn original_coplanar_step_face_is_not_a_cut_cap() {
    kernel_test(|| {
        let fixture = Fixture::new();
        let crossing = solidcraft_kernel::box_solid(Vec3::new(-10., 0., 0.), Vec3::new(10., 10., 5.)).unwrap();
        let touching = solidcraft_kernel::box_solid(Vec3::new(0., 0., 0.), Vec3::new(10., 10., 10.)).unwrap();
        let step = solidcraft_kernel::boolean(&crossing, &touching, BoolOp::Union).unwrap().unwrap();
        let (mut worker, loaded) = fixture.load(&[("stepped block", &step)]);
        let section = worker
            .call(
                "v1.section",
                json!({"source_sha256":loaded["source"]["sha256"],
            "plane":{"origin":[0,0,0],"normal":[1,0,0]},"kept_side":"positive","direction":[1,0,0],"up":[0,0,1]}),
            )
            .unwrap();
        let regions: Vec<Region2> =
            section["section"]["caps"].as_array().unwrap().iter().map(|cap| serde_json::from_value(cap["region"].clone()).unwrap()).collect();
        let area: f64 = regions.iter().map(|region| region.outer.signed_area() + region.holes.iter().map(Loop2Geom::signed_area).sum::<f64>()).sum();
        assert!((area - 50.).abs() < 1e-6, "only the crossed lower step is cut, not the original upper face: {section}");
    });
}

#[test]
fn selected_open_body_rejects_whole_section_and_exclusion_is_explicit() {
    kernel_test(|| {
        use solidcore_record::{Plane, Vec2};
        let fixture = Fixture::new();
        let solid = solidcraft_kernel::cylinder(Vec3::ZERO, Vec3::Z, 5., 20.).unwrap();
        let sheet =
            solidcraft_kernel::extrude_sheet(&Plane::XY, &[vec![Seg2::Line { a: Vec2::new(20., 0.), b: Vec2::new(30., 0.) }]], 0., 20.).unwrap();
        let (mut worker, loaded) = fixture.load(&[("closed cylinder", &solid), ("open sheet", &sheet)]);
        let bodies = loaded["bodies"].as_array().unwrap();
        let open = bodies.iter().position(|body| body["closed"] == false).unwrap();
        let before = geometry_snapshot(&mut worker, &loaded);
        let error = worker.call("v1.section", query(&loaded, 10., "positive")).unwrap_err();
        assert!(matches!(&error,Error::Geometry(reason) if reason.contains("open, refused or mesh-only")));
        assert_eq!(geometry_snapshot(&mut worker, &loaded), before, "a late geometry refusal must not publish an earlier body's partial cut");
        let mut excluded = query(&loaded, 10., "positive");
        excluded["exclude_bodies"] = json!([open]);
        let result = worker.call("v1.section", excluded).unwrap();
        assert_eq!(result["section"]["bodies"][open]["status"], "excluded");
        assert!(result["section"]["bodies"][open]["result_body"].is_null());
        let caps = result["section"]["caps"].as_array().unwrap();
        assert_eq!(caps.len(), 1);
        assert_ne!(caps[0]["source_body"], open);
        assert_eq!(geometry_snapshot(&mut worker, &loaded), before);
    });
}

#[test]
fn differently_segmented_conic_outer_and_hole_keep_material_symmetry() {
    kernel_test(|| {
        let fixture = Fixture::new();
        let profile = Region2 { outer: ellipse(Vec2::new(3., -4.), 8., 5., 0), holes: vec![ellipse(Vec2::new(3., -4.), 2., 1., 2).reversed()] };
        let body = solidcraft_kernel::extrude_planar_regions(&Plane { origin: Vec3::ZERO, x: Vec3::X, y: Vec3::Y }, &[profile], 0., 20.).unwrap();
        let (mut worker, loaded) = fixture.load(&[("elliptical ring", &body)]);
        let before = geometry_snapshot(&mut worker, &loaded);
        for side in ["positive", "negative"] {
            let mut request = query(&loaded, 10., side);
            request["symmetry_axis"] = json!([0, 1]);
            let section = worker.call("v1.section", request).unwrap();
            assert_symmetry(&section, [0., 1.], true);
            let caps = section["section"]["caps"].as_array().unwrap();
            assert_eq!(caps.len(), 1);
            let region: Region2 = serde_json::from_value(caps[0]["region"].clone()).unwrap();
            assert_eq!(region.holes.len(), 1);
            let area = region.outer.signed_area() + region.holes.iter().map(Loop2Geom::signed_area).sum::<f64>();
            // Native conic signed_area is numerical, not a symbolic integral.
            assert!((area - 38. * std::f64::consts::PI).abs() < 1e-4, "elliptical material area changed: {area}");
            let view = hlr::View::new(if side == "positive" { Vec3::Z } else { -Vec3::Z }, Vec3::Y).unwrap();
            let center: [f64; 2] = serde_json::from_value(section["section"]["symmetry"]["center"].clone()).unwrap();
            assert!((center[0] - view.x.dot(Vec3::new(3., -4., 10.))).abs() < 1e-8);
            assert!((center[1] - view.y.dot(Vec3::new(3., -4., 10.))).abs() < 1e-8);
        }
        assert_eq!(geometry_snapshot(&mut worker, &loaded), before);
    });
}

#[test]
fn off_axis_bore_and_asymmetric_outer_are_not_material_symmetric() {
    kernel_test(|| {
        let fixture = Fixture::new();
        let outer = solidcraft_kernel::cylinder(Vec3::ZERO, Vec3::Z, 5., 20.).unwrap();
        let bore = solidcraft_kernel::cylinder(Vec3::new(1., 1., -1.), Vec3::Z, 1., 22.).unwrap();
        let bored = solidcraft_kernel::boolean(&outer, &bore, BoolOp::Cut).unwrap().unwrap();
        let rectangle = solidcraft_kernel::box_solid(Vec3::ZERO, Vec3::new(10., 8., 20.)).unwrap();
        let corner = solidcraft_kernel::box_solid(Vec3::new(-1., -1., -1.), Vec3::new(3., 2., 21.)).unwrap();
        let notched = solidcraft_kernel::boolean(&rectangle, &corner, BoolOp::Cut).unwrap().unwrap();
        for (name, body, holes) in [("off-axis bore", &bored, 1), ("asymmetric outline", &notched, 0)] {
            let (mut worker, loaded) = fixture.load(&[(name, body)]);
            let before = geometry_snapshot(&mut worker, &loaded);
            let mut request = query(&loaded, 10., "positive");
            request["symmetry_axis"] = json!([1, 0]);
            let section = worker.call("v1.section", request).unwrap();
            assert_symmetry(&section, [1., 0.], false);
            let caps = section["section"]["caps"].as_array().unwrap();
            assert_eq!(caps.len(), 1);
            assert_eq!(caps[0]["region"]["holes"].as_array().unwrap().len(), holes);
            assert_eq!(geometry_snapshot(&mut worker, &loaded), before);
        }
    });
}

#[test]
fn multiple_caps_never_claim_a_single_region_symmetry() {
    kernel_test(|| {
        let fixture = Fixture::new();
        let a = solidcraft_kernel::cylinder(Vec3::ZERO, Vec3::Z, 2., 20.).unwrap();
        let b = solidcraft_kernel::cylinder(Vec3::new(10., 0., 0.), Vec3::Z, 2., 20.).unwrap();
        let (mut worker, loaded) = fixture.load(&[("a", &a), ("b", &b)]);
        let mut request = query(&loaded, 10., "positive");
        request["symmetry_axis"] = json!([0, 1]);
        let section = worker.call("v1.section", request).unwrap();
        assert_eq!(section["section"]["caps"].as_array().unwrap().len(), 2);
        assert!(section["section"].as_object().unwrap().contains_key("symmetry"));
        assert!(section["section"]["symmetry"].is_null());
    });
}

#[test]
fn oblique_triangle_symmetry_uses_directional_extrema_not_world_bbox_center() {
    kernel_test(|| {
        let fixture = Fixture::new();
        let along = Vec2::new(0.8, 0.6);
        let normal = Vec2::new(-0.6, 0.8);
        let origin = Vec2::new(13., -7.);
        let vertices = [origin, origin + along * 10. - normal * 3., origin + along * 10. + normal * 3.];
        let region =
            Region2 { outer: Loop2 { segs: (0..3).map(|i| Seg2::Line { a: vertices[i], b: vertices[(i + 1) % 3] }).collect() }, holes: vec![] };
        let body = solidcraft_kernel::extrude_planar_regions(&Plane { origin: Vec3::ZERO, x: Vec3::X, y: Vec3::Y }, &[region], 0., 20.).unwrap();
        let (mut worker, loaded) = fixture.load(&[("oblique triangular prism", &body)]);
        for side in ["positive", "negative"] {
            let view = hlr::View::new(if side == "positive" { Vec3::Z } else { -Vec3::Z }, Vec3::Y).unwrap();
            let world_axis = Vec3::new(along.x, along.y, 0.);
            let axis = [view.x.dot(world_axis), view.y.dot(world_axis)];
            let mut request = query(&loaded, 10., side);
            request["symmetry_axis"] = json!(axis);
            let result = worker.call("v1.section", request).unwrap();
            assert_symmetry(&result, axis, true);
            let center: [f64; 2] = serde_json::from_value(result["section"]["symmetry"]["center"].clone()).unwrap();
            let expected = origin + along * 5.;
            let world_center = Vec3::new(expected.x, expected.y, 10.);
            assert!((center[0] - view.x.dot(world_center)).abs() < 1e-8);
            assert!((center[1] - view.y.dot(world_center)).abs() < 1e-8);
        }
    });
}

fn native_fixture(name: &str) -> (Worker, Value) {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../tests/fixtures/models").canonicalize().unwrap();
    let mut worker = Worker::new(vec![root.clone()]).unwrap();
    let loaded = worker.call("v1.load", json!({"path":root.join(name)})).unwrap();
    (worker, loaded)
}

fn axial_query(loaded: &Value, origin: [f64; 3], normal: [f64; 3], side: &str) -> Value {
    let direction = if side == "positive" { normal } else { normal.map(|v| -v) };
    json!({"source_sha256":loaded["source"]["sha256"],"plane":{"origin":origin,"normal":normal},
        "kept_side":side,"direction":direction,"up":[0,1,0],"restore_axial_cavities":true})
}

fn material_area(response: &Value) -> f64 {
    response["section"]["caps"]
        .as_array()
        .unwrap()
        .iter()
        .map(|c| {
            let r: Region2 = serde_json::from_value(c["region"].clone()).unwrap();
            r.outer.signed_area() + r.holes.iter().map(Loop2Geom::signed_area).sum::<f64>()
        })
        .sum()
}

fn assert_contour_references(response: &Value) {
    let outlines = response["section"]["outlines"].as_array().unwrap();
    assert!(!outlines.is_empty(), "{response}");
    let mut referenced = vec![false; outlines.len()];
    for cap in response["section"]["caps"].as_array().unwrap() {
        let r: Region2 = serde_json::from_value(cap["region"].clone()).unwrap();
        let rings: Vec<_> = std::iter::once(&r.outer).chain(&r.holes).collect();
        let mut previous = None;
        for omission in cap["outline_omissions"].as_array().unwrap() {
            let li = omission["loop"].as_u64().unwrap() as usize;
            let lo = omission["start"].as_u64().unwrap() as usize;
            let hi = omission["end"].as_u64().unwrap() as usize;
            let oi = omission["outline"].as_u64().unwrap() as usize;
            assert!(lo < hi && hi <= rings[li].segs.len());
            assert!(previous.is_none_or(|(last_loop, last_end)| li > last_loop || (li == last_loop && lo >= last_end)));
            previous = Some((li, hi));
            referenced[oi] = true;
            for key in ["source_body", "source_placement", "result_body"] {
                assert_eq!(outlines[oi][key], cap[key]);
            }
        }
    }
    assert!(referenced.into_iter().all(|v| v), "{response}");
    for outline in outlines {
        let segs: Vec<Seg2> = serde_json::from_value(outline["segs"].clone()).unwrap();
        let tolerance = outline["provenance"]["planar_read_tolerance_mm"].as_f64().unwrap();
        for pair in segs.windows(2) {
            assert!((pair[0].end() - pair[1].start()).len() <= tolerance);
        }
        assert_eq!((segs[0].start() - segs.last().unwrap().end()).len() <= tolerance, outline["closed"].as_bool().unwrap());
        assert!(!outline["provenance"]["entry_faces"].as_array().unwrap().is_empty());
    }
}

#[test]
fn native_cross_bore_restores_full_circle_and_inclined_ellipse_both_sides_without_changing_material_or_source() {
    kernel_test(|| {
        let (mut worker, loaded) = native_fixture("axial-cross-bore.sc");
        let before = geometry_snapshot(&mut worker, &loaded);
        for side in ["positive", "negative"] {
            for tilt in [0., 0.2] {
                let mut request = axial_query(&loaded, [40., 0., 0.], [1., 0., tilt], side);
                let mut raw_request = request.clone();
                raw_request["restore_axial_cavities"] = json!(false);
                let raw = worker.call("v1.section", raw_request).unwrap();
                request["symmetry_axis"] = json!([0., 1.]);
                let restored = worker.call("v1.section", request).unwrap();
                assert_contour_references(&restored);
                assert_eq!(restored["quality"], raw["quality"]);
                assert_eq!(restored["drawing"]["lines"], raw["drawing"]["lines"]);
                assert!((material_area(&restored) - material_area(&raw)).abs() < 1e-6);
                assert!(restored["section"]["caps"].as_array().unwrap().len() > 1);
                let outlines = restored["section"]["outlines"].as_array().unwrap();
                assert_eq!(outlines.len(), 1, "one full exterior contour, not duplicated physical arcs");
                assert_eq!(outlines[0]["closed"], true);
                let ring = Loop2 { segs: serde_json::from_value(outlines[0]["segs"].clone()).unwrap() };
                assert!((ring.signed_area().abs() - 225. * std::f64::consts::PI * (1. + tilt * tilt).sqrt()).abs() < 1e-3);
                assert!(ring.segs.iter().all(|s| matches!(s, Seg2::Arc { .. } | Seg2::Conic { .. })));
                // Pinned half-space native borders differ from their exact reflection by
                // >1e-7 mm (including recognized partial arcs), beyond report tolerance1e-9.
                // The ideal shaft is symmetric; the actual displayed curves are not.
                assert_symmetry(&restored, [0., 1.], false);
                let span: [f64; 2] = serde_json::from_value(restored["section"]["axis_span_mm"].clone()).unwrap();
                assert!((span[1] - span[0] - 30.).abs() < 1e-6);
                assert_eq!(raw["section"]["outlines"], json!([]));
                assert!(raw["section"]["caps"].as_array().unwrap().iter().all(|c| c["outline_omissions"] == json!([])));
            }
        }
        assert_eq!(geometry_snapshot(&mut worker, &loaded), before);
    });
}

#[test]
fn native_box_and_blind_conical_recess_restore_connected_open_lines_without_hatching_void() {
    kernel_test(|| {
        for name in ["axial-box-bore.sc", "axial-blind-conical-recess.sc"] {
            let (mut worker, loaded) = native_fixture(name);
            let before = geometry_snapshot(&mut worker, &loaded);
            for side in ["positive", "negative"] {
                let mut request = axial_query(&loaded, [0., 0., 0.], [1., 0., 0.], side);
                let mut raw_request = request.clone();
                raw_request["restore_axial_cavities"] = json!(false);
                let raw = worker.call("v1.section", raw_request).unwrap();
                request["symmetry_axis"] = json!([0., 1.]);
                let restored = worker.call("v1.section", request).unwrap();
                assert_contour_references(&restored);
                assert!((material_area(&restored) - material_area(&raw)).abs() < 1e-6);
                assert!(material_area(&restored) < 900.);
                assert_eq!(restored["drawing"]["lines"], raw["drawing"]["lines"]);
                for outline in restored["section"]["outlines"].as_array().unwrap() {
                    assert_eq!(outline["closed"], false);
                    let segs: Vec<Seg2> = serde_json::from_value(outline["segs"].clone()).unwrap();
                    assert!(segs.iter().all(|s| matches!(s, Seg2::Line { .. })));
                }
                assert_symmetry(&restored, [0., 1.], true);
            }
            assert_eq!(geometry_snapshot(&mut worker, &loaded), before);
        }
    });
}

#[test]
fn native_mixed_bores_remove_only_the_selected_entry_loops() {
    kernel_test(|| {
        let (mut worker, loaded) = native_fixture("axial-mixed-bores.sc");
        let before = geometry_snapshot(&mut worker, &loaded);
        let response = worker.call("v1.section", axial_query(&loaded, [40., 0., 0.], [1., 0., 0.], "positive")).unwrap();
        assert_contour_references(&response);
        for outline in response["section"]["outlines"].as_array().unwrap() {
            assert!(outline["provenance"]["retained_inner_loops"].as_u64().unwrap() > 0);
            assert!(outline["provenance"]["selected_entry_loops"].as_u64().unwrap() > 0);
        }
        assert_eq!(geometry_snapshot(&mut worker, &loaded), before);
    });
}

#[test]
fn no_cavity_or_noncontaining_axis_leaves_section_unchanged() {
    kernel_test(|| {
        let fixture = Fixture::new();
        let shaft = solidcraft_kernel::cylinder(Vec3::ZERO, Vec3::X, 15., 80.).unwrap();
        let tool = solidcraft_kernel::cylinder(Vec3::new(20., -20., 0.), Vec3::Y, 4., 40.).unwrap();
        let bored = solidcraft_kernel::boolean(&shaft, &tool, BoolOp::Cut).unwrap().unwrap();
        for body in [&shaft, &bored] {
            let (mut worker, loaded) = fixture.load(&[("unchanged", body)]);
            let request = axial_query(&loaded, [40., 0., 0.], [1., 0., 0.], "positive");
            let restored = worker.call("v1.section", request.clone()).unwrap();
            let mut raw = request;
            raw["restore_axial_cavities"] = json!(false);
            let raw = worker.call("v1.section", raw).unwrap();
            assert_eq!(restored["section"], raw["section"]);
            assert_eq!(restored["quality"], raw["quality"]);
            assert_eq!(restored["drawing"]["lines"], raw["drawing"]["lines"]);
        }
    });
}

#[test]
fn truly_disconnected_section_refuses_restoration_instead_of_fabricating_connectivity() {
    kernel_test(|| {
        let fixture = Fixture::new();
        let left = solidcraft_kernel::box_solid(Vec3::new(-10., -5., 0.), Vec3::new(-5., 5., 20.)).unwrap();
        let right = solidcraft_kernel::box_solid(Vec3::new(5., -5., 0.), Vec3::new(10., 5., 20.)).unwrap();
        let bridge = solidcraft_kernel::box_solid(Vec3::new(-6., -5., 15.), Vec3::new(6., 5., 20.)).unwrap();
        let joined = solidcraft_kernel::boolean(&left, &bridge, BoolOp::Union).unwrap().unwrap();
        let joined = solidcraft_kernel::boolean(&joined, &right, BoolOp::Union).unwrap().unwrap();
        let (mut worker, loaded) = fixture.load(&[("connected above the section", &joined)]);
        let mut request = query(&loaded, 10., "positive");
        request["restore_axial_cavities"] = json!(true);
        assert!(matches!(worker.call("v1.section",request),Err(Error::Geometry(s)) if s.contains("disconnected") && s.contains("cutaway")));
    });
}

#[test]
fn native_open_curved_restoration_keeps_whole_curve_symmetry_and_physical_material() {
    kernel_test(|| {
        let (mut worker, loaded) = native_fixture("axial-open-curved.sc");
        let before = geometry_snapshot(&mut worker, &loaded);
        for side in ["positive", "negative"] {
            let mut request = axial_query(&loaded, [40., 0., 0.], [1., 0., 0.], side);
            let mut raw = request.clone();
            raw["restore_axial_cavities"] = json!(false);
            let raw = worker.call("v1.section", raw).unwrap();
            request["symmetry_axis"] = json!([1., 0.]);
            let response = worker.call("v1.section", request).unwrap();
            assert_contour_references(&response);
            assert!((material_area(&response) - material_area(&raw)).abs() < 1e-6);
            assert_eq!(response["quality"], raw["quality"]);
            assert_eq!(response["drawing"]["lines"], raw["drawing"]["lines"]);
            assert!(response["section"]["outlines"].as_array().unwrap().iter().any(|o| {
                let segs: Vec<Seg2> = serde_json::from_value(o["segs"].clone()).unwrap();
                o["closed"] == false && segs.iter().any(|s| !matches!(s, Seg2::Line { .. }))
            }));
            // Native trimmed-cap reflection mismatch exceeds3.5e-7 mm. No false
            // 1e-9 symmetry certificate for the idealized source design.
            assert_symmetry(&response, [1., 0.], false);
        }
        assert_eq!(geometry_snapshot(&mut worker, &loaded), before);
    });
}

#[test]
fn native_stepped_coplanar_face_is_subtracted_without_suppressing_its_new_difference_border() {
    kernel_test(|| {
        let (mut worker, loaded) = native_fixture("axial-stepped-recess.sc");
        let before = geometry_snapshot(&mut worker, &loaded);
        let mut request = query(&loaded, 15., "negative");
        request["restore_axial_cavities"] = json!(true);
        request["symmetry_axis"] = json!([0., 1.]);
        let response = worker.call("v1.section", request).unwrap();
        assert_contour_references(&response);
        assert!((material_area(&response) - 420.).abs() < 1e-5, "original coplanar area was hatched: {response}");
        let mut excluded = false;
        let mut unsuppressed_step_border = false;
        for cap in response["section"]["caps"].as_array().unwrap() {
            if !cap["provenance"]["excluded_original_coplanar_faces"].as_array().unwrap().is_empty() {
                excluded = true;
                assert_eq!(cap["provenance"]["boundary_operation"], "native_coplanar_sheet_difference_from_original_coplanar_faces");
            }
            let region: Region2 = serde_json::from_value(cap["region"].clone()).unwrap();
            for (li, ring) in std::iter::once(&region.outer).chain(&region.holes).enumerate() {
                for (si, seg) in ring.segs.iter().enumerate() {
                    if let Seg2::Line { a, b } = seg
                        && (a.x - 20.).abs() < 1e-6
                        && (b.x - 20.).abs() < 1e-6
                    {
                        assert!(!cap["outline_omissions"].as_array().unwrap().iter().any(|o| {
                            o["loop"].as_u64() == Some(li as u64)
                                && o["start"].as_u64().unwrap() <= si as u64
                                && (si as u64) < o["end"].as_u64().unwrap()
                        }));
                        unsuppressed_step_border = true;
                    }
                }
            }
        }
        assert!(excluded && unsuppressed_step_border, "{response}");
        assert_symmetry(&response, [0., 1.], true);
        assert_eq!(geometry_snapshot(&mut worker, &loaded), before);
    });
}
