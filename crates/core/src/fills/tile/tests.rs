use serde_json::{Value, json};

use super::*;
use crate::engine::Session;
use crate::fills::{HatchLine, Target, default_patterns, strokes_placed};
use crate::render::{Drawing, Part, Prim, Rgb, View};

const ALL: (P2, P2) = (P2(-1e6, -1e6), P2(1e6, 1e6));
const HERE: (P2, f64) = (P2(0.0, 0.0), 0.0);

fn square(x: f64, y: f64, s: f64) -> Vec<P2> {
    vec![P2(x, y), P2(x + s, y), P2(x + s, y + s), P2(x, y + s)]
}

fn poly(points: Vec<P2>) -> Curve {
    Curve::Poly { points, arcs: Vec::new(), closed: true }
}

fn line(a: P2, b: P2) -> Mark {
    Mark::Line { curve: Curve::line(a, b), pen: None, color: None }
}

fn circle(x: f64, y: f64, radius: f64) -> Mark {
    Mark::Line { curve: Curve::Circle { centre: P2(x, y), radius }, pen: None, color: None }
}

fn fill(outline: Vec<Curve>) -> Mark {
    Mark::Fill { outline, color: None }
}

fn tile(across: P2, up: P2, marks: Vec<Mark>) -> FillPattern {
    FillPattern { target: Target::Model, tile: Some(Tile { repeat: Repeat::Grid { across, up }, marks }), ..Default::default() }
}

fn grid(size: f64, marks: Vec<Mark>) -> FillPattern {
    tile(P2(size, 0.0), P2(0.0, size), marks)
}

fn drawn(p: &FillPattern, rings: &[Vec<P2>], placed: (P2, f64)) -> Vec<Drawn> {
    assert_eq!(p.check("x"), Ok(()));
    Ready::new(p, 1.0, 0.0, false).drawn(rings, ALL, 50_000, placed).expect("drawn")
}

/// Whether the non-zero rule fills `q`.
fn filled(rings: &[Vec<P2>], q: P2) -> bool {
    let wind = |r: &Vec<P2>| -> i32 {
        geom::ring_edges(r)
            .map(|(a, b)| {
                if (a.1 > q.1) == (b.1 > q.1) || q.0 >= a.0 + (q.1 - a.1) * (b.0 - a.0) / (b.1 - a.1) {
                    0
                } else if b.1 > a.1 {
                    1
                } else {
                    -1
                }
            })
            .sum()
    };
    rings.iter().map(wind).sum::<i32>() != 0
}

fn run(s: &mut Session, id: &str, p: Value) -> Value {
    s.execute(id, &p).unwrap_or_else(|e| panic!("{id} {p}: {e}"))
}

#[test]
fn families_of_lines_draw_as_they_did() {
    let rings = vec![square(0.0, 0.0, 3000.0), square(500.0, 700.0, 900.0)];
    for (n, p) in default_patterns().into_iter().filter(|(_, p)| p.tile.is_none()) {
        for placed in [HERE, (P2(130.0, 45.0), 27.0)] {
            let k = if p.target == Target::Drafting { 100.0 } else { 1.0 };
            let was = strokes_placed(&p, &rings, k, ALL, 50_000, placed).unwrap();
            let now = Ready::new(&p, k, 0.0, false).drawn(&rings, ALL, 50_000, placed).unwrap();
            assert_eq!(was.len(), now.len(), "{n}");
            for (s, d) in was.iter().zip(now) {
                assert_eq!(d, Drawn::Line { pts: s.to_vec(), closed: false, pen: None, color: None }, "{n}");
            }
        }
        assert!(!serde_json::to_string(&p).unwrap().contains("tile"), "{n} is written as it was");
    }
}

#[test]
fn a_family_of_lines_may_have_a_pen_and_only_it_draws_with_it() {
    let lines = vec![HatchLine::simple(0.0, 100.0), HatchLine { pen: Some(Pen(9)), ..HatchLine::simple(90.0, 100.0) }];
    let p = FillPattern { target: Target::Model, lines, ..Default::default() };
    let d = drawn(&p, &[square(10.0, 10.0, 500.0)], HERE);
    for x in &d {
        let Drawn::Line { pts, pen, .. } = x else { panic!("a line") };
        let upright = (pts[0].0 - pts[1].0).abs() < 1e-6;
        assert_eq!(*pen, upright.then_some(Pen(9)));
    }
    assert_eq!(d.len(), 10);
}

