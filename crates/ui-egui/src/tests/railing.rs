//! Railings in the desktop: Edit Railing (its parts, its fixed size) and the screenshots of it.

use super::*;

/// Edit Railing for the project's plain railing type, "Railing - 1000mm", open over its Type Properties.
fn edit_railing(h: &mut Harness<BimApp>) {
    let name = "Railing - 1000mm".to_string();
    h.state_mut().open_railing_editor(&name);
    h.set_size(egui::vec2(1400.0, 900.0));
    h.run();
}

/// The window's rectangle, by its title.
fn window(h: &Harness<BimApp>) -> egui::Rect {
    h.get_by_label_contains("Edit Railing:").rect()
}

#[test]
fn edit_railing_adds_parts_in_three_columns_and_keeps_its_size() {
    let mut h = app(BOX);
    edit_railing(&mut h);
    let before = window(&h);
    // The older type opens as a top rail and balusters; a post added is picked, its parameters shown.
    assert!(h.query_by_label("Top Rail").is_some() && h.query_by_label("Baluster").is_some());
    press(&mut h, "+ Post");
    assert!(h.query_by_label("Line up with steps").is_some(), "a post's parameters");
    assert!(h.query_by_label("Space by").is_none(), "for balusters only");
    press(&mut h, "Baluster");
    assert!(h.query_by_label("Space by").is_some());
    press(&mut h, "+ Panel");
    assert!(h.query_by_label("Gap at the posts").is_some(), "the panel's parameters");
    press(&mut h, "Top Rail");
    assert!(h.query_by_label("Height of its top").is_some(), "a rail's parameters");
    assert_eq!(window(&h), before, "the window does not move or grow as parts are picked");
    press(&mut h, "OK");
    let t = h.state().session.model.types.railing.get("Railing - 1000mm").cloned().unwrap();
    assert_eq!((t.rails.len(), t.posts.len(), t.panel.is_some()), (1, 2, true));
}

#[test]
fn balusters_are_spaced_by_one_choice_that_shows_its_own_rows() {
    let mut h = app(BOX);
    edit_railing(&mut h);
    press(&mut h, "Baluster");
    let choose = |h: &mut Harness<BimApp>, from: &str, to: &str| {
        h.get_all_by_role(Role::ComboBox).find(|c| c.value().as_deref() == Some(from)).unwrap().click_accesskit();
        h.run();
        press(h, to);
        h.run();
    };
    let shown = |h: &Harness<BimApp>| {
        ["Space between", "Placing", "Balusters per tread", "Space between on landings", "Pattern offset"]
            .map(|l| h.query_by_label(l).is_some())
    };
    assert_eq!(shown(&h), [true, true, false, false, false]);
    choose(&mut h, "Distance", "Number per tread");
    assert_eq!(shown(&h), [false, false, true, true, false]);
    press(&mut h, "Apply");
    let baluster = |h: &Harness<BimApp>| {
        let t = &h.state().session.model.types.railing["Railing - 1000mm"];
        let p = t.posts.iter().find(|p| p.name == "Baluster").unwrap();
        (p.per_tread, p.single)
    };
    assert_eq!(baluster(&h), (2, false));
    // One or the other, never both, which the engine refuses.
    choose(&mut h, "Number per tread", "One in each bay");
    assert_eq!(shown(&h), [false, true, false, false, true]);
    press(&mut h, "Apply");
    assert_eq!(baluster(&h), (0, true));
    choose(&mut h, "One in each bay", "Distance");
    press(&mut h, "Apply");
    assert_eq!(baluster(&h), (0, false));
}

