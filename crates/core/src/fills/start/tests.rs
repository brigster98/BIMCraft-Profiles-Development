//! Walls' patterns by where their lines come out in an elevation: beds 100 mm apart, head joints 250.

use serde_json::{Value, json};

use crate::engine::Session;
use crate::geom::P2;
use crate::render::{Part, Prim, View};

fn run(s: &mut Session, id: &str, p: Value) -> Value {
    s.execute(id, &p).unwrap_or_else(|e| panic!("{id} {p}: {e}"))
}

fn id(v: &Value) -> u64 {
    v["id"].as_u64().or_else(|| v["ids"][0].as_u64()).unwrap_or_else(|| panic!("{v}"))
}

/// A project with a wall type whose sides show the grid.
fn gridded() -> Session {
    let mut s = Session::new();
    let lines = json!([{"angle": 0, "spacing": 100}, {"angle": 90, "spacing": 250}]);
    run(&mut s, "fill_pattern", json!({"name": "Grid", "target": "model", "lines": lines}));
    run(&mut s, "material", json!({"name": "Gridded", "surface": "Grid"}));
    let layers = json!([{"function": "structure", "material": "Gridded", "thickness": 200}]);
    run(&mut s, "type", json!({"category": "wall", "name": "Gridded", "layers": layers}));
    s
}

/// A house 6 x 4 m of four walls, their exteriors out: the south one first, then west, north and east.
fn house() -> (Session, Vec<u64>, u64) {
    let mut s = gridded();
    let points = json!([[6000, 0], [0, 0], [0, 4000], [6000, 4000]]);
    let ids = run(&mut s, "wall", json!({"points": points, "closed": true, "type": "Gridded", "height": 3000}))["ids"].clone();
    let south = id(&run(&mut s, "section", json!({"start": [0, -2000], "end": [6000, -2000]})));
    (s, ids.as_array().unwrap().iter().map(|v| v.as_u64().unwrap()).collect(), south)
}

/// Where, in elevation `view`, the head joints of wall `wall` are over 250 mm and its beds over 100.
fn phase(s: &Session, view: u64, wall: u64) -> (Vec<i64>, Vec<i64>) {
    let v = View { angle: 0.0, scale: 0.25, cx: 3000.0, cy: 1500.0, width: 3000, height: 1200 };
    let d = crate::render::section_picture_and_over(&s.model, view, v, v, &[]).1;
    let (mut heads, mut beds) = (Vec::new(), Vec::new());
    for ((p, part), owner) in d.prims.iter().zip(&d.parts).zip(&d.owners) {
        let Prim::Line { pts, .. } = p else { continue };
        if *part != Part::Pattern || *owner != Some(wall) {
            continue;
        }
        let q: Vec<P2> = pts.iter().map(|q| d.view.mm(*q)).collect();
        let (a, b) = (q[0], q[q.len() - 1]);
        if (a.1 - b.1).abs() < 1.0 && (a.0 - b.0).abs() > 50.0 {
            beds.push((a.1.round() as i64).rem_euclid(100));
        } else if (a.0 - b.0).abs() < 1.0 && (a.1 - b.1).abs() > 50.0 {
            heads.push((a.0.round() as i64).rem_euclid(250));
        }
    }
    for x in [&mut heads, &mut beds] {
        x.sort_unstable();
        x.dedup();
    }
    (heads, beds)
}

/// The same to a mm: a line's place in the picture is a float's.
fn is(s: &Session, view: u64, wall: u64, head: i64, bed: i64, when: &str) {
    let (heads, beds) = phase(s, view, wall);
    let near = |x: &[i64], want: i64, over: i64| {
        !x.is_empty() && x.iter().all(|a| (a - want).rem_euclid(over).min((want - a).rem_euclid(over)) <= 1)
    };
    assert!(near(&heads, head, 250) && near(&beds, bed, 100), "{when}: heads {heads:?}, beds {beds:?}, not {head} and {bed}");
}

#[test]
fn a_wall_told_where_its_pattern_starts_moves_its_own_lines_and_no_others() {
    let (mut s, w, view) = house();
    is(&s, view, w[0], 0, 0, "from the project's zero");
    // The south wall runs from its east end to its west: 120 along is 5880.
    run(&mut s, "modify", json!({"id": w[0], "surface_patterns": {"exterior": {"start": [120, 30]}}}));
    is(&s, view, w[0], 5880 % 250, 30, "told");
    let north = id(&run(&mut s, "section", json!({"start": [6000, 6000], "end": [0, 6000]})));
    is(&s, north, w[2], 6000 % 250, 0, "another wall");
    let (m, left) = crate::model::Model::read(&s.model.to_json().unwrap()).unwrap();
    assert!(left.is_empty() && m.wall(w[0]) == s.model.wall(w[0]), "{left:?}");
    run(&mut s, "undo", json!({}));
    run(&mut s, "undo", json!({}));
    is(&s, view, w[0], 0, 0, "undone");
    run(&mut s, "modify", json!({"id": w[0], "surface_patterns": {"exterior": {"start": [120, 30]}}}));
    run(&mut s, "modify", json!({"id": w[0], "surface_patterns": null}));
    assert!(s.model.wall(w[0]).unwrap().surface_patterns.is_none());
    for bad in [
        json!({"exterior": {"start": [1e300, 0]}}),
        json!({"exterior": {"start": [1, 2, 3]}}),
        json!({"top": {}}),
        json!({"exterior": {"angle": 1e9}}),
        json!([1, 2]),
        json!("x"),
    ] {
        assert!(s.execute("modify", &json!({"id": w[0], "surface_patterns": bad})).is_err(), "{bad}");
    }
}

