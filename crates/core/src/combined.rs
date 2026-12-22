//! The user's own combined build only, never upstream: the files of its earlier builds, and copies for upstream main.
//!
//! The first two combined builds held detail components (#939), which wrote file format 24. This one keeps upstream main's
//! 22, so it brings such a file back as it is read ([`from_24`]). What #939 alone had goes, named in what `open` calls
//! `left_out`: a sheet's type (its title block stays, an annotation of its own), an array's tie between its items (the items
//! stay, as groups), the draw order of details, dimensions to a region's edges, and the detail groups that hold detail
//! components, which only #939 groups (their members stay, loose).
//!
//! Upstream main reads this build's 22 but for some things it doesn't know yet, any of which makes it refuse the whole
//! file. `save {for_main}` writes a copy without them ([`for_main`]); the project itself keeps them.

use std::collections::{BTreeMap, BTreeSet};

use serde_json::{Map, Value, json};

use crate::geom::P2;
use crate::model::{Element, Model, SheetOrientation};

/// Whether `format` is one of the earlier combined builds', which [`from_24`] brings back.
pub(crate) fn is_newer(format: u64) -> bool {
    format == 24
}

fn object<'a>(v: &'a mut Value, key: &str) -> Option<&'a mut Map<String, Value>> {
    v.get_mut(key).and_then(Value::as_object_mut)
}

fn category(e: &Value) -> &str {
    e.get("category").and_then(Value::as_str).unwrap_or("")
}

/// Every element of a file, those in its model and detail groups too, given to `f`.
fn each_element(v: &mut Value, f: &mut dyn FnMut(&mut Value)) {
    for e in object(v, "elements").into_iter().flat_map(|es| es.values_mut()) {
        f(e);
    }
    for key in ["detail_groups", "model_groups"] {
        for g in object(v, key).into_iter().flat_map(|gs| gs.values_mut()) {
            for m in g.get_mut("members").and_then(Value::as_array_mut).into_iter().flatten() {
                if let Some(e) = m.get_mut("element") {
                    f(e);
                }
            }
        }
    }
}

/// The detail and model groups `which` picks (by its key, `detail_groups` or `model_groups`, and its type) taken out with
/// every one placed, their members left loose where they are; their paths.
fn ungroup(v: &mut Value, which: &dyn Fn(&str, &Value) -> bool) -> Vec<String> {
    let mut out = Vec::new();
    for (key, placed, kind) in [("detail_groups", "detailgroup", "detail-group"), ("model_groups", "modelgroup", "model-group")] {
        let names: Vec<String> =
            object(v, key).into_iter().flatten().filter(|(_, g)| which(key, g)).map(|(name, _)| name.clone()).collect();
        // A placed one names its type by the library's GUID for it, or by its name in an old file.
        let mut types: BTreeSet<String> = names.iter().cloned().collect();
        for l in object(v, "library").into_iter().flat_map(|l| l.values()) {
            let is = |k: &str| l.get(k).and_then(Value::as_str);
            if is("kind") == Some(kind) && is("name").is_some_and(|n| names.iter().any(|x| x == n)) {
                types.extend(is("guid").map(str::to_string));
            }
        }
        if let Some(groups) = object(v, key) {
            groups.retain(|name, _| !names.contains(name));
        }
        if let Some(es) = object(v, "elements") {
            es.retain(|_, e| !(category(e) == placed && e.get("type").and_then(Value::as_str).is_some_and(|t| types.contains(t))));
        }
        out.extend(names.iter().map(|name| format!("/{key}/{}", crate::lenient::escaped(name))));
    }
    out
}

/// Whether group type `g` holds a member of category `c`.
fn holds(g: &Value, c: &str) -> bool {
    g.get("members").and_then(Value::as_array).is_some_and(|ms| ms.iter().any(|m| m.get("element").is_some_and(|e| category(e) == c)))
}

