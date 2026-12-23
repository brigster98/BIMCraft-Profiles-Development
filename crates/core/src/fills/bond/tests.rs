use serde_json::{Value, json};

use super::*;
use crate::engine::Session;
use crate::fills::{Drawn, Ready};
use crate::render::{Part, Prim, View};

const BRICK: (f64, f64, f64) = (193.7, 57.2, 9.5);

/// A bond of each kind, its height such that a basketweave closes.
fn each(length: f64, joint: f64) -> Vec<Bond> {
    let height = (length + joint) / 3.0 - joint;
    Kind::ALL.iter().map(|k| Bond::new(*k, length, height, joint)).collect()
}

/// How many of the bond's units, each with its joint, hold `q`.
fn holding(b: &Bond, q: P2) -> usize {
    let (units, a, u) = b.units();
    let det = a.cross(u);
    let mut n = 0;
    for unit in &units {
        let corner = unit.at - P2(b.joint, b.joint) * 0.5;
        let d = q - corner;
        let (i, j) = ((d.cross(u) / det).round(), (a.cross(d) / det).round());
        for x in -14..=14 {
            for y in -14..=14 {
                let c = corner + a * (i + f64::from(x)) + u * (j + f64::from(y));
                n += usize::from(q.0 >= c.0 && q.0 < c.0 + unit.w + b.joint && q.1 >= c.1 && q.1 < c.1 + unit.h + b.joint);
            }
        }
    }
    n
}

/// Points that fall anywhere, the same each run.
fn strewn(n: usize, over: f64) -> impl Iterator<Item = P2> {
    (1..=n).map(move |i| P2((i as f64 * 0.754_877_666).fract() * over, (i as f64 * 0.569_840_291).fract() * over))
}

#[test]
fn the_units_cover_everywhere_once() {
    let sizes = [(193.7, 9.5), (390.0, 10.0), (75.0, 0.0)];
    for b in sizes.iter().flat_map(|(l, j)| each(*l, *j)).filter(|b| b.kind != Kind::Courses) {
        assert_eq!(b.check("x"), Ok(()), "{b:?}");
        for q in strewn(300, 2000.0) {
            assert_eq!(holding(&b, q), 1, "{:?} {}x{} at {q:?}", b.kind, b.length, b.height);
        }
    }
    // A herringbone needs no whole number of units: 2, 3 and 2.37 to one, and the longest there is.
    for ratio in [1.0, 2.0, 3.0, 2.37, 11.9] {
        let b = Bond::new(Kind::Herringbone, 50.0 * ratio, 50.0, 0.0);
        assert_eq!(FillPattern::of_bond(b).check("x"), Ok(()), "{ratio}");
        assert!(strewn(300, 2000.0).all(|q| holding(&b, q) == 1), "{ratio}");
    }
}

fn drawn(p: &FillPattern, side: f64) -> Vec<(P2, P2)> {
    let ring = vec![P2(0.0, 0.0), P2(side, 0.0), P2(side, side), P2(0.0, side)];
    let lines = Ready::new(p, 1.0, 0.1, false).drawn(&[ring], (P2(-1e5, -1e5), P2(1e5, 1e5)), 50_000, (P2(0.0, 0.0), 0.0));
    let mut out = Vec::new();
    for d in lines.expect("drawn") {
        let Drawn::Line { pts, closed, .. } = d else { continue };
        out.extend(pts.windows(2).map(|w| (w[0], w[1])));
        if closed {
            out.extend(pts.last().copied().zip(pts.first().copied()));
        }
    }
    out
}

/// Whether some drawn segment passes within `near` of `q`.
fn on(lines: &[(P2, P2)], q: P2, near: f64) -> bool {
    lines.iter().any(|(a, b)| {
        let d = *b - *a;
        let t = ((q - *a).dot(d) / d.dot(d).max(1e-12)).clamp(0.0, 1.0);
        q.dist(*a + d * t) < near
    })
}

