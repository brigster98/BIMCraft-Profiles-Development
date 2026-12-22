//! Tags drawn by an annotation family, and the size tag: 3'-0" x 5'-0" as 3⁰5⁰.

use serde_json::{Value, json};

use crate::engine::Session;
use crate::family::size_tag::NAME;
use crate::model::Id;
use crate::render::{PAPER, Prim, draw, plan_fit};
use crate::size_text::{backgrounds, feet_inches, layout};
use crate::text::{LETTERING, Placed, TextType};

fn run(s: &mut Session, id: &str, p: Value) -> Value {
    s.execute(id, &p).unwrap_or_else(|e| panic!("{id}: {e}"))
}

fn id(v: &Value) -> u64 {
    v["id"].as_u64().or_else(|| v["ids"][0].as_u64()).unwrap_or_else(|| panic!("no id in {v}"))
}

/// A type of a door or a window, `width` by `height`.
fn size(s: &mut Session, category: &str, name: &str, width: f64, height: f64) {
    run(s, "type", json!({"category": category, "name": name, "width": width, "height": height}));
}

/// A wall with a door 3'-0" x 7'-0" and a window 2'-10" x 5'-2", in feet and inches.
fn house() -> (Session, u64, u64) {
    let mut s = Session::new();
    run(&mut s, "units", json!({"length": "ft-in"}));
    let wall = id(&run(&mut s, "wall", json!({"points": [[0, 0], [8000, 0]]})));
    size(&mut s, "door", "3070", 914.4, 2133.6);
    size(&mut s, "window", "21052", 863.6, 1574.8);
    let door = id(&run(&mut s, "door", json!({"wall": wall, "offset": 2000, "type": "3070"})));
    let window = id(&run(&mut s, "window", json!({"wall": wall, "offset": 5000, "type": "21052"})));
    (s, door, window)
}

fn text_of(s: &mut Session, tag: u64) -> String {
    let all = run(s, "elements", json!({"category": "tag"}));
    let one = all["elements"].as_array().unwrap().iter().find(|e| e["id"] == tag).unwrap();
    one["text"].as_str().unwrap_or_default().to_string()
}

#[test]
fn a_length_is_feet_and_raised_inches_and_never_a_wrong_whole_inch() {
    let inches = |i: f64| feet_inches(i * 25.4);
    assert_eq!(inches(36.0), "3⁰");
    assert_eq!(inches(34.0), "2¹⁰");
    assert_eq!(inches(132.0), "11⁰");
    assert_eq!(inches(142.0), "11¹⁰");
    assert_eq!(inches(11.0), "0¹¹");
    assert_eq!(inches(36.75), "3⁰⁻³⁄⁴");
    assert_eq!(inches(33.4375), "2⁹⁻⁷⁄¹⁶");
    for bad in [0.0, -5.0, f64::NAN, f64::INFINITY, 1e300] {
        assert_eq!(feet_inches(bad), "?");
    }
}

fn ink(c: &Placed, size: f64) -> [f64; 4] {
    let (mut b, half) = ([f64::MAX, f64::MAX, f64::MIN, f64::MIN], f64::from(c.shape.stroke) / 2.0);
    for (x, y) in c.shape.strokes.iter().flatten() {
        let (x, y) = (f64::from(*x), f64::from(*y));
        b = [b[0].min(x - half), b[1].min(y), b[2].max(x + half), b[3].max(y)];
    }
    let k = size * c.scale;
    [c.x + b[0] * k, c.rise * size + b[1] * k, c.x + b[2] * k, c.rise * size + b[3] * k]
}

