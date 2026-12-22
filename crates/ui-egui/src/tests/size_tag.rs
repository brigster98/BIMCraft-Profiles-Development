//! The Size Tag on the desktop: the Tag tool's Options Bar picks what draws its tags, the ghost shows it before the click, a
//! placed tag's Properties change its family and its second line, and the Family Editor has a length's Format and a label's
//! Background.

use super::family_views::editor;
use super::*;
use bimcraft_core::family::size_tag::NAME;
use bimcraft_core::model::Tag;
use bimcraft_core::size_text::{LabelBackground, PartFormat};

/// A wall with a door 3'-0" x 7'-0" and a window 2'-10" x 5'-2", in feet and inches.
const HOUSE: &str = r#"
units {"length": "ft-in"}
wall {"points": [[0,0],[8000,0]]}
type {"category": "door", "name": "3070", "width": 914.4, "height": 2133.6}
type {"category": "window", "name": "21052", "width": 863.6, "height": 1574.8}
door {"at": [2000, 0], "type": "3070", "mark": "D1"}
window {"at": [5000, 0], "type": "21052"}
"#;

fn tag(h: &Harness<BimApp>, id: Id) -> Tag {
    match h.state().session.model.elements.get(id) {
        Some(Element::Tag(t)) => t.clone(),
        other => panic!("{id} is no tag: {other:?}"),
    }
}

fn says(h: &Harness<BimApp>, id: Id) -> String {
    h.state().session.model.tag_text(&tag(h, id))
}

/// `option` picked in the drop-down named `combo`.
fn choose(h: &mut Harness<BimApp>, combo: &str, option: &str) {
    h.get_by_label(combo).scroll_to_me();
    h.run();
    h.get_by_label(combo).click();
    h.run();
    press_near(h, option, combo);
    h.run();
}

fn sized() -> (Harness<'static, BimApp>, Id, Id) {
    let mut h = app(HOUSE);
    h.set_size(vec2(1600., 1000.));
    h.state_mut().set_tool(Tool::Tag);
    h.run();
    let (door, window) = (find(&h, |e| matches!(e, Element::Door(_))), find(&h, |e| matches!(e, Element::Window(_))));
    (h, door, window)
}

/// The built-in mark's Label is a list of the fields of what the project has to tag; an element without the one picked is
/// tagged as usual, and its preview says so before the click.
#[test]
fn the_tag_tools_label_is_a_list_of_fields() {
    let (mut h, door, _) = sized();
    let offered = h.state().session.model.tag_fields();
    let cats: Vec<&str> = offered.iter().map(|(c, _)| *c).collect();
    assert_eq!(cats, ["door", "wall", "window"], "what the project has to tag, and no more");
    let of = |cat: &str| offered.iter().find(|(c, _)| *c == cat).unwrap().1.clone();
    assert!(of("door").contains(&"Width".to_string()) && !of("wall").contains(&"Sill".to_string()));
    h.get_by_label("Label:").click();
    h.run();
    assert!(h.query_by_label("Doors").is_some() && h.query_by_label("Walls").is_some());
    h.key_press(Key::Escape);
    h.state_mut().tag_label = "Mark".into();
    h.run();
    click(&mut h, P2(2400.0, 0.0));
    let t = find(&h, |e| matches!(e, Element::Tag(t) if t.host == gid(&h, door)));
    assert_eq!((tag(&h, t).label.as_deref(), says(&h, t).as_str()), (Some("Mark"), "D1"));
    let wall = find(&h, |e| matches!(e, Element::Wall(_)));
    h.state_mut().tag_label = "Sill".into();
    assert_eq!(h.state().tag_label_for(wall), None, "a wall has no sill: its usual tag, no refusal");
}

#[test]
fn the_tag_tool_places_size_tags_picked_in_its_options_bar() {
    let (mut h, door, window) = sized();
    assert!(h.query_by_label("Label:").is_some(), "the built-in mark's field");
    choose(&mut h, "Tag:", NAME);
    assert!(h.query_by_label("Label:").is_none(), "a family's labels say what they show");
    assert!(!h.state().session.model.families.contains_key(NAME), "picked, not made yet");
    click(&mut h, P2(5000.0, 0.0));
    let t = find(&h, |e| matches!(e, Element::Tag(t) if t.host == gid(&h, window)));
    assert_eq!(says(&h, t), "2¹⁰5²");
    // Undone, the family goes too, and the tool still places it.
    h.state_mut().run("undo", json!({}));
    h.run();
    assert!(!h.state().session.model.families.contains_key(NAME));
    click(&mut h, P2(2000.0, 0.0));
    let t = find(&h, |e| matches!(e, Element::Tag(t) if t.host == gid(&h, door)));
    assert_eq!(says(&h, t), "3⁰7⁰");
    choose(&mut h, "Tag:", "Built-in");
    click(&mut h, P2(5000.0, 0.0));
    let t = find(&h, |e| matches!(e, Element::Tag(t) if t.host == gid(&h, window)));
    assert_eq!(tag(&h, t).family, None);
}

#[test]
fn the_first_size_tag_is_seen_under_the_cursor_before_the_click() {
    let (mut h, ..) = sized();
    choose(&mut h, "Tag:", NAME);
    let at = h.state().screen(P2(5000.0, 0.0));
    h.hover_at(at);
    h.run();
    let sized = shapes(&h);
    choose(&mut h, "Tag:", "Built-in");
    h.hover_at(at);
    h.run();
    let built_in = shapes(&h);
    assert!(sized != built_in, "the ghost is the family's lettering, not the built-in mark");
    h.state_mut().set_tool(Tool::Modify);
    h.hover_at(at);
    h.run();
    assert!(sized != shapes(&h), "and it is there");
}

