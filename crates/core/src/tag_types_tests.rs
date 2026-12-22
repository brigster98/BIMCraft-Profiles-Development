//! Tag types: what they say, how they draw, and where their tags stand.
use crate::engine::Session;
use crate::geom::P2;
use crate::model::{Element, Id, Tag};
use crate::render::{self, Prim};
use serde_json::{Value, json};

fn run(s: &mut Session, command: &str, params: Value) -> Value {
    s.execute(command, &params).unwrap_or_else(|e| panic!("{command}: {e}"))
}

fn tag(s: &Session, id: u64) -> Tag {
    match s.model.elements.get(id) {
        Some(Element::Tag(t)) => t.clone(),
        other => panic!("{id} is no tag: {other:?}"),
    }
}

/// A wall 4 m long with door D-101 in it, and their ids.
fn door(s: &mut Session) -> (u64, u64) {
    let wall = run(s, "wall", json!({"points": [[0, 0], [4000, 0]]}))["ids"][0].as_u64().unwrap();
    let door = run(s, "door", json!({"wall": wall, "offset": 2000, "mark": "D-101"}))["id"].as_u64().unwrap();
    (wall, door)
}

fn placed(s: &mut Session, host: u64, kind: &str) -> u64 {
    run(s, "tag", json!({"ids": [host], "type": kind}))["ids"][0].as_u64().unwrap()
}

/// What element `id` draws in the first level's plan.
fn prims(s: &Session, id: u64) -> Vec<Prim> {
    let level = s.model.levels()[0].0;
    let d = render::plan(&s.model, level, 1200, 900);
    d.prims.iter().zip(&d.owners).filter(|(_, o)| **o == Some(id as Id)).map(|(p, _)| p.clone()).collect()
}

#[test]
fn a_tag_of_a_type_says_its_parts_with_their_words_and_leaves_out_what_has_no_value() {
    let mut s = Session::new();
    let (_, d) = door(&mut s);
    run(&mut s, "parameter", json!({"name": "Comments", "categories": ["door"]}));
    run(
        &mut s,
        "tag_type",
        json!({"name": "Door Full", "of": "door", "parts": [
            {"parameter": "Mark", "prefix": "NO. ", "break": true},
            {"parameter": "Comments", "prefix": "(", "suffix": ")", "break": true},
            {"parameter": "Width"}, {"parameter": "Height", "prefix": "x "}]}),
    );
    let t = placed(&mut s, d, "Door Full");
    assert_eq!(s.model.tag_text(&tag(&s, t)), "NO. D-101\n900 x 2100");
    run(&mut s, "modify", json!({"id": d, "params": {"Comments": "EXISTING"}}));
    assert_eq!(s.model.tag_text(&tag(&s, t)), "NO. D-101\n(EXISTING)\n900 x 2100");
    // Nothing to say at all is a question, as in a tag of no type.
    run(&mut s, "tag_type", json!({"name": "Said", "of": "door", "parts": [{"parameter": "Comments", "prefix": "("}]}));
    run(&mut s, "modify", json!({"id": d, "params": {"Comments": ""}}));
    run(&mut s, "modify", json!({"id": t, "type": "Said"}));
    assert_eq!(s.model.tag_text(&tag(&s, t)), "?");
}

#[test]
fn a_new_type_draws_what_a_tag_of_no_type_draws() {
    for (what, kind) in [("door", "Door Tag"), ("wall", "Wall Tag")] {
        let mut s = Session::new();
        let (w, d) = door(&mut s);
        let host = if what == "door" { d } else { w };
        run(&mut s, "tag_type", json!({"name": kind, "of": what}));
        let plain = run(&mut s, "tag", json!({"ids": [host], "type": null}))["ids"][0].as_u64().unwrap();
        let before = prims(&s, plain);
        assert!(!before.is_empty());
        run(&mut s, "modify", json!({"id": plain, "type": kind}));
        assert_eq!(tag(&s, plain).offset, None, "it stood where tags go, so it holds no place of its own");
        let after = prims(&s, plain);
        assert!(after.len() == before.len() && after.iter().zip(&before).all(|(a, b)| a.same_as(b)), "{what}");
    }
}

