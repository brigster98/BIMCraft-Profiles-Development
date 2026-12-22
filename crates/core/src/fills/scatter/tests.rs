use serde_json::{Value, json};

use super::*;
use crate::engine::Session;
use crate::fills::{FillPattern, Placed, Ready, Repeat, Target, Tile};
use crate::render::{Part, Prim, View};

const ALL: (P2, P2) = (P2(-1e9, -1e9), P2(1e9, 1e9));
const O: P2 = P2(0.0, 0.0);
const KNOWN: [u64; 16] = [
    0x2130748aaac80268,
    0xd9eef7f073d37c42,
    0xd1c0270687984b37,
    0xfaa6282a95da9f89,
    0x5ba4d4060a4ffdd3,
    0x35282f16fbd3f65c,
    0xd28c42a966c5914b,
    0x7f5d1226a94f47ce,
    0xbf0b34c6dfcea380,
    0x5c749fb26bbd641d,
    0xb5ad19f115a7333b,
    0xda5af2062bab76ec,
    0xe28195ddd9ee4956,
    0x91df2b1652002e2d,
    0xc965d6348c188782,
    0x531f68240f0e8950,
];

fn block(a: P2, b: P2) -> Mark {
    let points = vec![a, P2(b.0, a.1), b, P2(a.0, b.1)];
    Mark::Fill { outline: vec![Curve::Poly { points, arcs: Vec::new(), closed: true }], color: None }
}

fn line(a: P2, b: P2) -> Mark {
    Mark::Line { curve: Curve::line(a, b), pen: None, color: None }
}

fn pattern(of: Scatter, marks: Vec<Mark>) -> FillPattern {
    let p = FillPattern { target: Target::Model, tile: Some(Tile { repeat: Repeat::Scatter(of), marks }), ..Default::default() };
    assert_eq!(p.check("x"), Ok(()));
    p
}

fn stones(spacing: f64) -> FillPattern {
    pattern(Scatter::new(spacing, Vec::new()), vec![block(O, P2(20.0, 10.0))])
}

fn square(c: P2, half: f64) -> Vec<P2> {
    vec![P2(c.0 - half, c.1 - half), P2(c.0 + half, c.1 - half), P2(c.0 + half, c.1 + half), P2(c.0 - half, c.1 + half)]
}

fn drawn(p: &FillPattern, rings: &[Vec<P2>], window: (P2, P2), placed: impl Into<Placed>) -> Vec<Drawn> {
    Ready::new(p, 1.0, 0.1, false).drawn(rings, window, 50_000, placed).expect("drawn")
}

fn points(d: &Drawn) -> Vec<P2> {
    match d {
        Drawn::Line { pts, .. } => pts.clone(),
        Drawn::Fill { rings, .. } => rings.concat(),
    }
}

fn area(d: &[Drawn]) -> f64 {
    d.iter().map(|x| if let Drawn::Fill { rings, .. } = x { rings.iter().map(|r| geom::area(r)).sum() } else { 0.0 }).sum()
}

fn middle(d: &Drawn) -> P2 {
    let (lo, hi) = extent(&points(d));
    (lo + hi) * 0.5
}

/// Whether each of `a` is among `b`, to a thousandth of a millimetre.
fn among(a: &[Drawn], b: &[Drawn]) -> bool {
    let same = |x: &Drawn, y: &Drawn| {
        let (x, y) = (points(x), points(y));
        x.len() == y.len() && x.iter().zip(&y).all(|(p, q)| p.dist(*q) < 1e-3)
    };
    a.iter().all(|x| b.iter().any(|y| same(x, y)))
}