#[test]
fn newels_only_at_the_ends_is_a_choice_and_not_a_zero_to_know_about() {
    let mut h = app(BOX);
    edit_railing(&mut h);
    press(&mut h, "+ Post");
    assert!(h.query_by_label("Most space between").is_some());
    h.get_all_by_role(Role::ComboBox).find(|c| c.value().as_deref() == Some("Spread evenly")).unwrap().click_accesskit();
    h.run();
    press(&mut h, "None: only at ends and corners");
    h.run();
    assert!(h.query_by_label("Most space between").is_none(), "no space to give");
    press(&mut h, "Apply");
    let t = &h.state().session.model.types.railing["Railing - 1000mm"];
    let post = t.posts.iter().find(|p| p.kind == bimcraft_core::model::PostKind::Post).unwrap();
    assert_eq!(post.spacing, 0.0);
}

/// What Edit Railing looks like: `BIMCRAFT_RAILING_DUMP=<folder>` writes it with a rail, a post and a baluster picked, in
/// the three looks.
#[test]
fn edit_railing_screenshots() {
    let Ok(folder) = std::env::var("BIMCRAFT_RAILING_DUMP") else { return };
    std::fs::create_dir_all(&folder).unwrap();
    for (dark, look) in [(false, "light"), (true, "dark")] {
        let mut h = app(BOX);
        if dark {
            h.ctx.set_theme(egui::Theme::Dark);
        }
        edit_railing(&mut h);
        press(&mut h, "+ Post");
        for (pick, name) in [("Top Rail", "rail"), ("Post", "post"), ("Baluster", "baluster")] {
            press(&mut h, pick);
            h.run_steps(6);
            h.render().unwrap().save(std::path::Path::new(&folder).join(format!("railing-{name}-{look}.png"))).unwrap();
        }
    }
}

/// A project with the box and an L-shaped profile family "Shoe" (type `Std`), its top on its origin.
fn with_shoe() -> String {
    let pts = [[-20, -60], [40, -60], [40, -40], [0, -40], [0, 0], [-20, 0]];
    let lines: Vec<String> = (0..pts.len())
        .map(|i| {
            let (a, b) = (pts[i], pts[(i + 1) % pts.len()]);
            format!("{{\"start\": [{}, {}], \"end\": [{}, {}]}}", a[0], a[1], b[0], b[1])
        })
        .collect();
    format!(
        "{BOX}\nfamily {{\"name\": \"Shoe\", \"category\": \"profile\", \"types\": {{\"Std\": {{}}}}, \"profile\": [{}]}}",
        lines.join(", ")
    )
}

#[test]
fn edit_railing_shapes_a_rail_by_a_profile_family() {
    let mut h = app(&with_shoe());
    edit_railing(&mut h);
    press(&mut h, "Top Rail");
    assert!(h.query_by_label("Diameter").is_some() || h.query_by_label("Width").is_some(), "its own shape first");
    // The Profile drop-down, the rail's first that reads None (above its material's): None, then each profile family's types.
    h.get_all_by_role(Role::ComboBox)
        .filter(|n| n.value().as_deref() == Some("None"))
        .min_by(|a, b| a.rect().top().total_cmp(&b.rect().top()))
        .expect("the Profile drop-down, reading None")
        .click_accesskit();
    h.run();
    press(&mut h, "Shoe : Std");
    assert!(h.query_by_label("Width").is_none() && h.query_by_label("Diameter").is_none(), "the profile takes the shape's place");
    press(&mut h, "OK");
    let t = h.state().session.model.types.railing.get("Railing - 1000mm").cloned().unwrap();
    let p = t.rails[0].profile.clone().expect("the rail's profile");
    assert_eq!((p.family.as_str(), p.type_name.as_str()), ("Shoe", "Std"));
}