#[test]
fn an_unmoved_tag_stands_where_its_type_puts_it_whatever_happens_to_its_host() {
    let mut s = Session::new();
    let (w, d) = door(&mut s);
    run(&mut s, "tag_type", json!({"name": "Door Tag", "of": "door"}));
    let t = placed(&mut s, d, "Door Tag");
    let head = |s: &Session| s.model.tag_head(&tag(s, t)).unwrap().1;
    let thin = head(&s);
    run(&mut s, "type", json!({"category": "wall", "name": "Thick", "thickness": 600}));
    run(&mut s, "modify", json!({"id": w, "type": "Thick"}));
    assert!((head(&s).1 - thin.1).abs() > 100.0, "a thicker wall pushes it out: {:?} {thin:?}", head(&s));
    // Moved with its door, it still holds nothing; so does its copy, and its mirror image.
    run(&mut s, "move", json!({"ids": [w, d, t], "by": [1000, 500]}));
    assert_eq!(tag(&s, t).offset, None);
    let made = run(&mut s, "copy", json!({"ids": [w, d, t], "by": [0, 5000]}));
    let copy = made["ids"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(Value::as_u64)
        .find(|id| matches!(s.model.elements.get(*id), Some(Element::Tag(_))));
    assert_eq!(tag(&s, copy.unwrap()).offset, None);
    // Moved alone it stays where it is put, and `offset: null` puts it back.
    let from = head(&s);
    run(&mut s, "move", json!({"ids": [t], "by": [300, 700]}));
    assert!(head(&s).dist(from + P2(300.0, 700.0)) < 0.1, "{:?}", head(&s));
    assert!(tag(&s, t).offset.is_some());
    run(&mut s, "modify", json!({"id": t, "offset": null}));
    assert_eq!((tag(&s, t).offset, head(&s)), (None, from));
    // A tag of no type holds its own, as it always did.
    run(&mut s, "modify", json!({"id": t, "type": null}));
    assert_eq!(tag(&s, t).offset, Some(s.model.tag_offset(d as Id)));
}

#[test]
fn a_tag_type_draws_its_shape_and_background_in_its_text_type() {
    let mut s = Session::new();
    let (_, d) = door(&mut s);
    let text = s.model.text_types.keys().next().cloned().unwrap();
    run(&mut s, "text_type", json!({"name": "Tag Text", "like": text, "size": 5, "color": "#ff0000"}));
    run(&mut s, "tag_type", json!({"name": "Round", "of": "door", "shape": "circle", "text_type": "Tag Text"}));
    let t = placed(&mut s, d, "Round");
    let drawn = prims(&s, t);
    assert!(matches!(&drawn[0], Prim::Fill { rings, .. } if rings[0].len() == 48), "paper behind it");
    assert!(drawn.iter().any(|p| matches!(p, Prim::Line { closed: true, pts, .. } if pts.len() == 48)));
    assert!(drawn.iter().any(|p| matches!(p, Prim::Text { layout, .. } if layout.size == 5.0)));
    // However near the plan is seen, it is as big as any other lettering of 5 mm.
    let level = s.model.levels()[0].0;
    for wide in [300, 1200, 2400] {
        let d = render::plan(&s.model, level, wide, wide);
        let k = d.prims.iter().zip(&d.owners).find_map(|(p, o)| match p {
            Prim::Text { frame, .. } if *o == Some(t as Id) => Some(frame.k),
            _ => None,
        });
        assert!((k.unwrap() - d.k * crate::sheet::DENSITY as f32).abs() < 1e-3, "{wide}: {k:?} at {}", d.k);
    }
    run(&mut s, "tag_type", json!({"name": "Round", "background": "clear", "shape": "none"}));
    let drawn = prims(&s, t);
    assert!(drawn.iter().all(|p| matches!(p, Prim::Text { .. })), "its words alone");
    assert!(s.execute("text_type", &json!({"name": "Tag Text", "delete": true})).unwrap_err().contains("Round"));
}

#[test]
fn a_type_is_for_one_category_and_goes_only_when_no_tag_is_of_it() {
    let mut s = Session::new();
    let (w, d) = door(&mut s);
    let no = |s: &mut Session, c: &str, p: Value, says: &str| {
        let before = s.model.clone();
        let e = s.execute(c, &p).unwrap_err();
        assert!(e.contains(says), "{e}");
        assert!(*before == *s.model);
    };
    no(&mut s, "tag_type", json!({"name": "X"}), "needs `of`");
    no(&mut s, "tag_type", json!({"name": "X", "of": "grid"}), "no tags of `grid`");
    no(&mut s, "tag_type", json!({"name": "X", "of": "door", "parts": []}), "1 to 32");
    no(&mut s, "tag_type", json!({"name": "X", "of": "door", "parts": [{"parameter": "Nope"}]}), "no field `Nope`");
    no(&mut s, "tag_type", json!({"name": "X", "of": "door", "text_type": "Nope"}), "no text type `Nope`");
    no(&mut s, "tag_type", json!({"name": "X", "of": "door", "shape": "star"}), "star");
    run(&mut s, "tag_type", json!({"name": "Door Tag", "of": "door"}));
    no(&mut s, "tag", json!({"ids": [w], "type": "Door Tag"}), "is for a door");
    no(&mut s, "tag", json!({"ids": [d], "type": "Door Tag", "label": "Width"}), "not both");
    no(&mut s, "tag", json!({"ids": [d], "type": "Nope"}), "no tag type `Nope`");
    // Without ids, every one of its category that has no tag.
    let ids = run(&mut s, "tag", json!({"type": "Door Tag"}))["ids"].clone();
    let t = ids[0].as_u64().unwrap();
    assert_eq!((ids.as_array().unwrap().len(), tag(&s, t).host), (1, s.model.guid(d as Id)));
    no(&mut s, "modify", json!({"id": t, "label": "Width", "type": "Door Tag 2"}), "Door Tag 2");
    no(&mut s, "tag_type", json!({"name": "Door Tag", "delete": true}), "another type first");
    no(&mut s, "tag_type", json!({"name": "Door Tag", "of": "window"}), "stays for a door");
    run(&mut s, "tag_type", json!({"name": "Door Tag", "rename": "Doors"}));
    assert_eq!(tag(&s, t).type_name.as_deref(), Some("Doors"));
    run(&mut s, "delete", json!({"ids": [t]}));
    run(&mut s, "tag_type", json!({"name": "Doors", "delete": true}));
    assert!(!s.model.tag_types.contains_key("Doors"));
}

#[test]
fn a_project_parameter_a_tag_type_shows_is_followed_and_kept_and_all_of_it_is_saved() {
    let mut s = Session::new();
    let (_, d) = door(&mut s);
    run(&mut s, "parameter", json!({"name": "Rating", "categories": ["door"]}));
    run(&mut s, "modify", json!({"id": d, "params": {"Rating": "60 MIN"}}));
    run(&mut s, "tag_type", json!({"name": "Fire", "of": "door", "parts": [{"parameter": "Rating"}]}));
    let t = placed(&mut s, d, "Fire");
    run(&mut s, "parameter", json!({"name": "Rating", "rename": "Fire Rating"}));
    assert_eq!(s.model.tag_text(&tag(&s, t)), "60 MIN");
    let e = s.execute("parameter", &json!({"name": "Fire Rating", "delete": true})).unwrap_err();
    assert!(e.contains("Fire"), "{e}");
    let path = std::env::temp_dir().join(format!("bimcraft-tag-types-{}.bimc", std::process::id()));
    run(&mut s, "save", json!({"path": path}));
    let mut again = Session::new();
    run(&mut again, "open", json!({"path": path}));
    let _ = std::fs::remove_file(&path);
    assert_eq!(again.model.tag_types, s.model.tag_types);
    assert_eq!(tag(&again, t), tag(&s, t));
}

#[test]
fn a_new_project_tags_each_kind_with_its_default_type() {
    let mut s = Session::new();
    let (w, d) = door(&mut s);
    let ids = run(&mut s, "tag", json!({"ids": [w, d]}))["ids"].clone();
    let names: Vec<_> = ids.as_array().unwrap().iter().map(|id| tag(&s, id.as_u64().unwrap()).type_name).collect();
    assert_eq!(names, [Some("Wall Tag".to_string()), Some("Door Tag".to_string())]);
    // Told to be of no type, or given a field of its own, it is of none.
    for p in [json!({"ids": [d], "type": null}), json!({"ids": [d], "label": "Width"})] {
        let t = run(&mut s, "tag", p)["ids"][0].as_u64().unwrap();
        assert_eq!((tag(&s, t).type_name, tag(&s, t).offset), (None, Some(s.model.tag_offset(d as Id))));
    }
    // Another type made the default is what the next takes; deleted, there is none.
    run(&mut s, "tag_type", json!({"name": "Big", "of": "door", "shape": "circle", "default": true}));
    let t = run(&mut s, "tag", json!({"ids": [d]}))["ids"][0].as_u64().unwrap();
    assert_eq!(tag(&s, t).type_name.as_deref(), Some("Big"));
    run(&mut s, "delete", json!({"ids": [t]}));
    run(&mut s, "tag_type", json!({"name": "Big", "delete": true}));
    let t = run(&mut s, "tag", json!({"ids": [d]}))["ids"][0].as_u64().unwrap();
    assert_eq!(tag(&s, t).type_name, None);
    // The starters again: doors have a default once more, and what there is stays.
    let made = run(&mut s, "tag_type", json!({"starters": true}));
    assert_eq!((made["made"].as_array().unwrap().len(), &made["defaults"]["door"]), (0, &json!("Door Tag")));
    // In another language they come named in it.
    let pt = crate::model::Model::new_in("", crate::language::Language::Portuguese);
    assert_eq!(pt.tag_defaults.len(), s.model.tag_defaults.len());
    assert_eq!(pt.check(), Ok(()));
}

#[test]
fn components_take_the_default_of_their_family_s_category_and_follow_a_swap() {
    let mut s = Session::new();
    let form = json!([{"profile": [[-200, -200], [200, -200], [200, 200], [-200, 200]], "from": 0, "to": 400, "material": ""}]);
    for (name, category) in [("Sink One", "plumbing"), ("Seat One", "furniture")] {
        run(&mut s, "family", json!({"name": name, "category": category, "types": {"A": {}}, "forms": form}));
    }
    run(&mut s, "tag_type", json!({"name": "Fixture", "of": "component/plumbing", "default": true}));
    let sink = run(&mut s, "component", json!({"family": "Sink One", "type": "A", "at": [0, 0]}))["id"].as_u64().unwrap();
    let seat = run(&mut s, "component", json!({"family": "Seat One", "type": "A", "at": [3000, 0]}))["id"].as_u64().unwrap();
    // Tag All of the kind takes the plumbing alone.
    let ids = run(&mut s, "tag", json!({"category": "component/plumbing"}))["ids"].clone();
    let t = ids[0].as_u64().unwrap();
    assert_eq!((ids.as_array().unwrap().len(), tag(&s, t).host), (1, s.model.guid(sink as Id)));
    assert_eq!(tag(&s, t).type_name.as_deref(), Some("Fixture"));
    assert!(s.execute("tag", &json!({"ids": [seat], "type": "Fixture"})).is_err());
    // Swapped for a seat, its tag is of the seat's kind, in the same step, and the reply says so.
    let r = run(&mut s, "modify", json!({"id": sink, "family": "Seat One", "type": "A"}));
    assert!(r["warning"].as_str().is_some_and(|w| w.contains(&t.to_string())), "{r}");
    assert_eq!(tag(&s, t).type_name.as_deref(), Some("Component Tag"));
    run(&mut s, "undo", json!({}));
    assert_eq!(tag(&s, t).type_name.as_deref(), Some("Fixture"));
    let e = s.execute("tag_type", &json!({"name": "X", "of": "component/profile"})).unwrap_err();
    assert!(e.contains("no tags of"), "{e}");
}

#[test]
fn tag_all_takes_several_kinds_at_once() {
    let mut s = Session::new();
    let (w, d) = door(&mut s);
    let level = s.model.levels()[0].0;
    assert_eq!(crate::tag_types::untagged(&s.model, level, false), [("door", 1), ("wall", 1)]);
    let ids = run(&mut s, "tag", json!({"category": ["walls", "door"]}))["ids"].clone();
    let hosts: Vec<_> = ids.as_array().unwrap().iter().map(|id| tag(&s, id.as_u64().unwrap()).host).collect();
    assert_eq!(hosts, [s.model.guid(w as Id), s.model.guid(d as Id)]);
    assert!(crate::tag_types::untagged(&s.model, level, false).is_empty());
}

#[test]
fn a_part_names_the_type_mark_by_its_first_name_after_a_rename() {
    let mut s = Session::new();
    let (wall, _) = door(&mut s);
    let name = crate::element_json(&s.model, wall)["type"].clone();
    run(&mut s, "type_parameter", json!({"category": "wall", "type": name, "values": {"Type Mark": "W1"}}));
    run(&mut s, "parameter", json!({"name": "Type Mark", "rename": "Build up"}));
    run(&mut s, "tag_type", json!({"name": "Walls", "of": "wall", "parts": [{"parameter": "Type Mark", "prefix": "("}]}));
    assert_eq!(s.model.tag_types["Walls"].parts[0].parameter, "Build up");
}