#[test]
fn a_tiles_marks_repeat_and_are_cut_at_the_areas_edges_and_holes() {
    // A circle of 30 in every 100: whole in the middle of the area, cut where the hole's corner passes through one.
    let p = grid(100.0, vec![circle(50.0, 50.0, 30.0)]);
    let rings = vec![square(0.0, 0.0, 1000.0), square(450.0, 450.0, 200.0)];
    let d = drawn(&p, &rings, HERE);
    let whole = d.iter().filter(|x| matches!(x, Drawn::Line { closed: true, .. })).count();
    // 10 by 10, less the one inside the hole and the eight its edges run through.
    assert_eq!(whole, 91);
    assert_eq!(d.len(), 99, "each of the eight is one open arc: {d:?}");
    for x in &d {
        let Drawn::Line { pts, .. } = x else { panic!("a line") };
        for q in pts {
            let c = P2((q.0 / 100.0).floor() * 100.0 + 50.0, (q.1 / 100.0).floor() * 100.0 + 50.0);
            assert!((q.dist(c) - 30.0).abs() < 0.3, "{q:?} is on its circle, not a chord away");
            let deep = q.0 > 450.001 && q.0 < 649.999 && q.1 > 450.001 && q.1 < 649.999;
            assert!(!deep, "{q:?} is in the hole");
        }
    }
}

#[test]
fn a_solid_shape_fills_exactly_what_of_it_is_in_the_area() {
    // A concave shape with a hole, and an L-shaped area with a hole and an island in the hole.
    let shape = vec![P2(10.0, 10.0), P2(90.0, 10.0), P2(90.0, 90.0), P2(50.0, 30.0), P2(10.0, 90.0)];
    let hole = vec![P2(20.0, 15.0), P2(30.0, 15.0), P2(30.0, 25.0), P2(20.0, 25.0)];
    let p = grid(100.0, vec![fill(vec![poly(shape.clone()), poly(hole.clone())])]);
    let area = vec![P2(-33.0, -21.0), P2(471.0, -21.0), P2(471.0, 187.0), P2(212.0, 187.0), P2(212.0, 442.0), P2(-33.0, 442.0)];
    let rings = vec![area, square(20.0, 20.0, 150.0), square(65.0, 65.0, 60.0)];
    for (turned, placed) in [(false, HERE), (true, (P2(37.0, -12.0), 33.0))] {
        for reversed in [false, true] {
            // Whichever way round the area's rings come.
            let rings: Vec<Vec<P2>> =
                if reversed { rings.iter().map(|r| r.iter().rev().copied().collect()).collect() } else { rings.clone() };
            let d = drawn(&p, &rings, placed);
            let fills: Vec<&Vec<Vec<P2>>> =
                d.iter().filter_map(|x| if let Drawn::Fill { rings, .. } = x { Some(rings) } else { None }).collect();
            assert_eq!(fills.len(), d.len());
            let (sin, cos) = placed.1.to_radians().sin_cos();
            let (mut inside, mut outside) = (0, 0);
            for i in 0..140 {
                for j in 0..130 {
                    let q = P2(-50.3 + 4.01 * f64::from(i), -40.7 + 4.03 * f64::from(j));
                    let v = q - placed.0;
                    let v = P2(v.0 * cos + v.1 * sin, v.1 * cos - v.0 * sin);
                    let v = P2(v.0.rem_euclid(100.0), v.1.rem_euclid(100.0));
                    let wanted = rings.iter().filter(|r| geom::contains(r, q)).count() % 2 == 1
                        && geom::contains(&shape, v)
                        && !geom::contains(&hole, v);
                    assert_eq!(fills.iter().any(|r| filled(r, q)), wanted, "{q:?}, turned {turned}, reversed {reversed}");
                    if wanted { inside += 1 } else { outside += 1 }
                }
            }
            assert!(inside > 1000 && outside > 1000);
        }
    }
}

#[test]
fn a_skewed_grid_staggers_its_rows() {
    let p = tile(P2(200.0, 0.0), P2(100.0, 50.0), vec![line(P2(10.0, 5.0), P2(20.0, 5.0))]);
    let d = drawn(&p, &[square(0.0, 0.0, 400.0)], HERE);
    let starts = |y: f64| {
        let mut x: Vec<f64> = (d.iter())
            .filter_map(|x| if let Drawn::Line { pts, .. } = x { Some(pts[0]) } else { None })
            .filter(|q| (q.1 - y).abs() < 1e-6)
            .map(|q| q.0)
            .collect();
        x.sort_by(f64::total_cmp);
        x
    };
    assert_eq!((starts(5.0), starts(55.0), starts(105.0)), (vec![10.0, 210.0], vec![110.0, 310.0], vec![10.0, 210.0]));
    // Its two vectors the other way round, and one turned about, are the same grid.
    let same = tile(P2(100.0, 50.0), P2(-200.0, 0.0), vec![line(P2(10.0, 5.0), P2(20.0, 5.0))]);
    assert_eq!(drawn(&same, &[square(0.0, 0.0, 400.0)], HERE).len(), d.len());
}

#[test]
fn a_mark_is_drawn_in_every_tile_before_the_next_mark_is() {
    let p = grid(100.0, vec![fill(vec![poly(square(-20.0, -20.0, 140.0))]), line(P2(0.0, 50.0), P2(100.0, 50.0))]);
    let d = drawn(&p, &[square(0.0, 0.0, 300.0)], HERE);
    let last_fill = d.iter().rposition(|x| matches!(x, Drawn::Fill { .. })).unwrap();
    let first_line = d.iter().position(|x| matches!(x, Drawn::Line { .. })).unwrap();
    assert!(last_fill < first_line, "a shape reaching over the next tile doesn't hide its line");
}

