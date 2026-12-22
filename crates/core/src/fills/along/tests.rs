use super::*;
use crate::fills::{FillPattern, HatchLine, Mark, Target, Tile, scatter::Scatter};

const ALL: (P2, P2) = (P2(-1e9, -1e9), P2(1e9, 1e9));
const O: P2 = P2(0.0, 0.0);

/// Solid bricks `long` by `high`, no joint between them.
fn bricks(long: f64, high: f64) -> FillPattern {
    let points = vec![O, P2(long, 0.0), P2(long, high), P2(0.0, high)];
    let mark = Mark::Fill { outline: vec![Curve::Poly { points, arcs: Vec::new(), closed: true }], color: None };
    tile(Repeat::Grid { across: P2(long, 0.0), up: P2(0.5 * long, high) }, vec![mark])
}

/// Bricks as their joints: the course under each and the joint at its start.
fn joints(long: f64, high: f64) -> FillPattern {
    let line = |a, b| Mark::Line { curve: Curve::line(a, b), pen: None, color: None };
    tile(Repeat::Grid { across: P2(long, 0.0), up: P2(0.0, high) }, vec![line(O, P2(long, 0.0)), line(O, P2(0.0, high))])
}

fn tile(repeat: Repeat, marks: Vec<Mark>) -> FillPattern {
    let p = FillPattern { target: Target::Model, tile: Some(Tile { repeat, marks }), ..Default::default() };
    assert_eq!(p.check("x"), Ok(()));
    p
}

fn frame(lo: P2, hi: P2) -> Vec<P2> {
    corners((lo, hi)).to_vec()
}

fn along(p: &FillPattern, rings: &[Vec<P2>], of: &Along) -> Vec<Drawn> {
    assert_eq!(of.check("x"), Ok(()));
    let placed = Placed { along: Some(Box::new(of.clone())), ..Placed::default() };
    Ready::new(p, 1.0, 0.5, false).drawn(rings, ALL, 50_000, placed).expect("drawn")
}

fn area(d: &[Drawn]) -> f64 {
    d.iter().map(|x| if let Drawn::Fill { rings, .. } = x { rings.iter().map(|r| geom::area(r)).sum() } else { 0.0 }).sum()
}

fn lines(d: &[Drawn]) -> Vec<Vec<P2>> {
    let line = |x: &Drawn| if let Drawn::Line { pts, .. } = x { Some(pts.clone()) } else { None };
    d.iter().filter_map(line).collect()
}

fn long(d: &[Drawn]) -> f64 {
    lines(d).iter().flat_map(|l| l.windows(2).map(|w| w[0].dist(w[1])).collect::<Vec<_>>()).sum()
}

/// How far each point of a grid over `rings` that is well inside is covered by `d`'s shapes: the least and the most.
fn covered(d: &[Drawn], rings: &[Vec<P2>], step: f64, clear: impl Fn(P2) -> bool) -> (i32, i32, usize) {
    let shapes: Vec<_> = (d.iter())
        .filter_map(|x| if let Drawn::Fill { rings, .. } = x { Some((rings.clone(), extent(rings.iter().flatten()))) } else { None })
        .collect();
    let (lo, hi) = extent(rings.iter().flatten());
    let (mut least, mut most, mut seen) = (i32::MAX, i32::MIN, 0);
    let mut y = lo.1 + step * 0.37;
    while y < hi.1 {
        let mut x = lo.0 + step * 0.41;
        while x < hi.0 {
            let q = P2(x, y);
            if crate::fills::tile::inside(rings, q) && clear(q) {
                let n = (shapes.iter())
                    .filter(|(_, (a, b))| a.0 <= q.0 && q.0 <= b.0 && a.1 <= q.1 && q.1 <= b.1)
                    .filter(|(r, _)| r.iter().any(|r| geom::contains(r, q)))
                    .count() as i32;
                (least, most, seen) = (least.min(n), most.max(n), seen + 1);
            }
            x += step;
        }
        y += step;
    }
    (least, most, seen)
}