#[test]
fn a_square_is_drawn_by_the_same_numbers_for_good() {
    // Worked out apart from this code, in Python, from splitmix64's published text.
    let of = |i: i64, j: i64, seed: u32| numbers(i, j, seed)[0];
    let got: Vec<u64> = [(0, 0), (1, 0), (0, 1), (1, 1), (-1, 0), (0, -1), (-1, -1), (2, 1), (1, 2), (7, -3), (100, 100), (-4096, 77)]
        .iter()
        .map(|(i, j)| of(*i, *j, 0))
        .chain([(0, 0), (1, 0), (0, 1), (-1, -1)].iter().map(|(i, j)| of(*i, *j, 1)))
        .collect();
    assert_eq!(got, KNOWN);
    let s = Scatter::new(100.0, Vec::new());
    let (at, turned, size, which) = s.at(3.0, -2.0, 5);
    assert!(at.0 >= 310.0 && at.0 <= 390.0 && at.1 >= -190.0 && at.1 <= -110.0, "{at:?}");
    assert!(turned.abs() <= std::f64::consts::PI && (0.7..=1.3).contains(&size) && which < 5);
    // At the last number there is, still one of them.
    assert_eq!(((u128::from(u64::MAX) * 5) >> 64) as usize, 4);
}

#[test]
fn neighbours_have_nothing_to_do_with_each_other() {
    let s = Scatter { loose: 1.0, ..Scatter::new(1.0, Vec::new()) };
    let at = |i: i32, j: i32| {
        let (at, turned, size, _) = s.at(f64::from(i), f64::from(j), 1);
        [at.0 - f64::from(i) - 0.5, at.1 - f64::from(j) - 0.5, turned, size - 1.0]
    };
    for (di, dj) in [(1, 0), (0, 1), (1, 1), (1, -1)] {
        for what in 0..4 {
            let pairs: Vec<(f64, f64)> =
                (0..10_000).map(|n| (n % 100, n / 100)).map(|(i, j)| (at(i, j)[what], at(i + di, j + dj)[what])).collect();
            let sum = |f: &dyn Fn(&(f64, f64)) -> f64| pairs.iter().map(f).sum::<f64>();
            let r = sum(&|p| p.0 * p.1) / (sum(&|p| p.0 * p.0) * sum(&|p| p.1 * p.1)).sqrt();
            assert!(r.abs() < 0.05, "{r} for {what} along {di}, {dj}");
        }
    }
    // They cover an area evenly.
    let p = stones(100.0);
    let d = drawn(&p, &[square(O, 5000.0)], ALL, (O, 0.0));
    let quarter = |x: f64, y: f64| d.iter().map(middle).filter(|q| q.0 * x > 0.0 && q.1 * y > 0.0).count() as f64;
    for (x, y) in [(1.0, 1.0), (-1.0, 1.0), (-1.0, -1.0), (1.0, -1.0)] {
        assert!((quarter(x, y) / 2500.0 - 1.0).abs() < 0.1, "{}", quarter(x, y));
    }
}

#[test]
fn every_view_of_an_area_draws_the_same_stones() {
    let p = stones(100.0);
    let area = [square(P2(10_000_000.0, 0.0), 3000.0)];
    let all = drawn(&p, &area, ALL, (O, 0.0));
    let window = |x: f64| (P2(x, -500.0), P2(x + 1000.0, 500.0));
    for x in [9_998_000.0, 9_998_500.0, 10_001_000.0] {
        let d = drawn(&p, &area, window(x), (O, 0.0));
        assert!(d.len() > 90 && d.len() < 200, "{}", d.len());
        assert!(among(&d, &all));
    }
}