#[test]
fn its_lines_are_the_middles_of_its_joints_and_its_edges_the_units() {
    for b in each(BRICK.0, BRICK.2).into_iter().filter(|b| b.kind != Kind::Courses) {
        let (p, e) = (FillPattern::of_bond(b), FillPattern { bond: None, tile: b.made(true).1, ..FillPattern::of_bond(b) });
        let (lines, edges) = (drawn(&p, 1000.0), drawn(&e, 1000.0));
        let (units, a, u) = b.units();
        let mut seen = 0;
        for unit in &units {
            for (i, j) in (-20..20).flat_map(|i| (-20..20).map(move |j| (f64::from(i), f64::from(j)))) {
                let at = unit.at + a * i + u * j;
                if at.0 < 20.0 || at.1 < 20.0 || at.0 + unit.w > 980.0 || at.1 + unit.h > 980.0 {
                    continue;
                }
                seen += 1;
                let (mx, my) = (at.0 + unit.w * 0.5, at.1 + unit.h * 0.5);
                let sides = |out: f64| [P2(mx, at.1 - out), P2(mx, at.1 + unit.h + out), P2(at.0 - out, my), P2(at.0 + unit.w + out, my)];
                assert!(sides(4.75).iter().all(|q| on(&lines, *q, 1e-3)), "{:?} lines round {at:?}", b.kind);
                assert!(sides(0.0).iter().all(|q| on(&edges, *q, 1e-3)), "{:?} edges round {at:?}", b.kind);
                // Nothing runs across a unit.
                assert!(!on(&lines, P2(mx, my), 10.0) && !on(&edges, P2(mx, my), 10.0), "{:?} crosses {at:?}", b.kind);
            }
        }
        assert!(seen > 8, "{:?}: {seen} units", b.kind);
    }
}

#[test]
fn head_joints_lie_over_bricks_and_headers_are_centred_on_stretchers() {
    let l = BRICK.0 + BRICK.2;
    let heads = |b: &Bond, course: f64| -> Vec<f64> {
        let y = course * (b.height + b.joint) + b.height * 0.5;
        let lines = drawn(&FillPattern::of_bond(*b), l * 6.0);
        let mut x: Vec<f64> = (lines.iter().filter(|(a, c)| (a.0 - c.0).abs() < 1e-6 && a.1.min(c.1) < y && a.1.max(c.1) > y))
            .map(|(a, _)| (a.0 + b.joint * 0.5 + 1e-6).rem_euclid(l) - 1e-6)
            .collect();
        x.sort_by(f64::total_cmp);
        x.dedup_by(|a, b| (*a - *b).abs() < 1e-6 || (*a - *b).abs() > l - 1e-6);
        x
    };
    let of = |kind| Bond::new(kind, BRICK.0, BRICK.1, BRICK.2);
    let is = |x: Vec<f64>, want: &[f64]| {
        let near = |a: f64, b: f64| ((a - b).abs()).min(l - (a - b).abs()) < 1e-6;
        assert!(x.len() == want.len() && x.iter().all(|a| want.iter().any(|b| near(*a, b * l))), "{x:?} not {want:?} of {l}");
    };
    is(heads(&of(Kind::Stack), 1.0), &[0.0]);
    is(heads(&of(Kind::Running), 1.0), &[0.5]);
    let third = Bond { shift: Some(1.0 / 3.0), ..of(Kind::Running) };
    is(heads(&third, 1.0), &[1.0 / 3.0]);
    is(heads(&third, 2.0), &[2.0 / 3.0]);
    is(heads(&of(Kind::English), 0.0), &[0.0]);
    is(heads(&of(Kind::English), 1.0), &[0.25, 0.75]);
    is(heads(&of(Kind::Common), 5.0), &[0.25, 0.75]);
    // Flemish comes again every one and a half: over the stretcher from 0, the header is a quarter in from each end.
    is(heads(&of(Kind::Flemish), 0.0), &[0.0, 0.5]);
    is(heads(&of(Kind::Flemish), 1.0), &[0.25, 0.75]);
}

