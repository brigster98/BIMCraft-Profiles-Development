//! The combined build's own files (`combined.rs`): those of its format 24 builds read, and copies for upstream main.
use serde_json::{Value, json};

use crate::engine::Session;
use crate::geom::P2;

fn run(s: &mut Session, id: &str, p: Value) -> Value {
    s.execute(id, &p).unwrap_or_else(|e| panic!("{id} {p}: {e}"))
}

fn file(name: &str) -> std::path::PathBuf {
    std::env::temp_dir().join(format!("bimcraft-combined-{}-{name}.bimc", std::process::id()))
}

/// A project's file, as JSON.
fn written(s: &mut Session, name: &str, p: Value) -> (std::path::PathBuf, Value, Value) {
    let path = file(name);
    let mut p = p;
    p["path"] = json!(path);
    let said = run(s, "save", p);
    let v = serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
    (path, v, said)
}

#[test]
fn a_file_of_format_24_opens_with_its_sheet_its_turned_tag_and_its_filled_region() {
    let mut s = Session::new();
    run(&mut s, "type", json!({"category": "floor", "name": "2x8", "layers": [{"function": "structure", "thickness": 184}]}));
    run(&mut s, "type", json!({"category": "framing", "name": "Cabin", "spacing": 406.4}));
    let floor = run(&mut s, "floor", json!({"boundary": [[0, 0], [4000, 0], [4000, 3000], [0, 3000]], "type": "2x8"}))["id"].clone();
    run(&mut s, "frame", json!({"id": floor, "type": "Cabin", "angle": 90}));
    let members = run(&mut s, "framing", json!({"id": floor}))["members"].clone();
    let joist = members.as_array().unwrap().iter().find(|m| m["role"] == "joist").unwrap()["key"].clone();
    let tag = run(&mut s, "tag", json!({"id": floor, "member": joist}))["ids"][0].to_string();
    run(&mut s, "sheet", json!({"name": "Plans", "size": "A2"}));
    run(
        &mut s,
        "family",
        json!({"name": "Blob", "category": "annotation", "types": {"A": {}}, "symbols": [{"fill": {"rings": [[[0, 0], [5, 0], [5, 5]]]}}]}),
    );
    let (path, mut v, _) = written(&mut s, "24", json!({}));
    // As the builds with #939 wrote it.
    v["format"] = json!(24);
    v["elements"][&tag]["rotate"] = json!(true);
    let o = v["elements"].as_object_mut().unwrap();
    o.insert("150000".into(), json!({"category": "array", "guid": crate::ids::Guid::new(), "kind": "linear", "count": 2}));
    let sheet = o.values_mut().find(|e| e["category"] == "sheet").unwrap().as_object_mut().unwrap();
    sheet.remove("size");
    sheet.insert("type".into(), json!(crate::ids::Guid::new()));
    v["types"]["sheet"] = json!({"No Title Block": {}});
    v["families"]["Blob"]["symbols"][0]["fill"] = json!({"sketch": [
        {"start": [0, 0], "end": [5, 0]}, {"start": [0, 5], "end": [0, 0]}, {"start": [5, 0], "end": [0, 5], "turn": 90}]});
    std::fs::write(&path, v.to_string()).unwrap();
    let mut s = Session::new();
    let said = run(&mut s, "open", json!({"path": path}));
    assert_eq!(said["left_out"], json!(["/elements/150000"]), "{said}");
    let (_, v, _) = written(&mut s, "22", json!({}));
    assert_eq!(v["format"], json!(22));
    assert_eq!(v["elements"][&tag]["orientation"], json!("model"), "a tag that turned with its joist still does");
    assert!(v["elements"].as_object().unwrap().values().any(|e| e["category"] == "sheet" && e["size"] == "A2"));
    let ring = v["families"]["Blob"]["symbols"][0]["fill"]["rings"][0].clone();
    let points: Vec<[f64; 2]> = serde_json::from_value(ring).unwrap();
    // The two straight lines' corners, and the quarter circle round (0, 0) from (5, 0) to (0, 5) as chords.
    assert_eq!(points.len(), 14, "{points:?}");
    assert!(points.iter().filter(|p| p[0].hypot(p[1]) > 1e-6).all(|p| (p[0].hypot(p[1]) - 5.0).abs() < 1e-9), "{points:?}");
}

