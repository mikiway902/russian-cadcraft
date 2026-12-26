//! Document-owned, user-supplied materials. Applying a designation delegates to
//! the drawing-book API; catalog properties never calculate mass or modify sources.
use super::data;
use crate::{
    Result, Session,
    cmd::{CommandSpec, bad},
    find_command,
};
use cadcraft_doc::{Common, Drawing, Handle, RawTag, foreign::ForeignObject};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::{collections::BTreeMap, sync::Arc};

const CMD: &str = "gost.materials";
const RECORD: &str = "CADCRAFT_GOST_MATERIALS";
const KIND: &str = "materials";
const MAX_ENTRIES: usize = 128;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Entry {
    id: String,
    name: String,
    designation: String,
    #[serde(default)]
    standard: String,
    #[serde(default)]
    source: String,
    #[serde(default)]
    properties: BTreeMap<String, String>,
}

#[derive(Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Catalog {
    entries: BTreeMap<String, Entry>,
}

pub(super) fn specs() -> Vec<CommandSpec> {
    vec![CommandSpec::new(CMD, "GOST Materials Catalog", run)
        .menu(&["Format", "GOST", "GOST Materials Catalog"])
        .params("{action?:list|upsert|delete|apply (list), entry?:{id,name,designation,standard?:string,source?:string,properties?:{key:string}}, id?:string, layout?:string (current paper tab)}; upsert replaces an entry with the same stable case-sensitive ASCII id; apply writes designation to MATERIAL using gost.sheet.set (managed book or independent target only); no engineering constants or mass calculation")]
}

fn text(value: &str, max: usize, required: bool) -> bool {
    (!required || !value.trim().is_empty()) && value.chars().count() <= max && !value.chars().any(char::is_control)
}

fn valid_id(id: &str) -> bool {
    !id.is_empty() && id.len() <= 64 && id.bytes().all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.'))
}

fn validate(entry: &Entry) -> Result<()> {
    if !valid_id(&entry.id) {
        return Err(bad(CMD, "id must contain 1..64 ASCII letters, digits, dots, underscores or hyphens"));
    }
    if !text(&entry.name, 255, true) || !text(&entry.designation, 255, true) || !text(&entry.standard, 255, false) || !text(&entry.source, 255, false)
    {
        return Err(bad(CMD, "name and designation are required; text fields allow at most 255 characters without controls"));
    }
    if entry.properties.len() > 32 || entry.properties.iter().any(|(k, v)| !text(k, 64, true) || !text(v, 255, true)) {
        return Err(bad(
            CMD,
            "at most 32 explicit properties; nonempty names up to 64 and values up to 255 characters without controls (include units in values)",
        ));
    }
    Ok(())
}

fn record(d: &Drawing) -> Result<Option<&ForeignObject>> {
    let mut entries = d.foreign.dictionary.iter().filter(|(key, _)| key.eq_ignore_ascii_case(RECORD));
    let Some((_, handle)) = entries.next() else { return Ok(None) };
    if entries.next().is_some() {
        return Err(bad(CMD, "duplicate materials dictionary entries"));
    }
    let mut objects = d.foreign.objects.iter().filter(|o| o.handle == *handle);
    let object = objects
        .next()
        .filter(|o| o.kind.eq_ignore_ascii_case("XRECORD"))
        .ok_or_else(|| bad(CMD, "materials dictionary entry must reference an XRECORD"))?;
    if objects.next().is_some() {
        return Err(bad(CMD, "duplicate materials XRECORD handles"));
    }
    Ok(Some(object))
}

