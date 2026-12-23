//! Surface patterns in sections and elevations: walls and roofs show their materials' patterns as lines of the drawing over
//! the picture, in the plane of each face, hidden behind whatever is nearer.

use serde_json::{Value, json};

use crate::component_paint_tests::run;
use crate::engine::Session;
use crate::geom::P2;
use crate::ids::Id;
use crate::render::{self, Drawing, Part, Prim, View};

/// A project whose `Brick` has a surface of lines, 100 mm apart, level and upright, and `Plaster` none; wall type `Clad` is
/// 100 of Brick outside 100 of Plaster.
fn clad() -> Session {
    let mut s = Session::new();
    let lines = json!([{"angle": 0, "spacing": 100}, {"angle": 90, "spacing": 200}]);
    run(&mut s, "fill_pattern", json!({"name": "Courses", "target": "model", "lines": lines}));
    run(&mut s, "material", json!({"name": "Brick", "color": [180, 90, 70], "surface": "Courses"}));
    run(&mut s, "material", json!({"name": "Plaster", "color": [230, 230, 230]}));
    let layers = json!([{"function": "finish", "material": "Brick", "thickness": 100}, {"function": "structure", "material": "Plaster", "thickness": 100}]);
    run(&mut s, "type", json!({"category": "wall", "name": "Clad", "layers": layers}));
    s
}

fn wall(s: &mut Session, from: [f64; 2], to: [f64; 2]) -> Id {
    let made = run(s, "wall", json!({"points": [from, to], "type": "Clad", "height": 3000}));
    s.model.elements.iter().rev().find(|(_, e)| e.category() == "wall").map(|(id, _)| *id).unwrap_or_else(|| panic!("{made}"))
}

/// A section looking north from y = -3000, its line from x = 0: a drawing point is the model's (x, z).
fn from_south(s: &mut Session) -> Id {
    run(s, "section", json!({"start": [0, -3000], "end": [9000, -3000]}))["id"].as_u64().unwrap()
}

const VIEW: View = View { angle: 0.0, scale: 0.1, cx: 4500.0, cy: 2000.0, width: 1000, height: 700 };

fn drawn(s: &Session, section: Id) -> Drawing {
    render::section_picture_and_over(&s.model, section, VIEW, VIEW, &[]).1
}

/// The pattern lines of element `id`, as model points of the drawing.
fn lines(d: &Drawing, id: Id) -> Vec<[P2; 2]> {
    let of = |((p, part), owner): ((&Prim, &Part), &Option<Id>)| match p {
        Prim::Line { pts, .. } if *part == Part::Pattern && *owner == Some(id) => {
            assert_eq!(pts.len(), 2, "a straight line is one stroke");
            Some([d.view.mm(pts[0]), d.view.mm(pts[1])])
        }
        _ => None,
    };
    d.prims.iter().zip(&d.parts).zip(&d.owners).filter_map(of).collect()
}

fn level(l: &&[P2; 2]) -> bool {
    (l[0].1 - l[1].1).abs() < 0.5
}

fn ends(l: &[P2; 2]) -> (f64, f64) {
    (l[0].0.min(l[1].0), l[0].0.max(l[1].0))
}

#[test]
fn a_wall_shows_its_outer_layers_pattern_in_an_elevation_and_none_from_its_plain_side() {
    let mut s = clad();
    // Its exterior is to the left of start to end: south.
    let id = wall(&mut s, [7000.0, 0.0], [1000.0, 0.0]);
    let south = from_south(&mut s);
    let north = run(&mut s, "section", json!({"start": [9000, 3000], "end": [0, 3000]}))["id"].as_u64().unwrap();
    let d = drawn(&s, south);
    let all = lines(&d, id);
    let courses: Vec<_> = all.iter().filter(level).collect();
    assert!((29..=31).contains(&courses.len()), "{}", courses.len());
    for l in &courses {
        assert!((l[0].1 / 100.0 - (l[0].1 / 100.0).round()).abs() < 0.01, "a course's height: {l:?}");
        let (a, b) = ends(l);
        assert!((a - 1000.0).abs() < 1.0 && (b - 7000.0).abs() < 1.0, "from end to end of the wall, exactly: {l:?}");
    }
    let joints = all.iter().filter(|l| !level(l)).count();
    assert!((29..=31).contains(&joints), "{joints}");
    assert!(lines(&drawn(&s, north), id).is_empty(), "its plaster side has no pattern");
}

