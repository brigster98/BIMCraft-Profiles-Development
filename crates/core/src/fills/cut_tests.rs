//! Which way a drafting pattern runs in what a view cuts, by the angles of its lines in the drawing.

use serde_json::{Value, json};

use super::{Cut, FillPattern, Target};
use crate::engine::Session;
use crate::geom::P2;
use crate::pen::Pen;
use crate::render::{Drawing, Prim, View};

fn run(s: &mut Session, id: &str, p: Value) -> Value {
    s.execute(id, &p).unwrap_or_else(|e| panic!("{id} {p}: {e}"))
}

/// A project whose concrete is cut with lines leaning 30 degrees, and a wall of it for each of `angles`, well apart.
fn walls(cut: &str, angles: &[f64]) -> (Session, Vec<u64>) {
    let mut s = Session::new();
    run(&mut s, "fill_pattern", json!({"name": "Lean", "target": "drafting", "lines": [{"angle": 30, "spacing": 1.5}], "cut": cut}));
    run(&mut s, "material", json!({"name": "Leaning", "cut": "Lean"}));
    let layers = json!([{"function": "structure", "material": "Leaning", "thickness": 400}]);
    run(&mut s, "type", json!({"category": "wall", "name": "Lean 400", "layers": layers}));
    let ids = angles
        .iter()
        .enumerate()
        .map(|(i, a)| {
            let (sin, cos) = a.to_radians().sin_cos();
            let at = P2(i as f64 * 8000.0, 0.0);
            let points = json!([[at.0, at.1], [at.0 + 3000.0 * cos, at.1 + 3000.0 * sin]]);
            run(&mut s, "wall", json!({"points": points, "type": "Lean 400"}))["ids"][0].as_u64().unwrap()
        })
        .collect();
    (s, ids)
}

/// The angles, whole degrees from 0 to 179 on screen, of the fine lines `d` draws of `id`.
fn leans(d: &Drawing, id: u64) -> Vec<i64> {
    let mut out: Vec<i64> = (d.prims.iter().zip(&d.owners))
        .filter(|(_, o)| **o == Some(id))
        .filter_map(|(p, _)| match p {
            Prim::Line { pts, width, .. } if *width < d.width(Pen(4)) && pts.len() == 2 => {
                let (x, y) = (f64::from(pts[1].0 - pts[0].0), f64::from(pts[0].1 - pts[1].1));
                (x.hypot(y) > 30.0).then(|| (y.atan2(x).to_degrees().round() as i64).rem_euclid(180))
            }
            _ => None,
        })
        .collect();
    out.sort_unstable();
    out.dedup();
    out
}

fn plan(s: &Session, angle: f64) -> Drawing {
    let level = s.model.levels()[0].0;
    crate::render::draw(&s.model, level, View { angle, scale: 0.2, cx: 16_000.0, cy: 0.0, width: 8000, height: 4000 })
}

const RUNS: [f64; 5] = [0.0, 40.0, 90.0, 180.0, 220.0];

#[test]
fn a_cut_pattern_runs_along_its_wall_or_square_to_the_view() {
    for (cut, want) in [("through", [30; 5]), ("along", [30, 70, 120, 30, 70]), ("view", [30; 5]), ("readable", [30, 70, 120, 30, 70])] {
        let (s, ids) = walls(cut, &RUNS);
        let d = plan(&s, 0.0);
        for ((id, a), w) in ids.iter().zip(RUNS).zip(want) {
            assert_eq!(leans(&d, *id), [w], "{cut} at {a}");
        }
    }
}

#[test]
fn in_a_view_turned_square_is_the_screens_and_not_the_projects() {
    let (s, ids) = walls("view", &RUNS);
    let d = plan(&s, 25.0);
    assert!(ids.iter().all(|id| leans(&d, *id) == [30]), "{:?}", ids.iter().map(|id| leans(&d, *id)).collect::<Vec<_>>());
    let (s, ids) = walls("along", &RUNS);
    assert_eq!(leans(&plan(&s, 25.0), ids[1]), [95], "along is along, however the view is turned");
}