#[test]
fn an_element_takes_its_stones_along_and_two_side_by_side_share_a_field() {
    let p = stones(100.0);
    let ring = square(O, 1000.0);
    let d = drawn(&p, std::slice::from_ref(&ring), ALL, (P2(30.0, 40.0), 10.0));
    // Moved by (5000, 300) and turned 25° more about where it started, its pattern with it.
    let (sin, cos) = 25.0_f64.to_radians().sin_cos();
    let to = |q: P2| {
        let v = q - P2(30.0, 40.0);
        P2(30.0 + v.0 * cos - v.1 * sin + 5000.0, 40.0 + v.0 * sin + v.1 * cos + 300.0)
    };
    let there = drawn(&p, &[ring.iter().map(|q| to(*q)).collect()], ALL, (P2(5030.0, 340.0), 35.0));
    let moved: Vec<Drawn> = d.iter().map(|x| x.clone().map(to)).collect();
    let whole = |d: &[Drawn]| d.iter().filter(|x| points(x).len() == 4).cloned().collect::<Vec<_>>();
    assert!(whole(&moved).len() > 300 && (there.len(), d.len()) == (d.len(), there.len()));
    assert!((area(&there) - area(&d)).abs() < 1e-3);
    assert!(whole(&moved).iter().filter(|x| among(std::slice::from_ref(*x), &there)).count() + 5 > whole(&moved).len());
    // Two halves of an area draw what the whole does, a stone their edge runs through a part in each.
    let half = |a: f64, b: f64| drawn(&p, &[vec![P2(a, -1000.0), P2(b, -1000.0), P2(b, 1000.0), P2(a, 1000.0)]], ALL, (O, 0.0));
    let one = area(&half(-1000.0, 1000.0));
    assert!((area(&half(-1000.0, 0.0)) + area(&half(0.0, 1000.0)) - one).abs() < 1e-3 && one > 0.0);
}

#[test]
fn stones_are_cut_at_the_outline_and_shrubs_left_whole() {
    let p = stones(50.0);
    let (outer, hole) = (square(O, 2000.0), square(P2(300.0, 0.0), 500.0));
    let d = drawn(&p, &[outer.clone(), hole.clone()], ALL, (O, 0.0));
    // 15 m2 less a bit, a stone of 200 mm2 to each 2500, sized evenly from 0.7 to 1.3: 1.03 of its area on average.
    let want = 15e6 / 2500.0 * 200.0 * 1.03;
    assert!((area(&d) / want - 1.0).abs() < 0.02, "{} of {want}", area(&d));
    assert!(d.iter().flat_map(points).all(|q| q.0.abs() < 2000.001 && q.1.abs() < 2000.001));
    // Whole: each has its four corners, its middle inside.
    let edge = Scatter { edge: Edge::Whole, ..Scatter::new(50.0, Vec::new()) };
    let d = drawn(&pattern(edge, vec![block(O, P2(20.0, 10.0))]), &[outer.clone(), hole.clone()], ALL, (O, 0.0));
    assert!(d.len() > 5500 && d.iter().all(|x| points(x).len() == 4));
    assert!(d.iter().map(middle).all(|q| super::super::tile::inside(&[outer.clone(), hole.clone()], q)));
    assert!(d.iter().flat_map(points).any(|q| q.0 > 2001.0), "over the edge");
}

#[test]
fn each_square_takes_one_drawing_whole_before_the_next() {
    // A stone in outline, its fill with its line over it, and a tuft of two strokes.
    let marks = vec![
        block(O, P2(20.0, 10.0)),
        line(O, P2(20.0, 0.0)),
        line(P2(100.0, 0.0), P2(105.0, 30.0)),
        line(P2(110.0, 0.0), P2(105.0, 30.0)),
    ];
    let upright = Scatter { turn: 0.0, size: 0.0, ..Scatter::new(80.0, vec![2, 2]) };
    let d = drawn(&pattern(upright, marks.clone()), &[square(O, 2000.0)], (P2(-1500.0, -1500.0), P2(1500.0, 1500.0)), (O, 0.0));
    let fills = d.iter().filter(|x| matches!(x, Drawn::Fill { .. })).count();
    let lines = d.len() - fills;
    assert!(fills > 500 && lines > fills, "{fills} {lines}");
    for w in d.windows(2) {
        if let (Drawn::Fill { .. }, next) = (&w[0], &w[1]) {
            let (Drawn::Line { pts, .. }, stone) = (next, points(&w[0])) else { panic!("its own line next") };
            assert!(pts.iter().all(|q| stone.iter().any(|p| p.dist(*q) < 1e-6)));
        }
    }
    // Marks that touch, or lie in each other, are one drawing, however they come.
    let mixed = vec![
        marks[2].clone(),
        marks[0].clone(),
        marks[3].clone(),
        marks[1].clone(),
        block(P2(300.0, 0.0), P2(400.0, 100.0)),
        line(P2(340.0, 50.0), P2(360.0, 50.0)),
    ];
    let (sorted, each) = drawings_of(mixed, 1e-6);
    assert_eq!(each, [2, 2, 2]);
    assert_eq!(sorted[..4], [marks[2].clone(), marks[3].clone(), marks[0].clone(), marks[1].clone()]);
    let apart = drawings_of(vec![line(O, P2(10.0, 10.0)), line(P2(0.0, 1.0), P2(10.0, 11.0)), line(P2(5.0, 0.0), P2(5.0, 4.9))], 1e-3);
    assert_eq!(apart.1, [1, 1, 1]);
    let crossed = drawings_of(vec![line(O, P2(10.0, 10.0)), line(P2(0.0, 10.0), P2(10.0, 0.0))], 1e-3);
    assert_eq!(crossed.1, [2]);
}

