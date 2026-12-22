use serde_json::{Value, json};

use super::*;
use crate::curves::Curve;
use crate::engine::Session;
use crate::fills::{FillPattern, Mark, Ready, Repeat, Target, Tile};
use crate::render::{Part, Prim, View};

const ALL: (P2, P2) = (P2(-1e9, -1e9), P2(1e9, 1e9));
const O: P2 = P2(0.0, 0.0);

fn of(unit: f64, depth: f64) -> Rings {
    Rings { unit, depth, inner: 0.0, count: None, shift: None, rings: None, courses: Vec::new() }
}

fn pattern(r: Rings, marks: Vec<Mark>) -> FillPattern {
    FillPattern { target: Target::Model, tile: Some(Tile { repeat: Repeat::Rings(r), marks }), ..Default::default() }
}

fn line(a: P2, b: P2) -> Mark {
    Mark::Line { curve: Curve::line(a, b), pen: None, color: None }
}

fn block(a: P2, b: P2) -> Mark {
    let points = vec![a, P2(b.0, a.1), b, P2(a.0, b.1)];
    Mark::Fill { outline: vec![Curve::Poly { points, arcs: Vec::new(), closed: true }], color: None }
}

fn square(c: P2, half: f64) -> Vec<P2> {
    vec![P2(c.0 - half, c.1 - half), P2(c.0 + half, c.1 - half), P2(c.0 + half, c.1 + half), P2(c.0 - half, c.1 + half)]
}

fn drawn(p: &FillPattern, rings: &[Vec<P2>], fine: f64, center: P2) -> Vec<Drawn> {
    assert_eq!(p.check("x"), Ok(()));
    let placed = Placed { center: Some(center), ..Default::default() };
    Ready::new(p, 1.0, fine, false).drawn(rings, ALL, 50_000, placed).expect("drawn")
}

fn points(d: &Drawn) -> &[P2] {
    match d {
        Drawn::Line { pts, .. } => pts,
        Drawn::Fill { rings, .. } => &rings[0],
    }
}

/// The area the shapes of `d` fill, holes taken away.
fn area(d: &[Drawn]) -> f64 {
    d.iter().map(|x| if let Drawn::Fill { rings, .. } = x { rings.iter().map(|r| geom::area(r)).sum() } else { 0.0 }).sum()
}

#[test]
fn a_ring_holds_a_whole_number_of_copies_by_size_or_as_many_as_told() {
    // One upright joint to a copy, all of three rings 100 deep from the centre 1000 out.
    let joint = vec![line(P2(0.0, 0.0), P2(0.0, 100.0))];
    let sized = Rings { inner: 1000.0, rings: Some(3), ..of(200.0, 100.0) };
    let d = drawn(&pattern(sized.clone(), joint.clone()), &[square(O, 5000.0)], 0.5, O);
    let count = |from: f64| d.iter().filter(|x| (points(x)[0].length() - from).abs() < 1e-6).count();
    assert_eq!([count(1000.0), count(1100.0), count(1200.0)], [33, 36, 39], "2 pi r / 200, r the ring's middle");
    assert_eq!(d.len(), 33 + 36 + 39, "three rings and no more");
    for x in &d {
        let p = points(x);
        assert!(p.len() == 2 && p[0].cross(p[1]).abs() < 1e-6 && (p[1].length() - p[0].length() - 100.0).abs() < 1e-6, "a ray: {p:?}");
    }
    // So many in every ring: rays from the first ring to the last.
    let told = Rings { count: Some(12), ..sized };
    let d = drawn(&pattern(told, joint), &[square(O, 5000.0)], 0.5, O);
    assert_eq!(d.len(), 36);
    assert!(d.iter().any(|x| points(x)[0].dist(P2(0.0, 1000.0)) < 1e-6), "the first copy starts at the top");
    let north = d.iter().filter(|x| points(x)[0].0.abs() < 1e-6 && points(x)[0].1 > 0.0).count();
    assert_eq!(north, 3, "in line, ring after ring");
}