fn load(d: &Drawing) -> Result<Catalog> {
    let Some(record) = record(d)? else { return Ok(Catalog::default()) };
    // Reuse the bounded/versioned extension codec, with XRECORD string chunks
    // (group 1) instead of entity xdata strings (group 1000).
    let mut common = Common::default();
    common.xdata.push(RawTag { code: 1001, value: "CADCRAFTGOST".into() });
    let mut bytes = 0usize;
    for (index, tag) in record.tags.iter().filter(|t| t.code == 1).enumerate() {
        if index >= 64 || tag.value.len() > 255 || tag.value.len() > 12_000 - bytes {
            return Err(bad(CMD, "materials metadata exceeds bounded XRECORD chunks or 12000 bytes"));
        }
        bytes += tag.value.len();
        common.xdata.push(RawTag { code: 1000, value: tag.value.clone() });
    }
    let catalog: Catalog = data::load(&common, KIND)?.ok_or_else(|| bad(CMD, "materials metadata kind missing"))?;
    if catalog.entries.len() > MAX_ENTRIES {
        return Err(bad(CMD, "at most 128 materials"));
    }
    for (id, entry) in &catalog.entries {
        validate(entry)?;
        if id != &entry.id {
            return Err(bad(CMD, "material key does not match stable id"));
        }
    }
    Ok(catalog)
}

fn encode(catalog: &Catalog) -> Result<Vec<RawTag>> {
    let mut common = Common::default();
    data::save(&mut common, KIND, catalog)?;
    Ok(common.xdata.into_iter().filter(|t| t.code == 1000).map(|t| RawTag { code: 1, value: t.value }).collect())
}

fn persist(d: &mut Drawing, existing: Option<Handle>, chunks: Vec<RawTag>) {
    let handle = existing.unwrap_or_else(|| d.new_handle());
    let owner = d.foreign.targets.iter().find(|(_, role)| role.0 == "NOD" && role.1.is_empty()).map(|(h, _)| *h);
    let owner = owner.unwrap_or_else(|| d.new_handle());
    let mut tags = vec![
        RawTag { code: 5, value: handle.hex() },
        RawTag { code: 330, value: owner.hex() },
        RawTag { code: 100, value: "AcDbXrecord".into() },
        RawTag { code: 280, value: "1".into() },
    ];
    tags.extend(chunks);
    let foreign = Arc::make_mut(&mut d.foreign);
    foreign.targets.insert(owner, ("NOD".into(), String::new()));
    if let Some(object) = foreign.objects.iter_mut().find(|o| o.handle == handle) {
        object.tags = tags;
    } else {
        foreign.objects.push(ForeignObject { handle, kind: "XRECORD".into(), tags });
        foreign.dictionary.push((RECORD.into(), handle));
    }
}

fn native(s: &mut Session, command: &str, params: &Value) -> Result<Value> {
    let spec = find_command(command).ok_or_else(|| bad(CMD, "native drawing-book command unavailable"))?;
    // Do not nest Session::execute: the outer materials command owns the single
    // transaction, event pass and Undo step.
    (spec.run)(s, params)
}

fn report(catalog: &Catalog) -> Value {
    json!({"entries":catalog.entries.values().collect::<Vec<_>>(),"limits":{"entries":MAX_ENTRIES,"metadata_bytes":12000,"properties":32},"application_field":"MATERIAL"})
}

