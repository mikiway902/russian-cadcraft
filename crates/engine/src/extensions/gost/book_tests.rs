use super::*;
use cadcraft_doc::{Insert, RawTag, Space};

fn frame<'a>(d: &'a Drawing, name: &str) -> (&'a cadcraft_doc::Entity, &'a Insert) {
    d.layout(name)
        .unwrap()
        .entities
        .iter()
        .find_map(|e| match &e.kind {
            EntityKind::Insert(i) if i.block.starts_with("GOST-SHEET-") => Some((e.as_ref(), i)),
            _ => None,
        })
        .unwrap()
}
fn value(d: &Drawing, name: &str, tag: &str) -> String {
    frame(d, name).1.attribs.iter().find(|a| a.tag == tag).unwrap().text.value.clone()
}
fn form(d: &Drawing, name: &str) -> String {
    d.block(&frame(d, name).1.block).unwrap().description.clone()
}

#[test]
fn common_fields_numbering_and_promotion_survive_dxf() {
    let mut s = crate::extensions::new_session();
    s.execute("gost.document", &json!({"fields":{"DESIGNATION":"АБВГ.001","TITLE":"Кронштейн","MATERIAL":"Сталь","DEVELOPER":"Иванов"}})).unwrap();
    s.execute("layout.new", &json!({"name":"Продолжение"})).unwrap();
    assert_eq!(value(s.doc().unwrap(), "GOST1", "SHEETS"), "2");
    assert_eq!(value(s.doc().unwrap(), "Продолжение", "SHEET"), "2");
    assert_eq!(value(s.doc().unwrap(), "Продолжение", "DESIGNATION_TOP"), "АБВГ.001");
    assert!(form(s.doc().unwrap(), "Продолжение").contains("form 2a,"));
    let reopened = cadcraft_io::read_dxf(cadcraft_io::write_dxf(s.doc().unwrap()).as_bytes()).unwrap();
    s.open_drawing(reopened, "Reopened", None);
    s.execute("layout.delete", &json!({"name":"GOST1"})).unwrap();
    assert!(form(s.doc().unwrap(), "Продолжение").contains("form 1,"));
    for (tag, text) in [("TITLE", "Кронштейн"), ("MATERIAL", "Сталь"), ("DEVELOPER", "Иванов"), ("SHEET", "1"), ("SHEETS", "1")] {
        assert_eq!(value(s.doc().unwrap(), "Продолжение", tag), text);
    }
    s.undo().unwrap();
    assert_eq!(value(s.doc().unwrap(), "GOST1", "SHEETS"), "2");
    s.redo().unwrap();
    assert_eq!(value(s.doc().unwrap(), "Продолжение", "SHEETS"), "1");
}

#[test]
fn format_changes_keep_geometry_fields_handles_and_foreign_data() {
    let mut s = crate::extensions::new_session();
    s.execute("layout.set", &json!({"name":"GOST1"})).unwrap();
    let h = s.execute("line", &json!({"points":[[30,100],[80,100]]})).unwrap()["handles"][0].as_str().unwrap().to_string();
    let reference = frame(s.doc().unwrap(), "GOST1").0.handle;
    s.doc_mut()
        .unwrap()
        .modify_entity(reference, |e| {
            e.common.xdata.extend([RawTag { code: 1001, value: "OTHER_APP".into() }, RawTag { code: 1000, value: "keep me".into() }])
        })
        .unwrap();
    s.execute("gost.sheet.set", &json!({"layout":"GOST1","format":"A3","landscape":true,"fields":{"TITLE":"Корпус","REV1_DOCUMENT":"Изм.1"}}))
        .unwrap();
    let d = s.doc().unwrap();
    assert_eq!(frame(d, "GOST1").0.handle, reference);
    assert!(d.entity(Handle::parse_hex(&h).unwrap()).is_some());
    assert_eq!(value(d, "GOST1", "TITLE"), "Корпус");
    assert_eq!(value(d, "GOST1", "REV1_DOCUMENT"), "Изм.1");
    assert_eq!(value(d, "GOST1", "FORMAT"), "A3");
    assert!(frame(d, "GOST1").0.common.xdata.iter().any(|t| t.value == "keep me"));
    assert_eq!(cadcraft_render::sheet(d, "GOST1").unwrap().size, cadcraft_geom::Vec2::new(420.0, 297.0));
    s.execute("gost.sheet.set", &json!({"layout":"GOST1","format":"A1","landscape":false})).unwrap();
    assert_eq!(cadcraft_render::sheet(s.doc().unwrap(), "GOST1").unwrap().size, cadcraft_geom::Vec2::new(594.0, 841.0));
    let before = s.doc().unwrap().clone();
    assert!(s.execute("gost.sheet.set", &json!({"layout":"GOST1","format":"A4","landscape":true})).is_err());
    assert_eq!(s.doc().unwrap(), &before);
    assert_eq!(s.space(), Space::Paper("GOST1".into()));
}