#[test]
fn a_tile_too_dense_is_given_up_before_it_is_worked_on() {
    let p = grid(1.0, vec![circle(0.5, 0.5, 0.3), fill(vec![poly(square(0.1, 0.1, 0.5))])]);
    assert_eq!(p.check("x"), Ok(()), "a tile of 1 mm, its curves under a mm");
    crate::fills::DONE.with(|d| d.set(0));
    let r = Ready::new(&p, 1.0, 0.0, false).drawn(&[square(0.0, 0.0, 1e6)], ALL, 50_000, HERE);
    assert_eq!(r, None);
    assert_eq!(crate::fills::DONE.with(std::cell::Cell::get), 0);
    // And past the most a drawing holds.
    assert_eq!(Ready::new(&p, 1.0, 0.0, false).drawn(&[square(0.0, 0.0, 100.0)], ALL, 500, HERE), None);
    assert!(!p.legible(1.0) && p.legible(2.0), "rows under two pixels apart aren't drawn");
}

#[test]
fn a_tile_is_checked() {
    let bad = |p: FillPattern, why: &str| {
        let e = p.check("x").expect_err(why);
        assert!(e.starts_with("fill pattern `x`") && e.contains(why), "{e}");
    };
    let ok = || vec![line(P2(0.0, 0.0), P2(50.0, 0.0))];
    bad(tile(P2(f64::NAN, 0.0), P2(0.0, 100.0), ok()), "`across`");
    bad(tile(P2(100.0, 0.0), P2(0.0, 0.0), ok()), "`up`");
    bad(tile(P2(100.0, 0.0), P2(0.0, 1e9), ok()), "`up`");
    bad(tile(P2(100.0, 100.0), P2(200.0, 200.0), ok()), "along one line");
    bad(tile(P2(1000.0, 0.0), P2(50_000.0, 0.01), ok()), "along one line");
    bad(grid(100.0, Vec::new()), "no marks");
    bad(grid(100.0, vec![line(P2(0.0, 0.0), P2(50.0, 0.0)); MAX_MARKS + 1]), "more than 1024");
    bad(grid(100.0, vec![line(P2(0.0, 0.0), P2(f64::INFINITY, 0.0))]), "mark 1");
    bad(grid(100.0, vec![line(P2(0.0, 0.0), P2(700.0, 0.0))]), "tiles from the first");
    bad(grid(100.0, vec![circle(50.0, 50.0, 20.0); 400]), "points between them");
    bad(grid(100.0, vec![fill(Vec::new())]), "outline");
    bad(grid(100.0, vec![fill(vec![Curve::line(P2(0.0, 0.0), P2(50.0, 0.0))])]), "open");
    let bow = vec![P2(0.0, 0.0), P2(50.0, 50.0), P2(50.0, 0.0), P2(0.0, 40.0)];
    bad(grid(100.0, vec![fill(vec![poly(bow)])]), "cross");
    bad(grid(100.0, vec![fill(vec![poly(square(0.0, 0.0, 50.0)), poly(square(30.0, 30.0, 50.0))])]), "cross");
    let many: Vec<P2> =
        (0..600).map(|i| (f64::from(i) * 0.6).to_radians().sin_cos()).map(|(s, c)| P2(50.0 + 40.0 * c, 50.0 + 40.0 * s)).collect();
    bad(grid(100.0, vec![fill(vec![poly(many)])]), "more than 500");
    bad(FillPattern { lines: vec![HatchLine::simple(0.0, 1.0)], ..grid(100.0, ok()) }, "not both");
    assert_eq!(grid(0.05, vec![circle(0.02, 0.02, 0.01)]).check("x"), Ok(()), "the smallest there is");
}

#[test]
fn a_tile_is_scaled_and_retargeted_whole() {
    let p = FillPattern { drawn: Some(50.0), ..grid(100.0, vec![circle(50.0, 50.0, 20.0)]) };
    let paper = p.retargeted(Target::Drafting);
    let Some(t) = &paper.tile else { panic!("still a tile") };
    assert_eq!(t.sides(), (P2(2.0, 0.0), P2(0.0, 2.0)));
    assert_eq!(t.marks, vec![circle(1.0, 1.0, 0.4)]);
    assert!(!paper.is_solid() && !p.is_solid() && FillPattern::default().is_solid());
    assert_eq!(paper.retargeted(Target::Model), p);
}

#[test]
fn a_curve_is_drawn_with_no_more_points_than_it_shows() {
    let p = grid(100.0, vec![circle(50.0, 50.0, 20.0)]);
    let points = |fine: f64| {
        let d = Ready::new(&p, 1.0, fine, false).drawn(&[square(0.0, 0.0, 100.0)], ALL, 10, HERE).unwrap();
        let Drawn::Line { pts, closed: true, .. } = &d[0] else { panic!("a circle") };
        for (a, b) in geom::ring_edges(pts) {
            assert!(20.0 - ((a + b) * 0.5).dist(P2(50.0, 50.0)) <= fine + 0.05);
        }
        pts.len()
    };
    assert!(points(1.0) < 24 && points(1.0) >= 8 && points(0.0) >= 72, "{} {}", points(1.0), points(0.0));
}

