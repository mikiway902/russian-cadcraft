use super::*;
use cadcraft_doc::{RawTag, Space};
fn session() -> Session {
    let mut s = Session::empty();
    s.new_drawing(false);
    super::super::profile::install(&mut s, &json!({})).unwrap();
    s
}
fn cases() -> Vec<Value> {
    vec![
        json!({"kind":"bolt","diameter":10,"length":40,"headWidth":17,"headHeight":6,"threadLength":24,"rootDiameter":8.2}),
        json!({"kind":"nut","acrossFlats":17,"thickness":8,"boreDiameter":8.5,"threadDiameter":10}),
        json!({"kind":"washer","outerDiameter":20,"innerDiameter":10.5,"thickness":2}),
        json!({"kind":"bearing","outerDiameter":35,"innerDiameter":15,"width":11}),
    ]
}
fn create(s: &mut Session, p: Value) -> Value {
    run(s, &json!({"action":"create","at":[3,4],"rotation":27,"scale":0.5,"parameters":p})).unwrap()
}
fn handle(v: &Value) -> Handle {
    Handle::parse_hex(v["handle"].as_str().unwrap()).unwrap()
}
fn block(s: &Session, h: Handle) -> Block {
    let EntityKind::Insert(i) = &s.doc().unwrap().entity(h).unwrap().kind else {
        panic!("not Insert");
    };
    s.doc().unwrap().block(&i.block).unwrap().as_ref().clone()
}
fn kinds(b: &Block) -> Vec<EntityKind> {
    b.entities.iter().map(|e| e.kind.clone()).collect()
}
fn edit(s: &mut Session, h: Handle, patch: Value) -> Result<Value> {
    run(s, &json!({"action":"edit","handle":h.hex(),"patch":patch}))
}
fn inspect(s: &mut Session, h: Handle) -> Value {
    run(s, &json!({"action":"inspect","handle":h.hex()})).unwrap()
}

#[test]
fn four_types_have_distinct_useful_native_geometry_and_explicit_limits() {
    let mut s = session();
    let mut geometries = Vec::new();
    for p in cases() {
        let r = create(&mut s, p);
        let h = handle(&r);
        let b = block(&s, h);
        assert!(b.anonymous);
        assert_eq!(b.units, 4);
        assert!(b.entities.len() >= 10);
        assert!(b.entities.iter().all(|e| matches!(e.kind, EntityKind::Line(_) | EntityKind::Circle(_) | EntityKind::Arc(_))));
        assert!(r["limitations"][0].as_str().unwrap().contains("not manufacturing geometry"));
        assert!(r["sources"].as_array().unwrap().len() == 2);
        let native = kinds(&b);
        assert!(geometries.iter().all(|old| old != &native));
        geometries.push(native);
    }
    let bolt = &geometries[0];
    assert!(bolt.iter().any(|k| matches!(k,EntityKind::Line(l) if l.a.x==40.0 && l.b.x==40.0)));
    assert!(bolt.iter().any(|k| matches!(k,EntityKind::Arc(a) if (a.radius-4.1).abs()<1e-12)));
    // Bearing envelope plus two crosses, without invented race or rolling-element dimensions.
    assert_eq!(geometries[2].len(), 10);
    assert_eq!(geometries[3].len(), 14);
}

#[test]
fn editing_every_kind_changes_geometry_and_preserves_outer_handle_transform_and_manual_work() {
    let mut s = session();
    let manual =
        s.doc_mut().unwrap().add(&Space::Model, Common::default(), EntityKind::Line(Line { a: Vec3::ZERO, b: Vec3::new(2.0, 3.0, 0.0) })).unwrap();
    let original_manual = s.doc().unwrap().entity(manual).unwrap().clone();
    for (p, patch) in
        cases().into_iter().zip([json!({"length":55,"threadLength":30}), json!({"thickness":12}), json!({"outerDiameter":25}), json!({"width":14})])
    {
        let r = create(&mut s, p);
        let h = handle(&r);
        let before = block(&s, h);
        let foreign = RawTag { code: 1000, value: "preserve-shop-data".into() };
        s.doc_mut()
            .unwrap()
            .modify_entity(h, |e| {
                e.common.xdata.push(RawTag { code: 1001, value: "SHOP".into() });
                e.common.xdata.push(foreign.clone());
            })
            .unwrap();
        let outer = s.doc().unwrap().entity(h).unwrap().kind.clone();
        let edited = edit(&mut s, h, patch).unwrap();
        assert_eq!(handle(&edited), h);
        assert_eq!(s.doc().unwrap().entity(h).unwrap().kind, outer);
        assert_ne!(kinds(&before), kinds(&block(&s, h)));
        assert!(s.doc().unwrap().entity(h).unwrap().common.xdata.contains(&foreign));
        assert_eq!(s.doc().unwrap().entity(manual).unwrap(), &original_manual);
    }
}