#[test]
fn attribute_edits_and_layout_copy_rename_keep_common_values_consistent() {
    let mut s = crate::extensions::new_session();
    s.execute("gost.document", &json!({"fields":{"TITLE":"Опора"}})).unwrap();
    s.execute("layout.copy", &json!({"from":"GOST1","to":"Лист2"})).unwrap();
    s.execute("layout.rename", &json!({"from":"Лист2","to":"Сборка"})).unwrap();
    let h = frame(s.doc().unwrap(), "Сборка").0.handle.hex();
    s.execute("attedit", &json!({"handle":h,"values":{"DESIGNATION":"АБВГ.002"}})).unwrap();
    assert_eq!(value(s.doc().unwrap(), "GOST1", "DESIGNATION"), "АБВГ.002");
    assert_eq!(value(s.doc().unwrap(), "Сборка", "DESIGNATION_TOP"), "АБВГ.002");
    assert_eq!(value(s.doc().unwrap(), "GOST1", "TITLE"), "Опора");
    assert_ne!(frame(s.doc().unwrap(), "GOST1").1.block, frame(s.doc().unwrap(), "Сборка").1.block);
    assert_eq!(value(s.doc().unwrap(), "Сборка", "SHEET"), "2");
}

#[test]
fn manual_sheet_is_independent_and_invalid_common_updates_are_atomic() {
    let mut s = crate::extensions::new_session();
    s.execute("gost.document", &json!({"fields":{"DESIGNATION":"ОБЩ.001"}})).unwrap();
    s.execute("gost.sheet", &json!({"layout":"Независимый","automatic":false,"form":"2a","fields":{"DESIGNATION":"ДРУГ.001","SHEET":"7"}})).unwrap();
    assert_eq!(value(s.doc().unwrap(), "GOST1", "DESIGNATION"), "ОБЩ.001");
    assert_eq!(value(s.doc().unwrap(), "GOST1", "SHEETS"), "1");
    assert_eq!(value(s.doc().unwrap(), "Независимый", "SHEET"), "7");
    s.execute("gost.sheet.set", &json!({"layout":"Независимый","format":"а4 × 4","landscape":true})).unwrap();
    let independent = frame(s.doc().unwrap(), "Независимый").0;
    let record: Record = data::load(&independent.common, KIND).unwrap().unwrap();
    assert!(!record.automatic);
    assert_eq!(record.fields.get("FORMAT").unwrap(), "A4x4");
    assert_eq!(value(s.doc().unwrap(), "Независимый", "FORMAT"), "A4x4");
    assert_eq!(value(s.doc().unwrap(), "Независимый", "SHEET"), "7");
    assert_eq!(value(s.doc().unwrap(), "Независимый", "DESIGNATION"), "ДРУГ.001");
    assert_eq!(value(s.doc().unwrap(), "GOST1", "SHEETS"), "1");
    assert_eq!(value(s.doc().unwrap(), "GOST1", "DESIGNATION"), "ОБЩ.001");
    assert!(frame_fits(s.doc().unwrap(), independent.handle, true, "A4x4"));
    let before = s.doc().unwrap().clone();
    for p in [json!({"fields":{"BOGUS":"x"}}), json!({"fields":{"TITLE":"Я".repeat(255)}}), json!({"fields":{"DESIGNATION":false}})] {
        assert!(s.execute("gost.document", &p).is_err());
        assert_eq!(s.doc().unwrap(), &before);
    }
}