// What the commands and the drawings make of one.

const RED: Rgb = Rgb(255, 0, 0);

/// A tile of 400: a grey stone with a hole, a heavy arc, a red line.
fn stone() -> Value {
    json!({"repeat": {"kind": "grid", "across": [400, 0], "up": [0, 400]}, "marks": [
        {"kind": "fill", "color": [200, 200, 200], "outline": [
            {"points": [[50, 50], [350, 50], [350, 350], [50, 350]], "closed": true}, {"centre": [200, 200], "radius": 60}]},
        {"kind": "line", "curve": {"start": [100, 0], "end": [300, 0], "arc": 180}, "pen": 12},
        {"kind": "line", "curve": {"start": [0, 0], "end": [0, 400]}, "color": "#ff0000"},
    ]})
}

fn with_stone() -> Session {
    let mut s = Session::new();
    run(&mut s, "fill_pattern", json!({"name": "Stone", "target": "model", "tile": stone()}));
    s
}

fn view() -> View {
    View { angle: 0.0, scale: 0.2, cx: 2000.0, cy: 2000.0, width: 900, height: 900 }
}

fn plan(s: &Session) -> Drawing {
    crate::render::draw(&s.model, s.model.levels()[0].0, view())
}

fn region(s: &mut Session) -> u64 {
    run(s, "filled_region_type", json!({"name": "Paving", "foreground": "Stone", "foreground_color": "#0000ff"}));
    let c = [[0, 0], [4000, 0], [4000, 4000], [0, 4000]];
    let sketch: Vec<Value> = (0..4).map(|i| json!([c[i], c[(i + 1) % 4]])).collect();
    run(s, "filled_region", json!({"sketch": sketch, "type": "Paving", "line_style": null}))["id"].as_u64().unwrap()
}

#[test]
fn a_command_gives_a_pattern_a_tile_in_place_of_lines_and_lines_in_place_of_a_tile() {
    let mut s = with_stone();
    let p = s.model.fill_patterns["Stone"].clone();
    assert!(p.tile.is_some() && p.lines.is_empty());
    // Given back as it is written, it is the same.
    let v = serde_json::to_value(&p).unwrap();
    assert_eq!(serde_json::from_value::<FillPattern>(v.clone()).unwrap(), p);
    run(&mut s, "fill_pattern", json!({"name": "Again", "target": "model", "tile": v["tile"]}));
    assert_eq!(s.model.fill_patterns["Again"], p);
    // Renamed, it keeps it; lines take its place, and it theirs.
    run(&mut s, "fill_pattern", json!({"name": "Again", "rename": "Other"}));
    assert_eq!(s.model.fill_patterns["Other"], p);
    run(&mut s, "fill_pattern", json!({"name": "Other", "lines": [{"angle": 0, "spacing": 100, "pen": 7}]}));
    let other = &s.model.fill_patterns["Other"];
    assert!(other.tile.is_none() && other.lines.len() == 1 && other.lines[0].pen == Some(Pen(7)));
    run(&mut s, "fill_pattern", json!({"name": "Other", "tile": stone()}));
    assert_eq!(s.model.fill_patterns["Other"], p);
    let was = s.model.clone();
    for (bad, why) in [
        (json!({"lines": [{"angle": 0, "spacing": 1}], "tile": stone()}), "not both"),
        (json!({"tile": {"repeat": {"kind": "spiral"}, "marks": []}}), "spiral"),
        (json!({"tile": {"repeat": {"kind": "grid", "across": [1, 0], "up": [0, 1], "turn": 3}, "marks": []}}), "turn"),
        (
            json!({"tile": {"repeat": {"kind": "grid", "across": [1, 0], "up": [0, 1]}, "marks": [{"kind": "line", "curve": {}}]}}),
            "a line is",
        ),
        (json!({"tile": {"repeat": {"kind": "grid", "across": [1, 0], "up": [0, 1]}, "marks": []}}), "no marks"),
        (json!({"lines": [{"angle": 0, "spacing": 1, "pen": 17}]}), "line weight"),
    ] {
        let mut p = bad;
        p["name"] = json!("Stone");
        let e = s.execute("fill_pattern", &p).unwrap_err();
        assert!(e.contains(why), "{e}");
    }
    assert!(s.model == was, "a refusal changes nothing");
    // A file keeps it.
    let (m, left_out) = crate::model::Model::read(&s.model.to_json().unwrap()).unwrap();
    assert!(left_out.is_empty(), "{left_out:?}");
    assert_eq!(m.fill_patterns["Stone"], p);
}

/// The pixel at `(x, y)` mm of a PNG of `d`.
fn pixel(d: &Drawing, png: &tiny_skia::Pixmap, x: f64, y: f64) -> (u8, u8, u8) {
    let (px, py) = d.view.px(P2(x, y));
    let c = png.pixel(px as u32, py as u32).unwrap();
    (c.red(), c.green(), c.blue())
}