#[test]
fn no_joint_runs_on_through_the_rings_of_a_pattern_by_size() {
    for (unit, depth, inner) in [(200.0, 100.0, 500.0), (400.0, 200.0, 0.0), (300.0, 100.0, 0.0)] {
        let r = Rings { inner, rings: Some(30), ..of(unit, depth) };
        let d = drawn(&pattern(r, vec![line(O, P2(0.0, depth))]), &[square(O, 20_000.0)], 0.5, O);
        // Each joint's way from the centre, ring by ring, and how many rings in a row it has gone on from one near it: near, a
        // tenth of a copy.
        let mut rows: Vec<Vec<f64>> = vec![Vec::new(); 30];
        for x in &d {
            let p = points(x);
            rows[((p[0].length() - inner) / depth).round() as usize].push(p[1].0.atan2(p[1].1));
        }
        let mut last: Vec<(f64, usize)> = Vec::new();
        let mut most = 0;
        for row in &rows {
            let near = 0.1 * std::f64::consts::TAU / row.len() as f64;
            let on = |a: f64| last.iter().filter(|(b, _)| (a - b).cos() > near.cos()).map(|(_, n)| *n).max().unwrap_or(0);
            let now: Vec<(f64, usize)> = row.iter().map(|a| (*a, on(*a) + 1)).collect();
            most = most.max(now.iter().map(|(_, n)| *n).max().unwrap_or(0));
            last = now;
        }
        assert!(most <= 3, "a joint runs through {most} rings of {unit} x {depth}");
    }
}

#[test]
fn a_line_round_the_ring_keeps_to_its_circle_and_a_tile_stands_as_drawn_at_the_top() {
    let r = Rings { inner: 1000.0, count: Some(8), rings: Some(1), ..of(800.0, 100.0) };
    let p = pattern(r, vec![line(P2(0.0, 50.0), P2(800.0, 50.0)), line(P2(100.0, 0.0), P2(100.0, 100.0))]);
    for fine in [5.0, 0.5, 0.05] {
        let d = drawn(&p, &[square(O, 5000.0)], fine, O);
        assert_eq!(d.len(), 9, "one line all round, and eight across it");
        assert!(points(&d[0])[0].dist(*points(&d[0]).last().unwrap()) < 1e-6);
        let mut most = 0.0_f64;
        for x in d.iter().take(1) {
            for w in points(x).windows(2) {
                most = most.max(1050.0 - ((w[0] + w[1]) * 0.5).length());
            }
        }
        assert!(most <= fine * 1.01 && most > fine * 0.1, "{most} off at {fine}");
    }
    // What is right of the tile's start is clockwise of the top.
    let d = drawn(&p, &[square(O, 5000.0)], 0.5, O);
    let first = d.iter().skip(1).map(|x| points(x)[0]).find(|q| q.1 > 900.0 && q.0 > 0.0).unwrap();
    assert!((first.0.atan2(first.1).to_degrees() - 45.0 / 8.0).abs() < 1e-6);
}

#[test]
fn shapes_are_cut_at_the_areas_edge_and_what_is_past_the_centre_is_left_out() {
    // One block to a copy, all of it: rings fill the area with no gap, however they are cut.
    let all = vec![block(O, P2(200.0, 100.0))];
    let p = pattern(of(200.0, 100.0), all);
    for (ring, center) in [(square(O, 700.0), O), (square(O, 700.0), P2(300.0, -200.0)), (square(O, 700.0), P2(2000.0, 500.0))] {
        let d = drawn(&p, std::slice::from_ref(&ring), 0.02, center);
        let got = area(&d);
        assert!((got / 1_960_000.0 - 1.0).abs() < 1e-3, "{got} of 1960000 round {center:?}");
        for x in &d {
            if let Drawn::Fill { rings, .. } = x {
                assert!(rings.iter().flatten().all(|q| q.0.abs() < 700.001 && q.1.abs() < 700.001), "outside the area");
            }
        }
    }
    // A hole in the area stays open.
    let d = drawn(&p, &[square(O, 700.0), square(P2(100.0, 0.0), 300.0)], 0.02, O);
    assert!((area(&d) / 1_600_000.0 - 1.0).abs() < 1e-3, "{}", area(&d));
    // A mark that runs in past the centre stops there, and one all past it is none.
    let low = pattern(Rings { rings: Some(1), count: Some(4), ..of(200.0, 100.0) }, vec![line(P2(50.0, -80.0), P2(50.0, 80.0))]);
    let d = drawn(&low, &[square(O, 700.0)], 0.5, O);
    assert_eq!(d.len(), 4);
    assert!(d.iter().all(|x| points(x)[0].length() < 1e-6 && (points(x)[1].length() - 80.0).abs() < 1e-6), "{d:?}");
    let gone = pattern(Rings { rings: Some(1), count: Some(4), ..of(200.0, 100.0) }, vec![block(P2(0.0, -80.0), P2(50.0, -10.0))]);
    assert!(drawn(&gone, &[square(O, 700.0)], 0.5, O).is_empty());
}

