use super::*;
use cadcraft_doc::{RawTag, Space};

fn session() -> Session {
    let mut s = Session::empty();
    s.new_drawing(false);
    super::super::profile::install(&mut s, &json!({})).unwrap();
    s
}
fn parameters() -> Value {
    json!({"text":"h 0,8…1; 58…62 HRC","leader":[-12.0,-10.0]})
}
fn create(s: &mut Session) -> Value {
    run(s, &json!({"action":"create","at":[30,40],"parameters":parameters()})).unwrap()
}
fn handle(r: &Value) -> Handle {
    Handle::parse_hex(r["handle"].as_str().unwrap()).unwrap()
}
fn block(s: &Session, h: Handle) -> Block {
    let EntityKind::Insert(i) = &s.doc().unwrap().entity(h).unwrap().kind else {
        panic!("not an INSERT");
    };
    s.doc().unwrap().block(&i.block).unwrap().as_ref().clone()
}
fn inspect(s: &mut Session, h: Handle) -> Value {
    run(s, &json!({"action":"inspect","handle":h.hex()})).unwrap()
}
fn edit(s: &mut Session, h: Handle, patch: Value) -> Result<Value> {
    run(s, &json!({"action":"edit","handle":h.hex(),"patch":patch}))
}
fn kinds(b: &Block) -> Vec<EntityKind> {
    b.entities.iter().map(|e| e.kind.clone()).collect()
}

#[test]
fn invalid_requests_are_atomic_without_an_outer_transaction() {
    let mut s = session();
    let mut invalid = Vec::new();
    for p in [
        json!({"text":"","leader":[-12,-10]}),
        json!({"text":" \t ","leader":[-12,-10]}),
        json!({"text":"one\ntwo","leader":[-12,-10]}),
        json!({"text":"%%d 50","leader":[-12,-10]}),
        json!({"text":"я".repeat(257),"leader":[-12,-10]}),
        json!({"text":null,"leader":[-12,-10]}),
        json!({"text":"50 HRC","leader":[0,0]}),
        json!({"text":"50 HRC","leader":[0.0001,0]}),
        json!({"text":"50 HRC","leader":[10000,10000]}),
        json!({"text":"50 HRC","leader":[1e9,0]}),
        json!({"text":"50 HRC","leader":[1]}),
        json!({"text":"50 HRC","leader":[1,2,3]}),
        json!({"text":"50 HRC","leader":["NaN",2]}),
        json!({"text":"50 HRC"}),
        json!({"leader":[-12,-10]}),
        json!({"text":"50 HRC","leader":[-12,-10],"infer":true}),
    ] {
        invalid.push(json!({"action":"create","at":[0,0],"parameters":p}));
    }
    for extra in [
        json!({"at":[1e10,0]}),
        json!({"at":[0]}),
        json!({"rotation":1e10}),
        json!({"scale":0}),
        json!({"scale":-1}),
        json!({"scale":1e7}),
        json!({"unknown":true}),
        json!({"parameters":{"text":{"a":{"b":1}},"leader":[1,2]}}),
    ] {
        let mut request = json!({"action":"create","at":[0,0],"parameters":parameters()});
        request.as_object_mut().unwrap().extend(extra.as_object().unwrap().clone());
        invalid.push(request);
    }
    for request in invalid {
        let before = s.doc().unwrap().clone();
        assert!(run(&mut s, &request).is_err(), "{request}");
        assert_eq!(s.doc().unwrap(), &before, "{request}");
    }
    let r = create(&mut s);
    let h = handle(&r);
    for patch in [
        json!({}),
        json!({"text":""}),
        json!({"text":"bad\rtext"}),
        json!({"text":"%%p"}),
        json!({"text":"x".repeat(513)}),
        json!({"leader":[0,0]}),
        json!({"leader":[1e5,0]}),
        json!({"leader":[1,2,3]}),
        json!({"leader":null}),
        json!({"scale":2}),
        json!({"rotation":90}),
        json!({"at":[1,2]}),
        json!({"kind":"automatic"}),
        json!({"unknown":1}),
    ] {
        let before = s.doc().unwrap().clone();
        assert!(edit(&mut s, h, patch.clone()).is_err(), "{patch}");
        assert_eq!(s.doc().unwrap(), &before, "{patch}");
    }
    s.doc_mut().unwrap().layers.iter_mut().find(|l| l.name == "GOST-DIM").unwrap().locked = true;
    let before = s.doc().unwrap().clone();
    assert!(edit(&mut s, h, json!({"text":"40…50 HRC"})).is_err());
    assert_eq!(s.doc().unwrap(), &before);
}