#[test]
fn a_start_goes_with_the_wall_however_it_is_edited() {
    let mut s = gridded();
    let view = id(&run(&mut s, "section", json!({"start": [0, -2000], "end": [6000, -2000]})));
    let w = id(&run(&mut s, "wall", json!({"points": [[5000, 0], [1000, 0]], "type": "Gridded", "height": 3000})));
    let start = json!({"exterior": {"start": [110, 40]}, "interior": {"start": [60, 70]}});
    let other = id(&run(&mut s, "section", json!({"start": [6000, 2000], "end": [0, 2000]})));
    run(&mut s, "modify", json!({"id": w, "surface_patterns": start}));
    is(&s, view, w, 4890 % 250, 40, "as told");
    // Moved, lines and all; up with its base.
    run(&mut s, "move", json!({"ids": [w], "by": [30, 0]}));
    is(&s, view, w, 4920 % 250, 40, "moved");
    run(&mut s, "modify", json!({"id": w, "base_offset": 25}));
    is(&s, view, w, 4920 % 250, 65, "raised");
    // Stretched by its start, its joints stay on the building, as its windows do; by its end, too.
    run(&mut s, "modify", json!({"id": w, "start": [5500, 0]}));
    is(&s, view, w, 4920 % 250, 65, "its start stretched");
    run(&mut s, "modify", json!({"id": w, "end": [900, 0]}));
    is(&s, view, w, 4920 % 250, 65, "its end stretched");
    is(&s, other, w, (6000 - 4970) % 250, 95, "the other side");
    // Turned round where it stands, its finishes change places, and each finish's pattern goes with it.
    run(&mut s, "flip", json!({"ids": [w]}));
    is(&s, view, w, 4970 % 250, 95, "flipped, the interior's");
    is(&s, other, w, (6000 - 4920) % 250, 65, "flipped, the exterior's");
    run(&mut s, "flip", json!({"ids": [w]}));
    // Cut in two, the pattern runs on through.
    let two = run(&mut s, "split", json!({"id": w, "at": [3333, 0]}))["ids"].clone();
    for part in two.as_array().unwrap() {
        is(&s, view, part.as_u64().unwrap(), 4920 % 250, 65, "split");
    }
    run(&mut s, "undo", json!({}));
    // Its mirror image, from the mirrored end.
    let image = run(&mut s, "mirror", json!({"ids": [w], "axis": [[3000, 0], [3000, 1000]], "copy": false}));
    is(&s, view, w, (6000 - 4920) % 250, 65, &format!("mirrored: {image}"));
}

#[test]
fn a_pattern_line_goes_to_a_point_in_an_elevation_across_itself_alone() {
    let (mut s, w, view) = house();
    // A head joint to a window's jamb at 1333, its beds as they were.
    let r = run(&mut s, "align_pattern", json!({"view": view, "id": w[0], "line": [[1250, 100], [1250, 200]], "to": [1333, 900]}));
    assert_eq!((r["ids"].clone(), r["starts"][0]["side"].clone()), (json!([w[0]]), json!("exterior")));
    is(&s, view, w[0], 1333 % 250, 0, "a head joint");
    run(&mut s, "align_pattern", json!({"view": view, "id": w[0], "line": [[0, 200], [900, 200]], "to": [4000, 245]}));
    is(&s, view, w[0], 1333 % 250, 45, "a bed joint");
    // Moved, the wall takes its joint with it.
    run(&mut s, "move", json!({"ids": [w[0]], "by": [0, -100]}));
    is(&s, view, w[0], 1333 % 250, 45, "moved after");
    for (bad, why) in [
        (json!({"view": view, "id": w[1], "line": [[0, 0], [100, 0]], "to": [0, 5]}), "away from this view"),
        (json!({"view": view, "id": w[0], "line": [[0, 0], [0, 0]], "to": [0, 5]}), "no length"),
        (json!({"view": view, "id": w[0], "line": [[0, 0]], "to": [0, 5]}), "two points"),
        (json!({"view": view, "id": view, "line": [[0, 0], [100, 0]], "to": [0, 5]}), "no wall"),
        (json!({"id": w[0], "line": [[0, 0], [100, 0]], "to": [0, 5]}), "is a wall: give `view`"),
        (json!({"line": [[0, 0], [100, 0]], "to": [0, 5]}), "`id`"),
    ] {
        let e = s.execute("align_pattern", &bad).unwrap_err();
        assert!(e.contains(why), "{e}");
    }
}