#[test]
fn inches_are_small_and_raised_and_the_gaps_are_from_ink_to_ink() {
    let t = TextType { font: LETTERING.into(), size: 2.0, ..TextType::default() };
    let feet = 2.0 / 0.7;
    // 2'-10" x 11'-11", and a word under it.
    let l = layout(&t, "2¹⁰11¹¹\nMAIN 5");
    let c = &l.lines[0].chars;
    let b: Vec<[f64; 4]> = c.iter().map(|c| ink(c, 2.0)).collect();
    let near = |a: f64, b: f64| assert!((a - b).abs() < 1e-3, "{a} is not {b}");
    near(b[0][3] - b[0][1], feet);
    near(b[1][3] - b[1][1], 2.0);
    near(b[1][1], 0.27 * feet);
    near(b[1][0] - b[0][2], 0.15 * feet);
    near(b[2][0] - b[1][2], 0.15 * 2.0);
    near(b[3][0] - b[2][2], 0.25 * feet);
    near(b[4][0] - b[3][2], 0.15 * feet);
    near(b[5][0] - b[4][2], 0.15 * feet);
    near(b[6][0] - b[5][2], 0.15 * 2.0);
    assert!(l.lines[1].chars.iter().all(|c| c.scale == 1.0 && c.rise == 0.0), "a digit of a word is no foot");
    // Two boxes, which meet.
    let boxes = backgrounds(&l);
    assert_eq!(boxes.len(), 2);
    near(boxes[0][3], boxes[1][1]);
    // A higher line's taller feet push the ones under them down.
    assert!(l.lines[1].top > 1.6 * 2.0 && l.lines[1].baseline - 2.0 > l.lines[0].baseline);
}

#[test]
fn a_size_tag_shows_its_doors_and_windows_sizes_with_the_comments_under_them() {
    let (mut s, door, window) = house();
    let tags = run(&mut s, "tag", json!({"family": NAME}));
    let tags: Vec<u64> = tags["ids"].as_array().unwrap().iter().filter_map(Value::as_u64).collect();
    assert_eq!(tags.len(), 2);
    let (a, b) = (text_of(&mut s, tags[0]), text_of(&mut s, tags[1]));
    assert_eq!([a, b], ["3⁰7⁰", "2¹⁰5²"]);
    run(&mut s, "parameter", json!({"name": "Comments", "kind": "text", "categories": ["door", "window"]}));
    run(&mut s, "modify", json!({"id": door, "params": {"Comments": "MAIN ENTRY"}}));
    assert_eq!(text_of(&mut s, tags[0]), "3⁰7⁰\nMAIN ENTRY");
    assert_eq!(text_of(&mut s, tags[1]), "2¹⁰5²", "no second line where there's nothing to say");
    // The unit's nominal size is read before the opening's, where the project has one.
    run(&mut s, "parameter", json!({"name": "Nominal Width", "kind": "length", "categories": ["door", "window"]}));
    run(&mut s, "modify", json!({"id": window, "params": {"Nominal Width": 838.2}}));
    assert_eq!(text_of(&mut s, tags[1]), "2⁹5²");
    // One tag's own words.
    run(&mut s, "modify", json!({"id": tags[1], "family": {"family": NAME, "params": {"Comments": "EGRESS"}}}));
    assert_eq!(text_of(&mut s, tags[1]), "2⁹5²\nEGRESS");
}

#[test]
fn a_metric_project_reads_millimetres_and_what_has_no_size_a_question_mark() {
    let mut s = Session::new();
    let wall = id(&run(&mut s, "wall", json!({"points": [[0, 0], [8000, 0]]})));
    size(&mut s, "door", "D", 900.0, 2100.0);
    let door = id(&run(&mut s, "door", json!({"wall": wall, "offset": 2000, "type": "D"})));
    let tag = id(&run(&mut s, "tag", json!({"id": door, "family": NAME})));
    assert_eq!(text_of(&mut s, tag), "900 x 2100");
    let tag = id(&run(&mut s, "tag", json!({"id": wall, "family": NAME})));
    assert!(text_of(&mut s, tag).starts_with("? x "), "a wall has a height but no width: never the family's own number");
}

#[test]
fn the_background_is_the_labels_own_and_a_tag_is_picked_by_its_lettering() {
    let (mut s, door, _) = house();
    let tag = run(&mut s, "tag", json!({"id": door, "family": NAME, "leader": true, "offset": [0, 1500]}));
    let tag = id(&tag) as Id;
    let papers = |s: &Session| {
        let level = s.model.levels()[0].0;
        let d = draw(&s.model, level, plan_fit(&s.model, level, 1200, 900, false));
        let own: Vec<usize> = d.owners.iter().enumerate().filter(|(_, o)| **o == Some(tag)).map(|(i, _)| i).collect();
        assert!(!own.is_empty(), "it is drawn: {:?}", d.notes);
        own.into_iter().filter(|i| matches!(d.prims[*i], Prim::Fill { color, .. } if color == PAPER)).count()
    };
    assert_eq!(papers(&s), 1);
    let mut f = serde_json::to_value(&s.model.families[NAME]).unwrap();
    f["symbols"][0]["text"].as_object_mut().unwrap().remove("background");
    let symbols = f["symbols"].clone();
    run(&mut s, "family", json!({"name": NAME, "symbols": symbols}));
    assert_eq!(papers(&s), 0);
}

