//! The user's own combined build only, never upstream: the files of its earlier builds, and copies for upstream main.
//!
//! The first two combined builds held detail components (#939), which wrote file format 24. This one keeps upstream main's
//! 22, so it brings such a file back as it is read ([`from_24`]). What #939 alone had goes, named in what `open` calls
//! `left_out`: a sheet's type (its title block stays, an annotation of its own), an array's tie between its items (the items
//! stay, as groups), the draw order of details, and dimensions to a region's edges.
//!
//! Upstream main reads this build's 22 but for five things it doesn't know yet, any of which makes it refuse the whole
//! file. `save_for_main` writes a copy without them ([`for_main`]); the project itself keeps them.

use serde_json::{Map, Value, json};

/// Whether `format` is one of the earlier combined builds', which [`from_24`] brings back.
pub(crate) fn is_newer(format: u64) -> bool {
    matches!(format, 23 | 24)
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
    for key in ["groups", "model_groups"] {
        for g in object(v, key).into_iter().flat_map(|gs| gs.values_mut()) {
            for m in g.get_mut("members").and_then(Value::as_array_mut).into_iter().flatten() {
                if let Some(e) = m.get_mut("element") {
                    f(e);
                }
            }
        }
    }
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

/// A file of the earlier combined builds (format 23 or 24) as one of 22, and what was left out of it, by its path.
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
    let standard = v.get("units").map(Value::to_string).unwrap_or_default();
    let paper = if standard.contains("ft") || standard.contains("in\"") { "ARCH D" } else { "A3" };
    each_element(v, &mut |e| match category(e) {
        "sheet" => {
            if let Some(o) = e.as_object_mut() {
                // Its paper is its title block's, as before; this is a sheet's that has none.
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

/// A project's file as upstream main opens it, and what it goes without: soffits, dimensions to a wall's core or a layer in
/// it, tags in sections and elevations, a profile family's symbolic lines and railings' shaped rails (a rail as wide and as
/// deep as its profile in `m`, the model the file is of). What else main doesn't know it leaves out by itself as it opens the file.
pub(crate) fn for_main(v: &mut Value, m: &crate::model::Model) -> Vec<String> {
    let mut said = Vec::new();
    let levels: std::collections::BTreeSet<String> = object(v, "elements")
        .into_iter()
        .flat_map(|es| es.values())
        .filter(|e| matches!(category(e), "section" | "elevation"))
        .filter_map(|e| e.get("guid")?.as_str().map(str::to_string))
        .collect();
    let of_section: std::collections::BTreeSet<String> = object(v, "elements")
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
        "tag" if in_section(e) => Some("tags in sections and elevations"),
        "dimension" if e.get("refs").and_then(Value::as_array).is_some_and(|rs| rs.iter().any(core)) => {
            Some("dimensions to a wall's core or layers")
        }
        _ => None,
    };
    let mut count = std::collections::BTreeMap::<&str, usize>::new();
    let mut lost = std::collections::BTreeSet::<String>::new();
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
            !(names(e.get("host")) || refs)
        });
        for e in es.values_mut() {
            if let Some(ms) = e.get_mut("members").and_then(Value::as_array_mut) {
                ms.retain(|m| !m.get("element").and_then(Value::as_str).is_some_and(|g| lost.contains(g)));
            }
        }
    }
    for key in ["groups", "model_groups"] {
        for g in object(v, key).into_iter().flat_map(|gs| gs.values_mut()) {
            if let Some(ms) = g.get_mut("members").and_then(Value::as_array_mut) {
                ms.retain(|m| m.get("element").is_none_or(|e| unknown(e).is_none()));
            }
        }
    }
    said.extend(count.iter().map(|(what, n)| format!("{n} {what}")));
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
