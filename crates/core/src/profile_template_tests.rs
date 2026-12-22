//! New profile families from a template (`family` with `template`), as Revit's profile templates start one: a blank one,
//! and ones whose notes say where the host, the wall, the mullion's centre, the rail or the tread is. The notes are text,
//! which a sweep's section never draws, and no template draws an outline.

use serde_json::{Value, json};

use crate::engine::Session;
use crate::family::{Expr, Family, PROFILE_TEMPLATES};
use crate::ids::Id;

fn num(e: &Expr) -> f64 {
    match e {
        Expr::Number(x) => *x,
        _ => f64::NAN,
    }
}

fn run(s: &mut Session, c: &str, p: Value) -> Value {
    s.execute(c, &p).unwrap_or_else(|e| panic!("{c} {p}: {e}"))
}

fn err(s: &mut Session, c: &str, p: Value) -> String {
    match s.execute(c, &p) {
        Ok(r) => panic!("{c} {p} should have been refused, and did {r}"),
        Err(e) => e,
    }
}

fn notes(f: &Family) -> Vec<String> {
    f.symbols.iter().filter_map(|s| s.text.as_ref()).map(|l| l.value.clone()).collect()
}

#[test]
fn each_template_starts_a_profile_family_with_no_outline_and_its_own_notes() {
    let mut s = Session::new();
    for (i, template) in PROFILE_TEMPLATES.iter().enumerate() {
        let name = format!("P{i}");
        run(&mut s, "family", json!({"name": name, "template": template}));
        let f = &s.model.families[&name];
        assert!(f.is_profile(), "{template}");
        assert!(f.profile.is_empty(), "{template} draws no outline");
        assert!(f.symbols.iter().all(|s| s.text.is_some()), "{template}: only notes, no lines a section would draw");
        assert!(f.planes.iter().all(|p| p.datum()), "{template}: its planes are the centre planes");
    }
    assert!(notes(&s.model.families["P0"]).is_empty(), "Profile is blank");
    let hosted = notes(&s.model.families["P1"]);
    assert_eq!(hosted.iter().filter(|n| *n == "Host Face").count(), 2, "{hosted:?}");
    assert_eq!(hosted.iter().filter(|n| *n == "Host").count(), 2, "{hosted:?}");
    let mullion = notes(&s.model.families["P2"]);
    for n in ["Center of Mullion", "Interior", "Exterior"] {
        assert!(mullion.iter().any(|m| m == n), "{n} in {mullion:?}");
    }
    assert!(mullion.iter().any(|m| m.contains("panels")), "{mullion:?}");
    // No note so long that the view fitted to them shrinks them: the others' notes are short.
    assert!(mullion.iter().all(|m| m.chars().count() <= 20), "{mullion:?}");
    let rail = notes(&s.model.families["P3"]);
    assert_eq!(rail, ["Rail Centerline", "Rail Top"]);
    let reveal = notes(&s.model.families["P4"]);
    assert_eq!(reveal.iter().filter(|n| *n == "Wall Face").count(), 2, "{reveal:?}");
    assert_eq!(reveal.iter().filter(|n| *n == "Wall").count(), 2, "{reveal:?}");
    let nosing = notes(&s.model.families["P5"]);
    for n in ["Tread Surface", "Riser Face"] {
        assert!(nosing.iter().any(|m| m == n), "{n} in {nosing:?}");
    }
    assert!(nosing.iter().any(|m| m.contains("quadrant")), "{nosing:?}");
}

#[test]
fn the_host_is_left_of_a_hosted_profiles_face_and_the_wall_right_of_a_reveals() {
    let mut s = Session::new();
    run(&mut s, "family", json!({"name": "H", "template": "Profile - Hosted"}));
    run(&mut s, "family", json!({"name": "R", "template": "profile - reveal"}));
    let x_of = |f: &Family, note: &str| -> Vec<f64> {
        f.symbols.iter().filter_map(|s| s.text.as_ref()).filter(|l| l.value == note).map(|l| num(&l.at[0])).collect()
    };
    let (h, r) = (&s.model.families["H"], &s.model.families["R"]);
    assert!(x_of(h, "Host").iter().all(|x| *x < 0.0), "{:?}", x_of(h, "Host"));
    assert!(x_of(r, "Wall").iter().all(|x| *x > 0.0), "{:?}", x_of(r, "Wall"));
    // The nosing's note sits in the quadrant it names: below the tread, in front of the riser, which the
    // stair reads to the right of the origin.
    run(&mut s, "family", json!({"name": "N", "template": "Profile - Stair Nosing"}));
    let n = &s.model.families["N"];
    let note = n.symbols.iter().filter_map(|s| s.text.as_ref()).find(|l| l.value.contains("quadrant")).unwrap();
    assert!(num(&note.at[0]) > 0.0 && num(&note.at[1]) < 0.0, "{note:?}");
}