/// Every symbol of `list`, and those inside a mirrored or repeated one, whose fill can't be read back is taken out.
fn fills_as_rings(list: &mut Vec<Value>) -> usize {
    let before = list.len();
    list.retain_mut(|s| {
        let Some(fill) = s.get_mut("fill").and_then(Value::as_object_mut) else { return true };
        let Some(lines) = fill.remove("sketch") else { return true };
        match rings(&lines) {
            Some(r) => {
                fill.insert("rings".into(), r);
                true
            }
            None => false,
        }
    });
    before - list.len()
}

/// The closed rings of points a fill's sketch lines make, an arc and a circle as chords of 7.5° or less: none when the lines
/// don't close, or an arc is drawn by formulas.
fn rings(lines: &Value) -> Option<Value> {
    const STEP: f64 = 7.5;
    let number = |v: &Value| v.as_f64().filter(|n| n.is_finite());
    let point = |v: &Value| Some((number(v.get(0)?)?, number(v.get(1)?)?));
    let mut left: Vec<(Value, Value, Vec<Value>)> = Vec::new();
    let mut out: Vec<Value> = Vec::new();
    for l in lines.as_array()? {
        if let (Some(c), Some(r)) = (l.get("centre"), l.get("radius")) {
            let ((x, y), r) = (point(c)?, number(r)?);
            let n = (360.0 / STEP) as usize;
            let at = |i: usize| (i as f64 * STEP).to_radians();
            out.push((0..n).map(|i| json!([x + r * at(i).cos(), y + r * at(i).sin()])).collect());
            continue;
        }
        let (a, b) = (l.get("start")?.clone(), l.get("end")?.clone());
        let mut mid = Vec::new();
        if let Some(turn) = l.get("turn").filter(|t| !t.is_null()) {
            let ((ax, ay), (bx, by), turn) = (point(&a)?, point(&b)?, number(turn)?.to_radians());
            // The centre is on the chord's perpendicular bisector, half the chord over tan(turn / 2) to its left.
            let half = (turn / 2.0).tan();
            if half.abs() > 1e-9 && turn.abs() < std::f64::consts::TAU {
                let (dx, dy) = ((bx - ax) / 2.0, (by - ay) / 2.0);
                let (cx, cy) = (ax + dx - dy / half, ay + dy + dx / half);
                let n = (turn.to_degrees().abs() / STEP).ceil().max(1.0) as usize;
                for i in 1..n {
                    let (sin, cos) = (turn * i as f64 / n as f64).sin_cos();
                    let (ux, uy) = (ax - cx, ay - cy);
                    mid.push(json!([cx + ux * cos - uy * sin, cy + ux * sin + uy * cos]));
                }
            }
        }
        left.push((a, b, mid));
    }
    // Two ends drawn by numbers meet within a micrometre, by formulas when they are the same.
    let meet = |a: &Value, b: &Value| match (point(a), point(b)) {
        (Some(a), Some(b)) => (a.0 - b.0).hypot(a.1 - b.1) <= 1e-3,
        _ => a == b,
    };
    while let Some((first, mut at, mid)) = left.pop() {
        let mut ring = vec![first.clone()];
        ring.extend(mid);
        while !meet(&at, &first) {
            let k = left.iter().position(|(a, b, _)| meet(a, &at) || meet(b, &at))?;
            let (a, b, mut mid) = left.swap_remove(k);
            let forward = meet(&a, &at);
            if !forward {
                mid.reverse();
            }
            ring.push(std::mem::replace(&mut at, if forward { b } else { a }));
            ring.extend(mid);
        }
        out.push(Value::Array(ring));
    }
    (!out.is_empty()).then_some(Value::Array(out))
}

/// The parameters #939 gave every sheet, by the key a sheet held each under, which 22 has none of.
const SHEET_FIELDS: &[(&str, &str)] = &[
    ("Created By", "created_by"),
    ("Approved By", "approved_by"),
    ("Revision", "revision"),
    ("Date", "date"),
    ("Scale Override", "scale_override"),
];