#[test]
fn solid_shapes_of_a_few_copies_a_ring_are_cut_true_however_far_they_turn() {
    // How much of a square of half side `h` round `s` lies in the bands 0 to `part` of every 300 out from the origin.
    let bands = |s: P2, h: f64, part: f64| {
        let n = 1500;
        let step = 2.0 * h / f64::from(n);
        let at = |k: i32| -h + (f64::from(k) + 0.5) * step;
        let hits = (0..n).flat_map(|i| (0..n).map(move |j| (i, j)));
        hits.filter(|(i, j)| (s + P2(at(*i), at(*j))).length().rem_euclid(300.0) < part).count() as f64 * step * step
    };
    for (count, half) in [(1, 7_500.0), (1, 15_000.0), (2, 7_500.0), (3, 7_500.0)] {
        let r = Rings { count: Some(count), ..of(400.0, 300.0) };
        let p = pattern(r, vec![block(O, P2(400.0, 150.0))]);
        for center in [O, P2(half, half), P2(half + 5000.0, 300.0)] {
            let want = bands(O - center, half, 150.0);
            for fine in [1.25, 0.125] {
                let d = drawn(&p, &[square(O, half)], fine, center);
                let got = area(&d);
                assert!((got / want - 1.0).abs() < 4e-3, "{got} of {want}: {count} copies, {half}, round {center:?}, {fine}");
                for x in &d {
                    let Drawn::Fill { rings, .. } = x else { panic!("a line") };
                    for q in rings.iter().flatten() {
                        assert!(q.0.abs() < half + 0.001 && q.1.abs() < half + 0.001, "outside the area");
                        // In a band, an arc's points on it and a cut's between.
                        let r = q.dist(center).rem_euclid(300.0);
                        assert!(!(150.0 + 0.01..300.0 - 2.0 * fine - 0.01).contains(&r), "{r} between the bands");
                    }
                }
            }
        }
    }
    // One with a bay and a hole, cut by the area's edge, is the same shape as uncut.
    let bay = |d: f64| P2(d, 0.0);
    let points = vec![O, bay(100.0), P2(100.0, 200.0), P2(300.0, 200.0), bay(300.0), bay(400.0), P2(400.0, 300.0), P2(0.0, 300.0)];
    let hole = vec![P2(150.0, 230.0), P2(250.0, 230.0), P2(250.0, 270.0), P2(150.0, 270.0)];
    let curve = |points| Curve::Poly { points, arcs: Vec::new(), closed: true };
    let mark = Mark::Fill { outline: vec![curve(points), curve(hole)], color: None };
    let p = pattern(Rings { inner: 1000.0, count: Some(1), rings: Some(1), ..of(400.0, 300.0) }, vec![mark]);
    let whole = area(&drawn(&p, &[square(O, 2000.0)], 0.05, O));
    let halves = [-2000.0, 0.0].map(|x: f64| vec![P2(x, -2000.0), P2(x + 2000.0, -2000.0), P2(x + 2000.0, 2000.0), P2(x, 2000.0)]);
    let cut: f64 = halves.iter().map(|r| area(&drawn(&p, std::slice::from_ref(r), 0.05, O))).sum();
    assert!(whole > 1e6 && (cut / whole - 1.0).abs() < 1e-3, "{cut} of {whole}");
}