#[test]
fn a_scatter_is_checked_and_one_too_dense_is_given_up_before_it_is_drawn() {
    let good = Scatter::new(100.0, vec![1]);
    let check = |of: Scatter, marks: Vec<Mark>| {
        FillPattern { tile: Some(Tile { repeat: Repeat::Scatter(of), marks }), ..Default::default() }.check("x")
    };
    let stone = || vec![block(O, P2(20.0, 10.0))];
    assert_eq!(check(good.clone(), stone()), Ok(()));
    for (bad, why) in [
        (Scatter { spacing: 0.0, ..good.clone() }, "spacing"),
        (Scatter { spacing: f64::NAN, ..good.clone() }, "spacing"),
        (Scatter { loose: 1.1, ..good.clone() }, "loose"),
        (Scatter { turn: -1.0, ..good.clone() }, "turn"),
        (Scatter { size: f64::NAN, ..good.clone() }, "size"),
        (Scatter { size: 1.0, ..good.clone() }, "size"),
        (Scatter { each: vec![2], ..good.clone() }, "each"),
        (Scatter { each: vec![1, 0], ..good.clone() }, "each"),
        (Scatter { each: vec![u32::MAX, 2], ..good.clone() }, "each"),
        (Scatter { spacing: 4.0, ..good.clone() }, "across"),
    ] {
        let e = check(bad, stone()).unwrap_err();
        assert!(e.contains(why), "{e}");
    }
    // Drawings far apart in the tile are fine: each is laid from its own middle.
    assert_eq!(
        check(Scatter { each: vec![1, 1], ..good.clone() }, vec![block(O, P2(20.0, 10.0)), block(P2(900.0, 0.0), P2(920.0, 10.0))]),
        Ok(())
    );
    let dense = stones(6.0);
    let t = std::time::Instant::now();
    assert_eq!(Ready::new(&dense, 1.0, 0.1, false).drawn(&[square(O, 1e6)], ALL, 50_000, (O, 0.0)), None);
    assert!(t.elapsed().as_millis() < 100);
    // As outlines, as a hidden face or a section box's cap shows it, each drawing is still its own.
    let frame = Mark::Fill {
        outline: [30.0, 10.0].map(|h| Curve::Poly { points: square(O, h), arcs: Vec::new(), closed: true }).to_vec(),
        color: None,
    };
    let tile = Tile { repeat: Repeat::Scatter(Scatter::new(100.0, vec![1, 1])), marks: vec![frame, line(O, P2(5.0, 5.0))] };
    let lines = tile.outlined();
    let Repeat::Scatter(s) = &lines.repeat else { panic!("scattered") };
    assert_eq!((lines.marks.len(), s.each.clone()), (3, vec![2, 1]));
    assert_eq!(lines.check("x"), Ok(()));
}

fn run(s: &mut Session, id: &str, p: Value) -> Value {
    s.execute(id, &p).unwrap_or_else(|e| panic!("{id} {p}: {e}"))
}