#[test]
fn courses_are_lines_and_boards_are_courses_on_end() {
    let siding = Bond::new(Kind::Courses, 5.0, 100.0, 0.0);
    let p = FillPattern::of_bond(siding);
    assert_eq!((p.check("x"), p.tile.is_none(), p.lines.len()), (Ok(()), true, 1));
    assert!((p.lines[0].spacing - 100.0).abs() < 1e-9);
    // Board and batten: the batten is the joint, and shows both its edges.
    let boards = Bond { joint: 50.0, height: 250.0, turned: 90.0, ..siding };
    let lines = drawn(&FillPattern::of_bond(boards).at_scale(50.0), 1000.0);
    let mut x: Vec<i64> = lines.iter().map(|(a, _)| a.0.round() as i64).collect();
    x.sort_unstable();
    x.dedup();
    assert!(lines.iter().all(|(a, b)| (a.0 - b.0).abs() < 1e-6), "upright");
    assert_eq!(x, [0, 50, 300, 350, 600, 650, 900, 950]);
}

#[test]
fn a_basketweave_that_makes_no_square_is_told_the_height_that_does() {
    let b = Bond::new(Kind::Basketweave, BRICK.0, BRICK.1, BRICK.2);
    let e = b.check("Paving").unwrap_err();
    assert!(e.contains("`height` 58.23"), "{e}");
    assert_eq!(Bond { height: b.square_height(), ..b }.check("Paving"), Ok(()));
}

#[test]
fn a_joint_shows_both_edges_from_half_a_millimetre_on_paper() {
    let b = Bond::new(Kind::Running, BRICK.0, BRICK.1, BRICK.2);
    let p = FillPattern::of_bond(b);
    assert_eq!((b.edges(19.0), b.edges(19.1), b.edges(50.0)), (true, false, false));
    assert_eq!(*p.at_scale(50.0), p);
    assert!(p.at_scale(10.0).tile != p.tile);
    let (line, both) = (Bond { joints: Joints::Line, ..b }, Bond { joints: Joints::Edges, ..b });
    assert!(!line.edges(1.0) && both.edges(1000.0));
    assert!(!Bond { joint: 0.0, ..both }.edges(1.0), "no joint, no two edges");
}

#[test]
fn a_file_holds_the_bond_and_reads_it_back() {
    for b in each(BRICK.0, BRICK.2) {
        let p = FillPattern::of_bond(Bond { turned: 30.0, bed_pen: Some(Pen::FINE), ..b });
        assert_eq!(p.check("x"), Ok(()), "{:?}", b.kind);
        let text = serde_json::to_string(&p).unwrap();
        assert!(!text.contains("tile") && !text.contains("lines"), "{text}");
        assert_eq!(serde_json::from_str::<FillPattern>(&text).unwrap(), p);
        let twice = p.scaled(2.0);
        assert_eq!((twice.check("x"), twice.bond.unwrap().height), (Ok(()), b.height * 2.0));
    }
    let both = r#"{"target":"model","lines":[{"angle":0,"spacing":10}],"bond":{"kind":"stack","length":100,"height":50}}"#;
    assert!(serde_json::from_str::<FillPattern>(both).unwrap_err().to_string().contains("one of them"));
}