#[test]
fn the_centre_a_view_shows_is_of_the_rings_it_draws() {
    let mut s = paved();
    let level = s.model.levels()[0].0;
    let ring = json!([[0, 0], [4000, 0], [4000, 4000], [0, 4000]]);
    let floor = run(&mut s, "floor", json!({"boundary": ring, "type": "Terrace"}))["id"].as_u64().unwrap();
    let plain = run(&mut s, "floor", json!({"boundary": [[5000, 0], [7000, 0], [7000, 2000], [5000, 2000]], "type": "Generic - 200mm"}));
    let plain = plain["id"].as_u64().unwrap();
    let id = |s: &Session, k: u64| k.id_in(&s.model.elements).unwrap();
    let shown = |s: &Session, k: u64| center_shown(&s.model, &plan(s), id(s, k)).map(|c| c.at);
    run(&mut s, "detail", json!({"view": level, "detail": "fine"}));
    assert_eq!((shown(&s, floor), shown(&s, plain)), (Some(P2(2000.0, 2000.0)), None));
    // Under Fine a floor's surface isn't drawn.
    run(&mut s, "detail", json!({"view": level, "detail": "medium"}));
    assert_eq!(shown(&s, floor), None);
    assert!(center_of(&s.model, floor).is_some());
    // The view's own pattern in rings is, at any detail; another in place of the rings leaves none.
    let over = |s: &mut Session, k: u64, name: &str| {
        let front = json!({"pattern": name, "color": [0, 0, 0]});
        run(s, "graphics", json!({"view": level, "elements": {k.to_string(): {"projection": {"foreground": front}}}}))
    };
    over(&mut s, plain, "Round Paving");
    assert_eq!(shown(&s, plain), Some(P2(6000.0, 1000.0)));
    run(&mut s, "detail", json!({"view": level, "detail": "fine"}));
    run(&mut s, "fill_pattern", json!({"name": "Rows", "target": "model", "lines": [{"angle": 0, "spacing": 100}]}));
    over(&mut s, floor, "Rows");
    assert_eq!(shown(&s, floor), None);
}

#[test]
fn a_centre_kilometres_away_costs_what_the_view_shows_and_stays_true() {
    let far = P2(10_000_000.0, 0.0);
    let p = pattern(of(200.0, 100.0), vec![line(O, P2(200.0, 0.0)), line(O, P2(0.0, 100.0))]);
    let before = super::super::DONE.with(|d| d.get());
    let d = drawn(&p, &[square(O, 1000.0)], 0.1, far);
    assert!(super::super::DONE.with(|d| d.get()) - before < 5_000);
    assert!((200..400).contains(&d.len()), "{}", d.len());
    for x in &d {
        for q in points(x) {
            let r = q.dist(far) / 100.0;
            assert!(q.0.abs() < 1000.1 && q.1.abs() < 1000.1);
            assert!(points(x).len() == 2 || (r - r.round()).abs() < 0.01);
        }
    }
}

#[test]
fn rings_are_checked_and_too_many_are_given_up_before_they_are_drawn() {
    let joint = || vec![line(O, P2(0.0, 100.0))];
    let good = of(200.0, 100.0);
    assert_eq!(pattern(good.clone(), joint()).check("x"), Ok(()));
    for (bad, why) in [
        (Rings { unit: 0.0, ..good.clone() }, "across"),
        (Rings { depth: f64::NAN, ..good.clone() }, "up"),
        (Rings { inner: -1.0, ..good.clone() }, "inner"),
        (Rings { count: Some(0), ..good.clone() }, "count"),
        (Rings { count: Some(3601), ..good.clone() }, "count"),
        (Rings { shift: Some(1.0), ..good.clone() }, "shift"),
        (Rings { shift: Some(f64::NAN), ..good.clone() }, "shift"),
        (Rings { rings: Some(0), ..good.clone() }, "rings"),
    ] {
        let e = pattern(bad, joint()).check("x").unwrap_err();
        assert!(e.contains(why), "{e}");
    }
    // A ring either side of its own, and a tile, but no further.
    assert_eq!(pattern(good.clone(), vec![line(P2(-150.0, -90.0), P2(350.0, 190.0))]).check("x"), Ok(()));
    let e = pattern(good.clone(), vec![line(O, P2(0.0, 250.0))]).check("x").unwrap_err();
    assert!(e.contains("reaches more than 1 tiles"), "{e}");
    let dense = pattern(Rings { count: Some(3600), ..of(1.0, 0.05) }, joint_small());
    let t = std::time::Instant::now();
    assert_eq!(Ready::new(&dense, 1.0, 0.1, false).drawn(&[square(O, 1e5)], ALL, 50_000, (O, 0.0)), None);
    assert!(t.elapsed().as_secs() < 5);
}