#[test]
fn what_is_nearer_hides_a_walls_pattern_and_an_opening_leaves_it_out() {
    let mut s = clad();
    let id = wall(&mut s, [7000.0, 0.0], [1000.0, 0.0]);
    run(&mut s, "window", json!({"host": id, "at": [3000, 0], "width": 1000, "height": 1000, "sill": 1000}));
    run(&mut s, "wall", json!({"points": [[5000, -1000], [6000, -1000]], "height": 1500}));
    let south = from_south(&mut s);
    let d = drawn(&s, south);
    let near = |z: f64| {
        let mut out: Vec<(f64, f64)> = lines(&d, id).iter().filter(level).filter(|l| (l[0].1 - z).abs() < 1.0).map(ends).collect();
        out.sort_by(|a, b| a.0.total_cmp(&b.0));
        out
    };
    let whole = near(2800.0);
    assert!(whole.len() == 1 && (whole[0].1 - 7000.0).abs() < 1.0, "over both: {whole:?}");
    let low = near(500.0);
    assert!(low.len() == 2 && (low[0].1 - 5000.0).abs() < 25.0 && (low[1].0 - 6000.0).abs() < 25.0, "behind the low wall: {low:?}");
    let sill = near(1600.0);
    assert!(sill.len() == 2 && sill[0].1 < 2600.0 && sill[1].0 > 3400.0, "either side of the window: {sill:?}");
}

#[test]
fn paint_wins_over_the_layer() {
    let mut s = clad();
    let id = wall(&mut s, [7000.0, 0.0], [1000.0, 0.0]);
    let south = from_south(&mut s);
    run(&mut s, "paint", json!({"id": id, "face": "exterior", "material": "Plaster"}));
    assert!(lines(&drawn(&s, south), id).is_empty());
    let first = id;
    let id = wall(&mut s, [1000.0, 500.0], [7000.0, 500.0]);
    run(&mut s, "delete", json!({"ids": [first]}));
    assert!(lines(&drawn(&s, south), id).is_empty(), "its plaster faces south");
    run(&mut s, "paint", json!({"id": id, "face": "interior", "material": "Brick"}));
    assert!(!lines(&drawn(&s, south), id).is_empty());
}

#[test]
fn a_turned_walls_pattern_is_foreshortened_and_its_courses_stay_level_with_its_neighbours() {
    let mut s = clad();
    let straight = wall(&mut s, [3000.0, 0.0], [1000.0, 0.0]);
    let turned = wall(&mut s, [7000.0, 4000.0], [3000.0, 0.0]);
    let south = from_south(&mut s);
    let d = drawn(&s, south);
    let heights = |id: Id| {
        let mut z: Vec<i64> = lines(&d, id).iter().filter(level).map(|l| l[0].1.round() as i64).collect();
        z.dedup();
        z
    };
    assert_eq!(heights(straight), heights(turned));
    let mut x: Vec<f64> = lines(&d, turned).iter().filter(|l| !level(l)).map(|l| l[0].0).collect();
    x.sort_by(f64::total_cmp);
    for w in x.windows(2) {
        assert!((w[1] - w[0] - 200.0 * 45.0_f64.to_radians().cos()).abs() < 0.5, "{w:?}");
    }
    assert!(x.len() > 20, "{}", x.len());
}

#[test]
fn two_walls_in_line_share_their_joints() {
    let mut s = clad();
    let a = wall(&mut s, [3050.0, 0.0], [1000.0, 0.0]);
    let b = wall(&mut s, [7000.0, 0.0], [3050.0, 0.0]);
    let south = from_south(&mut s);
    let d = drawn(&s, south);
    for id in [a, b] {
        let joints: Vec<f64> = lines(&d, id).iter().filter(|l| !level(l)).map(|l| l[0].0).collect();
        assert!(joints.len() > 8, "{joints:?}");
        assert!(joints.iter().all(|x| (x / 200.0 - (x / 200.0).round()).abs() < 0.01), "{joints:?}");
    }
}