#[test]
fn a_region_of_a_tile_shows_its_shapes_arcs_pens_and_colours_in_the_picture() {
    let mut s = with_stone();
    let id = region(&mut s);
    let d = plan(&s);
    let png = tiny_skia::Pixmap::decode_png(&crate::render::png(&d).unwrap()).unwrap();
    let at = |x, y| pixel(&d, &png, x, y);
    assert_eq!(at(1300.0, 1330.0), (200, 200, 200), "the stone");
    assert_eq!(at(1400.0, 1400.0), (255, 255, 255), "its hole");
    assert_eq!(at(1222.0, 1300.0), (255, 255, 255), "the joint");
    let red = at(1200.0, 1340.0);
    assert!(red.0 > 200 && red.1 < 200 && red.1 == red.2, "the line's own colour: {red:?}");
    // The arc hangs 100 below the line between its ends, in the region's colour, which it takes having none of its own; the
    // straight line between them isn't drawn.
    let arc = at(1400.0, 1100.0);
    assert!(arc.2 > 200 && arc.0 < 120, "the arc: {arc:?}");
    assert_eq!(at(1360.0, 1200.0), (255, 255, 255), "no chord");
    // The arc's pen is wider than a thin line's.
    let widths: Vec<(f32, Rgb)> = (d.prims.iter().zip(&d.owners))
        .filter_map(|(p, o)| if let (Prim::Line { width, color, .. }, true) = (p, *o == Some(id)) { Some((*width, *color)) } else { None })
        .collect();
    let of = |c: Rgb| widths.iter().find(|(_, x)| *x == c).unwrap().0;
    assert!(of(Rgb(0, 0, 255)) > 2.0 * of(RED), "{widths:?}");
    // The SVG and the PDF are of the same drawing.
    assert!(crate::render::svg(&d).contains("#c8c8c8"));
}

#[test]
fn a_regions_origin_and_angle_move_and_turn_its_tile() {
    let mut s = with_stone();
    let id = region(&mut s);
    run(&mut s, "modify", json!({"id": id, "pattern_origin": [200, 200]}));
    let d = plan(&s);
    let png = tiny_skia::Pixmap::decode_png(&crate::render::png(&d).unwrap()).unwrap();
    assert_eq!(pixel(&d, &png, 1600.0, 1600.0), (255, 255, 255), "the hole is where the stones met");
    assert_eq!(pixel(&d, &png, 1500.0, 1530.0), (200, 200, 200));
}

#[test]
fn nothing_that_takes_a_pattern_takes_a_tile_for_a_solid_one() {
    // A tile of thin lines alone: whatever shows it has lines of it, and no solid fill of its colour.
    let mut s = Session::new();
    let marks = json!([{"kind": "line", "curve": {"centre": [100, 100], "radius": 80}, "color": [1, 2, 3]}]);
    let t = json!({"repeat": {"kind": "grid", "across": [200, 0], "up": [0, 200]}, "marks": marks});
    run(&mut s, "fill_pattern", json!({"name": "Rings", "target": "model", "tile": t}));
    let mark = Rgb(1, 2, 3);
    let (lines, fills) = (
        |d: &Drawing| d.prims.iter().filter(|p| matches!(p, Prim::Line { color, .. } if *color == mark)).count(),
        |d: &Drawing| {
            d.prims
                .iter()
                .zip(&d.parts)
                .filter(|(p, part)| {
                    **part == Part::Pattern && matches!(p, Prim::Fill { color, .. } if *color == mark || *color == Rgb(9, 9, 9))
                })
                .count()
        },
    );
    let level = s.model.levels()[0].1.name.clone();
    let layers = json!([{"function": "structure", "material": "Concrete", "thickness": 200}]);
    run(&mut s, "type", json!({"category": "floor", "name": "Slab", "layers": layers}));
    run(&mut s, "wall", json!({"points": [[0, 0], [4000, 0], [4000, 4000], [0, 4000]], "closed": true, "level": level, "height": 3000}));
    let boundary = json!([[0, 0], [4000, 0], [4000, 4000], [0, 4000]]);
    let floor = run(&mut s, "floor", json!({"boundary": boundary, "level": level, "type": "Slab"}));
    assert!(floor["id"].is_u64(), "{floor}");
    // Every material's surface, cut and backgrounds.
    for name in s.model.materials.keys().cloned().collect::<Vec<_>>() {
        run(
            &mut s,
            "material",
            json!({"name": name, "surface": "Rings", "cut": "Rings", "surface_color": [9, 9, 9], "cut_color": [9, 9, 9],
                "surface_background": "Rings", "cut_background": "Rings"}),
        );
    }
    run(&mut s, "detail", json!({"view": level, "detail": "fine"}));
    let d = plan(&s);
    assert!(lines(&d) > 50, "{}", lines(&d));
    assert_eq!(fills(&d), 0);
    // A view's overrides, in projection and cut, of floors and walls.
    for category in ["floor", "wall"] {
        for part in ["projection", "cut"] {
            for layer in ["foreground", "background"] {
                let style = json!({ part: { layer: {"pattern": "Rings", "color": [9, 9, 9]} } });
                run(&mut s, "graphics", json!({"view": level, "categories": {category: style}}));
                let d = plan(&s);
                assert!(lines(&d) > 0, "{category} {part} {layer}");
                assert_eq!(fills(&d), 0, "{category} {part} {layer}");
            }
        }
    }
}