#[test]
fn a_copy_for_main_goes_without_what_main_refuses_and_the_project_keeps_it() {
    let mut s = Session::new();
    let walls = run(&mut s, "wall", json!({"points": [[0, 0], [0, 6000], [8000, 6000], [8000, 0]], "closed": true}))["ids"].clone();
    let roof =
        run(&mut s, "roof", json!({"boundary": [[-600, -600], [8600, -600], [8600, 6600], [-600, 6600]], "slope": 30}))["id"].clone();
    let ring = |f: &dyn Fn(usize) -> Value| (0..4).map(f).collect::<Vec<_>>();
    let loops = json!([ring(&|k| json!({"roof": roof, "edge": k})), ring(&|k| json!({"wall": walls[k]}))]);
    run(&mut s, "soffit", json!({"loops": loops, "offset": 2800}));
    run(
        &mut s,
        "dimension",
        json!({"refs": [{"id": walls[0], "face": "core-left"}, {"id": walls[2], "face": "core-left"}], "at": [4000, 3000]}),
    );
    run(&mut s, "dimension", json!({"refs": [{"id": walls[0]}, {"id": walls[2]}], "at": [4000, 2000]}));
    let window = run(&mut s, "window", json!({"at": [4000, 0], "mark": "W1"}))["id"].clone();
    let view = run(&mut s, "elevation", json!({"name": "South", "start": [0, -3000], "end": [8000, -3000], "depth": 5000}))["id"].clone();
    run(&mut s, "tag", json!({"ids": [window], "view": view}));
    run(&mut s, "tag", json!({"ids": [window]}));
    let (own, _, _) = written(&mut s, "own", json!({}));
    let (_, v, said) = written(&mut s, "main", json!({"for_main": true}));
    let count = |v: &Value, c: &str| v["elements"].as_object().unwrap().values().filter(|e| e["category"] == c).count();
    assert_eq!((count(&v, "soffit"), count(&v, "dimension"), count(&v, "tag")), (0, 1, 1), "{said}");
    assert_eq!(count(&v, "wall"), 4);
    let without = said["without"].to_string();
    assert!(["1 soffits", "1 tags in sections", "1 dimensions to a wall's core"].iter().all(|w| without.contains(w)), "{said}");
    assert_eq!(s.path.as_deref(), Some(own.as_path()), "the project keeps its file");
    assert_eq!(s.model.elements.values().filter(|e| e.category() == "soffit").count(), 1, "and its soffit");
    assert!(s.execute("save", &json!({"path": own, "for_main": true})).is_err(), "never over the project itself");
}