#[test]
fn edits_keep_stable_handles_affine_arrays_foreign_data_and_copied_insert_isolation() {
    let mut s = session();
    let manual =
        s.doc_mut().unwrap().add(&Space::Model, Common::default(), EntityKind::Line(Line { a: Vec3::ZERO, b: Vec3::new(100.0, 0.0, 0.0) })).unwrap();
    let manual_before = s.doc().unwrap().entity(manual).unwrap().clone();
    let r = create(&mut s);
    let h = handle(&r);
    let foreign = RawTag { code: 1000, value: "shop-treatment-note".into() };
    s.doc_mut()
        .unwrap()
        .modify_entity(h, |e| {
            e.common.xdata.push(RawTag { code: 1001, value: "SHOP".into() });
            e.common.xdata.push(foreign.clone());
            let EntityKind::Insert(i) = &mut e.kind else { panic!("treatment insert required") };
            i.insert = Vec3::new(50.0, 60.0, 2.0);
            i.rotation = 0.7;
            i.scale = Vec3::new(-2.0, 3.0, 1.0);
            i.rows = 2;
            i.cols = 3;
            i.row_spacing = 20.0;
            i.col_spacing = 30.0;
        })
        .unwrap();
    let original = s.doc().unwrap().entity(h).unwrap().clone();
    let copy = s.doc_mut().unwrap().add(&Space::Model, original.common.clone(), original.kind.clone()).unwrap();
    let copy_before = s.doc().unwrap().entity(copy).unwrap().clone();
    let definition_before = block(&s, h);
    let r = edit(&mut s, h, json!({"text":"40…50 HRC","leader":[15,-8]})).unwrap();
    assert_eq!(handle(&r), h);
    assert_ne!(r["block"], definition_before.name);
    assert_ne!(kinds(&block(&s, h)), kinds(&definition_before));
    assert_eq!(block(&s, copy), definition_before);
    assert_eq!(s.doc().unwrap().entity(copy).unwrap(), &copy_before);
    assert_eq!(inspect(&mut s, copy)["parameters"], parameters());
    let mut expected = original.kind.clone();
    let EntityKind::Insert(i) = &mut expected else { panic!("treatment insert required") };
    i.block = r["block"].as_str().unwrap().into();
    assert_eq!(s.doc().unwrap().entity(h).unwrap().kind, expected);
    assert!(s.doc().unwrap().entity(h).unwrap().common.xdata.contains(&foreign));
    assert_eq!(s.doc().unwrap().entity(manual).unwrap(), &manual_before);
    let isolated_name = r["block"].clone();
    s.set_selection(vec![h]);
    let r = run(&mut s, &json!({"action":"edit","patch":{"text":"42 ± 2 HRC"}})).unwrap();
    assert_eq!(handle(&r), h);
    assert_eq!(r["block"], isolated_name);
    assert_eq!(run(&mut s, &json!({"action":"inspect"})).unwrap()["parameters"]["text"], "42 ± 2 HRC");
}

#[test]
fn native_shelf_arrow_and_text_persist_in_dxf_and_remain_editable() {
    let mut s = session();
    let p = json!({"text":"Азотировать h 0,3…0,5; 800…940 HV; ".repeat(6),"leader":[-12.0,-10.0]});
    let r = run(&mut s, &json!({"action":"create","at":[12,24],"rotation":27,"scale":0.5,"parameters":p})).unwrap();
    let h = handle(&r);
    let bytes = cadcraft_io::write_dxf(s.doc().unwrap());
    let drawing = cadcraft_io::read_dxf(bytes.as_bytes()).unwrap();
    let mut reopened = Session::empty();
    reopened.open_drawing(drawing, "treatment", None);
    let before = reopened.doc().unwrap().clone();
    let info = inspect(&mut reopened, h);
    assert_eq!(reopened.doc().unwrap(), &before, "inspect must not mutate");
    assert_eq!(info["parameters"], p);
    assert_eq!(info["geometryCount"], 4);
    assert_eq!(info["transform"]["at"], json!([12.0, 24.0, 0.0]));
    assert_eq!(info["transform"]["scale"], json!([0.5, 0.5, 0.5]));
    assert!((info["transform"]["rotation"].as_f64().unwrap() - 27.0).abs() < 1e-9);
    let b = block(&reopened, h);
    assert_eq!(b.entities.iter().filter(|e| matches!(e.kind, EntityKind::Line(_))).count(), 2);
    assert_eq!(b.entities.iter().filter(|e| matches!(e.kind, EntityKind::Solid(_))).count(), 1);
    let text = b.entities.iter().find_map(|e| if let EntityKind::Text(t) = &e.kind { Some(t) } else { None }).unwrap();
    assert_eq!(text.value, p["text"].as_str().unwrap());
    assert_eq!(text.style, "GOST");
    assert!(b.entities.iter().all(|e| match e.kind {
        EntityKind::Text(_) => e.common.layer == "GOST-TEXT",
        EntityKind::Line(_) | EntityKind::Solid(_) => e.common.layer == "GOST-THIN",
        _ => false,
    }));
    let old = kinds(&b);
    let updated = edit(&mut reopened, h, json!({"text":"h 0,8…1; 58…62 HRC","leader":[10,-6]})).unwrap();
    assert_eq!(handle(&updated), h);
    assert_eq!(updated["transform"], info["transform"]);
    assert_ne!(kinds(&block(&reopened, h)), old);
}