#[test]
fn a_section_boxs_cap_shows_a_tile_in_lines_and_keeps_its_ground() {
    let mut s = with_stone();
    let name = s.model.materials.keys().next().unwrap().clone();
    run(&mut s, "material", json!({"name": name, "cut": "Stone"}));
    let layer = crate::model::Layer { material: name, thickness: 4000.0, ..Default::default() };
    let look = crate::graphics::Look::default();
    let ring = square(0.0, 0.0, 4000.0);
    let (base, strokes) =
        crate::render::cap_fill(&s.model, &look, (1, Some(&layer)), &ring, P2(1.0, 0.0), (50.0, crate::graphics::Detail::Fine));
    assert_eq!(base, None, "a stone's grey is not the cap's");
    assert!(strokes.iter().any(|(_, c)| *c == Rgb(200, 200, 200)), "its outline is");
    assert!(strokes.iter().any(|(_, c)| *c == RED));
}

#[test]
fn a_tile_goes_out_to_a_pat_file_where_it_is_straight_lines_and_is_named_where_it_is_not() {
    let mut s = with_stone();
    // A skewed grid of three lines, one longer than the tile, one in a pen.
    let t = json!({"repeat": {"kind": "grid", "across": [200, 0], "up": [100, 50]}, "marks": [
        {"kind": "line", "curve": {"points": [[0, 0], [200, 0], [200, 50]]}},
        {"kind": "line", "curve": {"start": [10, 10], "end": [60, 35]}, "pen": 9}]});
    run(&mut s, "fill_pattern", json!({"name": "Bond", "target": "model", "tile": t}));
    let out = run(&mut s, "export_fill_patterns", json!({"names": ["Bond", "Stone", "Sand"]}));
    assert_eq!(out["left_out"][0]["name"], "Stone");
    assert!(out["left_out"][0]["why"].as_str().unwrap().contains("solid shape"), "{out}");
    assert_eq!(out["plain"], json!(["Bond"]));
    let back = crate::pat::read(out["text"].as_str().unwrap()).unwrap();
    let names: Vec<&str> = back.patterns.iter().map(|(n, _)| n.as_str()).collect();
    assert_eq!(names, ["Bond", "Sand"]);
    // The same ink: as long in all, and every stroke's middle on one of the tile's.
    // Its edges off the grid's lines.
    let rings = [square(-1003.0, -1007.0, 3000.0)];
    let ink = |p: &FillPattern| -> Vec<[P2; 2]> {
        (Ready::new(p, 1.0, 0.0, false).drawn(&rings, ALL, 50_000, HERE).unwrap().into_iter())
            .flat_map(|x| if let Drawn::Line { pts, .. } = x { pts.windows(2).map(|w| [w[0], w[1]]).collect() } else { Vec::new() })
            .collect()
    };
    let (was, now) = (ink(&s.model.fill_patterns["Bond"]), ink(&back.patterns[0].1));
    let length = |v: &[[P2; 2]]| v.iter().map(|[a, b]| a.dist(*b)).sum::<f64>();
    assert!((length(&was) - length(&now)).abs() < 0.02 * length(&was), "{} {}", length(&was), length(&now));
    let on = |q: P2| was.iter().any(|[a, b]| ((q.dist(*a) + q.dist(*b)) - a.dist(*b)).abs() < 1e-3);
    assert!(now.iter().filter(|[a, b]| a.dist(*b) < 100.0).all(|[a, b]| on((*a + *b) * 0.5)));
    // One at a slope no copy of it meets.
    let odd = Tile {
        repeat: Repeat::Grid { across: P2(100.0, 0.0), up: P2(0.0, 100.0) },
        marks: vec![line(P2(0.0, 0.0), P2(10.0, 10.0_f64.sqrt()))],
    };
    assert!(crate::fills::make::families_of(&odd).unwrap_err().contains("slope"));
}

fn detail(s: &mut Session, p: Value) -> u64 {
    run(s, "detail_line", p)["id"].as_u64().unwrap()
}

