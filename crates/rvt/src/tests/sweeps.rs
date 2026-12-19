//! Wall sweeps: rebuilt as BIMCraft's own on the wall they run along, their profile cut from the solid Revit draws, or brought in as
//! that solid with the reason.
//!
//! Revit's solid is made here the round-trip way: the sweep a BIMCraft model builds on the imported wall, its triangles written as
//! the sweep's graphics (a mesh, feet). The import must come back with that sweep.

use std::collections::BTreeMap;

use super::walls::{base, import, straight, walls};
use crate::project_fixture::{NameEntry, Project, Rec, V, ginfo, graphics_block, root, tree_bytes};
use bimcraft_core::family::sketch::{FormCurve, FormLine};
use bimcraft_core::family::{Category, Expr, Family};
use bimcraft_core::geom::P2;
use bimcraft_core::model::{Element, Model};
use bimcraft_core::view3d::P3;
use bimcraft_core::walls::sweeps::{SweepFace, SweepReturns, WallSweep, preview};

const CORNICES: i64 = -2_000_181;
const PROFILES: i64 = -2_003_000;

/// A profile family of one type, `name`, its outline the ring `corners` (mm, +x out of the face, +y up).
fn profile(name: &str, corners: &[[f64; 2]]) -> Family {
    let n = corners.len();
    let lines = (0..n)
        .map(|k| {
            let (p, q) = (corners[k], corners[(k + 1) % n]);
            FormLine {
                id: Default::default(),
                guid: Default::default(),
                curve: FormCurve::Line { start: [Expr::Number(p[0]), Expr::Number(p[1])], end: [Expr::Number(q[0]), Expr::Number(q[1])], turn: None },
                axis: false,
            }
        })
        .collect();
    Family { category: Category::Profile, profile: lines, types: BTreeMap::from([(name.to_string(), BTreeMap::new())]), ..Default::default() }
}

/// An L: 150 out at the bottom for 50 up, then 60 out up to 200.
const ELL: [[f64; 2]; 6] = [[0.0, 0.0], [150.0, 0.0], [150.0, 50.0], [60.0, 50.0], [60.0, 200.0], [0.0, 200.0]];

fn sweep(face: SweepFace, height: f64, offset: f64, flip: bool, (start_offset, end_offset): (f64, f64)) -> WallSweep {
    WallSweep {
        id: Default::default(),
        guid: Default::default(),
        profile: "Cornice".into(),
        type_name: "Cornice".into(),
        face,
        height,
        offset,
        flip,
        material: String::new(),
        returns: SweepReturns::default(),
        vertical: false,
        along: 0.0,
        start_offset,
        end_offset,
    }
}

/// The wall project (wall 100) and, in its import, the model and the wall's id: what the sweeps are built on.
fn project() -> (Project, Model, bimcraft_core::model::Id) {
    let mut p = base(2024);
    straight(&mut p, 100, false);
    let i = import(&p);
    let [(wall, _)] = walls(&i)[..] else { panic!("{:?}", i.skipped) };
    let mut m = i.model.clone();
    m.families.insert("Cornice".into(), profile("Cornice", &ELL));
    (p, m, wall)
}

/// Writes triangles `tris` (mm, the project's axes) as element `id`'s graphics, a mesh in feet, and the sweep's record naming `refs`.
fn drawn(p: &mut Project, id: u32, tris: &[[P3; 3]], refs: &[u64]) {
    let feet: Vec<[f32; 3]> = tris.iter().flatten().map(|v| v.map(|c| (c / 304.8) as f32)).collect();
    let mut b = [f64::INFINITY, f64::INFINITY, f64::INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY];
    for v in &feet {
        for k in 0..3 {
            b[k] = b[k].min(f64::from(v[k]));
            b[k + 3] = b[k + 3].max(f64::from(v[k]));
        }
    }
    let points = V::Counted(feet.iter().map(|p| V::Seq(p.iter().map(|v| V::F32(*v)).collect())).collect());
    let facets = V::Counted((0..tris.len()).map(|k| V::Seq((0..3).map(|j| V::U16((3 * k + j) as u16)).collect())).collect());
    let mut objects = crate::project_fixture::Objects::new();
    objects.insert(2, root(id, vec![V::Own(3, "GPolyMesh")], b, b));
    objects.insert(3, ("GPolyMesh", vec![ginfo(0), V::Inline("FloatMesh", vec![points, facets])]));
    p.recs.push(Rec::new(id, CORNICES).at(b, refs));
    p.graphics.extend(graphics_block(id, &tree_bytes(&objects)));
}