/// Keeps what sheets said of [`SHEET_FIELDS`] as project parameters for sheets, which title blocks' labels letter as they did
/// and a sheet list shows; a sheet list's columns 22 has no value for go, their paths in `gone`.
fn sheet_fields(v: &mut Value, gone: &mut Vec<String>) {
    let mut used = BTreeSet::new();
    for e in object(v, "elements").into_iter().flat_map(|es| es.values_mut()).filter(|e| category(e) == "sheet") {
        let Some(sheet) = e.as_object_mut() else { continue };
        for (name, key) in SHEET_FIELDS {
            let Some(said) = sheet.remove(*key).filter(|x| x.as_str().is_some_and(|t| !t.is_empty())) else { continue };
            used.insert(*name);
            if let Some(params) = sheet.entry("params").or_insert_with(|| json!({})).as_object_mut() {
                params.entry(*name).or_insert(said);
            }
        }
    }
    for f in object(v, "families").into_iter().flat_map(|fs| fs.values_mut()) {
        if f.get("category").and_then(Value::as_str) != Some("title_block") {
            continue;
        }
        let symbols = f.get("symbols").map(Value::to_string).unwrap_or_default();
        for (name, _) in SHEET_FIELDS {
            // A label names it as a part, and as a field in its text.
            if !symbols.contains(&format!("\"parameter\":\"{name}\"")) && !symbols.contains(&format!("{{{name}}}")) {
                continue;
            }
            used.insert(*name);
            let Some(o) = f.as_object_mut() else { continue };
            let own = o.entry("parameters").or_insert_with(|| json!([]));
            let Some(own) = own.as_array_mut() else { continue };
            if !own.iter().any(|p| p.get("name").and_then(Value::as_str) == Some(*name)) {
                own.push(json!({"name": name, "kind": "text", "value": ""}));
            }
        }
    }
    for (id, e) in object(v, "elements").into_iter().flatten() {
        if category(e) != "schedule" || e.get("of").and_then(Value::as_str) != Some("sheet") {
            continue;
        }
        for (key, by) in [("fields", "name"), ("filters", "field"), ("sort", "field")] {
            let Some(list) = e.get_mut(key).and_then(Value::as_array_mut) else { continue };
            let n = list.len();
            list.retain(|f| !matches!(f.get(by).and_then(Value::as_str), Some("Type" | "Scale" | "Title Block")));
            if list.len() < n {
                gone.push(format!("/elements/{id}/{key}"));
            }
            for (name, _) in SHEET_FIELDS {
                if list.iter().any(|f| f.get(by).and_then(Value::as_str) == Some(*name)) {
                    used.insert(*name);
                }
            }
        }
    }
    if used.is_empty() {
        return;
    }
    let Some(o) = v.as_object_mut() else { return };
    let Some(all) = o.entry("parameters").or_insert_with(|| json!({})).as_object_mut() else { return };
    for name in used {
        let p = all.entry(name).or_insert_with(|| json!({"kind": "text", "categories": []}));
        if let Some(on) = p.get_mut("categories").and_then(Value::as_array_mut)
            && !on.iter().any(|c| c == "sheet")
        {
            on.push(json!("sheet"));
        }
    }
}