#[test]
fn shared_block_copies_are_not_modified_and_each_copy_keeps_typed_dimensions() {
    let mut s = session();
    let r = create(&mut s, cases()[0].clone());
    let h = handle(&r);
    let e = s.doc().unwrap().entity(h).unwrap().clone();
    let copy = s.doc_mut().unwrap().add(&Space::Model, e.common.clone(), e.kind.clone()).unwrap();
    let before = block(&s, copy);
    let r = edit(&mut s, h, json!({"length":80})).unwrap();
    assert_ne!(r["block"], before.name);
    assert_eq!(block(&s, copy), before);
    assert_eq!(inspect(&mut s, copy)["parameters"]["length"], 40.0);
    assert_eq!(inspect(&mut s, h)["parameters"]["length"], 80.0);
}

#[test]
fn invalid_creation_is_atomic_without_an_outer_transaction() {
    let mut s = session();
    let mut invalid = Vec::new();
    for mut p in cases() {
        for key in p.as_object().unwrap().keys().filter(|k| k.as_str() != "kind").cloned().collect::<Vec<_>>() {
            let old = p[&key].clone();
            for bad in [json!(0), json!(-1), json!(1e7), Value::Null, json!("NaN")] {
                p[&key] = bad;
                invalid.push(json!({"action":"create","at":[0,0],"parameters":p}));
            }
            p[&key] = old;
        }
    }
    for (index, key, val) in [
        (0, "rootDiameter", 10.0),
        (0, "headWidth", 10.0),
        (0, "threadLength", 41.0),
        (1, "boreDiameter", 10.0),
        (1, "threadDiameter", 17.0),
        (2, "innerDiameter", 20.0),
        (3, "innerDiameter", 35.0),
    ] {
        let mut p = cases()[index].clone();
        p[key] = json!(val);
        invalid.push(json!({"action":"create","at":[0,0],"parameters":p}));
    }
    for extra in
        [json!({"at":[1e10,0]}), json!({"at":[0]}), json!({"rotation":1e10}), json!({"scale":0}), json!({"scale":-1}), json!({"unknown":true})]
    {
        let mut r = json!({"action":"create","at":[0,0],"parameters":cases()[2]});
        r.as_object_mut().unwrap().extend(extra.as_object().unwrap().clone());
        invalid.push(r);
    }
    for p in invalid {
        let before = s.doc().unwrap().clone();
        assert!(run(&mut s, &p).is_err(), "{p}");
        assert_eq!(s.doc().unwrap(), &before, "{p}");
    }
    let too_deep = json!({"action":"create","parameters":{"kind":"washer","outerDiameter":{"a":{"b":1}}},"at":[0,0]});
    assert!(run(&mut s, &too_deep).is_err());
    assert!(number("non-finite", f64::INFINITY, 0.001, 1e6).is_err());
    assert!(number("non-finite", f64::NAN, 0.001, 1e6).is_err());
}

#[test]
fn invalid_edits_preserve_geometry_metadata_and_handle_allocator_for_every_type() {
    let mut s = session();
    for (p, relation) in
        cases().into_iter().zip([json!({"rootDiameter":10}), json!({"threadDiameter":17}), json!({"innerDiameter":21}), json!({"innerDiameter":36})])
    {
        let r = create(&mut s, p.clone());
        let h = handle(&r);
        let mut patches = vec![
            relation,
            json!({}),
            json!({"kind":"washer"}),
            json!({"at":[0,0]}),
            json!({"scale":2}),
            json!({"rotation":10}),
            json!({"unknown":1}),
        ];
        for key in p.as_object().unwrap().keys().filter(|k| k.as_str() != "kind") {
            for value in [json!(0), json!(-1), json!(1e7), Value::Null, json!("infinity")] {
                let mut patch = serde_json::Map::new();
                patch.insert(key.clone(), value);
                patches.push(Value::Object(patch));
            }
        }
        for patch in patches {
            let before = s.doc().unwrap().clone();
            assert!(edit(&mut s, h, patch.clone()).is_err(), "{patch}");
            assert_eq!(s.doc().unwrap(), &before, "{patch}");
        }
    }
}