fn sweeps_of(i: &bimcraft_core::import::Imported) -> Vec<&WallSweep> {
    i.model
        .elements
        .values()
        .filter_map(|e| match e {
            Element::Wall(w) => Some(w.sweeps.iter()),
            _ => None,
        })
        .flatten()
        .collect()
}

fn components(i: &bimcraft_core::import::Imported) -> usize {
    i.model.elements.values().filter(|e| matches!(e, Element::Component(_))).count()
}

fn outline(f: &Family, t: &str) -> Vec<P2> {
    let r = f.profile_regions(t, &Default::default()).unwrap();
    let [region] = &r[..] else { panic!("{r:?}") };
    region.outer.clone()
}

/// Whether two rings have the same corners, wherever each starts and whichever way it runs.
fn same_corners(a: &[P2], b: &[[f64; 2]]) -> bool {
    let mut a: Vec<(i64, i64)> = a.iter().map(|p| ((p.0 * 10.0).round() as i64, (p.1 * 10.0).round() as i64)).collect();
    let mut b: Vec<(i64, i64)> = b.iter().map(|p| ((p[0] * 10.0).round() as i64, (p[1] * 10.0).round() as i64)).collect();
    a.sort_unstable();
    b.sort_unstable();
    a == b
}

#[test]
fn a_straight_sweep_along_one_wall_comes_in_as_that_walls_sweep_its_profile_cut_from_its_shape() {
    for face in [SweepFace::Exterior, SweepFace::Interior] {
        let (mut p, m, wall) = project();
        let want = sweep(face, 1000.0, 0.0, false, (0.0, 0.0));
        drawn(&mut p, 300, &preview(&m, wall, &want), &[100, 800]);
        p.names.push(NameEntry { id: 800, name: "Cornice".into(), category: PROFILES });
        let i = import(&p);
        assert!(i.model.check().is_ok(), "{:?}", i.model.check());
        let [s] = sweeps_of(&i)[..] else { panic!("{face:?}: {:?}", i.skipped) };
        assert_eq!((s.face, s.flip, s.type_name.as_str()), (face, false, "Cornice"), "{s:?}");
        assert_eq!((s.height, s.offset, s.start_offset, s.end_offset), (1000.0, 0.0, 0.0, 0.0), "{s:?}");
        assert!(same_corners(&outline(&i.model.families[&s.profile], &s.type_name), &ELL));
        assert_eq!(i.model.families[&s.profile].category, Category::Profile);
        // Not a component as well.
        assert_eq!(components(&i), 0, "{:?}", i.skipped);
        let notes = i.skipped.join("\n");
        assert!(notes.contains("1 wall sweep: comes in as a wall sweep on its wall"), "{notes}");
    }
}

#[test]
fn a_sweep_off_its_face_short_of_its_ends_comes_in_so() {
    let (mut p, m, wall) = project();
    let want = sweep(SweepFace::Exterior, 2400.0, 25.0, false, (600.0, 1200.0));
    drawn(&mut p, 300, &preview(&m, wall, &want), &[100, 800]);
    p.names.push(NameEntry { id: 800, name: "Cornice".into(), category: PROFILES });
    let i = import(&p);
    let [s] = sweeps_of(&i)[..] else { panic!("{:?}", i.skipped) };
    assert_eq!((s.height, s.offset, s.start_offset, s.end_offset), (2400.0, 25.0, 600.0, 1200.0), "{s:?}");
}

#[test]
fn a_mirrored_sweep_of_a_profile_already_made_is_that_profile_flipped_and_an_unnamed_one_is_named_by_its_id() {
    let (mut p, m, wall) = project();
    let one = sweep(SweepFace::Exterior, 500.0, 0.0, false, (0.0, 0.0));
    let two = sweep(SweepFace::Exterior, 2000.0, 0.0, true, (0.0, 0.0));
    let three = sweep(SweepFace::Interior, 500.0, 0.0, false, (0.0, 0.0));
    drawn(&mut p, 300, &preview(&m, wall, &one), &[100, 800]);
    drawn(&mut p, 301, &preview(&m, wall, &two), &[100, 800]);
    drawn(&mut p, 302, &preview(&m, wall, &three), &[100]);
    p.names.push(NameEntry { id: 800, name: "Cornice".into(), category: PROFILES });
    let i = import(&p);
    assert!(i.model.check().is_ok(), "{:?}", i.model.check());
    let got = sweeps_of(&i);
    assert_eq!(got.len(), 3, "{:?}", i.skipped);
    let by_height = |h: f64, face: SweepFace| got.iter().find(|s| s.height == h && s.face == face).copied();
    let (Some(a), Some(b), Some(c)) = (by_height(500.0, SweepFace::Exterior), by_height(2000.0, SweepFace::Exterior), by_height(500.0, SweepFace::Interior))
    else {
        panic!("{got:?}")
    };
    assert_eq!((a.profile.as_str(), a.flip), ("Cornice", false));
    assert_eq!((b.profile.as_str(), b.flip, b.offset), ("Cornice", true, 0.0), "{b:?}");
    assert_eq!(c.profile, "Revit sweep profile 302");
    let profiles = i.model.families.values().filter(|f| f.category == Category::Profile).count();
    assert_eq!(profiles, 2);
}