/// A file of the earlier combined builds (format 24) as one of 22, and what was left out of it, by its path.
pub(crate) fn from_24(v: &mut Value) -> Vec<String> {
    let mut gone = Vec::new();
    if let Some(es) = object(v, "elements") {
        es.retain(|id, e| {
            let array = category(e) == "array";
            if array {
                gone.push(format!("/elements/{id}"));
            }
            !array
        });
    }
    // Upstream main's detail groups hold no detail component.
    gone.extend(ungroup(v, &|_, g| holds(g, "annotation")));
    let standard = v.get("units").map(Value::to_string).unwrap_or_default();
    let paper = if standard.contains("ft") || standard.contains("in\"") { "ARCH D" } else { "A3" };
    each_element(v, &mut |e| match category(e) {
        "sheet" => {
            if let Some(o) = e.as_object_mut() {
                // This is a sheet's that has no title block; one that has takes its paper from it ([`papers`]).
                o.remove("type");
                o.entry("size").or_insert_with(|| json!(paper));
            }
        }
        // A framing tag's `rotate` is now the tag's orientation along its member.
        "tag" => {
            if let Some(o) = e.as_object_mut()
                && o.remove("rotate") == Some(json!(true))
            {
                o.insert("orientation".into(), json!("model"));
            }
        }
        _ => {}
    });
    if let Some(types) = object(v, "types") {
        types.remove("sheet");
    }
    sheet_fields(v, &mut gone);
    for (name, f) in object(v, "families").into_iter().flatten() {
        let path = format!("/families/{}", crate::lenient::escaped(name));
        if let Some(symbols) = f.get_mut("symbols").and_then(Value::as_array_mut)
            && fills_as_rings(symbols) > 0
        {
            gone.push(format!("{path}/symbols"));
        }
        // A dimension to a region's edge names a sketch line of it, which 22 has none of.
        if let Some(dims) = f.get_mut("dimensions").and_then(Value::as_array_mut) {
            let n = dims.len();
            dims.retain(|d| {
                let refs = d.get("refs").and_then(Value::as_array).map(Vec::as_slice).unwrap_or_default();
                !refs.iter().any(|r| r.get("symbol").is_some() && r.get("line").is_some())
            });
            if dims.len() < n {
                gone.push(format!("{path}/dimensions"));
            }
        }
    }
    if let Some(o) = v.as_object_mut() {
        o.insert("format".into(), json!(22));
    }
    gone
}

/// Gives each sheet of a file of the earlier combined builds, whose paper was its title block's, that paper as its own size,
/// which the desktop and export read here: a named one where it is one, else its width and height.
pub(crate) fn papers(m: &mut Model) {
    let sizes: Vec<_> = m
        .sheets()
        .into_iter()
        .filter(|id| m.title_block_on(*id).is_some())
        .filter_map(|id| {
            let P2(w, h) = m.sheet_paper(id)?;
            let is = |x: P2| (x.0 - w).abs() < 0.05 && (x.1 - h).abs() < 0.05;
            let named = crate::model::PAPER_SIZES.iter().find(|n| crate::model::paper(n).is_some_and(is));
            let size = named.map_or_else(|| format!("{}x{}", tidy(w), tidy(h)), |n| n.to_string());
            crate::model::paper(&size)?;
            Some((id, size))
        })
        .collect();
    for (id, size) in sizes {
        if let Some(Element::Sheet(sh)) = m.elements.get_mut(id) {
            sh.size = size;
            sh.orientation = SheetOrientation::Landscape;
        }
    }
}

/// `mm` to the thousandth: 279.4, not 279.40000000000003.
fn tidy(mm: f64) -> f64 {
    (mm * 1000.0).round() / 1000.0
}

/// The categories and subcategories this build has and upstream main has not, as graphics, filters and schedules name them.
/// Main refuses a file that names one of them anywhere.
const CATEGORIES: &[&str] = &[
    "soffit",
    "gutter",
    "roofgutter",
    "floorjoistline",
    "floorbeamline",
    "floorblockingline",
    "roofrafterline",
    "roofbeamline",
    "roofblockingline",
];

/// The fields of a schedule of framing members upstream main has not.
const MEMBER_FIELDS: &[&str] = &["Size", "Species", "Grade", "Plies", "Mark", "Opening", "Header Length"];

fn unknown_name(v: &Value) -> bool {
    v.as_str().is_some_and(|n| CATEGORIES.contains(&n))
}