#[test]
fn a_straight_line_lays_a_pattern_as_its_origin_and_angle_do() {
    let area_of = vec![frame(P2(-1500.0, -700.0), P2(2100.0, 1900.0)), frame(P2(0.0, 0.0), P2(300.0, 400.0))];
    let angle = 30.0f64;
    let (sin, cos) = angle.to_radians().sin_cos();
    let start = P2(130.0, -40.0);
    let of = Along::new(Curve::line(start, start + P2(cos, sin) * 500.0));
    let hatch = FillPattern {
        target: Target::Model,
        lines: vec![HatchLine { angle: 45.0, origin: O, shift: 0.0, spacing: 150.0, dashes: vec![], pen: None }],
        ..Default::default()
    };
    let stones = tile(
        Repeat::Scatter(Scatter::new(200.0, vec![])),
        vec![Mark::Line { curve: Curve::line(O, P2(80.0, 0.0)), pen: None, color: None }],
    );
    for p in [joints(215.0, 75.0), hatch, stones] {
        let straight = Ready::new(&p, 1.0, 0.5, false).drawn(&area_of, ALL, 50_000, (start, angle)).expect("drawn");
        let bent = along(&p, &area_of, &of);
        assert!((long(&straight) - long(&bent)).abs() < 1e-3 * long(&straight).sqrt(), "{} {}", long(&straight), long(&bent));
    }
    let p = bricks(215.0, 75.0);
    assert!((area(&along(&p, &area_of, &of)) - (3600.0 * 2600.0 - 120_000.0)).abs() < 1.0);
}

#[test]
fn courses_go_round_an_arc_and_joints_point_at_its_centre() {
    // An arch 3 m across, its voussoirs 250 deep standing on it.
    let arch = Curve::arc(P2(1500.0, 0.0), P2(-1500.0, 0.0), 180.0);
    let ring = |r: f64| (0..=90).map(move |k| (f64::from(k) * 2.0).to_radians()).map(move |t| P2(t.cos(), t.sin()) * r);
    let band: Vec<P2> = ring(1750.0).chain(ring(1500.0).rev()).collect();
    let d = along(&joints(75.0, 250.0), &[band], &Along { offset: P2(0.0, 0.0), ..Along::new(arch) });
    let mut out = 0;
    for l in lines(&d) {
        let (a, b) = (l[0], l[l.len() - 1]);
        if l.len() == 2 && a.dist(b) > 200.0 {
            assert!(a.unit().cross(b.unit()).abs() < 1e-3, "{a:?} {b:?}");
            out += 1;
        } else {
            assert!(l.iter().all(|q| (q.length() - 1500.0).abs() < 1.5 || (q.length() - 1750.0).abs() < 1.5), "{l:?}");
        }
    }
    // Pi 1500 / 75.
    assert!((60..=64).contains(&out), "{out}");
}

#[test]
fn an_area_is_covered_once_whatever_the_line_does() {
    let area_of = vec![frame(P2(-3000.0, -2000.0), P2(3000.0, 2500.0))];
    let corner = Curve::Poly { points: vec![P2(-2500.0, 0.0), O, P2(400.0, 2000.0)], arcs: vec![], closed: false };
    let wave = Curve::Fit {
        points: vec![P2(-3000.0, 0.0), P2(-1500.0, 900.0), P2(0.0, -600.0), P2(1200.0, 700.0), P2(3000.0, 0.0)],
        tangents: [None, None],
    };
    let bend = Curve::arc(P2(-800.0, -1000.0), P2(800.0, -1000.0), -180.0);
    let round = Curve::Circle { centre: P2(200.0, 100.0), radius: 900.0 };
    let square = Curve::Poly { points: frame(P2(-1000.0, -1000.0), P2(1000.0, 1000.0)), arcs: vec![], closed: true };
    for (name, curve) in [("corner", corner), ("wave", wave), ("bend", bend), ("round", round), ("square", square)] {
        for curve in [curve.clone(), curve.reversed()] {
            let t = std::time::Instant::now();
            let d = along(&bricks(215.0, 75.0), &area_of, &Along::new(curve.clone()));
            let full = 6000.0 * 4500.0;
            let (least, most, seen) = covered(&d, &area_of, 41.0, |_| true);
            println!("{name}: {} shapes, {:.4} of the area, {least}..{most} of {seen}, {:?}", d.len(), area(&d) / full, t.elapsed());
            assert!((area(&d) / full - 1.0).abs() < 0.01, "{name}: {}", area(&d) / full);
        }
    }
}

