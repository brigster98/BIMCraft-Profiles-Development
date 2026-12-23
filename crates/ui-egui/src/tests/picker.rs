//! The New, Edit, Duplicate and Load beside a type's family in Type Properties: the dialog waits while the family is drawn, and
//! comes back with it picked. And a stair type's Nosing and Cove group, and the sizes it starts at.

use super::typeprops::retype;
use super::*;

const CUT: &str = r#"
units {"length": "ft-in"}
type {"category": "stair", "name": "Cut", "construction": "stringers", "tread_thickness": 27, "riser_thickness": 19, "nosing": 32, "stringer_width": 38, "stringer_depth": 286, "left_stringer": "open", "nosing_return": 32, "nosing_cove": 19}
stair {"start": [0, 0], "angle": 0, "type": "Cut"}
"#;

fn stair_type(script: &str) -> Harness<'static, BimApp> {
    let mut h = app(script);
    h.set_size(vec2(1400., 1100.));
    let of = ids(&h, "stair")[0];
    h.state_mut().select_and_edit_type(of);
    h.run();
    h
}

/// The button `label` in the row under `row`'s list.
fn work(h: &mut Harness<BimApp>, row: &str, label: &str) {
    let list = h.get_by_role_and_label(Role::ComboBox, row);
    list.scroll_to_me();
    h.run();
    press_near(h, label, row);
    h.run();
    h.run();
}

#[test]
fn a_stairs_nosing_and_cove_are_drawn_from_its_type_which_waits_for_them() {
    let mut h = stair_type(CUT);
    let before = h.state().session.model.types.stair["Cut"].clone();
    retype(&mut h, "Stringer Width", 0, "1 3/4\"");
    work(&mut h, "Nosing Profile", "New");
    assert!(h.state().type_dialog.is_none(), "the dialog waits");
    let f = h.state().active_family().expect("the Family Editor").family().unwrap();
    assert!(f.parameters.iter().any(|p| p.name == "Thickness"), "which the stair sets");
    press(&mut h, "Load into Project and Close");
    h.run();
    assert!(h.state().type_dialog.is_some(), "and is back");
    assert_eq!(h.state().status.text, "", "no note left half behind the dialog that is back");
    assert_eq!(h.state().session.model.types.stair["Cut"], before, "nothing applied");
    // Its length is the profile's now, shown and not typed, and so is its return.
    assert!(h.query_by_role_and_label(Role::TextInput, "Nosing Length").is_none());
    assert!(h.query_by_role_and_label(Role::TextInput, "Tread Return").is_none());
    // Whether it is returned round the open side is still the type's to say.
    let tick = h.get_by_role_and_label(Role::CheckBox, "Tread Return");
    tick.scroll_to_me();
    h.run();
    h.get_by_role_and_label(Role::CheckBox, "Tread Return").click();
    h.run();
    work(&mut h, "Cove Profile", "New");
    press(&mut h, "Load into Project and Close");
    h.run();
    press(&mut h, "OK");
    let t = &h.state().session.model.types.stair["Cut"];
    assert!((t.stringer_width - 44.45).abs() < 1e-6, "what was typed is kept: {}", t.stringer_width);
    assert_eq!(t.nosing_profile.as_ref().map(|p| p.family.as_str()), Some("Nosing 1"));
    assert_eq!(t.cove_profile.as_ref().map(|p| p.family.as_str()), Some("Cove 1"));
    assert_eq!(t.nosing_return, 0.0, "the return taken off");
    assert!((t.nosing - 32.0).abs() < 0.1, "New starts at the size it had: {}", t.nosing);
}