fn run(s: &mut Session, p: &Value) -> Result<Value> {
    let object = p.as_object().ok_or_else(|| bad(CMD, "parameters must be an object"))?;
    let action = match p.get("action") {
        Some(v) => v.as_str().ok_or_else(|| bad(CMD, "action must be a string"))?,
        None => "list",
    };
    let allowed: &[&str] = match action {
        "list" => &["action"],
        "upsert" => &["action", "entry"],
        "delete" => &["action", "id"],
        "apply" => &["action", "id", "layout"],
        _ => return Err(bad(CMD, "action must be list, upsert, delete or apply")),
    };
    if object.keys().any(|k| !allowed.contains(&k.as_str())) {
        return Err(bad(CMD, "unknown parameter for action"));
    }
    let mut catalog = load(s.doc()?)?;
    match action {
        "list" => return Ok(report(&catalog)),
        "upsert" => {
            let value = p.get("entry").ok_or_else(|| bad(CMD, "entry required"))?;
            // Bound untrusted fields before deserializing owned strings.
            let fields = value.as_object().filter(|o| o.len() <= 6).ok_or_else(|| bad(CMD, "entry must be an object with known material fields"))?;
            for (key, value) in fields {
                if key == "properties" {
                    let properties = value
                        .as_object()
                        .filter(|o| o.len() <= 32)
                        .ok_or_else(|| bad(CMD, "properties must be an object with at most 32 explicit values"))?;
                    if properties.iter().any(|(k, v)| !text(k, 64, true) || !v.as_str().is_some_and(|v| text(v, 255, true))) {
                        return Err(bad(CMD, "invalid property name or value"));
                    }
                } else if !matches!(key.as_str(), "id" | "name" | "designation" | "standard" | "source")
                    || !value.as_str().is_some_and(|v| text(v, 255, false))
                {
                    return Err(bad(CMD, "invalid material field"));
                }
            }
            let entry = Entry::deserialize(value).map_err(|e| bad(CMD, format!("invalid entry: {e}")))?;
            validate(&entry)?;
            if catalog.entries.get(&entry.id) == Some(&entry) {
                return Ok(report(&catalog));
            }
            if catalog.entries.len() >= MAX_ENTRIES && !catalog.entries.contains_key(&entry.id) {
                return Err(bad(CMD, "at most 128 materials"));
            }
            catalog.entries.insert(entry.id.clone(), entry);
        }
        "delete" | "apply" => {
            let id = p.get("id").and_then(Value::as_str).filter(|id| valid_id(id)).ok_or_else(|| bad(CMD, "valid material id required"))?;
            let entry = catalog.entries.get(id).ok_or_else(|| bad(CMD, "material id not found"))?;
            if action == "apply" {
                let layout = match p.get("layout") {
                    Some(v) => v
                        .as_str()
                        .filter(|v| text(v, 255, true))
                        .ok_or_else(|| bad(CMD, "layout must be a nonempty string up to 255 characters"))?
                        .to_string(),
                    None => s.space().layout().ok_or_else(|| bad(CMD, "layout required in Model space"))?.to_string(),
                };
                let book = native(s, "gost.document", &json!({}))?;
                let sheet = book["sheets"]
                    .as_array()
                    .and_then(|sheets| sheets.iter().find(|sheet| sheet["layout"].as_str().is_some_and(|n| n.eq_ignore_ascii_case(&layout))))
                    .ok_or_else(|| bad(CMD, "native GOST sheet not found"))?;
                let managed = sheet["automatic"].as_bool() == Some(true);
                let canonical = sheet["layout"].as_str().ok_or_else(|| bad(CMD, "sheet layout missing"))?.to_string();
                let updated: Vec<_> = book["sheets"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .filter(|sheet| if managed { sheet["automatic"] == true } else { sheet["layout"] == canonical })
                    .filter_map(|sheet| sheet["layout"].as_str().map(str::to_string))
                    .collect();
                let book = native(s, "gost.sheet.set", &json!({"layout":canonical,"fields":{"MATERIAL":entry.designation}}))?;
                return Ok(
                    json!({"id":id,"material":entry.designation,"layout":canonical,"scope":if managed {"managed_book"} else {"independent_sheet"},"updated_layouts":updated,"document":book}),
                );
            }
            catalog.entries.remove(id);
        }
        _ => return Err(bad(CMD, "unsupported material action")),
    }
    // Complete every fallible validation/encoding step before acquiring doc_mut.
    let chunks = encode(&catalog)?;
    let existing = record(s.doc()?)?.map(|o| o.handle);
    persist(s.doc_mut()?, existing, chunks);
    Ok(report(&catalog))
}

#[cfg(test)]
#[path = "materials_tests.rs"]
mod tests;