#[test]
fn kept_upright_a_pattern_is_turned_half_round_where_it_would_be_upside_down() {
    let on_screen = |along: f64, view: f64| (Cut::Readable.angle(0.0, along, view) + view).rem_euclid(360.0);
    for (along, view, want) in [
        (0.0, 0.0, 0.0),
        (90.0, 0.0, 90.0),
        (-90.0, 0.0, 90.0),
        (180.0, 0.0, 0.0),
        (135.0, 0.0, 315.0),
        (80.0, 25.0, 285.0),
        (-120.0, 0.0, 60.0),
    ] {
        assert!((on_screen(along, view) - want).abs() < 1e-9, "{along} in {view}: {}", on_screen(along, view));
    }
    let of = [Cut::Through, Cut::Along, Cut::View].map(|c| c.angle(10.0, 220.0, 25.0));
    assert_eq!(of, [10.0, 220.0, -25.0]);
}

#[test]
fn a_section_and_a_viewport_turned_on_its_sheet_carry_the_pattern_with_them() {
    let (mut s, ids) = walls("view", &[0.0, 90.0]);
    let section = run(&mut s, "section", json!({"start": [1500, -2000], "end": [1500, 2000]}))["id"].as_u64().unwrap();
    let d = crate::render::section(&s.model, section, crate::render::section_fit(&s.model, section, 2000, 1500));
    assert_eq!(leans(&d, ids[0]), [30], "the wall cut across");
    // A viewport turned is the view turned whole, its patterns with it.
    let level = s.model.levels()[0].0;
    let sheet = run(&mut s, "sheet", json!({"name": "Plans"}))["id"].as_u64().unwrap();
    let port = run(&mut s, "place", json!({"sheet": sheet, "view": level}))["id"].as_u64().unwrap();
    let on = |s: &Session| {
        let d = crate::sheet::draw(&s.model, sheet).expect("drawn");
        let mut seen: Vec<i64> = (d.prims.iter())
            .filter_map(|p| match p {
                Prim::Line { pts, .. } if pts.len() == 2 => {
                    let (x, y) = (f64::from(pts[1].0 - pts[0].0), f64::from(pts[0].1 - pts[1].1));
                    (x.hypot(y) > 3.0).then(|| (y.atan2(x).to_degrees().round() as i64).rem_euclid(180))
                }
                _ => None,
            })
            .filter(|a| a % 90 != 0)
            .collect();
        seen.sort_unstable();
        seen.dedup();
        seen
    };
    assert_eq!(on(&s), [30]);
    run(&mut s, "rotate", json!({"ids": [port], "angle": 90}));
    assert_eq!(on(&s), [120]);
}

#[test]
fn only_a_drafting_pattern_says_which_way_it_runs_and_a_file_keeps_it() {
    let (mut s, _) = walls("view", &[0.0]);
    assert_eq!(s.model.fill_patterns["Lean"].cut, Cut::View);
    let (m, left) = crate::model::Model::read(&s.model.to_json().unwrap()).unwrap();
    assert!(left.is_empty() && m.fill_patterns == s.model.fill_patterns, "{left:?}");
    assert!(!serde_json::to_string(&m.fill_patterns["Sand"]).unwrap().contains("cut"));
    // A way a newer build knows and this one doesn't is left out, and the pattern stays.
    let mut v: Value = serde_json::from_str(&s.model.to_json().unwrap()).unwrap();
    v["fill_patterns"]["Lean"]["cut"] = json!("spiral");
    let (m, left) = crate::model::Model::read(&v.to_string()).unwrap();
    assert_eq!((left, m.fill_patterns["Lean"].cut), (vec!["/fill_patterns/Lean/cut".to_string()], Cut::Through));
    // Its lines changed, it runs as it did; made a model one, along what is cut.
    run(&mut s, "fill_pattern", json!({"name": "Lean", "lines": [{"angle": 60, "spacing": 2}]}));
    assert_eq!(s.model.fill_patterns["Lean"].cut, Cut::View);
    run(&mut s, "fill_pattern", json!({"name": "Lean", "target": "model"}));
    assert_eq!(s.model.fill_patterns["Lean"].cut, Cut::Through);
    for bad in
        [json!({"name": "Lean", "cut": "view"}), json!({"name": "Tile 300", "cut": "readable"}), json!({"name": "Sand", "cut": "up"})]
    {
        let e = s.execute("fill_pattern", &bad).unwrap_err();
        assert!(e.contains("cut"), "{e}");
    }
    assert!(FillPattern { target: Target::Model, cut: Cut::View, ..Default::default() }.check("x").is_err());
}