/// Takes [`CATEGORIES`] out of every `categories` in `v`, a list of names or settings by name; whether there were any.
fn categories_out(v: &mut Value) -> bool {
    match v {
        Value::Array(list) => list.iter_mut().fold(false, |any, x| categories_out(x) || any),
        Value::Object(o) => {
            let mut any = false;
            for (key, x) in o.iter_mut() {
                match x {
                    Value::Array(names) if key == "categories" => {
                        let n = names.len();
                        names.retain(|x| !unknown_name(x));
                        any |= names.len() < n;
                    }
                    Value::Object(by) if key == "categories" => {
                        let n = by.len();
                        by.retain(|k, _| !CATEGORIES.contains(&k.as_str()));
                        any |= by.len() < n;
                    }
                    x => any |= categories_out(x),
                }
            }
            any
        }
        _ => false,
    }
}

/// Whether `e`'s `categories` is a list with nothing in it.
fn no_categories(e: &Value) -> bool {
    e.get("categories").and_then(Value::as_array).is_some_and(Vec::is_empty)
}

/// Takes every category upstream main doesn't know out of the file's graphics, templates, Object Styles, filters, project
/// parameters and schedules. A filter or a parameter of those alone goes, the filter from the views it is on too. Said in `said`.
fn styles_for_main(v: &mut Value, said: &mut Vec<String>) {
    let mut any = false;
    if let Some(styles) = object(v, "object_styles") {
        let n = styles.len();
        styles.retain(|k, _| !CATEGORIES.contains(&k.as_str()));
        any |= styles.len() < n;
    }
    let mut filters = BTreeSet::new();
    for (key, what) in [("view_filters", "view filter"), ("parameters", "project parameter")] {
        let Some(all) = object(v, key) else { continue };
        all.retain(|name, x| {
            // One with no categories before is left as it was.
            let had = !no_categories(x);
            any |= categories_out(x);
            let goes = had && no_categories(x);
            if goes {
                said.push(format!("the {what} {name}"));
                if key == "view_filters" {
                    filters.insert(name.clone());
                }
            }
            !goes
        });
    }
    let library = object(v, "library").into_iter().flat_map(|l| l.values()).filter(|l| {
        let is = |k: &str| l.get(k).and_then(Value::as_str);
        is("kind").is_some_and(|k| k.contains("filter")) && is("name").is_some_and(|n| filters.contains(n))
    });
    let guids: Vec<String> = library.filter_map(|l| l.get("guid")?.as_str().map(str::to_string)).collect();
    filters.extend(guids);
    for key in ["view_templates", "elements"] {
        for x in object(v, key).into_iter().flat_map(|xs| xs.values_mut()) {
            any |= categories_out(x);
            let on = x.get_mut("graphics").and_then(|g| g.get_mut("filters")).and_then(Value::as_array_mut);
            if let Some(on) = on.filter(|_| !filters.is_empty()) {
                on.retain(|a| !a.get("filter").and_then(Value::as_str).is_some_and(|f| filters.contains(f)));
            }
        }
    }
    if any {
        said.push("what views, filters, parameters and Object Styles say of gutters, soffits and framing lines by role".into());
    }
}