fn joint_small() -> Vec<Mark> {
    vec![line(O, P2(0.0, 0.05))]
}

#[test]
fn the_middle_is_what_the_outlines_arcs_go_round_else_the_boxs() {
    let arc = |c: P2, r: f64, from: f64, to: f64| -> Vec<P2> {
        (0..=24).map(|k| (from + (to - from) * f64::from(k) / 24.0).to_radians()).map(|a| c + P2(a.cos(), a.sin()) * r).collect()
    };
    let c = P2(1234.0, -567.0);
    let near = |rings: &[Vec<P2>], q: P2| assert!(middle(rings).unwrap().dist(q) < 0.5, "{:?}, not {q:?}", middle(rings));
    near(&[square(c, 500.0)], c);
    near(&[vec![O, P2(400.0, 0.0), P2(400.0, 100.0), O]], P2(200.0, 50.0));
    near(&[arc(c, 2000.0, 0.0, 180.0)], c);
    let mut quarter = arc(c, 2000.0, 0.0, 90.0);
    quarter.push(c);
    near(&[quarter], c);
    let mut arch = arc(c, 2000.0, 20.0, 160.0);
    arch.extend(arc(c, 1500.0, 160.0, 20.0));
    near(&[arch], c);
    let round: Vec<P2> = arc(c, 800.0, 0.0, 360.0).into_iter().take(24).collect();
    // A round patio is, but a round column's hole is not, though it is the only arc there is.
    near(std::slice::from_ref(&round), c);
    near(&[square(P2(1000.0, -500.0), 3000.0), round.clone()], P2(1000.0, -500.0));
    near(&[round.iter().map(|q| c + (*q - c) * 0.1).collect(), round.clone()], c);
    // Nor is one rounded corner.
    let mut corner = vec![O, P2(6000.0, 0.0)];
    corner.extend(arc(P2(5000.0, 3000.0), 1000.0, 0.0, 90.0));
    corner.push(P2(0.0, 4000.0));
    near(&[corner], P2(3000.0, 2000.0));
    // Two arcs round two points, and a side that barely bows, say nothing.
    let other: Vec<P2> = round.iter().map(|q| *q + P2(1800.0, 0.0)).collect();
    let (lo, hi) = extent(round.iter().chain(&other));
    near(&[round, other], (lo + hi) * 0.5);
    let mut bowed = arc(P2(0.0, -20_000.0), 20_000.0, 85.0, 95.0);
    bowed.extend([P2(-1743.0, -1000.0), P2(1743.0, -1000.0)]);
    near(&[bowed], P2(0.0, -500.0));
    assert_eq!(middle(&[]), None);
}

fn run(s: &mut Session, id: &str, p: Value) -> Value {
    s.execute(id, &p).unwrap_or_else(|e| panic!("{id} {p}: {e}"))
}

const PAVING: &str = r#"{"repeat": {"kind": "rings", "unit": 200, "depth": 100}, "marks": [
    {"kind": "line", "curve": {"start": [0, 0], "end": [200, 0]}}, {"kind": "line", "curve": {"start": [0, 0], "end": [0, 100]}}]}"#;

/// A project with paving in rings, as filled region type `Paving` and as the surface of floor type `Terrace`.
fn paved() -> Session {
    let mut s = Session::new();
    let tile: Value = serde_json::from_str(PAVING).unwrap();
    run(&mut s, "fill_pattern", json!({"name": "Round Paving", "target": "model", "tile": tile}));
    run(&mut s, "filled_region_type", json!({"name": "Paving", "foreground": "Round Paving", "foreground_color": [0, 0, 0]}));
    run(&mut s, "material", json!({"name": "Setts", "color": [200, 200, 200], "surface": "Round Paving"}));
    run(
        &mut s,
        "type",
        json!({"category": "floor", "name": "Terrace", "layers": [{"function": "finish", "material": "Setts", "thickness": 80}]}),
    );
    s
}