#[test]
fn round_a_centre_each_ring_is_a_course() {
    for kind in Kind::ALL.into_iter().filter(|k| k.coursed()) {
        let b = Bond { round: Some(Round { inner: 1000.0, rings: Some(12) }), ..Bond::new(kind, 200.0, 90.0, 10.0) };
        for edges in [false, true] {
            let p = FillPattern { tile: b.made(edges).1, bond: None, ..FillPattern::of_bond(b) };
            assert_eq!(p.check("x"), Ok(()), "{kind:?}");
            let ring = vec![P2(-4e3, -4e3), P2(4e3, -4e3), P2(4e3, 4e3), P2(-4e3, 4e3)];
            let lines = Ready::new(&p, 1.0, 0.5, false).drawn(&[ring], (P2(-1e5, -1e5), P2(1e5, 1e5)), 50_000, (P2(0.0, 0.0), 0.0));
            if edges {
                assert!(!lines.expect("drawn").is_empty());
                continue;
            }
            // The rays in each ring, a head joint each.
            let mut rays = [0usize; 12];
            for d in lines.expect("drawn") {
                let Drawn::Line { pts, .. } = d else { continue };
                let (a, z) = (pts[0].length(), pts[pts.len() - 1].length());
                if (a - z).abs() > 50.0 {
                    rays[((a.min(z) - 1000.0) / 100.0).round() as usize] += 1;
                }
            }
            let whole = |i: usize, unit: f64| (std::f64::consts::TAU * (1050.0 + 100.0 * i as f64) / unit).round() as usize;
            for (i, n) in rays.iter().enumerate() {
                let want = match kind {
                    Kind::English if i % 2 == 1 => whole(i, 105.0),
                    Kind::Common if i % 6 == 5 => whole(i, 105.0),
                    Kind::Flemish => whole(i, 315.0) * 2,
                    _ => whole(i, 210.0),
                };
                assert_eq!(*n, want, "{kind:?} ring {i}");
            }
        }
    }
}

#[test]
fn a_bond_goes_to_a_pat_file_as_its_lines() {
    for b in each(300.0, 0.0).into_iter().chain([Bond::new(Kind::Running, 215.0, 65.0, 10.0)]) {
        let name = format!("{:?}", b.kind);
        let p = FillPattern::of_bond(b);
        let text = crate::pat::write([(&name, &p)]);
        let back = crate::pat::read(&text).unwrap_or_else(|e| panic!("{name}: {e:?}\n{text}"));
        // One along the area's very edge may be in it or out.
        let inside = |q: &P2| [q.0, q.1].iter().all(|x| (1.0..899.0).contains(x));
        let (theirs, ours) = (drawn(&back.patterns[0].1, 900.0), drawn(&p, 900.0));
        for (a, z) in &ours {
            assert!([*a, (*a + *z) * 0.5, *z].iter().all(|q| !inside(q) || on(&theirs, *q, 0.01)), "{name}: {a:?} to {z:?}");
        }
        for (a, z) in &theirs {
            assert!([*a, (*a + *z) * 0.5, *z].iter().all(|q| !inside(q) || on(&ours, *q, 0.01)), "{name}: {a:?} to {z:?} is not ours");
        }
    }
}

#[test]
fn what_cannot_be_laid_is_refused_in_words() {
    let good = Bond::new(Kind::Running, 200.0, 60.0, 10.0);
    let round = Some(Round::default());
    for (b, says) in [
        (Bond { length: 0.0, ..good }, "length"),
        (Bond { length: f64::NAN, ..good }, "length"),
        (Bond { height: 1e12, ..good }, "height"),
        (Bond { height: -1.0, ..good }, "height"),
        (Bond { joint: 61.0, ..good }, "joint"),
        (Bond { joint: f64::INFINITY, ..good }, "joint"),
        (Bond { shift: Some(1.0), ..good }, "shift"),
        (Bond { shift: Some(f64::NAN), ..good }, "shift"),
        (Bond { every: Some(5), ..good }, "common"),
        (Bond { kind: Kind::Common, every: Some(1), ..good }, "every"),
        (Bond { kind: Kind::Common, every: Some(u32::MAX), ..good }, "every"),
        (Bond { kind: Kind::Courses, ..good }, "no `length`"),
        (Bond { kind: Kind::Herringbone, length: 50.0, ..good }, "longer"),
        (Bond { kind: Kind::Herringbone, length: 2000.0, ..good }, "at most 12"),
        (Bond { kind: Kind::English, length: 10.0, height: 10.0, ..good }, "header"),
        (Bond { turned: f64::NAN, ..good }, "turned"),
        (Bond { kind: Kind::Herringbone, round, ..good }, "round"),
        (Bond { turned: 45.0, round, ..good }, "turned"),
        (Bond { round: Some(Round { inner: -1.0, rings: None }), ..good }, "inner"),
        (Bond { round: Some(Round { inner: 0.0, rings: Some(0) }), ..good }, "rings"),
    ] {
        let e = FillPattern::of_bond(b).check("x").unwrap_err();
        assert!(e.contains(says), "{e:?} doesn't say {says:?}");
    }
    let drafting = FillPattern { target: Target::Drafting, ..FillPattern::of_bond(good) };
    assert!(drafting.check("x").unwrap_err().contains("model pattern"));
    // The joint may be as wide as the unit, and a unit as small as there is: a wall of them is given up, not waited for.
    assert_eq!(FillPattern::of_bond(Bond { joint: 60.0, ..good }).check("x"), Ok(()));
    let small = FillPattern::of_bond(Bond::new(Kind::Running, 1.0, 1.0, 0.0));
    let wall = vec![P2(0.0, 0.0), P2(1e5, 0.0), P2(1e5, 1e4), P2(0.0, 1e4)];
    assert_eq!(small.check("x"), Ok(()));
    let all = (P2(-1e6, -1e6), P2(1e6, 1e6));
    assert_eq!(Ready::new(&small, 1.0, 0.1, false).drawn(&[wall], all, 50_000, (P2(0.0, 0.0), 0.0)), None);
}