#[test]
fn lines_and_regions_drawn_make_a_tile() {
    let mut s = Session::new();
    run(&mut s, "line_style", json!({"name": "Heavy", "pen": 12, "color": [0, 0, 0]}));
    run(&mut s, "line_style", json!({"name": "Rust", "pen": 3, "color": [160, 60, 20]}));
    // The rectangle from (1000, 1000) to (1400, 1200): a line over its whole width and out both ends, its copy along the top,
    // an arc over its right edge, a circle over its left one, a line outside it.
    let ids = [
        detail(&mut s, json!({"start": [900, 1000], "end": [1500, 1000], "style": "Heavy"})),
        detail(&mut s, json!({"start": [900, 1200], "end": [1500, 1200], "style": "Heavy"})),
        detail(&mut s, json!({"start": [1300, 1100], "end": [1500, 1100], "arc": 180, "style": "Rust"})),
        detail(&mut s, json!({"centre": [1000, 1100], "radius": 40, "style": "Rust"})),
        detail(&mut s, json!({"start": [2000, 1000], "end": [2500, 1000], "style": "Rust"})),
    ];
    run(&mut s, "filled_region_type", json!({"name": "Grey", "foreground": "Solid fill", "foreground_color": [180, 180, 180]}));
    let c = [[1100, 1050], [1250, 1050], [1250, 1150], [1100, 1150]];
    let sketch: Vec<Value> = (0..4).map(|i| json!([c[i], c[(i + 1) % 4]])).collect();
    let grey = run(&mut s, "filled_region", json!({"sketch": sketch, "type": "Grey", "line_style": null}))["id"].as_u64().unwrap();
    let hatched = run(&mut s, "filled_region", json!({"sketch": sketch, "type": "Crosshatch"}))["id"].as_u64().unwrap();
    let mut all = ids.to_vec();
    all.push(grey);
    let make = |ids: &[u64], name: &str| json!({"ids": ids, "from": [1400, 1200], "to": [1000, 1000], "name": name, "kind": "tile"});
    let e = s.execute("make_fill_pattern", &make(&[grey, hatched], "No")).unwrap_err();
    assert!(e.contains(&format!("filled region {hatched}")) && e.contains("solid"), "{e}");
    run(&mut s, "make_fill_pattern", make(&all, "Made"));
    let p = &s.model.fill_patterns["Made"];
    let Some(t) = &p.tile else { panic!("a tile: {p:?}") };
    assert_eq!(t.sides(), (P2(400.0, 0.0), P2(0.0, 200.0)));
    let [Mark::Fill { color, .. }, bed, arc, ring] = t.marks.as_slice() else { panic!("a shape and three lines: {:#?}", t.marks) };
    assert_eq!(*color, Some([180, 180, 180]));
    let Mark::Line { curve, pen, color } = bed else { panic!("the bed") };
    assert_eq!((*pen, *color), (Some(Pen(12)), None), "black is the pattern's own colour");
    assert!(curve.start().dist(O) < 1e-6 && curve.end().dist(P2(400.0, 0.0)) < 1e-6, "cut at both edges: {curve:?}");
    let Mark::Line { curve, color, .. } = arc else { panic!("the arc") };
    assert_eq!((curve.kind(), *color), ("arc", Some([160, 60, 20])));
    // 180° counter-clockwise from (300, 100): down round (400, 100), cut at the edge below its centre.
    assert!(curve.end().dist(P2(400.0, 0.0)) < 1e-3, "{curve:?}");
    assert!(matches!(ring, Mark::Line { curve: Curve::Circle { centre: P2(0.0, 100.0), .. }, .. }), "whole over the edge: {ring:?}");
    // Families of lines still, unless asked.
    run(&mut s, "make_fill_pattern", json!({"ids": ids, "from": [1400, 1200], "to": [1000, 1000], "name": "Lines"}));
    assert!(s.model.fill_patterns["Lines"].tile.is_none());
    assert!(s.execute("make_fill_pattern", &json!({"ids": ids, "from": [0, 0], "to": [9, 9], "name": "X", "kind": "blob"})).is_err());
    // One undo step.
    run(&mut s, "undo", json!({}));
    run(&mut s, "undo", json!({}));
    assert!(!s.model.fill_patterns.contains_key("Made"));
}

#[test]
fn a_drafting_tile_is_the_drawing_on_paper() {
    let mut s = Session::new();
    let id = detail(&mut s, json!({"centre": [500, 500], "radius": 200}));
    let made = run(
        &mut s,
        "make_fill_pattern",
        json!({"ids": [id], "from": [0, 0], "to": [1000, 1000], "name": "D", "kind": "tile", "target": "drafting"}),
    );
    let scale = made["pattern"]["drawn"].as_f64().unwrap();
    let Some(t) = &s.model.fill_patterns["D"].tile else { panic!("a tile") };
    assert!((t.sides().0.0 - 1000.0 / scale).abs() < 1e-9);
}