#[test]
fn erasing_the_first_frame_promotes_the_next_managed_sheet_in_one_undo() {
    let mut s = crate::extensions::new_session();
    s.execute("gost.document", &json!({"fields":{"TITLE":"Корпус"}})).unwrap();
    s.execute("layout.new", &json!({"name":"Second"})).unwrap();
    let h = frame(s.doc().unwrap(), "GOST1").0.handle;
    s.execute("erase", &json!({"handles":[h.hex()]})).unwrap();
    assert_eq!(value(s.doc().unwrap(), "Second", "SHEET"), "1");
    assert_eq!(value(s.doc().unwrap(), "Second", "SHEETS"), "1");
    assert_eq!(value(s.doc().unwrap(), "Second", "TITLE"), "Корпус");
    assert!(form(s.doc().unwrap(), "Second").contains("form 1,"));
    s.undo().unwrap();
    assert!(s.doc().unwrap().entity(h).is_some());
    assert_eq!(value(s.doc().unwrap(), "Second", "SHEET"), "2");
    s.redo().unwrap();
    assert_eq!(value(s.doc().unwrap(), "Second", "SHEETS"), "1");
}

#[test]
fn additional_book_formats_keep_canonical_metadata_geometry_and_numbering() {
    let mut s = crate::extensions::new_session();
    s.execute("gost.document", &json!({"fields":{"TITLE":"Корпус","DESIGNATION":"АБВГ.001","MATERIAL":"Сталь"}})).unwrap();
    s.execute("gost.sheet", &json!({"layout":"Second","format":"А1 × 3","landscape":true})).unwrap();
    s.execute("layout.set", &json!({"name":"GOST1"})).unwrap();
    let line = s.execute("line", &json!({"points":[[30,100],[80,100]]})).unwrap();
    let user = Handle::parse_hex(line["handles"][0].as_str().unwrap()).unwrap();
    let geometry = s.doc().unwrap().entity(user).unwrap().kind.clone();
    let reference = frame(s.doc().unwrap(), "GOST1").0.handle;
    s.doc_mut()
        .unwrap()
        .modify_entity(reference, |e| {
            e.common.xdata.extend([RawTag { code: 1001, value: "OTHER_APP".into() }, RawTag { code: 1000, value: "keep me".into() }])
        })
        .unwrap();

    fn assert_page(d: &Drawing, reference: Handle, format: &str, portrait: (f64, f64), landscape: bool) {
        let page = &d.layout("GOST1").unwrap().page;
        assert_eq!((page.width_mm, page.height_mm), portrait);
        assert_eq!(page.paper, format);
        assert_eq!(page.landscape, landscape);
        let (w, h) = if landscape { (portrait.1, portrait.0) } else { portrait };
        assert_eq!(cadcraft_render::sheet(d, "GOST1").unwrap().size, cadcraft_geom::Vec2::new(w, h));
        assert!(frame_fits(d, reference, landscape, format));
        let record: Record = data::load(&frame(d, "GOST1").0.common, KIND).unwrap().unwrap();
        assert_eq!(record.fields.get("FORMAT").unwrap(), format);
        for (tag, expected) in
            [("FORMAT", format), ("TITLE", "Корпус"), ("MATERIAL", "Сталь"), ("REV1_DOCUMENT", "Изм.1"), ("SHEET", "1"), ("SHEETS", "2")]
        {
            assert_eq!(value(d, "GOST1", tag), expected);
        }
        assert_eq!(value(d, "Second", "FORMAT"), "A1x3");
        assert_eq!(value(d, "Second", "SHEET"), "2");
        assert_eq!(value(d, "Second", "DESIGNATION_TOP"), "АБВГ.001");
    }

    for (input, format, portrait, landscape) in [
        ("a1 × 3", "A1x3", (841.0, 1783.0), false),
        ("a1 × 3", "A1x3", (841.0, 1783.0), true),
        ("А4 х 4", "A4x4", (297.0, 841.0), false),
        ("А4 х 4", "A4x4", (297.0, 841.0), true),
    ] {
        let before = cadcraft_io::write_dxf(s.doc().unwrap());
        let undo = s.state().unwrap().undo.len();
        s.execute("gost.sheet.set", &json!({"layout":"GOST1","format":input,"landscape":landscape,"fields":{"REV1_DOCUMENT":"Изм.1"}})).unwrap();
        let d = s.doc().unwrap();
        let (entity, _) = frame(d, "GOST1");
        assert_eq!(entity.handle, reference);
        assert_eq!(d.entity(user).unwrap().kind, geometry);
        assert!(entity.common.xdata.iter().any(|t| t.value == "keep me"));
        assert_page(d, reference, format, portrait, landscape);
        assert_eq!(s.state().unwrap().undo.len(), undo + 1);
        let after = cadcraft_io::write_dxf(d);
        s.undo().unwrap();
        assert_eq!(cadcraft_io::write_dxf(s.doc().unwrap()), before);
        s.redo().unwrap();
        assert_eq!(cadcraft_io::write_dxf(s.doc().unwrap()), after);
    }

    let reopened = cadcraft_io::read_dxf(cadcraft_io::write_dxf(s.doc().unwrap()).as_bytes()).unwrap();
    s.open_drawing(reopened, "Additional formats", None);
    s.execute("gost.book.sync", &json!({})).unwrap();
    assert_eq!(value(s.doc().unwrap(), "GOST1", "FORMAT"), "A4x4");
    assert_eq!(s.doc().unwrap().entity(user).unwrap().kind, geometry);
    assert!(frame_fits(s.doc().unwrap(), reference, true, "A4x4"));
    s.execute("gost.sheet.order", &json!({"layout":"Second","index":1})).unwrap();
    assert!(form(s.doc().unwrap(), "Second").contains("form 1, A1x3"));
    assert!(form(s.doc().unwrap(), "GOST1").contains("form 2a, A4x4"));
    assert_eq!(value(s.doc().unwrap(), "Second", "TITLE"), "Корпус");
    assert_eq!(value(s.doc().unwrap(), "Second", "MATERIAL"), "Сталь");
    assert_eq!(value(s.doc().unwrap(), "GOST1", "SHEET"), "2");
    assert_eq!(value(s.doc().unwrap(), "Second", "SHEET"), "1");
    assert_eq!(value(s.doc().unwrap(), "Second", "SHEETS"), "2");
    assert!(frame_fits(s.doc().unwrap(), frame(s.doc().unwrap(), "Second").0.handle, true, "A1x3"));
    s.undo().unwrap();
    assert_eq!(value(s.doc().unwrap(), "GOST1", "TITLE"), "Корпус");
    assert_eq!(value(s.doc().unwrap(), "GOST1", "SHEET"), "1");
    s.redo().unwrap();
    assert_eq!(value(s.doc().unwrap(), "GOST1", "SHEET"), "2");
    assert_eq!(s.doc().unwrap().entity(user).unwrap().kind, geometry);
}