#[test]
fn a_roof_shows_level_courses_as_far_apart_as_its_slope_makes_them_and_a_slabs_edge_none() {
    let mut s = clad();
    let layer = json!([{"function": "finish", "material": "Brick", "thickness": 200}]);
    run(&mut s, "type", json!({"category": "roof", "name": "Shingled", "layers": layer}));
    run(&mut s, "type", json!({"category": "floor", "name": "Tiled", "layers": layer}));
    let boundary = json!([[1000, 0], [7000, 0], [7000, 4000], [1000, 4000]]);
    let roof = run(&mut s, "roof", json!({"boundary": boundary, "type": "Shingled", "slope": 30, "overhang": 0}))["id"].as_u64().unwrap();
    let floor = run(&mut s, "floor", json!({"boundary": boundary, "type": "Tiled"}))["id"].as_u64().unwrap();
    let south = from_south(&mut s);
    let d = drawn(&s, south);
    let mut z: Vec<f64> = lines(&d, roof).iter().filter(level).map(|l| l[0].1).collect();
    z.sort_by(f64::total_cmp);
    z.dedup_by(|a, b| (*a - *b).abs() < 0.5);
    assert!(z.len() > 10, "{z:?}");
    for w in z.windows(2) {
        assert!((w[1] - w[0] - 50.0).abs() < 0.5, "100 up a slope of 30 degrees is 50 in height: {w:?}");
    }
    let eave = s
        .model
        .elements
        .get(roof)
        .and_then(|e| if let crate::model::Element::Roof(r) = e { Some(s.model.roof_eave_height(r)) } else { None });
    // The first course lies at the eave's top edge, the lowest of the face, and the next 50 over it.
    let from = z[0] - eave.unwrap();
    assert!((0.0..=300.0).contains(&from), "from the eave: {from}");
    assert!(lines(&d, floor).is_empty(), "a slab's edge isn't its top");
}

#[test]
fn a_views_override_replaces_the_pattern_and_the_cut_is_drawn_over_it() {
    let mut s = clad();
    let id = wall(&mut s, [7000.0, 0.0], [1000.0, 0.0]);
    wall(&mut s, [4000.0, 0.0], [4000.0, -4000.0]);
    let south = from_south(&mut s);
    let d = drawn(&s, south);
    let last = d.parts.iter().rposition(|p| *p == Part::Pattern);
    let first = d.parts.iter().position(|p| *p == Part::Cut);
    let ours = d.owners.iter().zip(&d.parts).rposition(|(o, p)| *o == Some(id) && *p == Part::Pattern);
    assert!(last.is_some() && ours.is_some() && first.is_some(), "a pattern and a cut");
    assert!(ours < first, "the pattern lies under the cut: {ours:?} {first:?}");
    run(&mut s, "fill_pattern", json!({"name": "Wide", "target": "model", "lines": [{"angle": 0, "spacing": 500}]}));
    let front = json!({"pattern": "Wide", "color": [255, 0, 0]});
    run(&mut s, "graphics", json!({"view": south, "elements": {id.to_string(): {"projection": {"foreground": front}}}}));
    let d = drawn(&s, south);
    let red = |(p, o): (&Prim, &Option<Id>)| matches!(p, Prim::Line { color: render::Rgb(255, 0, 0), .. } if *o == Some(id));
    let n = d.prims.iter().zip(&d.owners).filter(|x| red(*x)).count();
    assert!((5..=14).contains(&n), "{n}");
    assert_eq!(lines(&d, id).len(), n, "in place of the material's");
    let none = json!({"pattern": null, "color": [0, 0, 0]});
    run(&mut s, "graphics", json!({"view": south, "elements": {id.to_string(): {"projection": {"foreground": none}}}}));
    assert!(lines(&drawn(&s, south), id).is_empty(), "hidden in this view");
}

#[test]
fn pattern_lines_take_halftone_pick_as_their_element_and_go_when_too_fine() {
    let mut s = clad();
    let id = wall(&mut s, [7000.0, 0.0], [1000.0, 0.0]);
    let south = from_south(&mut s);
    let colours = |d: &Drawing| -> Vec<render::Rgb> {
        let of = |((p, part), o): ((&Prim, &Part), &Option<Id>)| match p {
            Prim::Line { color, .. } if *part == Part::Pattern && *o == Some(id) => Some(*color),
            _ => None,
        };
        d.prims.iter().zip(&d.parts).zip(&d.owners).filter_map(of).collect()
    };
    let d = drawn(&s, south);
    let plain = colours(&d);
    // On a course, away from the wall's edges.
    let (x, y) = d.view.px(P2(3050.0, 1500.0));
    assert_eq!(d.pick((x, y), 2.0), Some(id));
    run(&mut s, "graphics", json!({"view": south, "elements": {id.to_string(): {"halftone": true}}}));
    let faded = colours(&drawn(&s, south));
    assert!(faded.len() == plain.len() && faded[0] != plain[0], "{:?} {:?}", faded[0], plain[0]);
    // Lines 100 apart, at a hundredth of a pixel a millimetre, are a pixel apart; at less, none.
    let far = View { scale: 0.005, ..VIEW };
    let d = render::section_picture_and_over(&s.model, south, far, far, &[]).1;
    assert!(lines(&d, id).is_empty());
}