#[test]
fn stones_drawn_are_scattered_as_thick_as_they_were_drawn() {
    let mut s = Session::new();
    // Two stones and a tuft of two strokes that touch, and a stone out of the rectangle.
    let circle = |s: &mut Session, x: f64, y: f64| run(s, "detail_line", json!({"centre": [x, y], "radius": 30}))["id"].clone();
    let mut ids = vec![circle(&mut s, 100.0, 100.0), circle(&mut s, 300.0, 200.0), circle(&mut s, 900.0, 200.0)];
    for (a, b) in [([200, 300], [220, 350]), ([220, 350], [240, 300])] {
        ids.push(run(&mut s, "detail_line", json!({"start": a, "end": b}))["id"].clone());
    }
    let made = json!({"ids": ids, "from": [0, 0], "to": [400, 400], "name": "Stones", "kind": "tile", "scatter": {}});
    let r = run(&mut s, "make_fill_pattern", made.clone());
    assert_eq!(r["drawings"], 3);
    let repeat = &r["pattern"]["tile"]["repeat"];
    assert_eq!(repeat["kind"], "scatter");
    assert!((repeat["spacing"].as_f64().unwrap() - (160_000.0_f64 / 3.0).sqrt()).abs() < 1e-6, "{repeat}");
    assert_eq!(repeat["each"].as_array().unwrap().iter().map(|n| n.as_u64().unwrap()).sum::<u64>(), 4);
    let with = |k: &str, v: Value| {
        let mut p = made.clone();
        p[k] = v;
        p["name"] = json!(format!("Other {}", p[k]));
        p
    };
    let r = run(&mut s, "make_fill_pattern", with("scatter", json!({"spacing": 90, "turn": 10, "edge": "whole", "seed": 7})));
    let repeat = &r["pattern"]["tile"]["repeat"];
    assert_eq!((&repeat["spacing"], &repeat["edge"], &repeat["seed"]), (&json!(90.0), &json!("whole"), &json!(7)));
    assert!(s.execute("make_fill_pattern", &with("kind", json!("lines"))).unwrap_err().contains("takes a `scatter`"));
    assert!(s.execute("make_fill_pattern", &with("rings", json!({}))).unwrap_err().contains("not both"));
    assert!(s.execute("make_fill_pattern", &with("scatter", json!({"packed": true}))).unwrap_err().contains("packed"));
    // Not in a PAT file, and kept in the project's own.
    let e = crate::fills::make::families_of(s.model.fill_patterns["Stones"].tile.as_ref().unwrap()).unwrap_err();
    assert!(e.contains("scattered"), "{e}");
    let again = crate::model::Model::read(&s.model.to_json().unwrap()).unwrap().0;
    assert_eq!(again.fill_patterns["Stones"], s.model.fill_patterns["Stones"]);
}

#[test]
fn the_starters_scatter_in_a_region_near_and_far_and_say_when_there_are_too_many() {
    let mut s = Session::new();
    let level = s.model.levels()[0].0;
    for (name, x) in [("Gravel", 0.0), ("Planting", 50_000_000.0)] {
        run(&mut s, "filled_region_type", json!({"name": name, "foreground": name}));
        let at = |a: f64, b: f64| json!([x + a, b]);
        let sketch = json!([{"start": at(0.0, 0.0), "end": at(3000.0, 0.0)}, {"start": at(3000.0, 0.0), "end": at(3000.0, 3000.0)}, {"start": at(3000.0, 3000.0), "end": at(0.0, 3000.0)}, {"start": at(0.0, 3000.0), "end": at(0.0, 0.0)}]);
        run(&mut s, "filled_region", json!({"sketch": sketch, "type": name}));
        let view = |scale: f64| View { angle: 0.0, scale, cx: x + 1500.0, cy: 1500.0, width: 900, height: 900 };
        let count = |s: &Session, scale: f64| {
            let d = crate::render::draw(&s.model, level, view(scale));
            d.parts.iter().zip(&d.prims).filter(|(p, x)| **p == Part::Pattern && matches!(x, Prim::Line { .. } | Prim::Fill { .. })).count()
        };
        assert!(count(&s, 0.25) > 50, "{name}: {}", count(&s, 0.25));
    }
    let tile = json!({"repeat": {"kind": "scatter", "spacing": 5}, "marks": [{"kind": "line", "curve": {"start": [0, 0], "end": [3, 0]}}]});
    run(&mut s, "fill_pattern", json!({"name": "Grit", "target": "model", "tile": tile}));
    run(&mut s, "filled_region_type", json!({"name": "Gravel", "foreground": "Grit"}));
    let d = crate::render::draw(&s.model, level, View { angle: 0.0, scale: 0.5, cx: 1500.0, cy: 1500.0, width: 1600, height: 1600 });
    assert!(d.notes.iter().any(|n| n.contains("too many drawings")), "{:?}", d.notes);
}