#[test]
fn round_a_circle_it_is_the_ring_the_same_tile_laid_in_rings_is() {
    // Both take whole copies: along the circle itself, which is a ring's inner edge, with its `count` told.
    let (r, unit, deep) = (1000.0, 200.0, 100.0);
    let copies = (std::f64::consts::TAU * r / unit).round() as u32;
    let marks = || vec![Mark::Line { curve: Curve::line(O, P2(0.0, deep)), pen: None, color: None }];
    let rings: Repeat = serde_json::from_value(serde_json::json!({
        "kind": "rings", "unit": unit, "depth": deep, "inner": r, "count": copies, "rings": 1
    }))
    .unwrap();
    let of = vec![frame(P2(-1100.0, -1100.0), P2(1100.0, 1100.0))];
    let placed = Placed { center: Some(O), ..Placed::default() };
    let rayed = Ready::new(&tile(rings, marks()), 1.0, 0.5, false).drawn(&of, ALL, 50_000, placed).expect("drawn");
    // Run clockwise, out is away from the centre; one row of the grid.
    let round = Along::new(Curve::Circle { centre: O, radius: r }.reversed());
    let grid = Repeat::Grid { across: P2(unit, 0.0), up: P2(0.0, deep) };
    let bent = along(&tile(grid, marks()), &of, &round);
    let joints = |d: &[Drawn]| {
        let mut turns: Vec<f64> = (lines(d).iter())
            .filter(|l| l.iter().all(|q| (r - 1.0..r + deep + 1.0).contains(&q.length())) && l[0].dist(l[l.len() - 1]) > 0.9 * deep)
            .map(|l| l[0].1.atan2(l[0].0).rem_euclid(std::f64::consts::TAU))
            .collect();
        turns.sort_by(f64::total_cmp);
        turns
    };
    let (rayed, bent) = (joints(&rayed), joints(&bent));
    assert_eq!((rayed.len(), bent.len()), (copies as usize, copies as usize));
    for turns in [rayed, bent] {
        for w in turns.windows(2) {
            assert!((w[1] - w[0] - std::f64::consts::TAU / f64::from(copies)).abs() < 2e-3, "{w:?}");
        }
    }
}

#[test]
fn the_longest_line_and_the_finest_pattern_are_given_up_and_not_waited_for() {
    // A line that winds through as many points as one may have, over a bed 200 m across, under bricks 20 mm long.
    let wind = |n: usize, high: f64| {
        let points = (0..n).map(|k| P2(k as f64 * 200_000.0 / n as f64, if k % 2 == 0 { 0.0 } else { high })).collect();
        Along::new(Curve::Poly { points, arcs: Vec::new(), closed: false })
    };
    let bed = vec![frame(P2(0.0, -100_000.0), P2(200_000.0, 100_000.0))];
    for (of, p) in [
        (wind(MAX_GUIDE, 30.0), bricks(20.0, 5.0)),
        (wind(MAX_GUIDE, 5_000.0), bricks(20.0, 5.0)),
        (wind(MAX_GUIDE, 90_000.0), joints(5_000.0, 5_000.0)),
        (wind(MAX_GUIDE, 90_000.0), bricks(1_000.0, 500.0)),
    ] {
        let t = std::time::Instant::now();
        let placed = Placed { along: Some(Box::new(of)), ..Placed::default() };
        let d = Ready::new(&p, 1.0, 5.0, false).drawn(&bed, ALL, 50_000, placed);
        println!("{:?}: {:?}", d.map(|d| d.len()), t.elapsed());
        assert!(t.elapsed().as_secs() < 60, "{:?}", t.elapsed());
    }
}