#[test]
fn a_nosing_edited_from_the_stairs_type_comes_back_changed_with_no_question_asked() {
    let mut h = stair_type(CUT);
    work(&mut h, "Nosing Profile", "New");
    press(&mut h, "Load into Project and Close");
    h.run();
    assert!(h.state().type_dialog.is_some());
    // Edit opens the family the project has; changed, it is that family still.
    work(&mut h, "Nosing Profile", "Edit");
    assert!(h.state().type_dialog.is_none(), "the dialog waits");
    press(&mut h, "Family Types");
    press(&mut h, "New Parameter");
    type_into(&mut h, "Name:", "Parameter 1");
    press_near(&mut h, "OK", "Name:");
    press(&mut h, "OK");
    press(&mut h, "Load into Project and Close");
    h.run();
    assert!(h.query_by_label("Family Already Exists").is_none(), "Edit was the answer");
    assert!(h.state().type_dialog.is_some(), "and the dialog is back");
    let f = &h.state().session.model.families["Nosing 1"];
    assert!(f.parameters.iter().any(|p| p.name == "Parameter 1"), "the project has the changed nosing");
}

#[test]
fn a_stair_switched_to_stringers_starts_with_sizes_and_keeps_those_it_had() {
    let mut h = stair_type(
        r#"type {"category": "stair", "name": "Slab", "construction": "monolithic", "waist": 150, "tread_thickness": 33}
stair {"start": [0, 0], "angle": 0, "type": "Slab"}"#,
    );
    h.get_by_role_and_label(Role::ComboBox, "Construction").click();
    h.run();
    press(&mut h, "Stringers on Both Sides");
    h.run();
    press(&mut h, "OK");
    let t = &h.state().session.model.types.stair["Slab"];
    assert_eq!(t.built(), bimcraft_core::model::Construction::Stringers);
    assert_eq!(t.tread_thickness, 33.0, "one it had stays");
    assert!(t.stringer_width > 0.0 && t.stringer_depth > 0.0 && t.riser_thickness > 0.0 && t.nosing > 0.0, "{t:?}");
}

/// A mullion's and a fascia's profile are drawn from their type too.
#[test]
fn a_mullions_and_a_fascias_profile_have_the_same_buttons() {
    let mut h = app(BOX);
    h.set_size(vec2(1400., 1100.));
    let board = bimcraft_core::family::profile::fascia_starter("A", 19.0, 184.0).unwrap();
    let mut json = serde_json::to_value(&board).unwrap();
    json["name"] = json!("Board");
    h.state_mut().run("family", json);
    h.state_mut().run("type", json!({"category": "fascia", "name": "Plain", "profile": "Board", "profile_type": "A"}));
    let m = std::sync::Arc::clone(&h.state().session.model);
    let mullion = m.types.mullion.keys().next().cloned().unwrap();
    let open = |h: &mut Harness<BimApp>, category: &'static str, name: &str| {
        let m = std::sync::Arc::clone(&h.state().session.model);
        h.state_mut().type_dialog = Some(crate::properties::TypeDialog::new(&m, category, name.to_string(), Vec::new(), false));
        h.run();
    };
    open(&mut h, "fascia", "Plain");
    work(&mut h, "Profile", "Duplicate");
    assert_eq!(h.state().active_family().map(|ed| ed.title().to_string()).as_deref(), Some("Board 2"));
    press(&mut h, "Load into Project and Close");
    h.run();
    press(&mut h, "OK");
    assert_eq!(h.state().session.model.types.fascia["Plain"].profile, "Board 2");
    open(&mut h, "mullion", &mullion);
    work(&mut h, "Profile", "New");
    press(&mut h, "Load into Project and Close");
    h.run();
    press(&mut h, "OK");
    assert!(h.state().session.model.types.mullion[&mullion].is_profiled());
}