#[test]
fn invalid_additional_format_updates_cannot_mutate_a_book_or_its_undo_history() {
    let mut s = crate::extensions::new_session();
    s.execute("gost.sheet.set", &json!({"layout":"GOST1","format":"A4x4","landscape":false})).unwrap();
    s.execute("gost.sheet", &json!({"layout":"Second","format":"A1x3"})).unwrap();
    let before = s.state().unwrap().doc.clone();
    let undo = s.state().unwrap().undo.len();
    let space = s.space().clone();
    for p in [
        json!({"layout":"GOST1","format":"A1x5","fields":{"TITLE":"Не менять"}}),
        json!({"layout":"GOST1","format":"A4x2"}),
        json!({"layout":"GOST1","format":"A4x10"}),
        json!({"layout":"GOST1","format":"A3x2.5"}),
        json!({"layout":"GOST1","format":"A1x3","landscape":true,"fields":{"TITLE":"Ш".repeat(200)}}),
        json!({"layout":"GOST1","format":"A4","landscape":true}),
    ] {
        assert!(s.execute("gost.sheet.set", &p).is_err(), "must reject {p}");
        assert!(Arc::ptr_eq(&before, &s.state().unwrap().doc), "must not edit for {p}");
        assert_eq!(s.state().unwrap().undo.len(), undo);
        assert_eq!(s.space(), space);
    }
}