#[test]
fn a_template_is_for_a_new_profile_only() {
    let mut s = Session::new();
    let e = err(&mut s, "family", json!({"name": "X", "template": "Profile - Gutter"}));
    assert!(e.contains("Profile - Hosted") && e.contains("Profile - Stair Nosing"), "{e}");
    run(&mut s, "family", json!({"name": "X", "template": "Profile"}));
    let e = err(&mut s, "family", json!({"name": "X", "template": "Profile - Rail"}));
    assert!(e.contains("already"), "{e}");
    let e = err(&mut s, "family", json!({"name": "Y", "template": "Profile", "category": "furniture"}));
    assert!(e.contains("profile"), "{e}");
    let e = err(&mut s, "family", json!({"name": "Y", "template": 3}));
    assert!(e.contains("template"), "{e}");
    assert!(!s.model.families.contains_key("Y"));
}

#[test]
fn a_profile_drawn_from_a_template_sweeps_and_its_notes_stay_out_of_the_section() {
    let mut s = Session::new();
    run(
        &mut s,
        "family",
        json!({"name": "Casing", "template": "Profile - Hosted", "types": {"A": {}},
        "profile": [{"start": [0, 0], "end": [20, 0]}, {"start": [20, 0], "end": [20, 80]},
                    {"start": [20, 80], "end": [0, 80]}, {"start": [0, 80], "end": [0, 0]}]}),
    );
    let f = &s.model.families["Casing"];
    assert_eq!(f.profile.len(), 4);
    assert_eq!(notes(f).len(), 4, "the notes kept");
    let w = run(&mut s, "wall", json!({"points": [[0, 0], [0, 4000]], "height": 3000}))["ids"][0].as_u64().unwrap() as Id;
    run(&mut s, "wall_sweep", json!({"walls": [w], "profile": "Casing", "type": "A", "height": 900}));
    assert!(!s.model.wall(w).unwrap().sweeps.is_empty());
    let lines = crate::walls::sweeps::symbolic(&s.model, w, crate::geom::P2(-2000.0, 2000.0), crate::geom::P2(1.0, 0.0), None);
    assert!(lines.is_empty(), "notes are never drawn in a section: {lines:?}");
}

#[test]
fn the_family_editor_starts_a_template_as_the_command_does() {
    for template in PROFILE_TEMPLATES {
        let f = crate::family::profile::template_family(template).unwrap();
        let mut s = Session::new();
        run(&mut s, "family", json!({"name": "P", "template": template}));
        let made = &s.model.families["P"];
        assert_eq!(notes(&f), notes(made), "{template}");
        assert!(f.is_profile() && f.types.contains_key("Standard") && made.types.contains_key("Standard"), "{template}");
    }
}

/// The profiles a dialog's New starts from build at the sizes given, stand where their origin asks, and follow their
/// parameters; one with no size is refused.
#[test]
fn the_profiles_to_start_from_stand_where_what_they_shape_has_them() {
    use crate::family::profile as p;
    let bounds = |f: &Family| {
        let regions = f.profile_regions("A", &Default::default()).unwrap();
        let points: Vec<crate::geom::P2> = regions.iter().flat_map(|r| r.outer.clone()).collect();
        let of = |g: fn(f64, f64) -> f64, from: f64, y: bool| {
            (points.iter().map(|q| if y { q.1 } else { q.0 }).fold(from, g) * 100.0).round() / 100.0
        };
        [of(f64::min, f64::MAX, false), of(f64::min, f64::MAX, true), of(f64::max, f64::MIN, false), of(f64::max, f64::MIN, true)]
    };
    assert_eq!(bounds(&p::rail_starter("A", false, 40.0, 60.0).unwrap()), [-20.0, -60.0, 20.0, 0.0], "hung from the rail's top");
    assert_eq!(bounds(&p::rail_starter("A", true, 50.0, 0.0).unwrap()), [-25.0, -50.0, 25.0, 0.0]);
    assert_eq!(bounds(&p::fascia_starter("A", 19.0, 184.0).unwrap()), [0.0, -184.0, 19.0, 0.0], "out from the roof's edge");
    assert_eq!(bounds(&p::mullion_starter("A", 50.0, 150.0).unwrap()), [-25.0, -75.0, 25.0, 75.0]);
    assert_eq!(
        bounds(&p::nosing_starter("A", 25.0, 38.0).unwrap()),
        [0.0, -38.0, 25.0, 0.0],
        "in front of the riser, under the tread's top"
    );
    assert_eq!(bounds(&p::nosing_starter("A", 10.0, 38.0).unwrap()), [0.0, -38.0, 10.0, 0.0], "square where it is too short to be round");
    let cove = p::cove_starter("A", 20.0).unwrap();
    assert_eq!(bounds(&cove), [0.0, -20.0, 20.0, 0.0]);
    // Hollow: less than the triangle between its ends.
    let area: f64 = cove.profile_regions("A", &Default::default()).unwrap().iter().map(|r| r.area()).sum();
    assert!(area > 0.0 && area < 200.0, "{area}");
    assert!(p::fascia_starter("A", 0.0, 184.0).is_err() && p::cove_starter("A", f64::NAN).is_err());
}
