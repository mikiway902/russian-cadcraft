use super::*;
use cadcraft_doc::EntityKind;

fn entry(id: &str, designation: &str) -> Value {
    json!({"id":id,"name":"Материал пользователя","designation":designation,"standard":"По документу поставщика","source":"Паспорт партии","properties":{"Примечание":"Проверено пользователем"}})
}

fn put(s: &mut Session, id: &str, designation: &str) -> Value {
    s.execute(CMD, &json!({"action":"upsert","entry":entry(id, designation)})).unwrap()
}

fn frame<'a>(d: &'a Drawing, layout: &str) -> &'a cadcraft_doc::Entity {
    d.layout(layout).unwrap().entities.iter().find(|e| matches!(&e.kind, EntityKind::Insert(i) if i.block.starts_with("GOST-SHEET-"))).unwrap()
}

fn material(d: &Drawing, layout: &str) -> String {
    let payload: Value = data::load(&frame(d, layout).common, "sheet").unwrap().unwrap();
    payload["fields"]["MATERIAL"].as_str().unwrap_or_default().to_string()
}

#[test]
fn catalog_dxf_undo_redo_and_last_entry_deletion_roundtrip() {
    let mut s = crate::extensions::new_session();
    let empty = s.doc().unwrap().clone();
    let undo = s.state().unwrap().undo.len();
    let first = put(&mut s, "supplier.42", "Сплав — по паспорту");
    assert_eq!(s.state().unwrap().undo.len(), undo + 1);
    assert_eq!(first["entries"][0]["properties"]["Примечание"], "Проверено пользователем");
    assert_eq!(s.execute(CMD, &json!({})).unwrap(), first);
    assert_eq!(s.state().unwrap().undo.len(), undo + 1, "listing is read-only");
    put(&mut s, "supplier.42", "Сплав — по паспорту");
    assert_eq!(s.state().unwrap().undo.len(), undo + 1, "identical upsert is read-only");
    s.undo().unwrap();
    assert_eq!(s.doc().unwrap(), &empty);
    s.redo().unwrap();
    let dxf = cadcraft_io::write_dxf(s.doc().unwrap());
    assert!(dxf.contains(RECORD));
    s.open_drawing(cadcraft_io::read_dxf(dxf.as_bytes()).unwrap(), "Catalog", None);
    assert_eq!(s.execute(CMD, &json!({})).unwrap(), first);
    let before = s.doc().unwrap().clone();
    let undo = s.state().unwrap().undo.len();
    let edited = put(&mut s, "supplier.42", "Новое обозначение");
    assert_eq!(edited["entries"].as_array().unwrap().len(), 1, "stable id replaces, not appends");
    assert_eq!(s.state().unwrap().undo.len(), undo + 1);
    s.undo().unwrap();
    assert_eq!(s.doc().unwrap(), &before);
    s.redo().unwrap();
    s.execute(CMD, &json!({"action":"delete","id":"supplier.42"})).unwrap();
    assert!(s.execute(CMD, &json!({})).unwrap()["entries"].as_array().unwrap().is_empty());
    s.undo().unwrap();
    assert_eq!(s.execute(CMD, &json!({})).unwrap(), edited);
    s.redo().unwrap();
    s.open_drawing(cadcraft_io::read_dxf(cadcraft_io::write_dxf(s.doc().unwrap()).as_bytes()).unwrap(), "Empty catalog", None);
    assert!(s.execute(CMD, &json!({})).unwrap()["entries"].as_array().unwrap().is_empty());
}