#[test]
fn dxf_retains_all_typed_parameters_native_geometry_placement_and_editability() {
    let mut s = session();
    let mut created = Vec::new();
    for p in cases() {
        created.push(create(&mut s, p));
    }
    let bytes = cadcraft_io::write_dxf(s.doc().unwrap());
    let d = cadcraft_io::read_dxf(bytes.as_bytes()).unwrap();
    let mut reopened = Session::empty();
    reopened.open_drawing(d, "fasteners", None);
    for (r, patch) in created.iter().zip([json!({"length":60}), json!({"thickness":11}), json!({"thickness":3}), json!({"width":14})]) {
        let h = handle(r);
        let before = reopened.doc().unwrap().clone();
        let info = inspect(&mut reopened, h);
        assert_eq!(reopened.doc().unwrap(), &before, "inspection must not mutate");
        assert_eq!(info["parameters"], r["parameters"]);
        assert_eq!(info["geometryCount"], r["geometryCount"]);
        assert_eq!(info["transform"]["at"], r["transform"]["at"]);
        assert_eq!(info["transform"]["scale"], r["transform"]["scale"]);
        assert!((info["transform"]["rotation"].as_f64().unwrap() - 27.0).abs() < 1e-9);
        let old = kinds(&block(&reopened, h));
        edit(&mut reopened, h, patch).unwrap();
        assert_ne!(kinds(&block(&reopened, h)), old);
        assert_eq!(handle(&inspect(&mut reopened, h)), h);
    }
}

#[test]
fn model_and_paper_placement_have_explicit_uniform_drawing_scale_not_catalogue_resizing() {
    let mut s = session();
    let p = cases()[2].clone();
    let model = create(&mut s, p.clone());
    let paper_name = s.doc().unwrap().layouts.first().unwrap().name.clone();
    s.state_mut().unwrap().space = Space::Paper(paper_name.clone());
    let paper = run(&mut s, &json!({"action":"create","at":[50,70],"rotation":90,"scale":2,"parameters":p})).unwrap();
    assert_eq!(s.doc().unwrap().space_of(handle(&paper)), Some(Space::Paper(paper_name)));
    assert_eq!(s.doc().unwrap().space_of(handle(&model)), Some(Space::Model));
    assert_eq!(paper["parameters"], model["parameters"]);
    assert_eq!(kinds(&block(&s, handle(&paper))), kinds(&block(&s, handle(&model))));
    assert_eq!(paper["transform"]["at"], json!([50.0, 70.0, 0.0]));
    assert_eq!(paper["transform"]["scale"], json!([2.0, 2.0, 2.0]));
    let transform = paper["transform"].clone();
    edit(&mut s, handle(&paper), json!({"thickness":4})).unwrap();
    assert_eq!(inspect(&mut s, handle(&paper))["transform"], transform);
}

#[test]
fn command_create_and_edit_are_single_undo_steps_and_inspection_is_read_only() {
    let mut s = session();
    let before = s.doc().unwrap().clone();
    let r = s.execute(CMD, &json!({"action":"create","at":[0,0],"parameters":cases()[3]})).unwrap();
    let h = handle(&r);
    s.execute(CMD, &json!({"action":"edit","handle":h.hex(),"patch":{"width":18}})).unwrap();
    let after = cadcraft_io::write_dxf(s.doc().unwrap());
    s.execute(CMD, &json!({"action":"inspect","handle":h.hex()})).unwrap();
    s.execute("undo", &json!({})).unwrap();
    assert_eq!(inspect(&mut s, h)["parameters"]["width"], 11.0);
    s.execute("redo", &json!({})).unwrap();
    assert_eq!(cadcraft_io::write_dxf(s.doc().unwrap()), after);
    s.execute("undo", &json!({})).unwrap();
    s.execute("undo", &json!({})).unwrap();
    assert_eq!(s.doc().unwrap(), &before);
}

#[test]
fn selection_fallback_and_locked_layer_rejection_are_atomic() {
    let mut s = session();
    let r = create(&mut s, cases()[1].clone());
    let h = handle(&r);
    s.set_selection(vec![h]);
    assert_eq!(handle(&run(&mut s, &json!({"action":"inspect"})).unwrap()), h);
    run(&mut s, &json!({"action":"edit","patch":{"thickness":9}})).unwrap();
    s.doc_mut().unwrap().layers.iter_mut().find(|l| l.name == "GOST-DIM").unwrap().locked = true;
    let before = s.doc().unwrap().clone();
    assert!(edit(&mut s, h, json!({"thickness":10})).is_err());
    assert_eq!(s.doc().unwrap(), &before);
}