fn run(s: &mut Session, id: &str, p: Value) -> Value {
    s.execute(id, &p).unwrap_or_else(|e| panic!("{id} {p}: {e}"))
}

#[test]
fn the_command_makes_a_bond_and_changes_what_it_is_told() {
    let mut s = Session::new();
    let bond = |s: &Session| s.model.fill_patterns["Brick"].bond;
    let made = run(
        &mut s,
        "fill_pattern",
        json!({"name": "Brick", "bond": {"kind": "running", "length": 215, "height": 65, "joint": 10, "shift": 0.25}}),
    );
    assert_eq!(made["pattern"]["bond"]["length"], 215.0, "{made}");
    assert_eq!((made["pattern"]["target"].as_str(), made["pattern"].get("tile")), (Some("model"), None));
    // A new size, and nothing else changes.
    run(&mut s, "fill_pattern", json!({"name": "Brick", "bond": {"height": 50}}));
    let b = bond(&s).unwrap();
    assert_eq!((b.height, b.length, b.shift), (50.0, 215.0, Some(0.25)));
    // Another kind drops what was the last one's alone, and null what is told to go.
    run(&mut s, "fill_pattern", json!({"name": "Brick", "bond": {"kind": "common", "every": 8, "joint": null}}));
    let b = bond(&s).unwrap();
    assert_eq!((b.kind, b.every, b.shift, b.joint), (Kind::Common, Some(8), None, 0.0));
    run(&mut s, "fill_pattern", json!({"name": "Brick", "bond": {"kind": "courses"}}));
    assert_eq!(bond(&s).unwrap().length, 0.0);
    // Lines, a tile and a bond take each other's place, and only one is given.
    let e = s.execute("fill_pattern", &json!({"name": "Brick", "lines": [], "bond": {"height": 5}})).unwrap_err();
    assert!(e.contains("one of them"), "{e}");
    run(&mut s, "fill_pattern", json!({"name": "Brick", "lines": [{"angle": 0, "spacing": 75}]}));
    assert_eq!((bond(&s), s.model.fill_patterns["Brick"].lines.len()), (None, 1));
    for (bad, says) in [
        (json!({"name": "Brick", "bond": {"height": 5}}), "kind"),
        (json!({"name": "B", "bond": {"kind": "running", "length": 200, "height": 60, "gap": 5}}), "gap"),
        (json!({"name": "B", "bond": {"kind": "running", "length": 200, "height": -60}}), "height"),
        (json!({"name": "B", "bond": 5}), "bond"),
        (json!({"name": "B", "target": "drafting", "bond": {"kind": "running", "length": 200, "height": 60}}), "model pattern"),
        (json!({"name": "B"}), "`bond`"),
    ] {
        let e = s.execute("fill_pattern", &bad).unwrap_err();
        assert!(e.contains(says), "{bad}: {e}");
    }
    assert!(!s.model.fill_patterns.contains_key("B"));
}