#[test]
fn applying_managed_or_independent_material_is_explicit_and_one_undo() {
    let mut s = crate::extensions::new_session();
    s.execute("gost.document", &json!({"fields":{"MATERIAL":"Прежний","MASS":"0,5"}})).unwrap();
    s.execute("layout.new", &json!({"name":"Second"})).unwrap();
    s.execute(
        "gost.sheet",
        &json!({"layout":"Independent","automatic":false,"form":"1","fields":{"MATERIAL":"Независимый","MASS":"7,25","SHEET":"7"}}),
    )
    .unwrap();
    let user = s.execute("line", &json!({"points":[[30,100],[80,100]]})).unwrap()["handles"][0].as_str().and_then(Handle::parse_hex).unwrap();
    let user_entity = s.doc().unwrap().entity(user).unwrap().clone();
    let independent = frame(s.doc().unwrap(), "Independent").clone();
    let handle = frame(s.doc().unwrap(), "GOST1").handle;
    put(&mut s, "custom", "Материал Б");
    assert_eq!(material(s.doc().unwrap(), "GOST1"), "Прежний", "catalog edits never propagate");
    let before = s.doc().unwrap().clone();
    let undo = s.state().unwrap().undo.len();
    let result = s.execute(CMD, &json!({"action":"apply","id":"custom","layout":"gost1"})).unwrap();
    assert_eq!(result["scope"], "managed_book");
    assert_eq!(result["updated_layouts"], json!(["GOST1", "Second"]));
    assert_eq!(s.state().unwrap().undo.len(), undo + 1);
    assert_eq!(frame(s.doc().unwrap(), "GOST1").handle, handle);
    assert_eq!(material(s.doc().unwrap(), "GOST1"), "Материал Б");
    assert_eq!(material(s.doc().unwrap(), "Second"), "Материал Б");
    assert_eq!(frame(s.doc().unwrap(), "Independent"), &independent);
    assert_eq!(s.doc().unwrap().entity(user).unwrap(), &user_entity);
    assert_eq!(super::super::book::document_fields(s.doc().unwrap()).unwrap()["MASS"], "0,5");
    s.undo().unwrap();
    assert_eq!(s.doc().unwrap(), &before);
    s.redo().unwrap();
    let managed_first = frame(s.doc().unwrap(), "GOST1").clone();
    let managed_second = frame(s.doc().unwrap(), "Second").clone();
    let before = s.doc().unwrap().clone();
    let undo = s.state().unwrap().undo.len();
    let result = s.execute(CMD, &json!({"action":"apply","id":"custom"})).unwrap();
    assert_eq!(result["scope"], "independent_sheet", "current paper tab is the default target");
    assert_eq!(result["updated_layouts"], json!(["Independent"]));
    assert_eq!(s.state().unwrap().undo.len(), undo + 1);
    assert_eq!(material(s.doc().unwrap(), "Independent"), "Материал Б");
    assert_eq!(frame(s.doc().unwrap(), "GOST1"), &managed_first);
    assert_eq!(frame(s.doc().unwrap(), "Second"), &managed_second);
    let payload: Value = data::load(&frame(s.doc().unwrap(), "Independent").common, "sheet").unwrap().unwrap();
    assert_eq!(payload["fields"]["MASS"], "7,25");
    assert_eq!(payload["fields"]["SHEET"], "7");
    s.undo().unwrap();
    assert_eq!(s.doc().unwrap(), &before);
    s.redo().unwrap();
    let d = cadcraft_io::read_dxf(cadcraft_io::write_dxf(s.doc().unwrap()).as_bytes()).unwrap();
    s.open_drawing(d, "Applied", None);
    assert_eq!(material(s.doc().unwrap(), "Independent"), "Материал Б");
    assert_eq!(material(s.doc().unwrap(), "GOST1"), "Материал Б");
    put(&mut s, "custom", "Изменено только в каталоге");
    s.execute(CMD, &json!({"action":"delete","id":"custom"})).unwrap();
    assert_eq!(material(s.doc().unwrap(), "Independent"), "Материал Б");
    assert_eq!(material(s.doc().unwrap(), "GOST1"), "Материал Б");
}