/// A view's override gives a pattern to a face whose material has none, or that has no material, and to nothing else of it.
#[test]
fn a_views_override_reaches_a_plain_wall_and_one_of_no_material() {
    let mut s = clad();
    let plain = wall(&mut s, [1000.0, 0.0], [4000.0, 0.0]);
    run(&mut s, "wall", json!({"points": [[7000, 0], [4500, 0]], "height": 3000}));
    let bare = *s.model.elements.iter().rev().find(|(_, e)| e.category() == "wall").unwrap().0;
    let south = from_south(&mut s);
    let d = drawn(&s, south);
    assert!(lines(&d, plain).is_empty() && lines(&d, bare).is_empty());
    let front = json!({"pattern": "Courses", "color": [255, 0, 0]});
    run(&mut s, "graphics", json!({"view": south, "categories": {"wall": {"projection": {"foreground": front}}}}));
    let d = drawn(&s, south);
    assert!(lines(&d, plain).len() > 20 && lines(&d, bare).len() > 20, "{} {}", lines(&d, plain).len(), lines(&d, bare).len());
}

/// However thin what is nearer is, a course stops at it: here two posts a pixel or two wide.
#[test]
fn a_thin_post_in_front_cuts_the_courses() {
    let mut s = clad();
    let id = wall(&mut s, [7000.0, 0.0], [1000.0, 0.0]);
    for x in [3000.0, 5000.0] {
        run(&mut s, "wall", json!({"points": [[x, -1000], [x, -1015]], "height": 3000}));
    }
    let south = from_south(&mut s);
    // 200 of wall thickness is two pixels at this scale.
    let view = View { scale: 0.01, width: 200, height: 100, ..VIEW };
    run(&mut s, "fill_pattern", json!({"name": "Courses", "target": "model", "lines": [{"angle": 0, "spacing": 1000}]}));
    let d = render::section_picture_and_over(&s.model, south, view, view, &[]).1;
    let courses: Vec<_> = lines(&d, id).into_iter().filter(|l| (l[0].1 - 2000.0).abs() < 1.0).map(|l| ends(&l)).collect();
    assert_eq!(courses.len(), 3, "{courses:?}");
}

/// A drawn tile's curves come round a corner of what hides them whole, in its own pen, and the picture is as it was.
#[test]
fn a_drawn_tile_keeps_its_pens_and_the_picture_is_untouched() {
    let mut s = clad();
    let id = wall(&mut s, [7000.0, 0.0], [1000.0, 0.0]);
    let south = from_south(&mut s);
    let before = render::section_picture(&s.model, south, VIEW, &[]).unwrap();
    let scale: Value = json!([{"kind": "line", "curve": {"start": [0, 200], "end": [400, 200], "arc": 180}, "pen": 5}]);
    let tile = json!({"repeat": {"kind": "grid", "across": [400, 0], "up": [200, 200]}, "marks": scale});
    run(&mut s, "fill_pattern", json!({"name": "Scales", "target": "model", "tile": tile}));
    run(&mut s, "material", json!({"name": "Brick", "surface": "Scales"}));
    let after = render::section_picture(&s.model, south, VIEW, &[]).unwrap();
    assert!(before.rgba == after.rgba, "the pattern is lines, not pixels");
    let d = drawn(&s, south);
    let pens: Vec<_> = (0..d.prims.len()).filter(|i| d.owners[*i] == Some(id) && d.parts[*i] == Part::Pattern).map(|i| d.pens[i]).collect();
    assert!(pens.len() > 50 && pens.iter().all(|p| *p == pens[0] && p.is_some_and(|p| p != crate::pen::Pen::FINE)), "{}", pens.len());
}

/// The card's scene names the same faces, by plane, so its picture shows the same patterns.
#[test]
fn a_card_can_draw_a_patterned_elevation() {
    let mut s = clad();
    wall(&mut s, [7000.0, 0.0], [1000.0, 0.0]);
    let south = from_south(&mut s);
    let work = render::SectionWork::new(&s.model);
    assert!(render::section_card_cancellable(&s.model, &work, south, &|| false).is_some());
}