fn plan(s: &Session) -> crate::render::Drawing {
    let level = s.model.levels()[0].0;
    crate::render::draw(&s.model, level, View { angle: 0.0, scale: 0.2, cx: 2000.0, cy: 2000.0, width: 1600, height: 1600 })
}

/// What the pattern lines of element `id` go round, by the longest of them that bend; none, it draws none.
fn round_what(s: &Session, id: u64) -> Option<P2> {
    let d = plan(s);
    let bent = d.prims.iter().zip(&d.parts).zip(&d.owners).filter(|((_, part), o)| **part == Part::Pattern && **o == Some(id));
    let lines = bent.filter_map(|((p, _), _)| if let Prim::Line { pts, .. } = p { Some(pts) } else { None });
    let long = lines.filter(|p| p.len() > 2).max_by_key(|p| p.len())?;
    // Two of its chords' middles square to them meet at the centre, near enough.
    let q = |i: usize| d.view.mm(long[i]);
    Some(circle(q(0), q(long.len() / 3), q(long.len() * 2 / 3))?.0)
}

#[test]
fn a_region_and_a_floor_are_paved_round_their_middle_until_a_centre_is_set() {
    let mut s = paved();
    let four = json!([{"start": [0, 0], "end": [4000, 0]}, {"start": [4000, 0], "end": [4000, 4000]}, {"start": [4000, 4000], "end": [0, 4000]}, {"start": [0, 4000], "end": [0, 0]}]);
    let region = run(&mut s, "filled_region", json!({"sketch": four, "type": "Paving"}))["id"].as_u64().unwrap();
    let floor = run(&mut s, "floor", json!({"boundary": [[5000, 0], [7000, 0], [7000, 2000], [5000, 2000]], "type": "Terrace"}))["id"]
        .as_u64()
        .unwrap();
    let at = |s: &Session, id: u64| center_of(&s.model, id).unwrap();
    assert_eq!(at(&s, region), Center { at: P2(2000.0, 2000.0), set: false });
    assert_eq!(at(&s, floor), Center { at: P2(6000.0, 1000.0), set: false });
    assert!(round_what(&s, region).unwrap().dist(P2(2000.0, 2000.0)) < 100.0);
    // Moved, it goes along, unset; its grid's origin moving with it changes nothing.
    run(&mut s, "move", json!({"ids": [region], "by": [500, 0]}));
    assert_eq!(at(&s, region), Center { at: P2(2500.0, 2000.0), set: false });
    // Set, at the project's zero too, it stays when the outline changes, and moves and turns with the element.
    run(&mut s, "modify", json!({"ids": [region, floor], "pattern_center": [0, 0]}));
    assert_eq!(at(&s, region), Center { at: O, set: true });
    run(&mut s, "modify", json!({"id": floor, "boundary": [[5000, 0], [9000, 0], [9000, 2000], [5000, 2000]]}));
    assert_eq!(at(&s, floor), Center { at: O, set: true });
    run(&mut s, "move", json!({"ids": [region, floor], "by": [100, 200]}));
    assert_eq!((at(&s, region).at, at(&s, floor).at), (P2(100.0, 200.0), P2(100.0, 200.0)));
    run(&mut s, "mirror", json!({"ids": [region], "axis": [[0, 0], [0, 1000]], "copy": false}));
    assert_eq!(at(&s, region).at, P2(-100.0, 200.0));
    // It has no line to align by.
    let across = (P2(0.0, 0.0), P2(100.0, 0.0));
    assert!(s.model.align_pattern(region, across, across).unwrap_err().contains("pattern_center"));
    // Taken back, it is worked out again.
    run(&mut s, "modify", json!({"id": floor, "pattern_center": null}));
    assert_eq!(at(&s, floor), Center { at: P2(7100.0, 1200.0), set: false });
    assert!(s.execute("modify", &json!({"id": floor, "pattern_center": [1e300, 0]})).is_err());
    // Kept in the file, and none of a floor of no rings.
    let again = crate::model::Model::read(&s.model.to_json().unwrap()).unwrap();
    let model = again.0;
    assert_eq!(center_of(&model, region), center_of(&s.model, region));
    run(&mut s, "modify", json!({"id": floor, "type": "Generic - 200mm"}));
    assert_eq!(center_of(&s.model, floor), None);
}

