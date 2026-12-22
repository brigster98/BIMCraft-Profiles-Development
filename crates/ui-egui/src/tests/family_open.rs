//! New Family and Open Family, as Revit's File > New > Family and File > Open > Family, and the start page's Families: a
//! family's document opened from each, with the project behind it left as it was; and Edit Family on the contextual tab's Mode
//! panel, as Revit's Modify | <Category> and Modify | Place Component have it. Manage has neither.
use super::*;

/// The system's file dialog the last press began, answered with `path`.
fn answer(h: &mut Harness<BimApp>, path: &std::path::Path) {
    let tx = crate::dialog::BEGUN.with(|b| b.borrow_mut().pop()).expect("a dialog was begun");
    tx.send(Some(vec![path.to_path_buf()])).unwrap();
    h.run();
}

/// A family file, as Save Family writes one: Stool, a furniture family of one box, made in a session of its own.
fn stool(dir: &std::path::Path) -> std::path::PathBuf {
    let path = dir.join("Stool.json");
    let mut s = Session::new();
    s.execute(
        "family",
        &json!({"name": "Stool", "category": "furniture", "types": {"Low": {}},
                "forms": [{"profile": [[0, 0], [400, 0], [400, 400], [0, 400]], "to": 450}]}),
    )
    .unwrap();
    s.execute("family", &json!({"name": "Stool", "save": path.to_string_lossy()})).unwrap();
    path
}

/// The family document's name, as its title has it.
fn open_family(h: &Harness<BimApp>) -> Option<String> {
    h.state().active_family().map(|ed| ed.title().to_string())
}

/// The app on its start page, as the window opens with no project.
fn home() -> Harness<'static, BimApp> {
    let mut h = app("");
    h.state_mut().show_start_page();
    h.run();
    h
}

#[test]
fn the_start_pages_new_family_picks_a_category_and_closing_it_goes_back_to_the_page() {
    let mut h = home();
    // Headings, in capitals as the page sets them.
    h.get_by_label("MODELS");
    h.get_by_label("FAMILIES");
    let before = h.state().session.model.to_json().unwrap();
    press(&mut h, "New Family");
    press(&mut h, "Casework");
    assert!(!h.state().home.shown, "the family document has the window");
    assert_eq!(h.state().active_family().unwrap().draft_family().unwrap().category, bimcraft_core::family::Category::Casework);
    press(&mut h, "Close Family");
    assert!(h.state().active_family().is_none());
    assert!(h.state().home.shown, "with no project behind it, the start page comes back");
    assert_eq!(h.state().session.model.to_json().unwrap(), before);
}

#[test]
fn the_start_pages_open_family_opens_a_family_file_and_a_project_behind_the_page_stays() {
    let dir = tempfile::tempdir().unwrap();
    let file = stool(dir.path());
    let mut h = app(BOX);
    let before = h.state().session.model.to_json().unwrap();
    // The page brought up over a project.
    press(&mut h, "Home");
    assert!(h.state().home.shown && h.state().home.over);
    press(&mut h, "Open Family…");
    answer(&mut h, &file);
    assert_eq!(open_family(&h).as_deref(), Some("Stool"));
    assert!(!h.state().home.shown);
    assert_eq!(h.state().active_family().unwrap().draft_family().unwrap().forms.len(), 1);
    press(&mut h, "Close Family");
    assert!(!h.state().home.shown, "the project behind the page is on screen again");
    assert_eq!(h.state().session.model.to_json().unwrap(), before);
}

#[test]
fn file_new_family_asks_for_a_category_over_the_project() {
    let mut h = app(BOX);
    file_menu(&mut h, "New", "Family…");
    assert!(h.state().new_family_dialog.is_some(), "New Family asks for its category");
    // Cancel opens nothing.
    press_near(&mut h, "Cancel", "Category:");
    assert!(h.state().new_family_dialog.is_none() && h.state().active_family().is_none());
    new_family_of(&mut h, "Lighting");
    let ed = h.state().active_family().expect("the family document is open");
    assert_eq!(ed.draft_family().unwrap().category, bimcraft_core::family::Category::Lighting);
    press(&mut h, "Close Family");
    assert!(!h.state().home.shown, "the project is still open");
    assert_eq!(walls(&h).len(), 4);
}