/// The desktop repaints one overlay for each selection: its pattern lines are kept while the picture's faces are, and another
/// picture's are its own.
#[test]
fn an_overlay_draws_its_kept_pattern_lines_as_it_first_did_and_another_pictures_afresh() {
    let mut s = clad();
    let id = wall(&mut s, [7000.0, 0.0], [1000.0, 0.0]);
    let south = from_south(&mut s);
    let north = run(&mut s, "section", json!({"start": [9000, 3000], "end": [0, 3000]}))["id"].as_u64().unwrap();
    let work = render::SectionWork::new(&s.model);
    let picture = |of: Id| render::section_picture_with(&s.model, &work, of, VIEW, &[]).unwrap();
    let overlay = render::SectionOverlay::new(&s.model, &work, south, VIEW);
    let mut shown = picture(south);
    let first = lines(&overlay.draw(&s.model, Some(&shown)), id);
    assert_eq!(first, lines(&drawn(&s, south), id));
    assert!(!first.is_empty());
    shown.retint_section(&[(id, render::Rgb(0, 90, 200))]);
    assert_eq!(first, lines(&overlay.draw(&s.model, Some(&shown)), id), "a selection moves none");
    assert!(lines(&overlay.draw(&s.model, Some(&picture(north))), id).is_empty(), "the plain side shows none");
    assert_eq!(first, lines(&overlay.draw(&s.model, Some(&shown)), id), "nor does a picture between");
}

/// How long the patterns of the project at `BIMCRAFT_TIMING` take in its first elevation, or a brick house's: run in release or
/// not, with `--ignored --nocapture`.
#[test]
#[ignore = "times a patterned elevation, by hand"]
fn a_patterned_elevation_timed() {
    use std::time::Instant;
    let mut s = Session::new();
    let path = std::env::var("BIMCRAFT_TIMING").unwrap();
    s.execute("open", &json!({"path": path})).unwrap();
    let m = &s.model;
    let id = m.elements.iter().find(|(_, e)| matches!(e, crate::model::Element::Elevation(_))).map(|(id, _)| *id).unwrap();
    let ms = |t: Instant| t.elapsed().as_secs_f64() * 1e3;
    let view = render::section_fit(m, id, 1600, 1000);
    let work = render::SectionWork::new(m);
    for (what, view) in [("fitted", view), ("close", View { scale: view.scale * 4.0, ..view })] {
        let picture = render::section_picture_with(m, &work, id, view, &[]).unwrap();
        let overlay = render::SectionOverlay::new(m, &work, id, view);
        let t = Instant::now();
        let bare = overlay.draw_cancellable(m, None, &|| false).unwrap();
        let plain = ms(t);
        let t = Instant::now();
        let d = overlay.draw_cancellable(m, Some(&picture), &|| false).unwrap();
        let patterned = ms(t);
        let t = Instant::now();
        overlay.draw_cancellable(m, Some(&picture), &|| false).unwrap();
        let again = ms(t);
        let t = Instant::now();
        d.pick((800.0, 700.0), 4.0);
        let first = ms(t);
        let t = Instant::now();
        d.pick((820.0, 700.0), 4.0);
        let lines = d.prims.len() - bare.prims.len();
        println!(
            "{what}: {lines} pattern lines; drawing {plain:.1} ms without, {patterned:.1} with, {again:.1} again; first pick {first:.2}, next {:.3}",
            ms(t)
        );
    }
}

/// A quarter turn of radius 3000 about (4000, 1000), bulging south, its exterior out.
fn bay(s: &mut Session) -> Id {
    let r = 3000.0 * 0.5_f64.sqrt();
    let (west, east) = ([4000.0 - r, 1000.0 - r], [4000.0 + r, 1000.0 - r]);
    let made = run(s, "wall", json!({"points": [east, west], "arc": -90, "type": "Clad", "height": 3000}));
    s.model.elements.iter().rev().find(|(_, e)| e.category() == "wall").map(|(id, _)| *id).unwrap_or_else(|| panic!("{made}"))
}