/// Edit Railing with the top rail shaped by a profile: `BIMCRAFT_RAILING_DUMP=<folder>` writes it in light and dark.
#[test]
fn edit_railing_profile_screenshots() {
    let Ok(folder) = std::env::var("BIMCRAFT_RAILING_DUMP") else { return };
    std::fs::create_dir_all(&folder).unwrap();
    for (dark, look) in [(false, "light"), (true, "dark")] {
        let mut h = app(&with_shoe());
        if dark {
            h.ctx.set_theme(egui::Theme::Dark);
        }
        h.state_mut()
            .session
            .execute(
                "type",
                &serde_json::json!({"category": "railing", "name": "Railing - 1000mm",
                    "rails": [{"name": "Top Rail", "profile": {"family": "Shoe", "type": "Std"}, "height": 1000}],
                    "posts": [{"name": "Baluster", "kind": "baluster", "width": 20, "spacing": 120, "top": "Top Rail"}]}),
            )
            .unwrap();
        edit_railing(&mut h);
        press(&mut h, "Top Rail");
        h.run_steps(6);
        h.render().unwrap().save(std::path::Path::new(&folder).join(format!("railing-profile-{look}.png"))).unwrap();
    }
}

#[test]
fn a_stairs_railing_says_whether_it_stands_over_the_stringer_and_a_tick_moves_it() {
    let mut h = app(&format!("{BOX}\nstair {{\"start\": [2000, 1000], \"angle\": 90}}"));
    let stair = ids(&h, "stair")[0];
    assert!(h.state_mut().run("railing", json!({"host": stair, "side": "left"})).is_some());
    let railing = ids(&h, "railing")[0];
    let over = |h: &Harness<BimApp>| match h.state().session.model.elements.get(railing) {
        Some(Element::Railing(r)) => r.over_stringer,
        _ => panic!("the railing"),
    };
    assert!(over(&h), "a new one stands over the stringer");
    h.state_mut().selection = vec![railing];
    h.run();
    h.get_by_role_and_label(Role::CheckBox, "Over Stringer").scroll_to_me();
    h.run();
    pick(&mut h, Role::CheckBox, "Over Stringer");
    assert!(!over(&h), "unticked, it stands in from the stair's edge");
    // A railing along a drawn line has no stringer to stand over, and no such row.
    assert!(h.state_mut().run("railing", json!({"path": [[1000, 500], [1000, 5500]]})).is_some());
    let drawn = *ids(&h, "railing").iter().find(|id| **id != railing).unwrap();
    h.state_mut().selection = vec![drawn];
    h.run();
    assert!(h.query_by_role_and_label(Role::CheckBox, "Over Stringer").is_none());
}

#[test]
fn a_railing_selected_offers_edit_path_and_edit_hosts() {
    let mut h = app(&format!("{BOX}\nstair {{\"start\": [2000, 1000], \"angle\": 90}}\nrailing {{\"path\": [[1000, 500], [1000, 5500]]}}"));
    let (stair, railing) = {
        let m = &h.state().session.model;
        let find = |c: &str| m.elements.iter().find(|(_, e)| e.category() == c).map(|(id, _)| *id).unwrap();
        (find("stair"), find("railing"))
    };
    h.state_mut().selection = vec![railing];
    h.state_mut().raise_context();
    h.run();
    // Edit Path: its line, redrawn as lines, and Finish keeps it.
    press(&mut h, "Edit Path");
    assert_eq!(h.state().sketch.as_ref().map(|sk| sk.lines.len()), Some(1));
    h.state_mut().finish_sketch();
    h.run();
    assert!(h.state().sketch.is_none() && h.state().selection == vec![railing]);
    // Edit Hosts: a click on the stair adds it.
    press(&mut h, "Edit Hosts");
    assert!(h.state_mut().railing_host_pick_up(&[stair]));
    let Some(Element::Railing(rl)) = h.state().session.model.elements.get(railing) else { panic!() };
    assert_eq!(rl.hosts.len(), 1);
    press(&mut h, "Finish");
    assert!(h.state().railing_hosts.is_none());
}