#[test]
fn a_closed_line_takes_whole_copies() {
    let (r, unit) = (900.0, 215.0);
    let round = Curve::Circle { centre: O, radius: r };
    let d = along(&bricks(unit, 75.0), &[frame(P2(-1100.0, -1100.0), P2(1100.0, 1100.0))], &Along::new(round));
    // The first course inside the line: every brick as big as the next.
    let areas: Vec<f64> = (d.iter())
        .filter(|x| {
            let Drawn::Fill { rings, .. } = x else { return false };
            rings.iter().flatten().all(|q| (r - 76.0..r + 1.0).contains(&q.length()))
        })
        .map(|x| area(std::slice::from_ref(x)))
        .collect();
    let copies = (std::f64::consts::TAU * r / unit).round() as usize;
    assert!(areas.len() == copies || areas.len() == copies + 1, "{} {copies}", areas.len());
    let whole = areas.iter().copied().fold(0.0, f64::max);
    assert!(areas.iter().filter(|a| (*a / whole - 1.0).abs() < 0.02).count() >= copies - 1, "{areas:?}");
}

mod commands {
    use serde_json::{Value, json};

    use super::*;
    use crate::engine::Session;
    use crate::model::Element;

    fn run(s: &mut Session, id: &str, p: Value) -> Value {
        s.execute(id, &p).unwrap_or_else(|e| panic!("{id} {p}: {e}"))
    }

    fn follows(s: &Session, id: &Value) -> Along {
        of(&s.model, id.as_u64().unwrap()).unwrap().clone()
    }

    /// A path 1.2 m wide that runs 4 m east and bends north round a quarter circle.
    fn path(s: &mut Session) -> Value {
        run(s, "filled_region_type", json!({"name": "Brick", "foreground": "Brick 225 x 75"}));
        let sketch = json!([
            {"start": [0, 0], "end": [4000, 0]},
            {"start": [4000, 0], "end": [7000, 3000], "arc": 90},
            {"start": [7000, 3000], "end": [5800, 3000]},
            {"start": [5800, 3000], "end": [4000, 1200], "arc": -90},
            {"start": [4000, 1200], "end": [0, 1200]},
            {"start": [0, 1200], "end": [0, 0]}]);
        run(s, "filled_region", json!({"sketch": sketch, "type": "Brick"}))["id"].clone()
    }

    #[test]
    fn a_pattern_follows_the_edge_picked_from_the_end_it_is_picked_by() {
        let mut s = Session::new();
        let id = path(&mut s);
        run(&mut s, "pattern_along", json!({"id": id, "at": [500, 10]}));
        let a = follows(&s, &id);
        // The straight and the arc, one line without a corner.
        assert!(a.outline && a.curve.start().dist(O) < 1.0 && a.curve.end().dist(P2(7000.0, 3000.0)) < 1.0, "{a:?}");
        run(&mut s, "pattern_along", json!({"id": id, "at": [6900, 2500]}));
        assert!(follows(&s, &id).curve.end().dist(O) < 1.0);
        run(&mut s, "pattern_along", json!({"id": id, "reverse": true, "offset": [100, 20], "angle": 45}));
        let a = follows(&s, &id);
        assert!(a.curve.start().dist(O) < 1.0 && a.offset == P2(100.0, 20.0) && a.angle == 45.0);
        run(&mut s, "undo", json!({}));
        assert!(follows(&s, &id).curve.end().dist(O) < 1.0);
        run(&mut s, "pattern_along", json!({"id": id, "straight": true}));
        assert_eq!(of(&s.model, id.as_u64().unwrap()), None);
        for (bad, why) in [
            (json!({"id": id, "reverse": true}), "follows no line"),
            (json!({"id": id}), "give a `line`"),
            (json!({"id": id, "straight": true, "at": [0, 0]}), "alone"),
            (json!({"id": id, "line": id}), "no detail line"),
            (json!({"id": id, "at": [0, 0], "offset": [1e300, 0]}), "offset"),
        ] {
            let e = s.execute("pattern_along", &bad).unwrap_err();
            assert!(e.contains(why), "{e}");
        }
    }