#[test]
fn a_sweep_whose_shape_its_rebuilt_sweep_isnt_comes_in_as_its_shape_with_the_reason() {
    // Returns at both ends: the cut gives its profile, but the sweep rebuilt without returns doesn't hold what Revit's does.
    let (mut p, m, wall) = project();
    let mut returned = sweep(SweepFace::Exterior, 1000.0, 0.0, false, (600.0, 600.0));
    returned.returns = SweepReturns { start: true, end: true, ..Default::default() };
    drawn(&mut p, 300, &preview(&m, wall, &returned), &[100, 800]);
    // One that names no wall.
    let plain = sweep(SweepFace::Exterior, 1500.0, 0.0, false, (0.0, 0.0));
    drawn(&mut p, 301, &preview(&m, wall, &plain), &[800]);
    p.names.push(NameEntry { id: 800, name: "Cornice".into(), category: PROFILES });
    let i = import(&p);
    assert!(i.model.check().is_ok(), "{:?}", i.model.check());
    assert!(sweeps_of(&i).is_empty(), "{:?}", sweeps_of(&i));
    assert_eq!(components(&i), 2, "{:?}", i.skipped);
    let notes = i.skipped.join("\n");
    assert!(notes.contains("isn't rebuilt as a wall sweep, the sweep rebuilt from it doesn't"), "{notes}");
    assert!(notes.contains("isn't rebuilt as a wall sweep, its host wall isn't named"), "{notes}");
    assert!(notes.contains("comes in with its shape"), "{notes}");
    // No profile family is left over from the one that fell back.
    assert!(i.model.families.values().all(|f| f.category != Category::Profile), "{:?}", i.model.families.keys().collect::<Vec<_>>());
}

#[test]
fn a_sweeps_material_is_the_one_its_lists_name() {
    let (mut p, m, wall) = project();
    drawn(&mut p, 300, &preview(&m, wall, &sweep(SweepFace::Exterior, 1000.0, 0.0, false, (0.0, 0.0))), &[100, 800, 700]);
    p.names.push(NameEntry { id: 800, name: "Cornice".into(), category: PROFILES });
    let i = import(&p);
    let [s] = sweeps_of(&i)[..] else { panic!("{:?}", i.skipped) };
    assert_eq!(s.material, "Brick");
    assert!(i.model.check().is_ok(), "{:?}", i.model.check());
}

#[test]
fn reveals_are_listed_as_not_read_yet() {
    let mut p = base(2024);
    straight(&mut p, 100, false);
    p.recs.push(Rec::new(300, -2_000_182).at([0.0, 0.3, 3.0, 20.0, 0.4, 3.2], &[100]));
    let i = import(&p);
    let notes = i.skipped.join("\n");
    assert!(notes.contains("1 reveal left out, reveals aren't read yet"), "{notes}");
}

#[test]
fn hostile_sweep_shapes_never_panic_and_what_comes_in_checks_out() {
    let (mut p, m, wall) = project();
    let good = preview(&m, wall, &sweep(SweepFace::Exterior, 1000.0, 0.0, false, (0.0, 0.0)));
    // Half its triangles (an open shell), one squashed flat, and one far off.
    drawn(&mut p, 300, &good[..good.len() / 2], &[100, 800]);
    let flat: Vec<[P3; 3]> = good.iter().map(|t| t.map(|v| [v[0], v[1], 1000.0])).collect();
    drawn(&mut p, 301, &flat, &[100, 800]);
    let far: Vec<[P3; 3]> = good.iter().map(|t| t.map(|v| [v[0] + 1e5, v[1], v[2]])).collect();
    drawn(&mut p, 302, &far, &[100, 800, 100, 300, 4_000_000_000]);
    let i = import(&p);
    assert!(i.model.check().is_ok(), "{:?}", i.model.check());
    super::sweep(&p, 0x5eed, 60, |i, _| {
        assert!(i.model.check().is_ok());
    });
}