#[test]
fn shelf_junction_transform_and_paper_default_ignore_model_annotation_scale() {
    let mut s = session();
    s.doc_mut().unwrap().dim_styles.iter_mut().find(|d| d.name == "GOST").unwrap().scale = 25.0;
    let model = create(&mut s);
    assert_eq!(model["transform"]["scale"], json!([1.0, 1.0, 1.0]));
    let paper_name = s.doc().unwrap().layouts.first().unwrap().name.clone();
    s.state_mut().unwrap().space = Space::Paper(paper_name.clone());
    let paper = run(&mut s, &json!({"action":"create","at":[50,70],"parameters":parameters()})).unwrap();
    assert_eq!(paper["transform"]["scale"], json!([1.0, 1.0, 1.0]));
    assert_eq!(s.doc().unwrap().space_of(handle(&paper)), Some(Space::Paper(paper_name)));
    assert_eq!(kinds(&block(&s, handle(&model))), kinds(&block(&s, handle(&paper))));
    let r = run(&mut s, &json!({"action":"create","at":[50,70],"rotation":90,"scale":2,"parameters":parameters()})).unwrap();
    let h = handle(&r);
    let EntityKind::Insert(i) = &s.doc().unwrap().entity(h).unwrap().kind else { panic!("treatment insert required") };
    let b = block(&s, h);
    let mut leader = b.entities.iter().next().unwrap().kind.clone();
    leader.transform(&i.transform(b.base.xy()));
    let EntityKind::Line(line) = leader else { panic!("leader line required") };
    assert!((line.a.x - 50.0).abs() < 1e-9 && (line.a.y - 70.0).abs() < 1e-9);
    assert!((line.b.x - 70.0).abs() < 1e-9 && (line.b.y - 46.0).abs() < 1e-9);
    let edited = edit(&mut s, h, json!({"text":"40…50 HRC"})).unwrap();
    assert_eq!(edited["transform"], r["transform"]);
}

#[test]
fn create_edit_and_inspect_use_native_undo_redo_without_inspection_history() {
    let mut s = session();
    let before = s.doc().unwrap().clone();
    let created = s.execute(CMD, &json!({"action":"create","at":[0,0],"parameters":parameters()})).unwrap();
    let h = handle(&created);
    let create_dxf = cadcraft_io::write_dxf(s.doc().unwrap());
    s.execute(CMD, &json!({"action":"edit","handle":h.hex(),"patch":{"text":"40…50 HRC","leader":[15,-8]}})).unwrap();
    let edited_dxf = cadcraft_io::write_dxf(s.doc().unwrap());
    s.execute(CMD, &json!({"action":"inspect","handle":h.hex()})).unwrap();
    s.execute("undo", &json!({})).unwrap();
    assert_eq!(cadcraft_io::write_dxf(s.doc().unwrap()), create_dxf);
    assert_eq!(inspect(&mut s, h)["parameters"], parameters());
    s.execute("redo", &json!({})).unwrap();
    assert_eq!(cadcraft_io::write_dxf(s.doc().unwrap()), edited_dxf);
    s.execute("undo", &json!({})).unwrap();
    s.execute("undo", &json!({})).unwrap();
    assert_eq!(s.doc().unwrap(), &before);
    s.execute("redo", &json!({})).unwrap();
    s.execute("redo", &json!({})).unwrap();
    assert_eq!(cadcraft_io::write_dxf(s.doc().unwrap()), edited_dxf);
}