#[test]
fn file_open_family_opens_a_family_file_that_load_into_project_loads() {
    let dir = tempfile::tempdir().unwrap();
    let file = stool(dir.path());
    let mut h = app(BOX);
    // Wide enough for the family document's Family Editor panel to show its tools rather than fold them.
    h.set_size(vec2(1600.0, 800.0));
    assert!(!h.state().session.model.families.contains_key("Stool"));
    file_menu(&mut h, "Open", "Family…");
    answer(&mut h, &file);
    assert_eq!(open_family(&h).as_deref(), Some("Stool"));
    assert!(!h.state().session.model.families.contains_key("Stool"), "opened, not loaded");
    press(&mut h, "Load into Project and Close");
    assert!(h.state().active_family().is_none(), "{}", h.state().status.text);
    assert_eq!(h.state().session.model.families["Stool"].types.keys().collect::<Vec<_>>(), ["Low"]);
}

#[test]
fn a_file_that_isnt_a_family_opens_nothing_and_says_why() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("notes.json");
    std::fs::write(&file, "[1, 2, 3]").unwrap();
    let mut h = app(BOX);
    file_menu(&mut h, "Open", "Family…");
    answer(&mut h, &file);
    assert!(h.state().active_family().is_none());
    assert!(h.state().status.error && h.state().status.text.contains("isn't a family"), "{}", h.state().status.text);
}

#[test]
fn manage_has_no_new_family() {
    let mut h = app(BOX);
    press(&mut h, "Manage");
    assert!(h.query_by_label("New Family").is_none(), "it is on the start page and in File > New");
}

#[test]
fn edit_family_is_on_the_contextual_tab_of_a_family_instance_and_of_place_component_not_on_manage() {
    let mut h = app(&format!("{BOX}\ncomponent {{\"family\": \"Table\", \"type\": \"1600 x 900\", \"at\": [3000, 3000]}}"));
    h.set_size(vec2(1800.0, 900.0));
    press(&mut h, "Manage");
    assert!(h.query_by_label("Edit Family").is_none(), "not on Manage");
    // A wall selected: its tab has no Edit Family.
    click(&mut h, P2(2000.0, 0.0));
    assert_eq!(h.state().tab, Tab::Context);
    assert!(h.query_by_label("Edit Family").is_none(), "a wall is of no family");
    key(&mut h, Key::Escape);
    // The table selected: Modify | Furniture, its Mode panel's Edit Family.
    click(&mut h, P2(3800.0, 3000.0));
    assert_eq!(h.state().tab, Tab::Context);
    assert_eq!(h.state().context().as_deref(), Some("Modify | Furniture"));
    // Its Mode panel at the tab's right end, as Revit's: past Geometry's Paint and Remove Paint.
    let right = |h: &Harness<BimApp>, l: &str| h.get_by_label(l).rect().left();
    assert!(right(&h, "Edit Family") > right(&h, "Remove Paint"), "Mode is last");
    press(&mut h, "Edit Family");
    assert_eq!(open_family(&h).as_deref(), Some("Table"));
    press(&mut h, "Close Family");
    key(&mut h, Key::Escape);
    // Placing a component: Modify | Place Component has Load Family and Edit Family, of the family being placed.
    h.state_mut().set_tool(Tool::Component);
    h.run();
    let placing = h.state().placing().map(|(f, _)| f).expect("a family to place");
    assert!(h.query_by_label("Load Family").is_some());
    press(&mut h, "Edit Family");
    assert_eq!(open_family(&h), Some(placing));
}

