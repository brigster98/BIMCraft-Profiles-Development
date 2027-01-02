// Scratch: every edit on every element of a file, held to what should be true of any edit.
use bimcraft_core::engine::Session;
use bimcraft_core::model::Model;
use serde_json::{Map, Value, json};
use std::collections::{BTreeMap, BTreeSet};
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::Arc;

type Els = BTreeMap<String, Value>;
fn js(m: &Model) -> Value {
    serde_json::from_str(&m.to_json().unwrap()).unwrap()
}
fn els(v: &Value) -> Els {
    v["elements"].as_object().map(|o| o.iter().map(|(k, v)| (k.clone(), v.clone())).collect()).unwrap_or_else(|| {
        v["elements"].as_array().unwrap().iter().map(|e| (e["id"].to_string(), e.clone())).collect()
    })
}
fn same(a: &Value, b: &Value, tol: f64) -> bool {
    use Value::*;
    match (a, b) {
        (Number(x), Number(y)) => (x.as_f64().unwrap() - y.as_f64().unwrap()).abs() <= tol,
        (Array(x), Array(y)) => x.len() == y.len() && x.iter().zip(y).all(|(x, y)| same(x, y, tol)),
        (Object(x), Object(y)) => {
            x.keys().chain(y.keys()).all(|k| same(x.get(k).unwrap_or(&Null), y.get(k).unwrap_or(&Null), tol))
        }
        _ => a == b,
    }
}
fn short(v: &Value) -> String {
    let t = v.to_string();
    t.chars().take(110).collect()
}
fn diff(a: &Value, b: &Value, at: &str, tol: f64, out: &mut Vec<String>) {
    if out.len() > 6 || same(a, b, tol) {
        return;
    }
    match (a, b) {
        (Value::Object(x), Value::Object(y)) => {
            for k in x.keys().chain(y.keys()).collect::<BTreeSet<_>>() {
                diff(x.get(k).unwrap_or(&Value::Null), y.get(k).unwrap_or(&Value::Null), &format!("{at}.{k}"), tol, out)
            }
        }
        (Value::Array(x), Value::Array(y)) if x.len() == y.len() => {
            for (i, (x, y)) in x.iter().zip(y).enumerate() {
                diff(x, y, &format!("{at}[{i}]"), tol, out)
            }
        }
        _ => out.push(format!("{at}: {} -> {}", short(a), short(b))),
    }
}
fn kind(e: &Value) -> String {
    e["category"].as_str().unwrap_or("?").to_string()
}
/// Differences between two models' elements, by kind.
fn cmp(a: &Els, b: &Els, tol: f64) -> Vec<String> {
    let mut out = vec![];
    for k in a.keys().chain(b.keys()).collect::<BTreeSet<_>>() {
        match (a.get(k), b.get(k)) {
            (Some(x), Some(y)) => {
                if !same(x, y, tol) {
                    let mut d = vec![];
                    diff(x, y, "", tol, &mut d);
                    out.push(format!("[{} {k}] {}", kind(x), d.join("; ")));
                }
            }
            (Some(x), None) => out.push(format!("[{} {k}] gone", kind(x))),
            (None, Some(y)) => out.push(format!("[{} {k}] new", kind(y))),
            _ => {}
        }
    }
    out
}
struct Log {
    seen: BTreeMap<String, usize>,
}
impl Log {
    fn say(&mut self, what: &str, k: &str, detail: String) {
        // The same finding of the same kind is printed three times at most.
        let n = self.seen.entry(format!("{what}|{k}")).or_default();
        *n += 1;
        if *n <= 3 {
            println!("{what} | {k} | {}", detail.chars().take(900).collect::<String>());
        }
    }
}
fn quiet<T>(f: impl FnOnce() -> T) -> Result<T, String> {
    catch_unwind(AssertUnwindSafe(f)).map_err(|e| {
        e.downcast_ref::<String>().cloned().or_else(|| e.downcast_ref::<&str>().map(|s| s.to_string())).unwrap_or("panic".into())
    })
}
fn roundtrip(m: &Model, log: &mut Log, tag: &str, at: &str) {
    let a = m.to_json().unwrap();
    match quiet(|| Model::read(&a)) {
        Err(e) => log.say("READ PANIC", tag, format!("{at}: {e}")),
        Ok(Err(e)) => log.say("REOPEN REFUSED", tag, format!("{at}: {e}")),
        Ok(Ok((m2, left))) => {
            if !left.is_empty() {
                log.say("REOPEN LEFT OUT", tag, format!("{at}: {left:?}"));
            }
            if let Err(e) = m2.check() {
                log.say("REOPEN CHECK", tag, format!("{at}: {e}"));
            }
            let b = m2.to_json().unwrap();
            if a != b {
                let (a, b): (Value, Value) = (serde_json::from_str(&a).unwrap(), serde_json::from_str(&b).unwrap());
                let mut d = vec![];
                diff(&a, &b, "", 1e-9, &mut d);
                if !d.is_empty() {
                    log.say("REOPEN DIFFERS", tag, format!("{at}: {}", d.join("; ")));
                }
            }
        }
    }
}
fn draw_all(s: &mut Session, log: &mut Log, tag: &str, at: &str) {
    let m = Arc::clone(&s.model);
    let ids: Vec<(u32, String)> = els(&js(&m)).iter().filter_map(|(k, v)| k.parse().ok().map(|k| (k, kind(v)))).collect();
    for (id, k) in ids {
        if ["level", "planview", "section", "elevation", "sheet", "view3d", "detail", "drafting", "schedule", "columnschedule", "graphiclegend"].contains(&k.as_str()) {
            let cmd = if k == "schedule" { "schedule" } else { "render" };
            let p = if k == "schedule" { json!({"id": id}) } else { json!({"view": id, "width": 300, "height": 200, "path": format!("/tmp/h/x{}.png", std::process::id())}) };
            if let Err(e) = s.execute(cmd, &p) {
                log.say("DRAW", tag, format!("{at}: {k} {id}: {e}"));
            }
        }
    }
    if let Err(e) = quiet(|| bimcraft_core::ifc::export(&m)) {
        log.say("IFC PANIC", tag, format!("{at}: {e}"));
    }
}
fn strip(v: &Value, map: &BTreeSet<&str>) -> Value {
    let mut o: Map<String, Value> = v.as_object().cloned().unwrap_or_default();
    o.retain(|k, _| !map.contains(k.as_str()));
    Value::Object(o)
}