#[test]
fn a_plan_and_an_elevation_draw_a_wide_joint_as_two_edges_and_a_narrow_one_as_one_line() {
    let mut s = Session::new();
    run(&mut s, "fill_pattern", json!({"name": "Block", "bond": {"kind": "stack", "length": 390, "height": 190, "joint": 10}}));
    run(&mut s, "filled_region_type", json!({"name": "Block", "foreground": "Block"}));
    run(
        &mut s,
        "filled_region",
        json!({"type": "Block", "sketch":
        [[[0, 0], [4000, 0]], [[4000, 0], [4000, 4000]], [[4000, 4000], [0, 4000]], [[0, 4000], [0, 0]]]}),
    );
    run(&mut s, "material", json!({"name": "Block", "color": [180, 180, 180], "surface": "Block"}));
    run(
        &mut s,
        "type",
        json!({"category": "wall", "name": "Block", "layers": [{"function": "structure", "material": "Block", "thickness": 200}]}),
    );
    run(&mut s, "wall", json!({"points": [[4000, 9000], [0, 9000]], "type": "Block", "height": 3000}));
    let section = run(&mut s, "section", json!({"start": [0, 8000], "end": [4000, 8000]}))["id"].as_u64().unwrap();
    let level = s.model.levels()[0].0;
    let patterned = |d: &crate::render::Drawing| {
        let of = |(p, part): (&Prim, &Part)| match p {
            Prim::Line { pts, .. } if *part == Part::Pattern => pts.iter().map(|q| d.view.mm(*q)).collect(),
            _ => Vec::new(),
        };
        d.prims.iter().zip(&d.parts).map(of).filter(|l| !l.is_empty()).collect::<Vec<Vec<P2>>>()
    };
    // Where a course's joints are over its bed, 0 to 200, along an upright through a block's middle.
    let beds = |lines: &[Vec<P2>], x: f64| {
        let mut at: Vec<i64> = (lines.iter().flat_map(|l| l.windows(2)))
            .filter(|w| (w[0].1 - w[1].1).abs() < 1.0 && w[0].0.min(w[1].0) < x && w[0].0.max(w[1].0) > x)
            .map(|w| (w[0].1.rem_euclid(200.0)).round() as i64)
            .collect();
        at.sort_unstable();
        at.dedup();
        at
    };
    // By the view's scale, however far it is zoomed: 0.5 mm of paper is 10 at 1 : 20.
    for (scale, want) in [(20, vec![0, 190]), (21, vec![195])] {
        run(&mut s, "scale", json!({"view": "Level 1", "scale": scale}));
        run(&mut s, "scale", json!({"view": section, "scale": scale}));
        let view = View { angle: 0.0, scale: 0.4, cx: 2000.0, cy: 1000.0, width: 1200, height: 900 };
        assert_eq!(beds(&patterned(&crate::render::draw(&s.model, level, view)), 2200.0), want, "in plan at {scale}");
        let over = crate::render::section_picture_and_over(&s.model, section, view, view, &[]).1;
        assert_eq!(beds(&patterned(&over), 2200.0), want, "in elevation at {scale}");
    }
}

#[test]
fn a_bond_follows_a_line() {
    let mut s = Session::new();
    run(&mut s, "fill_pattern", json!({"name": "Brick", "bond": {"kind": "herringbone", "length": 200, "height": 100}}));
    run(&mut s, "filled_region_type", json!({"name": "Brick", "foreground": "Brick"}));
    let path = run(&mut s, "detail_line", json!({"start": [0, 0], "through": [2000, 600], "end": [4000, 0]}));
    let region = run(
        &mut s,
        "filled_region",
        json!({"type": "Brick", "sketch":
        [[[0, 0], [4000, 0]], [[4000, 0], [4000, 2000]], [[4000, 2000], [0, 2000]], [[0, 2000], [0, 0]]]}),
    );
    let id = |v: &Value| v["id"].as_u64().or_else(|| v["ids"][0].as_u64()).unwrap();
    run(&mut s, "pattern_along", json!({"id": id(&region), "line": id(&path)}));
    let level = s.model.levels()[0].0;
    let view = View { angle: 0.0, scale: 0.2, cx: 2000.0, cy: 1000.0, width: 1000, height: 600 };
    let d = crate::render::draw(&s.model, level, view);
    assert!(d.notes.is_empty(), "{:?}", d.notes);
    assert!(d.parts.iter().filter(|p| **p == Part::Pattern).count() > 100);
}