#[test]
fn a_bed_joint_takes_the_walls_round_the_corners_with_it_when_asked() {
    let (mut s, w, view) = house();
    // One wall drawn the other way, its other side out, is still one of the house's.
    let Some(crate::model::Element::Wall(east)) = s.model.elements.get(w[3]).cloned() else { panic!("wall") };
    run(&mut s, "modify", json!({"id": w[3], "start": east.end, "end": east.start}));
    let line = json!([[0, 200], [900, 200]]);
    let r = run(&mut s, "align_pattern", json!({"view": view, "id": w[0], "line": line, "to": [0, 233], "joined": true}));
    assert_eq!(r["ids"].as_array().unwrap().len(), 4, "{r}");
    let starts = r["starts"].as_array().unwrap();
    assert_eq!(starts.len(), 8, "a room's courses are the house's: {r}");
    assert!(starts.iter().all(|x| x["start"] == json!([null, 33.0])), "a bed joint says nothing of the head joints: {r}");
    let north = id(&run(&mut s, "section", json!({"start": [6000, 6000], "end": [0, 6000]})));
    is(&s, view, w[0], 0, 33, "the wall picked");
    is(&s, north, w[2], 0, 33, "the one across the house, its head joints where they were");
    run(&mut s, "undo", json!({}));
    run(&mut s, "undo", json!({}));
    assert!(w.iter().all(|w| s.model.wall(*w).unwrap().surface_patterns.is_none()), "one step");
    // Not asked, or a head joint: that wall alone.
    for (line, joined) in [(line, false), (json!([[250, 0], [250, 900]]), true)] {
        let r = run(&mut s, "align_pattern", json!({"view": view, "id": w[0], "line": line, "to": [33, 233], "joined": joined}));
        assert_eq!(r["ids"], json!([w[0]]));
    }
}

#[test]
fn the_courses_run_on_to_every_wall_that_touches_and_to_no_other() {
    let mut s = gridded();
    let wall = |s: &mut Session, a: [f64; 2], b: [f64; 2], base: f64| {
        id(&run(s, "wall", json!({"points": [a, b], "type": "Gridded", "height": 3000, "base_offset": base})))
    };
    let picked = wall(&mut s, [6000.0, 0.0], [0.0, 0.0], 0.0);
    let butting = wall(&mut s, [3000.0, 100.0], [3000.0, 4000.0], 0.0);
    let stacked = wall(&mut s, [5000.0, 0.0], [1000.0, 0.0], 3000.0);
    let past = wall(&mut s, [3000.0, 4000.0], [9000.0, 4000.0], 0.0);
    let apart = wall(&mut s, [0.0, 9000.0], [6000.0, 9000.0], 0.0);
    let over = wall(&mut s, [0.0, 9000.0], [6000.0, 9000.0], 3000.0);
    let view = id(&run(&mut s, "section", json!({"start": [0, -2000], "end": [6000, -2000]})));
    let line = json!([[0, 200], [900, 200]]);
    run(&mut s, "align_pattern", json!({"view": view, "id": picked, "line": line, "to": [0, 233], "joined": true}));
    let up = |w: u64| s.model.wall(w).unwrap().surface_patterns.exterior.start.1;
    assert_eq!([picked, butting, stacked, past].map(up), [Some(33.0), Some(33.0), Some(-2967.0), Some(33.0)]);
    assert_eq!([apart, over].map(up), [None; 2]);
    is(&s, view, stacked, 0, 33, "above, in line with those below");
}

#[test]
fn a_wall_whose_base_alone_goes_down_keeps_its_courses() {
    let (mut s, w, view) = house();
    run(&mut s, "modify", json!({"id": w[0], "surface_patterns": {"exterior": {"start": [null, 30]}}}));
    is(&s, view, w[0], 0, 30, "told its height alone");
    run(&mut s, "modify", json!({"id": w[0], "base_offset": -140, "height": 3140}));
    is(&s, view, w[0], 0, 30, "its base down, its top where it was");
    run(&mut s, "modify", json!({"id": w[0], "base_offset": -100}));
    is(&s, view, w[0], 0, 70, "raised whole");
}

#[test]
fn in_a_plan_it_moves_a_regions_pattern() {
    let mut s = gridded();
    run(&mut s, "filled_region_type", json!({"name": "Grid", "foreground": "Grid"}));
    let sketch = json!([[[0, 0], [1000, 0]], [[1000, 0], [1000, 1000]], [[1000, 1000], [0, 1000]], [[0, 1000], [0, 0]]]);
    let r = id(&run(&mut s, "filled_region", json!({"sketch": sketch, "type": "Grid"})));
    let out = run(&mut s, "align_pattern", json!({"id": r, "line": [[250, 0], [250, 500]], "to": [280, 77]}));
    assert_eq!(out["pattern_origin"], json!([30.0, 0.0]));
}