#[test]
fn a_copy_for_main_names_no_category_main_lacks_anywhere() {
    let mut s = Session::new();
    run(&mut s, "wall", json!({"points": [[0, 0], [0, 6000], [8000, 6000], [8000, 0]], "closed": true}));
    for (name, of) in [("Gutters", "gutter"), ("Soffits", "soffit"), ("Fascias", "fascia")] {
        run(&mut s, "schedule", json!({"name": name, "category": of}));
    }
    run(&mut s, "schedule", json!({"name": "Joists", "category": "framingmember", "fields": ["Role", "Size", "Species"]}));
    run(&mut s, "sheet", json!({"number": "A101", "name": "S"}));
    run(&mut s, "place", json!({"sheet": "A101", "view": "Gutters", "at": [200, 100]}));
    run(&mut s, "place", json!({"sheet": "A101", "view": "Fascias", "at": [200, 200]}));
    run(&mut s, "print_set", json!({"name": "All", "views": ["Gutters", "Fascias", "A101"]}));
    run(&mut s, "legend", json!({"sheet": "A101", "at": [40, 200], "category": "soffit"}));
    run(&mut s, "filter", json!({"name": "Sof", "categories": ["soffit"]}));
    run(&mut s, "filter", json!({"name": "Both", "categories": ["soffit", "wall"]}));
    run(&mut s, "graphics", json!({"view": "Level 1", "hide": ["soffit", "roofgutter", "roofrafterline", "door"]}));
    run(&mut s, "graphics", json!({"view": "Level 1", "filters": [{"filter": "Sof", "hidden": true}, {"filter": "Both", "hidden": true}]}));
    run(&mut s, "template", json!({"name": "T", "from": "Level 1"}));
    run(&mut s, "object_styles", json!({"categories": {"soffit": {"projection": 3}, "wall": {"projection": 4}}}));
    let (_, mut v, said) = written(&mut s, "names", json!({"for_main": true}));
    let count = |v: &Value, c: &str| v["elements"].as_object().unwrap().values().filter(|e| e["category"] == c).count();
    assert_eq!((count(&v, "schedule"), count(&v, "viewport"), count(&v, "table")), (2, 1, 0), "{said}");
    assert_eq!(v["print_sets"]["All"]["views"].as_array().map(Vec::len), Some(2), "{}", v["print_sets"]);
    assert_eq!(v["view_filters"].as_object().unwrap().keys().collect::<Vec<_>>(), ["Both"]);
    let level = v["elements"].as_object().unwrap().values().find(|e| e["name"] == "Level 1").unwrap();
    assert_eq!(level["graphics"]["filters"].as_array().map(Vec::len), Some(1), "{level}");
    assert!(level["graphics"]["categories"]["door"].is_object(), "what main knows stays: {level}");
    let joists = v["elements"].as_object().unwrap().values().find(|e| e["name"] == "Joists").unwrap();
    assert_eq!(joists["fields"].as_array().map(Vec::len), Some(1), "{joists}");
    // Nothing left names one, whether as a key or as a value; the types and the library are what main leaves out itself.
    for own in ["types", "library"] {
        v.as_object_mut().unwrap().remove(own);
    }
    for name in ["soffit", "gutter", "roofgutter", "roofrafterline"] {
        assert!(!v.to_string().contains(&format!("\"{name}\"")), "{name}: {v}");
    }
    let without = said["without"].to_string();
    assert!(without.contains("the view filter Sof") && without.contains("3 schedules and legends"), "{without}");
    assert_eq!(s.model.view_filters.len(), 2, "the project keeps its own");
    // The copy opens again.
    let (path, _, _) = written(&mut s, "names", json!({"for_main": true}));
    run(&mut Session::new(), "open", json!({"path": path}));
}

#[test]
fn a_file_of_format_24_with_detail_components_in_groups_opens_with_them_loose() {
    let mut s = Session::new();
    run(&mut s, "family", json!({"name": "Stud", "category": "annotation", "types": {"A": {}}, "symbols": [{"line": [[0, 0], [38, 89]]}]}));
    let lines: Vec<Value> = (0..4)
        .map(|i| run(&mut s, "detail_line", json!({"view": "Level 1", "start": [0, i * 100], "end": [500, i * 100]}))["id"].clone())
        .collect();
    run(&mut s, "create_group", json!({"ids": [lines[0], lines[1]], "name": "Studs"}));
    run(&mut s, "create_group", json!({"ids": [lines[2], lines[3]], "name": "Lines"}));
    let stud = run(&mut s, "annotation", json!({"family": "Stud", "at": [1000, 1000], "view": "Level 1"}))["id"].to_string();
    let (path, mut v, _) = written(&mut s, "groups", json!({}));
    v["format"] = json!(24);
    // The first line of the first group a detail component instead, as #939 grouped them.
    let mut member = v["elements"][&stud].clone();
    member.as_object_mut().unwrap().remove("guid");
    v["detail_groups"]["Studs"]["members"][0]["element"] = member;
    std::fs::write(&path, v.to_string()).unwrap();
    let mut s = Session::new();
    let said = run(&mut s, "open", json!({"path": path}));
    assert_eq!(said["left_out"], json!(["/detail_groups/Studs"]), "{said}");
    let count = |c: &str| s.model.elements.values().filter(|e| e.category() == c).count();
    assert_eq!((count("detailgroup"), count("line"), count("annotation")), (1, 4, 1), "its members stay, loose");
    assert_eq!(s.model.detail_groups.keys().collect::<Vec<_>>(), ["Lines"]);
}