#[test]
fn a_file_with_a_bond_or_a_tile_of_a_kind_this_build_does_not_know_still_opens() {
    let mut s = Session::new();
    let bond = json!({"kind": "stack", "length": 200, "height": 60, "joint": 10});
    for name in ["Newer", "Both", "Plain", "Key"] {
        run(&mut s, "fill_pattern", json!({"name": name, "bond": bond}));
    }
    run(&mut s, "filled_region_type", json!({"name": "New wall", "foreground": "Newer"}));
    let mut v: Value = serde_json::from_str(&s.model.to_json().unwrap()).unwrap();
    v["fill_patterns"]["Newer"]["bond"]["kind"] = json!("monk");
    v["fill_patterns"]["Both"]["lines"] = json!([{"angle": 0, "spacing": 10}]);
    v["fill_patterns"]["Key"]["bond"]["colour"] = json!("red");
    v["fill_patterns"]["Gravel"]["tile"]["repeat"]["kind"] = json!("spiral");
    let (m, mut out) = crate::model::Model::read(&v.to_string()).unwrap();
    out.sort();
    assert_eq!(
        out,
        ["/fill_patterns/Both/lines", "/fill_patterns/Gravel/tile", "/fill_patterns/Key/bond/colour", "/fill_patterns/Newer/bond"]
    );
    assert_eq!(m.check(), Ok(()));
    assert!(m.fill_patterns["Newer"].is_solid() && m.fill_patterns["Gravel"].is_solid());
    assert_eq!(m.region_types["New wall"].foreground.as_deref(), Some("Newer"), "what is filled with it keeps it");
    for name in ["Both", "Plain", "Key"] {
        assert_eq!(m.fill_patterns[name], s.model.fill_patterns[name], "{name}");
    }
}

#[test]
fn the_common_sizes_can_be_laid_and_say_where_they_come_from() {
    let mut s = Session::new();
    let listed = run(&mut s, "fill_pattern", json!({}))["bond_sizes"].clone();
    assert_eq!(listed.as_array().unwrap().len(), 8);
    for x in sizes() {
        assert_eq!(FillPattern::of_bond(Bond::new(Kind::Running, x.length, x.height, x.joint)).check(&x.name), Ok(()));
        assert!(!x.source.is_empty());
    }
}

#[test]
fn from_the_centre_the_first_ring_holds_three_units_or_more() {
    for kind in Kind::ALL.into_iter().filter(|k| k.coursed()) {
        let from = |inner: f64| {
            let b = Bond { round: Some(Round { inner, rings: None }), ..Bond::new(kind, 200.0, 90.0, 10.0) };
            assert_eq!(FillPattern::of_bond(b).check("x"), Ok(()));
            b.made(false).1.unwrap().rings().unwrap().inner
        };
        // Three of 210 mm go round at 100 mm from the centre: the ring from 50.27 on.
        assert_eq!((from(0.0), from(60.0), from(1000.0)), (100.0, 60.0, 1000.0), "{kind:?}");
    }
}

#[test]
fn units_too_big_for_a_pattern_are_refused_in_their_own_words() {
    let e = Bond::new(Kind::Stack, 90_000.0, 60_000.0, 20_000.0).check("x").unwrap_err();
    assert!(e.contains("its units and their joints are too big") && e.contains("110000 mm"), "{e}");
}