#[test]
fn a_pat_file_leaves_rings_out_and_says_so() {
    let mut s = paved();
    let out = run(&mut s, "export_fill_patterns", json!({"names": ["Round Paving"]}));
    assert!(out["left_out"][0]["why"].as_str().unwrap().contains("rings"), "{out}");
}

#[test]
fn a_drawn_tile_is_laid_in_rings_its_width_round_them() {
    let mut s = Session::new();
    let mut detail = |a: [f64; 2], b: [f64; 2]| run(&mut s, "detail_line", json!({"start": a, "end": b}))["id"].as_u64().unwrap();
    // The block's four sides: the upright ones are one joint, a whole tile apart; its foot and its head are both kept.
    let ids = [
        detail([0.0, 0.0], [200.0, 0.0]),
        detail([200.0, 0.0], [200.0, 100.0]),
        detail([200.0, 100.0], [0.0, 100.0]),
        detail([0.0, 100.0], [0.0, 0.0]),
    ];
    let made = run(
        &mut s,
        "make_fill_pattern",
        json!({"ids": ids, "from": [0, 0], "to": [200, 100], "name": "Ring", "kind": "tile", "rings": {"inner": 300, "count": 12}}),
    );
    let tile = &made["pattern"]["tile"];
    assert_eq!(tile["repeat"], json!({"kind": "rings", "unit": 200.0, "depth": 100.0, "inner": 300.0, "count": 12}));
    assert_eq!((tile["marks"].as_array().unwrap().len(), &made["trimmed"]), (3, &Value::Null), "{made}");
    let e = s.execute("make_fill_pattern", &json!({"ids": ids, "from": [0, 0], "to": [200, 100], "name": "R", "rings": {}})).unwrap_err();
    assert!(e.contains("kind: tile"), "{e}");
    let e = s.execute(
        "make_fill_pattern",
        &json!({"ids": ids, "from": [0, 0], "to": [200, 100], "name": "R", "kind": "tile", "rings": {"count": 0}}),
    );
    assert!(e.unwrap_err().contains("count"));
    // A shape that reaches in past the centre stops there, and the answer says so.
    let sides = json!([{"start": [20, -50], "end": [80, -50]}, {"start": [80, -50], "end": [80, 50]}, {"start": [80, 50], "end": [20, 50]}, {"start": [20, 50], "end": [20, -50]}]);
    let shape = run(&mut s, "filled_region", json!({"sketch": sides, "type": "Solid Black", "line_style": null}))["id"].as_u64().unwrap();
    let ask = json!({"ids": [shape], "from": [0, 0], "to": [200, 100], "name": "In", "kind": "tile", "rings": {}});
    assert_eq!(run(&mut s, "make_fill_pattern", ask)["trimmed"], 1);
}

#[test]
fn a_big_round_terrace_in_setts_prints_small() {
    // 20 m across, in setts 200 x 100, at 1 : 50 on A2: about 15,000 joints.
    let mut s = paved();
    let round: Vec<[f64; 2]> =
        (0..96).map(|k| (f64::from(k) * 3.75).to_radians()).map(|a| [10_000.0 * a.cos(), 10_000.0 * a.sin()]).collect();
    run(&mut s, "floor", json!({"boundary": round, "type": "Terrace"}));
    let sheet = run(&mut s, "sheet", json!({"name": "Terrace", "size": "A2"}))["id"].as_u64().unwrap();
    run(&mut s, "place", json!({"sheet": sheet, "view": "Level 1", "scale": 50}));
    let dir = std::env::temp_dir().join(format!("bimcraft-rings-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("terrace.pdf");
    run(&mut s, "export", json!({"format": "pdf", "view": "A101", "path": path}));
    let size = std::fs::metadata(&path).unwrap().len();
    let _ = std::fs::remove_dir_all(&dir);
    // About 40 bytes to a joint, and each ring one line: a line a stone more, and it is over.
    assert!((50_000..700_000).contains(&size), "{size} bytes");
}