#[test]
fn a_file_of_format_24_keeps_what_its_sheets_said_and_its_title_blocks_letter_it() {
    let mut s = Session::new();
    run(&mut s, "sheet", json!({"name": "Plans", "size": "A3"}));
    run(&mut s, "schedule", json!({"name": "Sheets", "category": "sheet", "fields": ["Number", "Name"]}));
    let (path, mut v, _) = written(&mut s, "sheets24", json!({}));
    v["format"] = json!(24);
    let mut title = serde_json::to_value(crate::family::title_block::starter(&s.model).unwrap()).unwrap();
    title["symbols"] = json!([{"text": {"at": [10, 10], "height": 2.5, "value": "{Created By}", "parts": [{"parameter": "Created By"}]}}]);
    title.as_object_mut().unwrap().remove("guid");
    let types: Vec<String> = title["types"].as_object().unwrap().keys().cloned().collect();
    v["families"]["Office"] = title;
    let mut sheet = Value::Null;
    for e in v["elements"].as_object_mut().unwrap().values_mut() {
        if e["category"] == "sheet" {
            e["created_by"] = json!("MR");
            e["revision"] = json!("");
            sheet = e["guid"].clone();
        }
        if e["category"] == "schedule" {
            e["fields"] = json!([{"name": "Number"}, {"name": "Title Block"}, {"name": "Approved By"}]);
        }
    }
    // Its title block is the office's.
    let on = v["elements"].as_object_mut().unwrap().values_mut().find(|e| e["category"] == "annotation" && e["view"] == sheet).unwrap();
    on["family"] = json!("Office");
    on["type"] = json!(types[0]);
    std::fs::write(&path, v.to_string()).unwrap();
    let mut s = Session::new();
    let said = run(&mut s, "open", json!({"path": path}));
    assert_eq!(said["left_out_count"], json!(1), "only the sheet list's Title Block column: {said}");
    let sheet = s.model.sheets()[0];
    assert_eq!(crate::family::title_block::lettered(&s.model, sheet).unwrap(), ["MR"]);
    assert!(s.model.parameters.contains_key("Approved By"), "the sheet list still has the column");
    // Main reads the same from the copy for it, which has nothing of its own.
    let (path, _, _) = written(&mut s, "sheets24main", json!({"for_main": true}));
    run(&mut Session::new(), "open", json!({"path": path}));
}

#[test]
fn a_file_of_format_24_has_its_sheets_on_their_title_blocks_paper() {
    let mut s = Session::new();
    run(&mut s, "units", json!({"length": "ft"}));
    run(&mut s, "sheet", json!({"number": "A1", "name": "Plans", "size": "A3"}));
    run(&mut s, "sheet", json!({"number": "A2", "name": "Tall", "size": "A3"}));
    let (path, mut v, _) = written(&mut s, "paper24", json!({}));
    v["format"] = json!(24);
    // The second sheet's title block is the office's own, on 11 x 17 stood up.
    let mut office = serde_json::to_value(crate::family::title_block::starter(&s.model).unwrap()).unwrap();
    office.as_object_mut().unwrap().remove("guid");
    let (width, height) = ("Sheet Width", "Sheet Height");
    office["types"] = json!({"11x17": {width: 279.4, height: 431.8}});
    v["families"]["Office"] = office;
    let mut second = Value::Null;
    for e in v["elements"].as_object_mut().unwrap().values_mut().filter(|e| e["category"] == "sheet") {
        // As build 2 wrote them: no size of their own.
        e.as_object_mut().unwrap().remove("size");
        if e["number"] == "A2" {
            second = e["guid"].clone();
        }
    }
    let on = v["elements"].as_object_mut().unwrap().values_mut().find(|e| e["category"] == "annotation" && e["view"] == second).unwrap();
    on["family"] = json!("Office");
    on["type"] = json!("11x17");
    std::fs::write(&path, v.to_string()).unwrap();
    let mut s = Session::new();
    run(&mut s, "open", json!({"path": path}));
    let own = |s: &Session| -> Vec<_> { s.model.sheets().into_iter().map(|id| s.model.sheet(id).unwrap().paper().unwrap()).collect() };
    assert_eq!(own(&s), [P2(420.0, 297.0), P2(279.4, 431.8)], "not ARCH D");
    // So a sheet printed is as big as its title block, here and in main.
    let (path, _, _) = written(&mut s, "paper24main", json!({"for_main": true}));
    let mut main = Session::new();
    run(&mut main, "open", json!({"path": path}));
    assert_eq!(own(&main), own(&s));
}