/// A bed 24 m across with a wavy edge of `n` points and a round one cut out of its middle.
fn bed(n: usize) -> Vec<Vec<P2>> {
    let round = |r: &dyn Fn(f64) -> f64| {
        let t = |k: usize| k as f64 * std::f64::consts::TAU / n as f64;
        (0..n).map(|k| P2(t(k).cos(), t(k).sin()) * r(t(k))).collect::<Vec<P2>>()
    };
    vec![round(&|t| 11_000.0 + 1000.0 * (5.0 * t).sin()), round(&|_| 3000.0)]
}

#[test]
fn a_bed_with_a_curved_edge_is_as_easy_to_fill_as_a_square_one() {
    let p = FillPattern { tile: Some(gravel()), ..Default::default() };
    let rings = bed(900);
    let ready = Ready::new(&p, 50.0, 10.0, false);
    let before = crate::fills::DONE.with(std::cell::Cell::get);
    let d = ready.drawn(&rings, ALL, 50_000, (O, 0.0)).expect("drawn");
    let done = crate::fills::DONE.with(std::cell::Cell::get) - before;
    // A stone to 95 mm square.
    let squares = rings.iter().map(|r| geom::area(r).abs()).fold(0.0, |a, b| f64::abs(a - b)) / (95.0 * 95.0);
    assert!(d.len() as f64 > squares, "{} of {squares}", d.len());
    assert!((done as f64) < 40.0 * squares, "{done} edges tried for {squares} squares");
}

#[test]
fn a_line_cut_against_its_row_alone_is_cut_as_against_the_whole_outline() {
    let mut marks = gravel().marks;
    marks.push(line(O, P2(3.0, 0.4)));
    let p = FillPattern { tile: Some(Tile { repeat: Repeat::Scatter(Scatter::new(4.0, vec![1; 5])), marks }), ..Default::default() };
    let rings = bed(60);
    let (mut inside, mut all) = (0.0, 0.0);
    let ready = Ready::new(&p, 200.0, 40.0, false);
    let frame = square(O, 13_000.0);
    let long = |d: &Drawn| {
        let mut pts = points(d);
        if let Drawn::Line { closed: true, .. } = d {
            pts.push(pts[0]);
        }
        pts.windows(2).map(|w| w[0].dist(w[1])).sum::<f64>()
    };
    for d in ready.drawn(&rings, ALL, 50_000, (O, 0.0)).expect("drawn") {
        for w in points(&d).windows(2) {
            assert!(super::super::tile::inside(&rings, (w[0] + w[1]) * 0.5), "{w:?} is outside");
        }
        inside += long(&d);
    }
    // The bed and what is round it, filled apart, are the frame's lines, none twice and none missed.
    for d in ready.drawn(&[frame.clone(), rings[0].clone(), rings[1].clone()], ALL, 50_000, (O, 0.0)).expect("drawn") {
        inside += long(&d);
    }
    for d in ready.drawn(&[frame], ALL, 50_000, (O, 0.0)).expect("drawn") {
        all += long(&d);
    }
    assert!((inside - all).abs() < 1e-3 * all.sqrt(), "{inside} of {all}");
}