#[test]
fn new_family_has_the_keys_while_it_is_open_and_esc_closes_it() {
    let mut h = app(BOX);
    h.state_mut().new_family_dialog = Some(bimcraft_core::family::Category::Generic);
    h.run();
    shortcut(&mut h, "RO");
    assert!(h.state().status.text.is_empty(), "Rotate isn't started behind it: {}", h.state().status.text);
    shortcut(&mut h, "WA");
    assert_eq!(h.state().tool, Tool::Modify);
    assert!(h.state().new_family_dialog.is_some());
    h.key_press(Key::Escape);
    h.run();
    assert!(h.state().new_family_dialog.is_none());
    // Closed, the project has them again.
    shortcut(&mut h, "WA");
    assert!(matches!(h.state().tool, Tool::Wall(_)));
}

#[test]
fn new_familys_list_goes_to_the_letters_typed_and_the_arrows() {
    use bimcraft_core::family::Category;
    let mut h = app(BOX);
    h.state_mut().new_family_dialog = Some(Category::Generic);
    h.run();
    for c in ["w", "i"] {
        h.event(egui::Event::Text(c.into()));
    }
    h.run();
    assert_eq!(h.state().new_family_dialog, Some(Category::Window));
    h.key_press(Key::ArrowUp);
    h.run();
    assert_eq!(h.state().new_family_dialog, Some(Category::Door));
    press(&mut h, "OK");
    assert!(h.state().active_family().is_some() && h.state().new_family_dialog.is_none());
}

#[test]
fn a_familys_menu_in_the_browser_opens_it() {
    let mut h = app(BOX);
    h.state_mut().run(
        "family",
        json!({"name": "Shelf", "types": {"A": {}}, "forms": [{"profile": [[0, 0], [100, 0], [100, 50], [0, 50]], "from": 0, "to": 60}]}),
    );
    h.run();
    h.state_mut().browser_find = "Shelf".into();
    h.run();
    h.run();
    browser_row_node(&h, "Shelf").click_secondary();
    h.run();
    press(&mut h, "Edit Family");
    assert_eq!(open_family(&h).as_deref(), Some("Shelf"));
}

/// Find knows tools listed under another's button, and the words people look a tool up by.
#[test]
fn find_knows_mullion_and_baseboard() {
    let mut h = app(BOX);
    let labels = |h: &Harness<BimApp>, q: &str| h.state().find_matches(q).into_iter().map(|(l, ..)| l).collect::<Vec<_>>();
    assert!(labels(&h, "mullion").contains(&"Curtain Wall".to_string()), "{:?}", labels(&h, "mullion"));
    assert!(labels(&h, "Mullions").contains(&"Curtain Wall".to_string()));
    assert_eq!(labels(&h, "baseboard"), ["Wall: Sweep"]);
    h.state_mut().find = Some("baseboard".into());
    h.run();
    press(&mut h, "Wall: Sweep");
    assert_eq!(h.state().tool, Tool::WallSweep);
}