#[test]
fn tab_picks_a_part_of_the_selected_railing_and_delete_leaves_it_out_of_the_pattern() {
    let script = format!(
        "{BOX}\n{}\n{}",
        r#"type {"category": "railing", "name": "P", "rails": [{"name": "Top", "width": 50, "height": 1000}], "posts": [{"name": "Post", "width": 50, "spacing": 1000}]}"#,
        r#"railing {"path": [[1000, 500], [4000, 500]], "type": "P"}"#
    );
    let mut h = app(&script);
    let railing = h.state().session.model.elements.iter().find(|(_, e)| e.category() == "railing").map(|(id, _)| *id).unwrap();
    h.state_mut().selection = vec![railing];
    h.run();
    // Tab over the railing's start: its first post, then the rail over it, then the whole railing again.
    let list = {
        let m = &h.state().session.model;
        let Some(Element::Railing(rl)) = m.elements.get(railing) else { panic!() };
        bimcraft_core::railings::parts_near(m, rl, P2(1000.0, 500.0), 30.0)
    };
    assert_eq!(list.first().map(|p| p.kind), Some(bimcraft_core::model::RailingPartKind::Post), "{list:?}");
    assert!(h.state_mut().railing_tab(railing, &list));
    h.run();
    assert!(h.query_by_label("Post: Post 1").is_some(), "the post's own Properties");
    assert!(h.query_by_label("Delete from Pattern").is_some());
    // Delete from Pattern: the post left out, the railing kept and still selected.
    press(&mut h, "Delete from Pattern");
    let m = &h.state().session.model;
    let Some(Element::Railing(rl)) = m.elements.get(railing) else { panic!("the railing stays") };
    assert!(rl.parts.iter().any(|e| e.excluded && e.at.index == 0));
    assert_eq!(
        bimcraft_core::railings::parts(m, rl).iter().filter(|p| p.at.kind == bimcraft_core::model::RailingPartKind::Post).count(),
        3
    );
    // With the railing alone selected, its deleted parts can be put back.
    h.run();
    press(&mut h, "Put Back Deleted Parts (1)");
    let Some(Element::Railing(rl)) = h.state().session.model.elements.get(railing) else { panic!() };
    assert!(rl.parts.is_empty());
}

#[test]
fn undo_in_edit_path_takes_back_the_last_change_to_the_path_not_the_model() {
    let mut h = app(&format!("{BOX}\nrailing {{\"path\": [[1000, 500], [1000, 5500]]}}"));
    let railing = ids(&h, "railing")[0];
    h.state_mut().selection = vec![railing];
    h.state_mut().raise_context();
    h.run();
    let steps = h.state().session.history().len();
    press(&mut h, "Edit Path");
    let lines = |h: &Harness<BimApp>| h.state().sketch.as_ref().map(|sk| sk.lines.len());
    assert_eq!(lines(&h), Some(1));
    // A line on from its end.
    press(&mut h, "Line");
    click(&mut h, P2(1000.0, 5500.0));
    click(&mut h, P2(3000.0, 5500.0));
    key(&mut h, Key::Escape);
    assert_eq!(lines(&h), Some(2));
    // Ctrl+Z takes the line back.
    h.key_press_modifiers(Modifiers::COMMAND, Key::Z);
    h.run();
    assert_eq!(lines(&h), Some(1));
    // Again, and Undo on the toolbar: the sketch's, never the model's behind it.
    click(&mut h, P2(1000.0, 5500.0));
    click(&mut h, P2(3000.0, 5500.0));
    key(&mut h, Key::Escape);
    assert_eq!(lines(&h), Some(2));
    press(&mut h, "Undo");
    assert_eq!(lines(&h), Some(1), "the toolbar's Undo takes back the line");
    assert_eq!(h.state().session.history().len(), steps, "and the model is as it was");
    assert!(h.state().sketch.is_some(), "still editing the path");
}