#[test]
fn an_asset_file_carries_a_tile_to_another_project() {
    let dir = std::env::temp_dir().join(format!("bimcraft-tile-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("Stone.bima").to_string_lossy().into_owned();
    let mut a = with_stone();
    run(&mut a, "export_assets", json!({"path": path, "fill_patterns": ["Stone"]}));
    let mut b = Session::new();
    let v = run(&mut b, "import_assets", json!({"path": path}));
    std::fs::remove_dir_all(&dir).unwrap();
    assert_eq!(v["left_out"], json!([]), "{v}");
    assert_eq!(b.model.fill_patterns["Stone"], a.model.fill_patterns["Stone"]);
}

#[test]
fn a_tile_of_many_marks_draws_on_a_large_round_terrace() {
    // 20 m across, in 144 edges, by a 300 tile of 12 marks: some 40,000 marks, and few of its tiles at an edge.
    let ring: Vec<P2> = (0..144).map(|i| f64::from(i) * std::f64::consts::TAU / 144.0).map(|a| P2(a.cos(), a.sin()) * 10_000.0).collect();
    let marks = (0..12).map(|i| fill(vec![poly(square(f64::from(i % 4) * 75.0 + 10.0, f64::from(i / 4) * 100.0 + 10.0, 50.0))])).collect();
    let p = grid(300.0, marks);
    let ready = Ready::new(&p, 1.0, 0.0, false);
    let out = ready.drawn(std::slice::from_ref(&ring), ALL, 50_000, HERE).expect("it draws");
    // Its shapes cover twelve 50 squares in each 300 of the terrace.
    let covered: f64 =
        out.iter().map(|d| if let Drawn::Fill { rings, .. } = d { rings.iter().map(|r| crate::geom::area(r)).sum() } else { 0.0 }).sum();
    let expected = crate::geom::area(&ring).abs() * 12.0 * 2500.0 / 90_000.0;
    assert!((covered / expected - 1.0).abs() < 0.005, "{covered} {expected}");
    // The same as each of its marks drawn alone, whose tiles are the marks themselves.
    let alone: usize = (p.tile.as_ref().unwrap().marks.iter())
        .map(|m| {
            Ready::new(&grid(300.0, vec![m.clone()]), 1.0, 0.0, false).drawn(std::slice::from_ref(&ring), ALL, 50_000, HERE).unwrap().len()
        })
        .sum();
    assert_eq!(out.len(), alone);
}

#[test]
fn thinning_a_curve_stops_at_its_budget_and_keeps_the_points_it_has_not_looked_at() {
    // A zigzag that narrows: each split takes one point off an end.
    let pts: Vec<P2> = (0..9_990).map(|i| P2(f64::from(i), f64::from(10_000 - i) * if i % 2 == 0 { 1.0 } else { -1.0 })).collect();
    let mut budget = 50_000;
    let out = thinned(&pts, 0.01, &mut budget);
    assert!(budget < 10_000, "{budget}");
    assert_eq!(out, pts, "none of them can go");
    let line: Vec<P2> = (0..100).map(|i| P2(f64::from(i), 0.0)).collect();
    assert_eq!(thinned(&line, 0.01, &mut 1_000), [line[0], line[99]]);
    assert_eq!(thinned(&line, 0.01, &mut 10), line);
}

/// A walk 1.5 m wide that winds 30 m east, its outline drawn through `n` points a side.
fn walk(n: usize) -> Vec<P2> {
    let at = |i: usize, off: f64| {
        let s = i as f64 / (n - 1) as f64;
        let turn = s * 7.0;
        let u = P2(30_000.0, 2_500.0 * 7.0 * turn.cos()).unit();
        P2(30_000.0 * s, 2_500.0 * turn.sin()) + u.perp() * off
    };
    (0..n).map(|i| at(i, -750.0)).chain((0..n).rev().map(|i| at(i, 750.0))).collect()
}

#[test]
fn an_area_with_hundreds_of_edges_draws_whichever_way_the_rows_run() {
    let long = |d: &[Drawn]| -> f64 {
        let of = |x: &Drawn| if let Drawn::Line { pts, .. } = x { pts.windows(2).map(|w| w[0].dist(w[1])).sum() } else { 0.0 };
        d.iter().map(of).sum()
    };
    let area = |d: &[Drawn]| -> f64 {
        d.iter().map(|x| if let Drawn::Fill { rings, .. } = x { rings.iter().map(|r| geom::area(r)).sum() } else { 0.0 }).sum()
    };
    let (across, up) = (P2(230.0, 0.0), P2(115.0, 110.0));
    let joints = vec![line(P2(0.0, 0.0), P2(230.0, 0.0)), line(P2(0.0, 0.0), P2(0.0, 110.0))];
    let brick = poly(vec![P2(0.0, 0.0), P2(230.0, 0.0), P2(230.0, 110.0), P2(0.0, 110.0)]);
    for n in [75, 300, 1500] {
        let of = [walk(n)];
        let whole = geom::area(&of[0]).abs();
        // One lattice three ways: its rows level, raked, and down to the left.
        let ways = [(across, up), (up, across), (up * -1.0, across)];
        let lengths = ways.map(|(a, b)| long(&drawn(&tile(a, b, joints.clone()), &of, HERE)));
        for l in lengths {
            // A course every 110 and a joint every 230 along it.
            assert!((l / (whole / 110.0 + whole / 230.0) - 1.0).abs() < 0.01, "{n}: {lengths:?}");
            assert!((l - lengths[0]).abs() < 1.0, "{n}: {lengths:?}");
        }
        if n < 1500 {
            for (a, b) in ways {
                let got = area(&drawn(&tile(a, b, vec![fill(vec![brick.clone()])]), &of, (P2(70.0, 30.0), 25.0)));
                assert!((got / whole - 1.0).abs() < 1e-3, "{n}: {got} of {whole}");
            }
        }
    }
}