#[test]
fn independent_form_two_survives_edit_rebuild_dxf_and_undo_with_hidden_fields() {
    let mut s = crate::extensions::new_session();
    let result = s
        .execute(
            "gost.sheet",
            &json!({
                "layout":"Text","form":"2","fields":{"TITLE":"Записка","DESIGNATION":"АБВГ.001 ПЗ","SHEET":"7","SHEETS":"9"}
            }),
        )
        .unwrap();
    assert_eq!(result["form"], "2");
    let handle = frame(s.doc().unwrap(), "Text").0.handle;
    let payload: Value = data::load(&frame(s.doc().unwrap(), "Text").0.common, KIND).unwrap().unwrap();
    assert_eq!(payload["form"], "2");
    assert_eq!(payload["automatic"], false);
    let user = s.execute("line", &json!({"points":[[30,100],[80,100]]})).unwrap()["handles"][0].as_str().and_then(Handle::parse_hex).unwrap();
    s.execute("attedit", &json!({"handle":handle.hex(),"values":{"TITLE":"Изменено","DEVELOPER_DATE":"26.11"}})).unwrap();
    let before = s.doc().unwrap().clone();
    let undo = s.state().unwrap().undo.len();
    let report = s.execute("gost.sheet.set", &json!({"layout":"Text","format":"A3","landscape":true})).unwrap();
    assert_eq!(s.state().unwrap().undo.len(), undo + 1);
    let sheet = report["sheets"].as_array().unwrap().iter().find(|f| f["layout"] == "Text").unwrap();
    assert_eq!(sheet["form"], "2");
    assert_eq!(sheet["automatic"], false);
    assert_eq!(frame(s.doc().unwrap(), "Text").0.handle, handle);
    assert!(s.doc().unwrap().entity(user).is_some());
    assert!(frame_fits(s.doc().unwrap(), handle, true, "A3"));
    assert_eq!(value(s.doc().unwrap(), "Text", "TITLE"), "Изменено");
    assert_eq!(value(s.doc().unwrap(), "Text", "SHEET"), "7");
    assert_eq!(value(s.doc().unwrap(), "Text", "SHEETS"), "9");
    let b = s.doc().unwrap().block(&frame(s.doc().unwrap(), "Text").1.block).unwrap();
    assert!(b.entities.iter().any(|e| matches!(&e.kind, EntityKind::Line(l)
        if l.a == cadcraft_geom::Vec3::new(230.0,45.0,0.0) && l.b == cadcraft_geom::Vec3::new(415.0,45.0,0.0))));
    assert!(b.entities.iter().any(|e| matches!(&e.kind, EntityKind::Line(l)
        if l.a == cadcraft_geom::Vec3::new(230.0,45.0,0.0) && l.b == cadcraft_geom::Vec3::new(230.0,5.0,0.0))));
    s.undo().unwrap();
    assert_eq!(s.doc().unwrap(), &before);
    s.redo().unwrap();
    let reopened = cadcraft_io::read_dxf(cadcraft_io::write_dxf(s.doc().unwrap()).as_bytes()).unwrap();
    s.open_drawing(reopened, "Reopened", None);
    s.execute("gost.sheet.set", &json!({"layout":"Text","fields":{"ORG":"Бюро"}})).unwrap();
    assert!(form(s.doc().unwrap(), "Text").contains("form 2,"));
    assert_eq!(value(s.doc().unwrap(), "Text", "DEVELOPER_DATE"), "26.11");
    assert_eq!(value(s.doc().unwrap(), "Text", "ORG"), "Бюро");
    s.execute("gost.sheet.set", &json!({"layout":"Text","form":"2a"})).unwrap();
    assert!(!frame(s.doc().unwrap(), "Text").1.attribs.iter().any(|a| a.tag == "TITLE"));
    s.execute("gost.sheet.set", &json!({"layout":"Text","form":"2","fields":{"SHEETS":"10"}})).unwrap();
    assert_eq!(value(s.doc().unwrap(), "Text", "TITLE"), "Изменено");
    assert_eq!(value(s.doc().unwrap(), "Text", "SHEETS"), "10");
    assert!(!frame(s.doc().unwrap(), "Text").1.attribs.iter().any(|a| a.tag == "DESIGNATION_TOP"));
    s.undo().unwrap();
    assert!(form(s.doc().unwrap(), "Text").contains("form 2a,"));
    s.redo().unwrap();
    assert!(form(s.doc().unwrap(), "Text").contains("form 2,"));
}