#[test]
fn a_curved_walls_courses_are_level_with_its_neighbours_and_its_joints_as_far_apart_round_it() {
    let mut s = clad();
    let id = bay(&mut s);
    let straight = wall(&mut s, [1800.0, 0.0], [200.0, 0.0]);
    let south = from_south(&mut s);
    let d = drawn(&s, south);
    let all = lines(&d, id);
    let courses: Vec<_> = all.iter().filter(level).collect();
    assert!((29..=31).contains(&courses.len()), "{}: one stroke each", courses.len());
    // Its outer face's ends: the radius is its middle's and half its 200 mm.
    let half = 3100.0 * 0.5_f64.sqrt();
    for l in &courses {
        assert!((l[0].1 / 100.0 - (l[0].1 / 100.0).round()).abs() < 0.01, "a course's height: {l:?}");
        let (a, b) = ends(l);
        assert!((a - (4000.0 - half)).abs() < 2.0 && (b - (4000.0 + half)).abs() < 2.0, "from end to end: {l:?}");
    }
    assert!(lines(&d, straight).iter().any(|l| level(&l)), "the wall beside it has the same");
    let mut angles: Vec<f64> = all.iter().filter(|l| !level(l)).map(|l| ((l[0].0 - 4000.0) / 3100.0).asin()).collect();
    angles.sort_by(f64::total_cmp);
    let want = 200.0 / 3100.0;
    assert!((23..=25).contains(&angles.len()), "{} joints", angles.len());
    for w in angles.windows(2) {
        assert!((w[1] - w[0] - want).abs() < 0.002, "{:?} round it, not {want}", w[1] - w[0]);
    }
    assert!((angles[angles.len() - 1] - std::f64::consts::FRAC_PI_4 + want).abs() < want + 0.002, "from its start, the east end");
}

#[test]
fn a_turrets_joints_stop_where_it_turns_away_and_its_inside_counts_its_own() {
    let mut s = clad();
    // A half circle bulging south, seen from outside, and one opening south, seen from inside, painted there.
    let half = |s: &mut Session, from: [f64; 2], to: [f64; 2], arc: f64| {
        run(s, "wall", json!({"points": [from, to], "arc": arc, "type": "Clad", "height": 3000}));
        s.model.elements.iter().rev().find(|(_, e)| e.category() == "wall").map(|(id, _)| *id).unwrap()
    };
    let out = half(&mut s, [4000.0, 0.0], [1000.0, 0.0], -180.0);
    let within = half(&mut s, [8000.0, 0.0], [5000.0, 0.0], 180.0);
    let south = from_south(&mut s);
    let d = drawn(&s, south);
    for (id, middle, radius) in [(out, 2500.0, 1600.0), (within, 6500.0, 1400.0)] {
        let all = lines(&d, id);
        let courses: Vec<_> = all.iter().filter(level).collect();
        assert!((29..=31).contains(&courses.len()), "{}", courses.len());
        assert!(courses.iter().all(|l| ends(l).1 - ends(l).0 > 2.0 * radius - 40.0), "courses run to its edge: {:?}", courses[0]);
        let mut across: Vec<f64> = all.iter().filter(|l| !level(l)).map(|l| (l[0].0 - middle) / radius).collect();
        across.sort_by(f64::total_cmp);
        assert!(across.len() > 12 && across.iter().all(|x| x.abs() < 0.999), "{across:?}");
        for w in across.windows(2) {
            assert!(
                (w[1].asin() - w[0].asin() - 200.0 / radius).abs() < 0.02,
                "{} apart, not {}",
                w[1].asin() - w[0].asin(),
                200.0 / radius
            );
        }
    }
}

#[test]
fn a_curved_wall_draws_on_a_card_and_takes_a_course_lined_up_in_an_elevation() {
    let mut s = clad();
    let id = bay(&mut s);
    let south = from_south(&mut s);
    let work = render::SectionWork::new(&s.model);
    assert!(render::section_card_cancellable(&s.model, &work, south, &|| false).is_some());
    let up = json!([[3000, 200], [5000, 200]]);
    run(&mut s, "align_pattern", json!({"view": south, "id": id, "line": up, "to": [4000, 233]}));
    let d = drawn(&s, south);
    let all = lines(&d, id);
    assert!(all.iter().filter(level).all(|l| ((l[0].1 - 33.0) / 100.0 - ((l[0].1 - 33.0) / 100.0).round()).abs() < 0.01));
    let joint = json!([[4000, 200], [4000, 300]]);
    let e = s.execute("align_pattern", &json!({"view": south, "id": id, "line": joint, "to": [4100, 0]})).unwrap_err();
    assert!(e.contains("curved"), "{e}");
    // Close to, only what is in the picture is worked out.
    let near = View { scale: 2.0, cx: 4000.0, cy: 1500.0, ..VIEW };
    let d = render::section_picture_and_over(&s.model, south, near, near, &[]).1;
    assert!(d.notes.is_empty() && (3..=8).contains(&lines(&d, id).iter().filter(level).count()), "{:?}", d.notes);
}