#[test]
fn a_tag_refuses_a_family_it_cant_be_drawn_by_and_one_in_use_stays() {
    let (mut s, door, _) = house();
    for (p, why) in [
        (json!({"id": door, "family": "Nothing"}), "there's no family `Nothing`"),
        (json!({"id": door, "family": 7}), "family"),
        (json!({"id": door, "family": NAME, "label": "Mark"}), "not both"),
        (json!({"id": door, "family": {"family": NAME, "type": "X"}}), "no type `X`"),
        (json!({"id": door, "family": {"family": NAME, "params": {"X": "1"}}}), "no parameter `X`"),
        (json!({"id": door, "family": {"family": NAME, "bindings": {"Comments": "{Mark}"}}}), "bindings"),
    ] {
        let e = s.execute("tag", &p).unwrap_err();
        assert!(e.contains(why), "{p}: {e}");
    }
    assert!(!s.model.families.contains_key(NAME), "a tag refused leaves no family behind");
    // A length's format on a text.
    run(&mut s, "tag", json!({"id": door, "family": NAME}));
    let mut f = serde_json::to_value(&s.model.families[NAME]).unwrap();
    f["symbols"][0]["text"]["parts"][3]["format"] = json!("feet_inches");
    let symbols = f["symbols"].clone();
    let e = s.execute("family", &json!({"name": NAME, "symbols": symbols})).unwrap_err();
    assert!(e.contains("format is for a length"), "{e}");
}

#[test]
fn a_ticked_vent_is_said_before_the_comments_from_the_windows_own_family_too() {
    let (mut s, _, window) = house();
    let tag = id(&run(&mut s, "tag", json!({"id": window, "family": NAME})));
    run(&mut s, "parameter", json!({"name": "Vent", "kind": "yesno", "categories": ["window"]}));
    assert_eq!(text_of(&mut s, tag), "2¹⁰5²", "unset is no");
    run(&mut s, "modify", json!({"id": window, "params": {"Vent": true}}));
    assert_eq!(text_of(&mut s, tag), "2¹⁰5²\nVENT", "alone, with no space after it to put it off centre");
    run(&mut s, "parameter", json!({"name": "Comments", "kind": "text", "categories": ["window"]}));
    run(&mut s, "modify", json!({"id": window, "params": {"Comments": "DH"}}));
    assert_eq!(text_of(&mut s, tag), "2¹⁰5²\nVENT DH");
    run(&mut s, "modify", json!({"id": window, "params": {"Vent": false}}));
    assert_eq!(text_of(&mut s, tag), "2¹⁰5²\nDH");
}

#[test]
fn a_window_familys_own_parameters_are_read_too() {
    let (mut s, _, _) = house();
    run(
        &mut s,
        "family",
        json!({"name": "Double Hung", "category": "window", "types": {"A": {}, "B": {"Comments": "TRIPLE DH", "Nominal Width": 762}},
            "parameters": [{"name": "Width", "value": 863.6}, {"name": "Height", "value": 1574.8}, {"name": "Sill Height", "value": 900},
                {"name": "Nominal Width", "value": 914.4}, {"name": "Comments", "kind": "text", "value": "DH"},
                {"name": "Vent", "kind": "yesno", "instance": true, "value": true}],
            "forms": [{"profile": [[-400, -40], [400, -40], [400, 40], [-400, 40]], "from": 0, "to": 40, "material": ""}]}),
    );
    let window = id(&run(&mut s, "window", json!({"at": [6500, 0], "family": "Double Hung", "type": "A"})));
    let tag = id(&run(&mut s, "tag", json!({"id": window, "family": NAME})));
    assert_eq!(text_of(&mut s, tag), "3⁰5²\nVENT DH");
    run(&mut s, "modify", json!({"id": window, "type": "B", "params": {"Vent": false}}));
    assert_eq!(text_of(&mut s, tag), "2⁶5²\nTRIPLE DH");
}

#[test]
fn a_label_the_element_has_no_field_for_is_refused_by_the_elements_number() {
    let (mut s, door, _) = house();
    let e = s.execute("tag", &json!({"id": door, "label": "Size"})).unwrap_err();
    assert!(e.contains(&format!("door {door} has no field `Size`")), "{e}");
}