#[test]
fn form_two_stays_outside_graphical_numbering_order_and_promotion() {
    let mut s = crate::extensions::new_session();
    s.execute("gost.sheet", &json!({"layout":"Text","form":"2","fields":{"TITLE":"Записка","SHEET":"7","SHEETS":"9"}})).unwrap();
    let text = frame(s.doc().unwrap(), "Text").0.handle;
    s.execute("gost.sheet", &json!({"layout":"Second"})).unwrap();
    s.execute("gost.sheet.order", &json!({"layout":"Text","index":1})).unwrap();
    s.execute("gost.book.sync", &json!({})).unwrap();
    assert_eq!(value(s.doc().unwrap(), "GOST1", "SHEETS"), "2");
    assert_eq!(value(s.doc().unwrap(), "Second", "SHEET"), "2");
    assert!(form(s.doc().unwrap(), "Second").contains("form 2a,"));
    s.execute("layout.delete", &json!({"name":"GOST1"})).unwrap();
    assert!(form(s.doc().unwrap(), "Second").contains("form 1,"));
    assert!(form(s.doc().unwrap(), "Text").contains("form 2,"));
    assert_eq!(frame(s.doc().unwrap(), "Text").0.handle, text);
    for (tag, expected) in [("SHEET", "7"), ("SHEETS", "9"), ("TITLE", "Записка")] {
        assert_eq!(value(s.doc().unwrap(), "Text", tag), expected);
    }
    s.undo().unwrap();
    assert_eq!(value(s.doc().unwrap(), "Second", "SHEET"), "2");
    s.redo().unwrap();
    assert!(form(s.doc().unwrap(), "Text").contains("form 2,"));
    let before = s.state().unwrap().doc.clone();
    let undo = s.state().unwrap().undo.len();
    for params in [
        json!({"layout":"Text","automatic":true}),
        json!({"layout":"Text","form":"bogus"}),
        json!({"layout":"Text","form":2}),
        json!({"layout":"Second","form":"2"}),
        json!({"layout":"Text","fields":{"TITLE":"Ш".repeat(255)}}),
    ] {
        assert!(s.execute("gost.sheet.set", &params).is_err(), "{params}");
        assert!(Arc::ptr_eq(&before, &s.state().unwrap().doc));
        assert_eq!(s.state().unwrap().undo.len(), undo);
    }
}

#[test]
fn legacy_sheet_records_without_form_migrate_without_changing_geometry_type() {
    let mut s = crate::extensions::new_session();
    for code in ["1", "2a"] {
        let layout = format!("Legacy{code}");
        s.execute("gost.sheet", &json!({"layout":layout,"form":code,"fields":{"DESIGNATION":"СТАР.001"}})).unwrap();
        let (entity, _) = frame(s.doc().unwrap(), &layout);
        let handle = entity.handle;
        let mut common = entity.common.clone();
        // Actual pre-form payload, encoded through the unchanged version-1 xdata codec.
        data::save(&mut common, KIND, &json!({"automatic":false,"fields":{"DESIGNATION":"СТАР.001","FORMAT":"A4"}})).unwrap();
        s.doc_mut().unwrap().modify_entity(handle, |e| e.common = common).unwrap();
    }
    let auto = frame(s.doc().unwrap(), "GOST1").0;
    let auto_handle = auto.handle;
    let mut common = auto.common.clone();
    data::save(&mut common, KIND, &json!({"automatic":true,"fields":{"TITLE":"Старый чертёж"}})).unwrap();
    s.doc_mut().unwrap().modify_entity(auto_handle, |e| e.common = common).unwrap();
    let reopened = cadcraft_io::read_dxf(cadcraft_io::write_dxf(s.doc().unwrap()).as_bytes()).unwrap();
    s.open_drawing(reopened, "Legacy", None);
    s.execute("gost.book.sync", &json!({})).unwrap();
    let auto_payload: Value = data::load(&frame(s.doc().unwrap(), "GOST1").0.common, KIND).unwrap().unwrap();
    assert_eq!(auto_payload["form"], "1");
    assert!(form(s.doc().unwrap(), "GOST1").contains("form 1,"));
    for code in ["1", "2a"] {
        let layout = format!("Legacy{code}");
        let report = s.execute("gost.sheet.set", &json!({"layout":layout,"format":"A3","landscape":true})).unwrap();
        let sheet = report["sheets"].as_array().unwrap().iter().find(|f| f["layout"] == layout).unwrap();
        assert_eq!(sheet["form"], code);
        assert_eq!(sheet["automatic"], false);
        let payload: Value = data::load(&frame(s.doc().unwrap(), &layout).0.common, KIND).unwrap().unwrap();
        assert_eq!(payload["form"], code);
        assert_eq!(value(s.doc().unwrap(), &layout, "DESIGNATION"), "СТАР.001");
    }
    // A continuation can become form 2 and fill a newly applicable field in one command.
    s.execute("gost.sheet.set", &json!({"layout":"Legacy2a","form":"2","fields":{"SHEETS":"3"}})).unwrap();
    assert_eq!(value(s.doc().unwrap(), "Legacy2a", "SHEETS"), "3");
    assert!(form(s.doc().unwrap(), "Legacy2a").contains("form 2,"));
}