#[test]
fn edit_railing_shapes_a_baluster_by_a_family() {
    let mut h = app(BOX);
    // A new family of the category starts as a turned baluster a railing can use.
    let family = crate::editor::FamilyEditor::blank(bimcraft_core::family::Category::Baluster);
    let mut json = serde_json::to_value(family.family().unwrap()).unwrap();
    json["name"] = serde_json::json!("Spindle");
    h.state_mut().session.execute("family", &json).unwrap();
    edit_railing(&mut h);
    press(&mut h, "Baluster");
    assert!(h.query_by_label("Width (across)").is_some());
    h.get_all_by_role(Role::ComboBox).find(|c| c.value().as_deref() == Some("Rectangle")).unwrap().click_accesskit();
    h.run();
    assert!(h.query_by_label("Circle").is_some(), "the plain shapes stay in the list");
    press(&mut h, "Spindle : Standard");
    assert!(h.query_by_label("Width (across)").is_none(), "its family sizes it");
    if let Ok(folder) = std::env::var("BIMCRAFT_RAILING_DUMP") {
        std::fs::create_dir_all(&folder).unwrap();
        h.run_steps(6);
        h.render().unwrap().save(std::path::Path::new(&folder).join("railing-family.png")).unwrap();
    }
    press(&mut h, "OK");
    let t = h.state().session.model.types.railing.get("Railing - 1000mm").cloned().unwrap();
    assert_eq!(t.posts[0].family.as_ref().map(|f| (f.family.as_str(), f.type_name.as_str())), Some(("Spindle", "Standard")));
}

#[test]
fn a_posts_new_family_is_named_a_post_and_a_balusters_a_baluster() {
    let title = |h: &Harness<BimApp>| h.state().active_family().map(|ed| ed.title().to_string());
    for (add, name) in [("+ Post", "Post 1"), ("+ Baluster", "Baluster 1")] {
        let mut h = app(BOX);
        edit_railing(&mut h);
        press(&mut h, add);
        // The New beside the upright's own Shape list: a post has newels' rows too.
        let from = h.get_by_role_and_label(Role::ComboBox, "Shape").rect().center();
        let at = h.get_all_by_label("New").map(|n| n.rect().center()).min_by(|a, b| a.distance(from).total_cmp(&b.distance(from)));
        click_at(&mut h, at.unwrap());
        h.run();
        assert_eq!(title(&h).as_deref(), Some(name), "{add}: {}", h.state().status.text);
    }
}

/// New, Edit, Duplicate and Load beside a row's list of families: the dialog waits while the family is drawn, and comes back
/// with it picked and what was typed kept, nothing put on the type before OK.
#[test]
fn a_rails_profile_is_drawn_from_edit_railing_which_waits_for_it() {
    let mut h = app(BOX);
    edit_railing(&mut h);
    press(&mut h, "Top Rail");
    let before = h.state().session.model.types.railing["Railing - 1000mm"].clone();
    let title = |h: &Harness<BimApp>| h.state().active_family().map(|ed| ed.title().to_string());
    let shown = |h: &Harness<BimApp>| h.query_by_label("Edit Railing: Railing - 1000mm").is_some();
    // Something typed and not applied.
    press(&mut h, "+ Baluster");
    press(&mut h, "Top Rail");
    press(&mut h, "New");
    h.run();
    assert_eq!(title(&h).as_deref(), Some("Rail Profile 1"), "the Family Editor, on a profile to change");
    assert!(!shown(&h), "the dialog waits");
    let f = h.state().active_family().unwrap().family().unwrap();
    assert!(f.is_profile());
    press(&mut h, "Load into Project and Close");
    h.run();
    assert!(shown(&h) && title(&h).is_none(), "and is back");
    assert_eq!(h.state().session.model.types.railing["Railing - 1000mm"], before, "nothing applied");
    press(&mut h, "OK");
    let t = h.state().session.model.types.railing["Railing - 1000mm"].clone();
    // The baluster every type has until told otherwise, and the one added.
    assert_eq!((before.posts.len(), t.posts.len()), (0, 2), "what was typed is kept");
    let top = t.rails.iter().find(|r| r.name == "Top Rail").unwrap();
    assert_eq!(top.profile.as_ref().map(|p| p.family.as_str()), Some("Rail Profile 1"));
    // It starts at the rail's own shape and size, so the railing stands as high as it did.
    assert_eq!(bimcraft_core::railings::height(&t), bimcraft_core::railings::height(&before));

    // A copy, closed without loading: the row is as it was.
    edit_railing(&mut h);
    press(&mut h, "Top Rail");
    press(&mut h, "Duplicate");
    h.run();
    assert_eq!(title(&h).as_deref(), Some("Rail Profile 2"));
    press(&mut h, "Close Family");
    h.run();
    if h.query_by_label("Close Without Loading").is_some() {
        press(&mut h, "Close Without Loading");
        h.run();
    }
    assert!(shown(&h));
    assert!(!h.state().status.text.contains("goes back to the dialog"), "the note of the way back goes with the trip");
    press(&mut h, "Edit");
    h.run();
    assert_eq!(title(&h).as_deref(), Some("Rail Profile 1"));
    press(&mut h, "Load into Project and Close");
    h.run();
    assert!(shown(&h));
    press(&mut h, "Cancel");
    assert_eq!(h.state().session.model.types.railing["Railing - 1000mm"], t);
}