#[test]
fn enter_takes_the_category_typed_in_new_family_whose_sizes_are_round_in_feet() {
    let mut h = app(r#"units {"length": "ft-in"}"#);
    h.state_mut().new_family_dialog = Some(bimcraft_core::family::Category::Generic);
    h.run();
    for c in ["w", "i"] {
        h.event(egui::Event::Text(c.into()));
    }
    h.run();
    h.key_press(Key::Enter);
    h.run();
    assert!(h.state().new_family_dialog.is_none());
    let types: Vec<String> = h.state().active_family().expect("open").draft_family().unwrap().types.keys().cloned().collect();
    assert_eq!(types, ["3'-0\" x 4'-0\""]);
}

/// The ribbon's buttons stay where they are when something is selected.
#[test]
fn selecting_moves_no_button_of_the_ribbon() {
    let mut h = wide(BOX);
    let at = |h: &Harness<BimApp>| ["Roof", "Door"].map(|l| h.get_by_label(l).rect().left());
    let before = at(&h);
    let wall = h.state().session.model.elements.iter().find(|(_, e)| e.category() == "wall").map(|(id, _)| *id).unwrap();
    h.state_mut().selection = vec![wall];
    h.run();
    assert_eq!(at(&h), before);
}

/// Escape closes Family Types as Cancel does, and Ctrl+N asks for a new project from a family's view.
#[test]
fn escape_closes_family_types_and_ctrl_n_works_from_a_family() {
    let mut h = app("");
    h.state_mut().new_family_dialog = Some(bimcraft_core::family::Category::Generic);
    h.run();
    press(&mut h, "OK");
    press(&mut h, "Family Types");
    assert!(h.state().active_family().unwrap().modal());
    h.key_press(Key::Escape);
    h.run();
    assert!(!h.state().active_family().unwrap().modal(), "closed");
    h.key_press_modifiers(Modifiers::COMMAND, Key::N);
    h.run();
    assert!(h.state().new_project_popup);
}

/// The notes of the open family document's profile.
fn profile_notes(h: &Harness<BimApp>) -> Vec<String> {
    let f = h.state().active_family().expect("the family document is open").draft_family().unwrap();
    assert_eq!(f.category, bimcraft_core::family::Category::Profile);
    assert!(f.profile.is_empty(), "a template draws no outline");
    f.symbols.iter().filter_map(|s| s.text.as_ref()).map(|l| l.value.clone()).collect()
}

#[test]
fn new_familys_profiles_go_on_to_their_templates_and_profile_alone_is_blank() {
    let mut h = app(BOX);
    assert!(h.query_by_label("Profile - Hosted").is_none());
    new_family_of(&mut h, "Profiles");
    assert!(profile_notes(&h).is_empty(), "Profile is blank");
    press(&mut h, "Close Family");
    // Picked, Profiles lists its templates under it; one double-clicked opens.
    file_menu(&mut h, "New", "Family…");
    let top = h.get_by_label("Category:").rect().top();
    let row = h.get_all_by_label("Profiles").map(|n| n.rect()).find(|r| r.top() > top).unwrap();
    click_at(&mut h, row.center());
    let names = ["Profile", "Profile - Hosted", "Profile - Mullion", "Profile - Rail", "Profile - Reveal", "Profile - Stair Nosing"];
    let tops: Vec<f32> = names.iter().map(|n| h.get_by_label(n).rect().top()).collect();
    assert!(tops.windows(2).all(|w| w[0] < w[1]) && tops[0] > row.top(), "listed in order under Profiles: {tops:?}");
    assert!(h.get_by_label("Profile - Hosted").rect().left() > row.left(), "indented under it");
    let hosted = h.get_by_label("Profile - Hosted").rect().center();
    click_at(&mut h, hosted);
    press_near(&mut h, "OK", "Category:");
    let notes = profile_notes(&h);
    assert_eq!(notes.iter().filter(|n| *n == "Host Face").count(), 2, "{notes:?}");
    assert!(notes.iter().any(|n| n == "Host"), "{notes:?}");
    assert_eq!(walls(&h).len(), 4, "the project is as it was");
}

#[test]
fn the_start_pages_new_family_has_the_profile_templates_in_a_menu_of_their_own() {
    let mut h = home();
    press(&mut h, "New Family");
    // Its templates open beside it as the pointer comes to it, as a submenu does.
    let profiles = h.get_by_label("Profiles").rect().center();
    h.hover_at(profiles);
    for _ in 0..3 {
        h.run();
    }
    press(&mut h, "Profile - Mullion");
    assert!(!h.state().home.shown, "the family document has the window");
    let notes = profile_notes(&h);
    for n in ["Center of Mullion", "Interior", "Exterior"] {
        assert!(notes.iter().any(|m| m == n), "{n} in {notes:?}");
    }
}

#[test]
fn the_desktops_profile_templates_are_the_cores() {
    assert_eq!(crate::editor::PROFILE_TEMPLATES, bimcraft_core::family::PROFILE_TEMPLATES);
}