    #[test]
    fn the_line_goes_with_the_element_and_a_mirror_mirrors_the_pattern() {
        let mut s = Session::new();
        let id = path(&mut s);
        // Out a little, so that no course lies on the outline itself, where a hair's breadth decides whether it is drawn.
        run(&mut s, "pattern_along", json!({"id": id, "at": [500, 10], "offset": [70, 31]}));
        let marks = |s: &Session, id: &Value| {
            let Some(Element::FilledRegion(r)) = s.model.elements.get(id.as_u64().unwrap()) else { panic!("region") };
            let profile = crate::sketch::solve(&r.sketch).unwrap();
            let rings = vec![profile.regions[0].outer.clone()];
            let p = &s.model.fill_patterns["Brick 225 x 75"];
            let d = Ready::new(p, 1.0, 0.5, false).drawn(&rings, ALL, 50_000, r.placed(&profile)).unwrap();
            let mut ends: Vec<(i64, i64)> = lines(&d).iter().flatten().map(|q| (q.0.round() as i64, q.1.round() as i64)).collect();
            ends.sort_unstable();
            (ends.len(), long(&d))
        };
        let first = marks(&s, &id);
        assert!(first.0 > 100);
        run(&mut s, "move", json!({"ids": [id], "by": [12_345, -678]}));
        let a = follows(&s, &id);
        assert!(a.curve.start().dist(P2(12_345.0, -678.0)) < 1.0);
        assert!((marks(&s, &id).1 - first.1).abs() < 5.0, "{:?} {first:?}", marks(&s, &id));
        run(&mut s, "rotate", json!({"ids": [id], "about": [0, 0], "angle": 37}));
        assert!((marks(&s, &id).1 - first.1).abs() < 5.0, "{:?} {first:?}", marks(&s, &id));
        run(&mut s, "mirror", json!({"ids": [id], "axis": [[0, 0], [0, 1000]], "copy": false}));
        assert!((marks(&s, &id).1 - first.1).abs() < 5.0, "{:?} {first:?}", marks(&s, &id));
        assert_eq!(s.model.warnings(), Vec::<String>::new());
    }

    #[test]
    fn an_outline_that_leaves_its_line_behind_is_warned_of() {
        let mut s = Session::new();
        let square = json!([[0, 0], [4000, 0], [4000, 3000], [0, 3000]]);
        let id = run(&mut s, "floor", json!({"boundary": square}))["id"].clone();
        run(&mut s, "pattern_along", json!({"id": id, "at": [2000, 0]}));
        assert_eq!(s.model.warnings(), Vec::<String>::new());
        let r = run(&mut s, "modify", json!({"id": id, "boundary": [[0, 500], [4000, 500], [4000, 3000], [0, 3000]]}));
        let w = s.model.warnings();
        assert_eq!((&r["patterns_left"], &r["warnings"]), (&json!([id]), &json!(w)), "the command that did it says so");
        assert!(run(&mut s, "modify", json!({"id": id, "pattern_angle": 5})).get("patterns_left").is_none(), "and no other");
        assert!(w.iter().any(|w| w.contains("no longer on its outline")), "{w:?}");
        run(&mut s, "pattern_along", json!({"id": id, "at": [2000, 500]}));
        assert_eq!(s.model.warnings(), Vec::<String>::new());
    }
}