/// As a person gets there: a railing picked, Edit Type, Rail Structure's Edit. Type Properties, which Edit Railing stands
/// over, waits too, and both come back in their order.
#[test]
fn edit_railing_opened_from_type_properties_leaves_the_drawing_clear() {
    let mut h = app(BOX);
    h.set_size(vec2(1400., 1000.));
    let m = std::sync::Arc::clone(&h.state().session.model);
    h.state_mut().type_dialog = Some(crate::properties::TypeDialog::new(&m, "railing", "Railing - 1000mm".into(), Vec::new(), false));
    h.run();
    press(&mut h, "Edit…");
    press(&mut h, "Top Rail");
    press(&mut h, "New");
    h.run();
    assert_eq!(h.state().active_family().map(|e| e.title().to_string()).as_deref(), Some("Rail Profile 1"));
    assert!(h.state().type_dialog.is_none() && h.state().railing_editor.is_none(), "nothing over the drawing");

    // Another type opened meanwhile asks for a family too: it is told, and the first still waits.
    h.state_mut().open_sheet(crate::Sheet::Plan(m.levels()[0].0));
    h.run();
    assert!(h.state().railing_editor.is_none(), "the family is still open");
    h.state_mut().open_railing_editor("Railing - 1000mm");
    h.run();
    press(&mut h, "Top Rail");
    press(&mut h, "New");
    h.run();
    assert!(h.query_by_label_contains("Another dialog waits for Rail Profile 1").is_some());
    press(&mut h, "Cancel");
    let doc = h.state().families[0].id;
    h.state_mut().open_sheet(crate::Sheet::Family(doc, Some(bimcraft_core::family::views::Which::Plan)));
    h.run();
    press(&mut h, "Load into Project and Close");
    h.run();
    h.run();
    assert!(h.state().type_dialog.is_some() && h.state().railing_editor.is_some(), "both are back");
    // Edit Railing stands over Type Properties, as before: its OK is the lower one.
    let oks: Vec<Pos2> = h.get_all_by_label("OK").map(|n| n.rect().center()).collect();
    let lower = oks.iter().copied().max_by(|a, b| a.y.total_cmp(&b.y)).unwrap();
    click_at(&mut h, lower);
    h.run();
    assert!(h.state().railing_editor.is_none() && h.state().type_dialog.is_some(), "{oks:?}");
    press(&mut h, "OK");
    let t = &h.state().session.model.types.railing["Railing - 1000mm"];
    assert_eq!(t.rails[0].profile.as_ref().map(|p| p.family.as_str()), Some("Rail Profile 1"));
}

/// What the rows look like: `BIMCRAFT_SHOTS=<folder>` writes a stair type's Nosing and Cove, a fascia type and Edit Railing
/// with a rail picked, in the five looks.
#[test]
#[ignore = "writes pictures: BIMCRAFT_SHOTS=folder"]
fn picker_shots() {
    use crate::style::Profile::{BimCraft, Rev};
    let Ok(folder) = std::env::var("BIMCRAFT_SHOTS") else { return };
    std::fs::create_dir_all(&folder).unwrap();
    for (look, profile, dark, light_canvas) in [
        ("rev-light", Rev, false, false),
        ("rev-dark", Rev, true, false),
        ("rev-dark-light-canvas", Rev, true, true),
        ("bimcraft-light", BimCraft, false, false),
        ("bimcraft-dark", BimCraft, true, false),
    ] {
        let mut h = super::software::drawn(CUT, profile, dark, light_canvas);
        let save = |h: &mut Harness<BimApp>, what: &str| {
            h.run_steps(5);
            let _ = h.render().unwrap().save(std::path::Path::new(&folder).join(format!("{what}-{look}.png")));
        };
        let of = ids(&h, "stair")[0];
        h.state_mut().select_and_edit_type(of);
        h.run();
        h.get_by_label("Cove Material").scroll_to_me();
        save(&mut h, "stair-sizes");
        h.get_by_label("Nosing Length").scroll_to_me();
        save(&mut h, "stair-step");
        work(&mut h, "Nosing Profile", "New");
        save(&mut h, "stair-drawing");
        press(&mut h, "Load into Project and Close");
        h.run();
        h.get_by_label("Cove Material").scroll_to_me();
        save(&mut h, "stair-profile");
        h.get_by_label("Nosing Length").scroll_to_me();
        save(&mut h, "stair-step-profile");
        press(&mut h, "Cancel");
        h.state_mut().open_railing_editor("Railing - 1000mm");
        h.run();
        press(&mut h, "Top Rail");
        save(&mut h, "railing");
    }
}