fn sweep() {
    let file = std::env::var("HUNT_FILE").unwrap();
    let only = std::env::var("HUNT_KIND").ok();
    let cap: usize = std::env::var("HUNT_CAP").ok().and_then(|v| v.parse().ok()).unwrap_or(4);
    let draw = std::env::var("HUNT_DRAW").is_ok();
    let twin = std::env::var("HUNT_TWIN").is_ok();
    let (part, parts): (usize, usize) =
        std::env::var("HUNT_PART").ok().and_then(|v| v.split_once('/').map(|(a, b)| (a.parse().unwrap(), b.parse().unwrap()))).unwrap_or((0, 1));
    std::panic::set_hook(Box::new(|_| {}));
    let mut b = Session::new();
    b.execute("open", &json!({"path": file})).unwrap();
    let base = Arc::clone(&b.model);
    let bj = js(&base);
    let be = els(&bj);
    let mut log = Log { seen: BTreeMap::new() };
    if part == 0 {
        roundtrip(&base, &mut log, "base", "base");
        draw_all(&mut b, &mut log, "base", "base");
    }
    if twin {
        twins(&base, &mut log, "base", "base");
    }
    let mut count: BTreeMap<String, usize> = BTreeMap::new();
    let drop: BTreeSet<&str> = ["id", "guid", "mark", "number", "name", "seq", "order"].into();
    let (mut ran, mut refused) = (0, BTreeMap::<(String, String, String), usize>::new());
    for (n, (k, e)) in be.iter().enumerate() {
        let cat = kind(e);
        if only.as_ref().is_some_and(|o| !o.split(',').any(|x| x == cat)) {
            continue;
        }
        let c = count.entry(cat.clone()).or_default();
        *c += 1;
        if *c > cap || n % parts != part {
            continue;
        }
        let id: u64 = k.parse().unwrap();
        let lev: u64 = be.iter().find(|(_, v)| kind(v) == "level").and_then(|(k, _)| k.parse().ok()).unwrap_or(0);
        let ax = json!([[1234.0, 0.0], [1234.0, 1000.0]]);
        let ops: Vec<(&str, Vec<(&str, Value)>, Option<(&str, Value)>)> = vec![
            ("move", vec![("move", json!({"ids": [id], "by": [230, 170]}))], Some(("move", json!({"ids": [id], "by": [-230, -170]})))),
            ("raise", vec![("move", json!({"ids": [id], "by": [0, 0, 120]}))], Some(("move", json!({"ids": [id], "by": [0, 0, -120]})))),
            ("rotate90", vec![("rotate", json!({"ids": [id], "about": [500, 500], "angle": 90}))], Some(("rotate", json!({"ids": [id], "about": [500, 500], "angle": -90})))),
            ("rotate", vec![("rotate", json!({"ids": [id], "about": [700, 900], "angle": 33}))], Some(("rotate", json!({"ids": [id], "about": [700, 900], "angle": -33})))),
            ("mirror", vec![("mirror", json!({"ids": [id], "axis": ax, "copy": false}))], Some(("mirror", json!({"ids": [id], "axis": ax, "copy": false})))),
            ("copy", vec![("copy", json!({"ids": [id], "by": [20000, 15000]}))], None),
            ("copyup", vec![("copy", json!({"ids": [id], "by": [0, 0, 400]}))], None),
            ("mirrorcopy", vec![("mirror", json!({"ids": [id], "axis": ax, "copy": true}))], None),
            ("rotatecopy", vec![("rotate", json!({"ids": [id], "about": [500, 500], "angle": 90, "copy": true}))], None),
            ("array", vec![("array", json!({"ids": [id], "count": 3, "to": [20000, 0]}))], None),
            ("group", vec![("create_group", json!({"ids": [id], "name": "HG"}))], None),
            ("clip", vec![("copy_to_clipboard", json!({"ids": [id]})), ("paste", json!({"by": [20000, 15000], "view": lev}))], None),
            ("clip_same", vec![("copy_to_clipboard", json!({"ids": [id]})), ("paste", json!({"mode": "same_place"}))], None),
            ("delete", vec![("delete", json!({"ids": [id]}))], None),
            ("pin", vec![("pin", json!({"ids": [id]}))], Some(("unpin", json!({"ids": [id]})))),
            ("all_same", vec![("modify", json!({"id": id, "phase_created": null}))], None),
        ];
        let mut moved_far: Option<Value> = None;
        {
            let mut s = Session::new();
            s.reset_shared(Arc::clone(&base), None);
            if s.execute("move", &json!({"ids": [id], "by": [20000, 15000]})).is_ok() {
                moved_far = els(&js(&s.model)).get(k).cloned();
            }
        }
        for (name, cmds, inv) in ops {
            let tag = format!("{name} {cat}");
            let at = format!("{id}");
            let mut s = Session::new();
            s.reset_shared(Arc::clone(&base), None);
            let r = quiet(|| {
                let mut r = Ok(Value::Null);
                for (c, p) in &cmds {
                    r = s.execute(c, p);
                    if r.is_err() {
                        break;
                    }
                }
                r
            });
            let r = match r {
                Err(e) => {
                    log.say("PANIC", &tag, format!("{at}: {e}"));
                    continue;
                }
                Ok(r) => r,
            };
            let got = match r {
                Err(e) => {
                    let low = e.to_lowercase();
                    if low.contains("panic") || low.contains("bug") || low.contains("internal") {
                        log.say("INTERNAL", &tag, format!("{at}: {e}"));
                    }
                    *refused.entry((name.into(), cat.clone(), e.chars().take(170).collect())).or_default() += 1;
                    if els(&js(&s.model)) != be {
                        log.say("REFUSED BUT CHANGED", &tag, at.clone());
                    }
                    continue;
                }
                Ok(v) => v,
            };
            ran += 1;
            let post = js(&s.model);
            let pe = els(&post);
            if let Err(e) = s.model.check() {
                log.say("CHECK", &tag, format!("{at}: {e}"));
            }
            roundtrip(&s.model, &mut log, &tag, &at);
            if name == "delete" {
                let d: Vec<String> = cmp(&be, &pe, 1e-9).into_iter().filter(|x| !x.contains(&format!(" {k}]"))).collect();
                if !d.is_empty() {
                    log.say("DELETE ALSO", &tag, format!("{at}: {}", d.join(" ")));
                }
            }
            if ["copy", "copyup", "mirrorcopy", "rotatecopy", "clip", "clip_same"].contains(&name) {
                // What was there stays as it was.
                let d: Vec<String> = cmp(&be, &pe, 1e-6).into_iter().filter(|x| !x.ends_with("] new")).collect();
                if !d.is_empty() {
                    log.say("COPY CHANGED OTHERS", &tag, format!("{at}: {}", d.join(" ")));
                }
                let new: Vec<&Value> = pe.iter().filter(|(k, v)| !be.contains_key(*k) && kind(v) == cat).map(|(_, v)| v).collect();
                if new.is_empty() {
                    log.say("COPY MADE NOTHING", &tag, format!("{at}: {}", short(&got)));
                }
                if let (true, [one], Some(far)) = (name == "copy" || name == "clip", new.as_slice(), &moved_far) {
                    let mut d = vec![];
                    diff(&strip(far, &drop), &strip(one, &drop), "", 1e-6, &mut d);
                    if !d.is_empty() {
                        log.say("COPY UNLIKE MOVE", &tag, format!("{at}: {}", d.join("; ")));
                    }
                }
            }
            if draw {
                draw_all(&mut s, &mut log, &tag, &at);
            }
            if twin {
                twins(&s.model, &mut log, &tag, &at);
            }
            if let Some((c, p)) = inv {
                match quiet(|| s.execute(c, &p)) {
                    Err(e) => log.say("PANIC BACK", &tag, format!("{at}: {e}")),
                    Ok(Err(e)) => log.say("CAN'T GO BACK", &tag, format!("{at}: {e}")),
                    Ok(Ok(_)) => {
                        let d = cmp(&be, &els(&js(&s.model)), 1e-4);
                        if !d.is_empty() {
                            log.say("NOT BACK", &tag, format!("{at}: {}", d.join(" ")));
                        }
                    }
                }
            }
            let last = js(&s.model);
            let mut steps = 0;
            while steps < 20 && s.execute("undo", &json!({})).is_ok() {
                steps += 1;
            }
            let now = js(&s.model);
            if now != bj {
                let mut d = vec![];
                diff(&bj, &now, "", 0.0, &mut d);
                log.say("UNDO DIFFERS", &tag, format!("{at}: {}", d.join("; ")));
            }
            for _ in 0..steps {
                s.execute("redo", &json!({})).ok();
            }
            if js(&s.model) != last {
                log.say("REDO DIFFERS", &tag, at.clone());
            }
        }
    }
    println!("ran {ran} edits on {} kinds", count.len());
    for ((op, cat, e), n) in refused {
        println!("REFUSED | {op} {cat} | x{n} {e}");
    }
}