/// What upstream main leaves out by itself as it opens the file, and says little of: named for the reply, not taken out.
fn left_by_main(v: &mut Value, said: &mut Vec<String>) {
    let mut count = BTreeMap::<&str, usize>::new();
    each_element(v, &mut |e| {
        let some = |key: &str| match e.get(key) {
            None | Some(Value::Null) => false,
            Some(Value::Array(a)) => !a.is_empty(),
            Some(_) => true,
        };
        let picked = e.get("sketch").and_then(Value::as_array).is_some_and(|ls| ls.iter().any(|l| l.get("picked").is_some()));
        for (has, what) in [
            (some("gutters"), "roofs' gutters"),
            (some("plate_offsets"), "roofs' plate offsets"),
            (some("rafter_cut") || some("fascia_depth"), "roofs' rafter cuts"),
            (some("rafter_or_truss"), "roofs' rafter or truss bearings"),
            (some("framing_edits"), "elements' edited framing members"),
            (picked, "floors' and roofs' ties to the walls they were picked on"),
        ] {
            if has {
                *count.entry(what).or_default() += 1;
            }
        }
    });
    said.extend(count.iter().map(|(what, n)| format!("{n} {what}")));
    // The types every project comes with are no loss.
    let stock = |name: &str| {
        name == crate::soffit::DEFAULT_TYPE || ["Half Round 5 in", "Half Round 6 in", "K-Style 5 in", "K-Style 6 in"].contains(&name)
    };
    for (key, what) in [("gutter", "gutter types"), ("soffit", "soffit types")] {
        let types = v.get("types").and_then(|t| t.get(key)).and_then(Value::as_object);
        let n = types.map_or(0, |t| t.keys().filter(|name| !stock(name)).count());
        if n > 0 {
            said.push(format!("{n} {what}"));
        }
    }
}