#[test]
fn invalid_catalog_and_application_edits_preserve_document_undo_and_redo() {
    let mut s = crate::extensions::new_session();
    put(&mut s, "custom", "Материал");
    put(&mut s, "temporary", "Временный");
    s.undo().unwrap();
    let before = s.doc().unwrap().clone();
    let undo = s.state().unwrap().undo.len();
    let redo = s.state().unwrap().redo.len();
    let mut huge = entry("huge", "Материал");
    huge["properties"] = json!((0..32).map(|i| (format!("property{i}"), "Я".repeat(255))).collect::<BTreeMap<_, _>>());
    for params in [
        json!([]),
        json!({"action":false}),
        json!({"action":"unknown"}),
        json!({"layout":"GOST1"}),
        json!({"action":"upsert","entry":entry("bad id", "Материал")}),
        json!({"action":"upsert","entry":{"id":"bad","name":" ","designation":"X"}}),
        json!({"action":"upsert","entry":{"id":"bad","name":"X","designation":"Y\nZ"}}),
        json!({"action":"upsert","entry":{"id":"bad","name":"X","designation":"Y","density":7.8}}),
        json!({"action":"upsert","entry":{"id":"bad","name":"X","designation":"Y","properties":{"density":7.8}}}),
        json!({"action":"upsert","entry":huge}),
        json!({"action":"delete","id":"missing"}),
        json!({"action":"apply","id":"custom","layout":"missing"}),
        json!({"action":"apply","id":"custom","layout":false}),
    ] {
        assert!(s.execute(CMD, &params).is_err(), "{params}");
        assert_eq!(s.doc().unwrap(), &before, "{params}");
        assert_eq!(s.state().unwrap().undo.len(), undo);
        assert_eq!(s.state().unwrap().redo.len(), redo);
    }
    s.execute("layout.set", &json!({"name":"Model"})).unwrap();
    let before = s.doc().unwrap().clone();
    assert!(s.execute(CMD, &json!({"action":"apply","id":"custom"})).is_err());
    assert_eq!(s.doc().unwrap(), &before);
}

#[test]
fn material_application_does_not_rewrite_specification_rows_or_quantities() {
    let mut s = crate::extensions::new_session();
    let spec = s.execute("gost.specification", &json!({"layout":"Specification","manual":[{"id":"stock","section":"Материалы","designation":"М.001","name":"Заготовка","material":"Вручную","quantity":2.5,"unit":"м"}]})).unwrap();
    let handle = spec["handle"].as_str().unwrap();
    let before = s.execute("gost.specification.inspect", &json!({"handle":handle})).unwrap();
    put(&mut s, "custom", "Материал Б");
    s.execute(CMD, &json!({"action":"apply","id":"custom","layout":"GOST1"})).unwrap();
    assert_eq!(s.execute("gost.specification.inspect", &json!({"handle":handle})).unwrap(), before);
    let drawing = s.doc().unwrap().clone();
    assert!(s.execute(CMD, &json!({"action":"apply","id":"custom","layout":"Specification"})).is_err());
    assert_eq!(s.doc().unwrap(), &drawing);
}

#[test]
fn malformed_persisted_catalog_is_not_replaced_or_defaulted() {
    let mut s = crate::extensions::new_session();
    put(&mut s, "custom", "Материал");
    let handle = record(s.doc().unwrap()).unwrap().unwrap().handle;
    let foreign = Arc::make_mut(&mut s.doc_mut().unwrap().foreign);
    let object = foreign.objects.iter_mut().find(|o| o.handle == handle).unwrap();
    object.tags.iter_mut().find(|t| t.code == 1).unwrap().value = "{broken".into();
    let before = s.doc().unwrap().clone();
    let undo = s.state().unwrap().undo.len();
    for params in [
        json!({}),
        json!({"action":"upsert","entry":entry("new", "Новый")}),
        json!({"action":"delete","id":"custom"}),
        json!({"action":"apply","id":"custom","layout":"GOST1"}),
    ] {
        assert!(s.execute(CMD, &params).is_err());
        assert_eq!(s.doc().unwrap(), &before);
        assert_eq!(s.state().unwrap().undo.len(), undo);
    }
}