/// What every view, schedule and export of a model shows, as text.
fn shows(m: &Model) -> BTreeMap<String, String> {
    use bimcraft_core::model::Element;
    let mut out = BTreeMap::new();
    let heavy = std::env::var("HUNT_HEAVY").is_ok();
    for (id, e) in m.elements.iter() {
        let d = match e {
            Element::Sheet(_) => bimcraft_core::sheet::draw(m, *id),
            Element::Level(_) | Element::PlanView(_) | Element::Section(_) | Element::Elevation(_) | Element::DetailView(_)
            | Element::DraftingView(_) | Element::ColumnSchedule(_) | Element::RebarDetail(_) => bimcraft_core::sheet::draw_view(m, *id, 50.0),
            Element::View3D(_) if heavy => bimcraft_core::sheet::draw_view(m, *id, 100.0),
            Element::Schedule(sc) => {
                let t = bimcraft_core::schedule::table_kept(m, Some(*id), sc);
                out.insert(format!("schedule {id}"), format!("{:?}", t.map(|t| (t.rows.clone(), t.ids.clone(), t.totals.clone()))));
                continue;
            }
            _ => continue,
        };
        out.insert(format!("{} {id}", e.category()), d.map(|d| bimcraft_core::render::svg(&d)).unwrap_or_default());
    }
    if heavy {
        out.insert("gltf".into(), bimcraft_core::gltf::export(m).map(|g| format!("{} {} {:x}", g.nodes, g.triangles, sum(&g.bytes))).unwrap_or_else(|e| e));
    }
    out
}
fn sum(b: &[u8]) -> u64 {
    b.iter().fold(0xcbf2_9ce4_8422_2325, |h, x| (h ^ u64::from(*x)).wrapping_mul(0x0100_0000_01b3))
}
/// The model with what it keeps, and the same one read afresh, show the same.
fn twins(m: &Model, log: &mut Log, tag: &str, at: &str) {
    let Ok(Ok((fresh, _))) = quiet(|| Model::read(&m.to_json().unwrap())) else { return };
    let (a, b) = match (quiet(|| shows(m)), quiet(|| shows(&fresh))) {
        (Ok(a), Ok(b)) => (a, b),
        (a, b) => {
            log.say("DRAW PANIC", tag, format!("{at}: {:?} {:?}", a.err(), b.err()));
            return;
        }
    };
    for (k, x) in &a {
        let Some(y) = b.get(k) else { continue };
        if x != y {
            let i = x.bytes().zip(y.bytes()).position(|(p, q)| p != q).unwrap_or(x.len().min(y.len()));
            let cut = |t: &str| t.chars().skip(t[..i].chars().count().saturating_sub(60)).take(160).collect::<String>().replace('\n', " ");
            log.say("STALE", &format!("{tag} in {}", k.split(' ').next().unwrap()), format!("{at} in {k}: kept `{}` fresh `{}`", cut(x), cut(y)));
            if let Ok(dir) = std::env::var("HUNT_KEEP") {
                std::fs::write(format!("{dir}/{}-{at}-{}-kept.svg", tag.replace(' ', "_"), k.replace(' ', "_")), x).ok();
                std::fs::write(format!("{dir}/{}-{at}-{}-fresh.svg", tag.replace(' ', "_"), k.replace(' ', "_")), y).ok();
            }
        }
    }
}
struct Dice(u64);
impl Dice {
    fn below(&mut self, n: usize) -> usize {
        self.0 ^= self.0 >> 12;
        self.0 ^= self.0 << 25;
        self.0 ^= self.0 >> 27;
        (self.0.wrapping_mul(0x2545_f491_4f6c_dd1d) % n.max(1) as u64) as usize
    }
}
/// Fields worth changing, by what `elements` says of one: a number a bit more, a flag turned, a text swapped for another's.
fn tweak(d: &mut Dice, e: &Value, all: &Els) -> Option<(String, Value)> {
    let o = e.as_object()?;
    let keys: Vec<&String> = o.keys().filter(|k| !["id", "guid", "category", "level"].contains(&k.as_str())).collect();
    let k = keys.get(d.below(keys.len()))?;
    let v = &o[*k];
    let new = match v {
        Value::Number(n) => {
            let x = n.as_f64()?;
            let f = [0.0, 1.0, -1.0, x * 0.5, x * 2.0, x + 10.0, -x, x + 1000.0][d.below(8)];
            if n.is_f64() { json!(f) } else { json!(f as i64) }
        }
        Value::Bool(b) => json!(!b),
        Value::String(_) => {
            let same: Vec<Value> = all.values().filter(|x| x["category"] == e["category"]).filter_map(|x| x.get(k.as_str()).cloned()).filter(|x| x.is_string()).collect();
            same.get(d.below(same.len()))?.clone()
        }
        Value::Array(a) if a.len() == 2 && a.iter().all(Value::is_number) => {
            json!([a[0].as_f64()? + [0.0, 100.0, -250.0, 1500.0][d.below(4)], a[1].as_f64()? + [0.0, 100.0, -250.0, 1500.0][d.below(4)]])
        }
        _ => return None,
    };
    Some((k.to_string(), new))
}
fn fuzz() {
    let file = std::env::var("HUNT_FILE").unwrap();
    let mut seed: u64 = std::env::var("HUNT_SEED").ok().and_then(|v| v.parse().ok()).unwrap_or(1);
    let steps: usize = std::env::var("HUNT_STEPS").ok().and_then(|v| v.parse().ok()).unwrap_or(30);
    let secs: u64 = std::env::var("HUNT_SECS").ok().and_then(|v| v.parse().ok()).unwrap_or(60);
    let deep = std::env::var("HUNT_TWIN").is_ok();
    std::panic::set_hook(Box::new(|i| if std::env::var("HUNT_LOUD").is_ok() { eprintln!("{i}") }));
    let mut b = Session::new();
    b.execute("open", &json!({"path": file})).unwrap();
    let base = Arc::clone(&b.model);
    shows(&base);
    let start = std::time::Instant::now();
    let mut log = Log { seen: BTreeMap::new() };
    let (mut ran, mut bad) = (0, 0);
    while start.elapsed().as_secs() < secs {
        let mut d = Dice(seed.wrapping_mul(0x9e37_79b9_7f4a_7c15) | 1);
        let mut s = Session::new();
        s.reset_shared(Arc::clone(&base), None);
        let mut trail: Vec<String> = vec![];
        let mut states = vec![s.model.to_json().unwrap()];
        for _ in 0..steps {
            let all = els(&js(&s.model));
            let ids: Vec<&String> = all.keys().collect();
            let lev: u64 = all.iter().find(|(_, v)| kind(v) == "level").and_then(|(k, _)| k.parse().ok()).unwrap_or(0);
            let mut pick = |d: &mut Dice| -> u64 { ids[d.below(ids.len())].parse().unwrap() };
            let some: Vec<u64> = (0..1 + d.below(3)).map(|_| pick(&mut d)).collect();
            let by = [[100.0, 0.0], [0.0, -350.0], [1200.0, 900.0], [-5000.0, 0.0]][d.below(4)];
            let (c, p) = match d.below(16) {
                0 | 1 => ("move", json!({"ids": some, "by": by})),
                2 => ("copy", json!({"ids": some, "by": by})),
                3 => ("rotate", json!({"ids": some, "about": [3000, 2000], "angle": ([15, 90, 180, -37][d.below(4)]), "copy": d.below(2) == 0})),
                4 => ("mirror", json!({"ids": some, "axis": [[3000, 0], [3000 + 1000 * d.below(2), 1000]], "copy": d.below(2) == 0})),
                5 => ("delete", json!({"ids": some})),
                6 => ("undo", json!({})),
                7 => ("redo", json!({})),
                8 => ("move", json!({"ids": some, "by": [0, 0, ([100, -200, 3000][d.below(3)])]})),
                9 => ("copy_to_clipboard", json!({"ids": some})),
                10 => ("paste", json!({"by": by, "view": lev})),
                11 => ("create_group", json!({"ids": some, "only": (["model", "detail"][d.below(2)])})),
                _ => {
                    let id = pick(&mut d);
                    match tweak(&mut d, &all[&id.to_string()], &all) {
                        Some((k, v)) => ("modify", json!({"id": id, k: v})),
                        None => continue,
                    }
                }
            };
            let was = states.last().unwrap().clone();
            let r = match quiet(|| s.execute(c, &p)) {
                Err(e) => {
                    log.say("PANIC", c, format!("seed {seed} {c} {p}: {e}"));
                    bad += 1;
                    break;
                }
                Ok(r) => r,
            };
            let now = s.model.to_json().unwrap();
            match r {
                Err(e) => {
                    let low = e.to_lowercase();
                    if low.contains("panic") || low.contains("internal") || low.contains("a bug") {
                        log.say("INTERNAL", c, format!("seed {seed} {c} {p}: {e}"));
                    }
                    if now != was {
                        log.say("REFUSED BUT CHANGED", c, format!("seed {seed} {c} {p}"));
                    }
                    continue;
                }
                Ok(_) => {
                    ran += 1;
                    trail.push(format!("{c} {p}"));
                }
            }
            if c != "undo" && c != "redo" && now != was {
                let mut undone = false;
                if s.execute("undo", &json!({})).is_ok() {
                    undone = true;
                    if s.model.to_json().unwrap() != was {
                        log.say("UNDO DIFFERS", c, format!("seed {seed} {}", trail.last().unwrap()));
                    }
                }
                if undone && (s.execute("redo", &json!({})).is_err() || s.model.to_json().unwrap() != now) {
                    log.say("REDO DIFFERS", c, format!("seed {seed} {}", trail.last().unwrap()));
                }
            }
            states.push(now);
            if let Err(e) = s.model.check() {
                log.say("CHECK", c, format!("seed {seed} {}: {e}", trail.join(" ; ")));
                bad += 1;
                break;
            }
            let n = log.seen.len();
            roundtrip(&s.model, &mut log, c, &format!("seed {seed} {}", trail.join(" ; ")));
            if deep {
                twins(&s.model, &mut log, c, &format!("s{seed}n{} {}", trail.len(), trail.last().unwrap()));
            }
            if log.seen.len() > n {
                bad += 1;
                break;
            }
        }
        seed += 1;
    }
    println!("fuzz: {ran} edits, to seed {seed}, {bad} runs stopped by a finding");
}
fn main() {
    bimcraft_core::sheet::kept::HELD.store(true, std::sync::atomic::Ordering::Relaxed);
    match std::env::args().nth(1).as_deref() {
        Some("fuzz") => fuzz(),
        Some("twin") => {
            let mut s = Session::new();
            s.execute("open", &json!({"path": std::env::args().nth(2).unwrap()})).unwrap();
            let mut log = Log { seen: BTreeMap::new() };
            for (n, line) in std::fs::read_to_string(std::env::args().nth(3).unwrap()).unwrap().lines().enumerate() {
                shows(&s.model);
                let (c, p) = line.split_once(' ').unwrap();
                println!("{n} {:?}", s.execute(c, &serde_json::from_str(p).unwrap()).map(|v| short(&v)));
            }
            twins(&s.model, &mut log, "twin", "twin");
        }
        _ => sweep(),
    }
}