/// What the window's last frame drew, counted.
fn shapes(h: &Harness<BimApp>) -> usize {
    h.output().shapes.len()
}

#[test]
fn a_placed_tags_properties_change_its_family_and_its_second_line() {
    let (mut h, door, _) = sized();
    h.state_mut().set_tool(Tool::Modify);
    h.state_mut().run("tag", json!({"id": door}));
    let t = find(&h, |e| matches!(e, Element::Tag(_)));
    h.state_mut().selection = vec![t];
    h.run();
    choose(&mut h, "Tag Family", NAME);
    assert_eq!(says(&h, t), "3⁰7⁰");
    type_into(&mut h, "Comments", "MAIN ENTRY");
    h.key_press(Key::Enter);
    h.run();
    assert_eq!(says(&h, t), "3⁰7⁰\nMAIN ENTRY");
    choose(&mut h, "Tag Family", "Built-in");
    assert_eq!((tag(&h, t).family, says(&h, t)), (None, "D1".to_string()));
}

#[test]
fn the_family_editor_has_a_lengths_format_and_a_labels_background() {
    let (mut h, door, _) = sized();
    h.state_mut().run("tag", json!({"id": door, "family": NAME}));
    let t = find(&h, |e| matches!(e, Element::Tag(_)));
    h.state_mut().set_tool(Tool::Modify);
    h.state_mut().selection = vec![t];
    h.run();
    press(&mut h, "Edit Family");
    h.run();
    h.state_mut().active_family_mut().unwrap().open_edit_label(0, false);
    h.run();
    assert!(h.query_by_label("Format 4").is_none(), "Comments is said one way");
    choose(&mut h, "Format 3", "1 or 0");
    choose(&mut h, "Format 2", "Millimetres");
    press(&mut h, "OK");
    let label = |h: &Harness<BimApp>| editor(h).draft_family().unwrap().symbols[0].text.clone().unwrap();
    assert_eq!(label(&h).parts.iter().map(|p| p.format).collect::<Vec<_>>(), [Some(PartFormat::FeetInches), None, None, None]);
    assert_eq!(label(&h).background, LabelBackground::Opaque);
    choose(&mut h, "Symbol Background 1", "Transparent");
    assert_eq!(label(&h).background, LabelBackground::Transparent);
}

#[test]
fn edit_family_is_offered_for_a_tag_drawn_by_one() {
    let (mut h, door, _) = sized();
    h.state_mut().set_tool(Tool::Modify);
    h.state_mut().run("tag", json!({"id": door}));
    let t = find(&h, |e| matches!(e, Element::Tag(_)));
    h.state_mut().selection = vec![t];
    h.run();
    assert!(h.query_by_label("Edit Family").is_none(), "the built-in mark has no family");
    h.state_mut().run("modify", json!({"id": t, "family": NAME}));
    h.run();
    assert_eq!(h.state().family_in_hand().as_deref(), Some(NAME));
    assert!(h.query_by_label("Edit Family").is_some());
}

/// Pictures of the size tag's controls in the five looks, for a look (not a check):
/// `BIMCRAFT_SHOTS=/dir cargo test -p bimcraft-ui-egui size_tag_shots -- --ignored`.
#[test]
#[ignore]
fn size_tag_shots() {
    use crate::style::Profile::{BimCraft, Rev};
    let Ok(folder) = std::env::var("BIMCRAFT_SHOTS") else { return };
    for (look, profile, dark, light_canvas) in [
        ("rev-light", Rev, false, false),
        ("rev-dark", Rev, true, false),
        ("rev-dark-light-canvas", Rev, true, true),
        ("bimcraft-light", BimCraft, false, false),
        ("bimcraft-dark", BimCraft, true, false),
    ] {
        let mut h = super::software::drawn(HOUSE, profile, dark, light_canvas);
        let save = |h: &mut Harness<BimApp>, what: &str| {
            for _ in 0..4 {
                h.run();
            }
            let _ = h.render().unwrap().save(std::path::Path::new(&folder).join(format!("{what}-{look}.png")));
        };
        let (door, window) = (find(&h, |e| matches!(e, Element::Door(_))), find(&h, |e| matches!(e, Element::Window(_))));
        h.state_mut().set_tool(Tool::Tag);
        h.run();
        choose(&mut h, "Tag:", NAME);
        let at = h.state().screen(P2(5000.0, 0.0));
        h.hover_at(at);
        save(&mut h, "placing");
        h.state_mut().run("tag", json!({"ids": [door], "family": {"family": NAME, "params": {"Comments": "MAIN ENTRY"}}}));
        h.state_mut().run("tag", json!({"ids": [window], "family": {"family": NAME}}));
        h.state_mut().set_tool(Tool::Modify);
        let t = find(&h, |e| matches!(e, Element::Tag(t) if t.host == gid(&h, door)));
        h.state_mut().selection = vec![t];
        save(&mut h, "placed");
        h.state_mut().edit_family(NAME);
        h.run();
        h.state_mut().active_family_mut().unwrap().select_symbol(0);
        h.run();
        h.get_by_label("Symbol Background 1").scroll_to_me();
        save(&mut h, "family");
        h.state_mut().active_family_mut().unwrap().open_edit_label(0, false);
        save(&mut h, "edit-label");
    }
}