/// Load beside a baluster's list takes a family from a file into the row, and one of another kind is not picked.
#[test]
fn a_balusters_family_is_loaded_from_edit_railing() {
    let dir = tempfile::tempdir().unwrap();
    let save = |name: &str, category: bimcraft_core::family::Category| {
        let mut json = serde_json::to_value(crate::editor::FamilyEditor::blank(category).family().unwrap()).unwrap();
        json["name"] = serde_json::json!(name);
        let path = dir.path().join(format!("{name}.json"));
        let mut s = Session::new();
        s.execute("family", &json).unwrap();
        s.execute("family", &serde_json::json!({"name": name, "save": path.to_string_lossy()})).unwrap();
        path
    };
    let answer = |h: &mut Harness<BimApp>, path: &std::path::Path| {
        let tx = crate::dialog::BEGUN.with(|b| b.borrow_mut().pop()).expect("a dialog was begun");
        tx.send(Some(vec![path.to_path_buf()])).unwrap();
        h.run();
        h.run();
    };
    let (spindle, stool) =
        (save("Spindle", bimcraft_core::family::Category::Baluster), save("Stool", bimcraft_core::family::Category::Furniture));
    // One the project has, defined otherwise: loading it asks first.
    let there = save("Chair", bimcraft_core::family::Category::Baluster);
    let mut h = app(BOX);
    edit_railing(&mut h);
    press(&mut h, "Baluster");
    press(&mut h, "Load…");
    answer(&mut h, &stool);
    assert!(h.query_by_label_contains("Stool is of the category").is_some());
    // A load given up at its question is not picked, nor is the next one that no row asked for.
    press(&mut h, "Load…");
    answer(&mut h, &there);
    press_near(&mut h, "Cancel", "Overwrite the existing version");
    h.run();
    assert!(h.state().family_loading.is_none() && h.state().picker_load.is_none());
    press(&mut h, "Load…");
    answer(&mut h, &spindle);
    assert!(h.query_by_label("Width (across)").is_none(), "its family sizes it");
    press(&mut h, "OK");
    let t = &h.state().session.model.types.railing["Railing - 1000mm"];
    let b = t.posts.iter().find(|p| p.name == "Baluster").unwrap();
    assert_eq!(b.family.as_ref().map(|f| f.family.as_str()), Some("Spindle"));
}

/// Edit Hosts' Finish starts the Options Bar in the Tools palette's layout.
#[test]
fn edit_hosts_has_finish_at_the_options_bars_start_in_the_tools_layout() {
    let mut h = bimcraft(&format!("{BOX}\nrailing {{\"path\": [[1000, 500], [1000, 5500]]}}"));
    let railing = ids(&h, "railing")[0];
    h.state_mut().railing_hosts = Some(crate::railingtype::HostEdit { railing, pick: None });
    h.run();
    let f = h.get_by_label("Finish Hosts").rect();
    assert!(f.left() >= h.state().view_rect.left(), "{f:?}");
    press(&mut h, "Finish Hosts");
    assert!(h.state().railing_hosts.is_none());
    assert_eq!(h.state().selection, vec![railing]);
}