#[test]
fn along_runs_up_a_wall_in_a_section_from_its_face_so_two_walls_show_it_alike() {
    // Two walls 733 mm apart, no whole number of the pattern's lines.
    let two = |cut: &str| {
        let (mut s, mut ids) = walls(cut, &[0.0]);
        let w = json!({"points": [[0, 733], [3000, 733]], "type": "Lean 400"});
        ids.push(run(&mut s, "wall", w)["ids"][0].as_u64().unwrap());
        let section = run(&mut s, "section", json!({"start": [1500, -2000], "end": [1500, 2000]}))["id"].as_u64().unwrap();
        (s, ids, section)
    };
    let view = View { angle: 0.0, scale: 0.2, cx: 2366.0, cy: 1500.0, width: 1000, height: 1000 };
    let above = View { cx: 1500.0, cy: 366.0, ..view };
    // The middles of the lines `d` draws of `id`, moved back by `by` px.
    let middles = |d: &Drawing, id: u64, by: P2| {
        let mut out: Vec<P2> = (d.prims.iter().zip(&d.owners))
            .filter(|(_, o)| **o == Some(id))
            .filter_map(|(p, _)| match p {
                Prim::Line { pts, width, .. } if *width < d.width(Pen(4)) && pts.len() == 2 => {
                    let mid = P2(f64::from(pts[0].0 + pts[1].0), f64::from(pts[0].1 + pts[1].1)) * 0.5 - by;
                    let (x, y) = (pts[0].0 - pts[1].0, pts[0].1 - pts[1].1);
                    (x.hypot(y) > 30.0).then_some(mid)
                }
                _ => None,
            })
            .collect();
        out.sort_by(|a, b| a.1.total_cmp(&b.1).then(a.0.total_cmp(&b.0)));
        out
    };
    let alike = |a: &[P2], b: &[P2]| !a.is_empty() && a.len() == b.len() && a.iter().zip(b).all(|(p, q)| p.dist(*q) < 0.1);
    for (cut, lean, same) in [("along", 120, true), ("readable", 120, true), ("through", 30, false)] {
        let (s, ids, section) = two(cut);
        let d = crate::render::section(&s.model, section, view);
        assert_eq!((leans(&d, ids[0]), leans(&d, ids[1])), (vec![lean], vec![lean]), "{cut}");
        let on = 733.0 * view.scale;
        assert_eq!(alike(&middles(&d, ids[0], P2(0.0, 0.0)), &middles(&d, ids[1], P2(on, 0.0))), same, "{cut} in a section");
        let d = crate::render::draw(&s.model, s.model.levels()[0].0, above);
        assert_eq!(alike(&middles(&d, ids[0], P2(0.0, 0.0)), &middles(&d, ids[1], P2(0.0, -on))), same, "{cut} in a plan");
    }
}

#[test]
fn along_runs_round_a_curved_wall_in_a_plan() {
    let (mut s, _) = walls("along", &[]);
    run(&mut s, "fill_pattern", json!({"name": "Lean", "lines": [{"angle": 90, "spacing": 1.5}]}));
    let made = run(&mut s, "wall", json!({"points": [[19000, 0], [13000, 0]], "arc": 180, "type": "Lean 400"}));
    let id = made["ids"][0].as_u64().unwrap();
    let d = plan(&s, 0.0);
    let mut n = 0;
    for (p, _) in d.prims.iter().zip(&d.owners).filter(|(_, o)| **o == Some(id)) {
        let Prim::Line { pts, width, .. } = p else { continue };
        if *width >= d.width(Pen(4)) || pts.len() != 2 {
            continue;
        }
        let (a, b) = (d.view.mm(pts[0]), d.view.mm(pts[1]));
        if a.dist(b) > 390.0 {
            // Square to the wall: pointing at its centre.
            let off = (b - a).unit().cross((a - P2(16_000.0, 0.0)).unit()).abs();
            assert!(off < 0.01, "{a:?} to {b:?}");
            n += 1;
        }
    }
    assert!(n > 20, "{n}");
}