/// A project's file as upstream main opens it, and what it goes without: soffits, schedules and legends of gutters and
/// soffits and every other place that names their categories, framing members' tags, dimensions to a wall's core or a layer in
/// it, tags in sections and elevations, a profile family's symbolic lines and railings' shaped rails (a rail as wide and as
/// deep as its profile in `m`, the model the file is of). What else main doesn't know it leaves out by itself as it opens the file.
pub(crate) fn for_main(v: &mut Value, m: &crate::model::Model) -> Vec<String> {
    let mut said = Vec::new();
    let levels: BTreeSet<String> = object(v, "elements")
        .into_iter()
        .flat_map(|es| es.values())
        .filter(|e| matches!(category(e), "section" | "elevation"))
        .filter_map(|e| e.get("guid")?.as_str().map(str::to_string))
        .collect();
    let of_section: BTreeSet<String> = object(v, "elements")
        .into_iter()
        .flat_map(|es| es.values())
        .filter(|e| e.get("parent").and_then(Value::as_str).is_some_and(|p| levels.contains(p)))
        .filter_map(|e| e.get("guid")?.as_str().map(str::to_string))
        .collect();
    let in_section = |e: &Value| e.get("view").and_then(Value::as_str).is_some_and(|g| levels.contains(g) || of_section.contains(g));
    let core = |r: &Value| match r.get("face") {
        Some(Value::String(f)) => f.starts_with("core-"),
        Some(Value::Object(_)) => true,
        _ => false,
    };
    let unknown = |e: &Value| match category(e) {
        "soffit" => Some("soffits"),
        "schedule" | "table" if e.get("of").is_some_and(unknown_name) => Some("schedules and legends of gutters or soffits"),
        "schedule" if e.get("categories").and_then(Value::as_array).is_some_and(|c| !c.is_empty() && c.iter().all(unknown_name)) => {
            Some("schedules and legends of gutters or soffits")
        }
        "tag" if ["member", "span"].iter().any(|k| e.get(k).is_some_and(|x| !x.is_null())) => Some("tags of framing members and spans"),
        "tag" if in_section(e) => Some("tags in sections and elevations"),
        "dimension" if e.get("refs").and_then(Value::as_array).is_some_and(|rs| rs.iter().any(core)) => {
            Some("dimensions to a wall's core or layers")
        }
        _ => None,
    };
    let mut count = BTreeMap::<&str, usize>::new();
    let mut lost = BTreeSet::<String>::new();
    if let Some(es) = object(v, "elements") {
        es.retain(|_, e| {
            let Some(what) = unknown(e) else { return true };
            *count.entry(what).or_default() += 1;
            lost.extend(e.get("guid").and_then(Value::as_str).map(str::to_string));
            false
        });
        // What names one of those goes with it: its tags and dimensions, its place in a group.
        es.retain(|_, e| {
            let names = |v: Option<&Value>| v.and_then(Value::as_str).is_some_and(|g| lost.contains(g));
            let refs = e.get("refs").and_then(Value::as_array).is_some_and(|rs| rs.iter().any(|r| names(r.get("id"))));
            !(names(e.get("host")) || names(e.get("view")) || refs)
        });
        for e in es.values_mut() {
            if let Some(ms) = e.get_mut("members").and_then(Value::as_array_mut) {
                ms.retain(|m| !m.get("element").and_then(Value::as_str).is_some_and(|g| lost.contains(g)));
            }
        }
    }
    for set in object(v, "print_sets").into_iter().flat_map(|sets| sets.values_mut()) {
        if let Some(views) = set.get_mut("views").and_then(Value::as_array_mut) {
            views.retain(|g| !g.as_str().is_some_and(|g| lost.contains(g)));
        }
    }
    let opens_on = v.get("starting_view").map(Value::to_string).unwrap_or_default();
    if lost.iter().any(|g| opens_on.contains(g.as_str()))
        && let Some(o) = v.as_object_mut()
    {
        o.remove("starting_view");
        said.push("the starting view".into());
    }
    for key in ["detail_groups", "model_groups"] {
        for g in object(v, key).into_iter().flat_map(|gs| gs.values_mut()) {
            if let Some(ms) = g.get_mut("members").and_then(Value::as_array_mut) {
                ms.retain(|m| m.get("element").is_none_or(|e| unknown(e).is_none()));
            }
        }
    }
    ungroup(v, &|_, g| g.get("members").and_then(Value::as_array).is_some_and(Vec::is_empty));
    said.extend(count.iter().map(|(what, n)| format!("{n} {what}")));
    // A schedule of framing members keeps the columns main has.
    let mut columns = 0;
    for e in object(v, "elements").into_iter().flat_map(|es| es.values_mut()) {
        if e.get("of").and_then(Value::as_str) != Some("framingmember") {
            continue;
        }
        for (key, by) in [("fields", "name"), ("filters", "field"), ("sort", "field")] {
            let Some(list) = e.get_mut(key).and_then(Value::as_array_mut) else { continue };
            let n = list.len();
            list.retain(|f| !f.get(by).and_then(Value::as_str).is_some_and(|f| MEMBER_FIELDS.contains(&f)));
            columns += n - list.len();
        }
    }
    if columns > 0 {
        said.push("the size, species, grade, plies, mark and opening columns of framing member schedules".into());
    }
    styles_for_main(v, &mut said);
    left_by_main(v, &mut said);
    for (name, f) in object(v, "families").into_iter().flatten() {
        if f.get("category").and_then(Value::as_str) == Some("profile")
            && f.get("symbols").and_then(Value::as_array).is_some_and(|s| !s.is_empty())
            && let Some(o) = f.as_object_mut()
        {
            o.remove("symbols");
            said.push(format!("the symbolic lines of the profile {name}"));
        }
    }
    let railings = v.get_mut("types").and_then(|t| object(t, "railing"));
    for (name, t) in railings.into_iter().flatten() {
        for (i, rail) in t.get_mut("rails").and_then(Value::as_array_mut).into_iter().flatten().enumerate() {
            let Some(o) = rail.as_object_mut() else { continue };
            if o.remove("profile").is_none() {
                continue;
            }
            let profile = m.types.railing.get(name).and_then(|t| t.rails.get(i)?.profile.as_ref());
            let section = profile.and_then(|p| crate::railings::profile_section(m, p).ok());
            let (w, h) = section.map_or((50.0, 50.0), |s| (s.width, s.depth));
            o.insert("width".into(), json!(w));
            o.insert("depth".into(), json!(h));
            said.push(format!("the profile of a rail of {name}, now a plain rail of its size"));
        }
    }
    said
}
