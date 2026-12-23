//! Annotate > Region: filled and masking regions sketched in the plan, their type and boundary in the Options Bar and
//! Properties; Manage > Fill Patterns: the region types and fill patterns, edited as a draft and applied as one step.

use super::*;
use bimcraft_core::fills::{HatchLine, Target};

fn rectangle(h: &mut Harness<BimApp>, a: P2, b: P2) {
    press(h, "Rectangle");
    click(h, a);
    click(h, b);
}

#[test]
fn a_filled_region_is_sketched_in_the_options_bars_type_and_line_style_any_number_of_loops() {
    let mut h = app(BOX);
    press(&mut h, "Annotate");
    press(&mut h, "Filled Region");
    assert!(h.query_by_label("Modify | Create Filled Region Boundary").is_some());
    // The type is the Type Selector's alone; the Options Bar has the line style.
    assert!(h.query_by_role_and_label(Role::ComboBox, "Region Type").is_none());
    press(&mut h, "Type Selector");
    press(&mut h, "Crosshatch");
    choose(&mut h, "Line Style", "<Invisible lines>");
    rectangle(&mut h, P2(1000.0, 1000.0), P2(3000.0, 3000.0));
    rectangle(&mut h, P2(5000.0, 1000.0), P2(7000.0, 2000.0));
    press(&mut h, "Finish Edit Mode");
    let regions = ids(&h, "region");
    assert_eq!(regions.len(), 1, "{}", h.state().status.text);
    let r = regions[0];
    assert_eq!((field(&h, r, "type"), field(&h, r, "line_style")), (json!("Crosshatch"), json!(null)));
    assert_eq!(field(&h, r, "area_m2"), json!(6.0), "two loops, one region");
    assert_eq!(h.state().selection, vec![r]);
    // Its type only in the Type Selector, its lines in Properties; its sketch with Edit Boundary.
    press(&mut h, "Modify | Filled Regions");
    assert!(h.query_by_role_and_label(Role::ComboBox, "Region Type").is_none(), "type is only in the Type Selector");
    press(&mut h, "Type Selector");
    press(&mut h, "Sand");
    choose(&mut h, "Line Style", "Wide Lines");
    assert_eq!((field(&h, r, "type"), field(&h, r, "line_style")), (json!("Sand"), json!("Wide Lines")));
    press(&mut h, "Edit Boundary");
    assert_eq!(h.state().sketch.as_ref().map(|s| s.lines.len()), Some(8));
    press(&mut h, "Cancel Edit Mode");
}

#[test]
fn a_masking_region_starts_in_masking_with_its_lines_unseen_and_fr_starts_a_filled_one() {
    let mut h = app(BOX);
    press(&mut h, "Annotate");
    press(&mut h, "Masking Region");
    assert!(h.query_by_label("Modify | Create Masking Region Boundary").is_some());
    rectangle(&mut h, P2(-500.0, 2000.0), P2(1500.0, 4000.0));
    press(&mut h, "Finish Edit Mode");
    let r = ids(&h, "region")[0];
    assert_eq!((field(&h, r, "type"), field(&h, r, "line_style")), (json!("Masking"), json!(null)));
    key(&mut h, Key::Escape);
    shortcut(&mut h, "FR");
    assert!(h.query_by_label("Modify | Create Filled Region Boundary").is_some());
}

#[test]
fn fill_patterns_are_made_and_changed_in_one_step_and_the_region_types_that_fill_with_them_follow() {
    let mut h = app(BOX);
    annotation(&mut h, "Fill Patterns");
    assert!(h.state().fill_patterns_dialog.is_some());
    // A simple pattern of its own: 30°, 3 mm, crosshatched.
    press(&mut h, "New Pattern");
    press(&mut h, "Simple Lines");
    type_into(&mut h, "Pattern 1: Name", "Lattice");
    // Its lines in Edit Lines: 30° and 120°, 3 mm apart; no columns of a simple pattern in the list.
    assert!(h.query_by_label("Lattice: Angle").is_none() && h.query_by_label("Lattice: Crosshatch").is_none());
    press(&mut h, "Lattice: Edit Lines");
    assert!(h.query_by_label("Lattice line 1: Shift").is_none() && h.query_by_label("Lattice line 1: Dashes").is_none(), "whole lines");
    type_into(&mut h, "Lattice line 1: Angle", "30");
    type_into(&mut h, "Lattice line 1: Spacing", "3");
    press(&mut h, "Add Line");
    type_into(&mut h, "Lattice line 2: Angle", "120");
    type_into(&mut h, "Lattice line 2: Spacing", "3");
    let steps = h.state().session.history().len();
    press(&mut h, "OK");
    assert!(h.state().fill_patterns_dialog.is_none(), "{}", h.state().status.text);
    let m = &h.state().session.model;
    assert_eq!(m.fill_patterns["Lattice"].target, Target::Drafting);
    assert_eq!(m.fill_patterns["Lattice"].lines, vec![HatchLine::simple(30.0, 3.0), HatchLine::simple(120.0, 3.0)]);
    assert_eq!(h.state().session.history().len(), steps + 1);
    assert_eq!(h.state().session.history().last(), Some(&"Fill Patterns"));
    // A type filling with it follows its new name.
    h.state_mut().session.execute("filled_region_type", &json!({"name": "Lattice Red", "foreground": "Lattice"})).unwrap();
    h.run();
    annotation(&mut h, "Fill Patterns");
    type_into(&mut h, "Lattice: Name", "Trellis");
    press(&mut h, "OK");
    assert_eq!(h.state().session.model.region_types["Lattice Red"].foreground.as_deref(), Some("Trellis"));
}

#[test]
fn patterns_come_in_from_a_pat_file_go_out_to_one_and_a_custom_one_is_kept_as_it_came() {
    let dir = std::env::temp_dir().join(format!("bimcraft-ui-pat-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let file = dir.join("in.pat");
    std::fs::write(
        &file,
        ";%UNITS=MM\n*Herringbone\n;%TYPE=MODEL\n45, 0,0, 0,100, 200,-200\n135, 0,0, 0,100, 200,-200\n*Flat\n0,0,0,0,0\n",
    )
    .unwrap();
    let mut h = app(BOX);
    annotation(&mut h, "Fill Patterns");
    h.state_mut().import_patterns(&file);
    h.run();
    assert!(h.query_by_label_contains("Flat").is_some(), "what was left out is said in the dialog");
    // A custom pattern is kept as it came: it has no Edit Lines.
    assert!(h.query_by_label("Herringbone: Edit Lines").is_none());
    press(&mut h, "OK");
    let m = &h.state().session.model;
    let p = &m.fill_patterns["Herringbone"];
    assert_eq!(p.target, Target::Model);
    assert_eq!(p.lines.len(), 2);
    assert_eq!(p.lines[1].dashes, [200.0, -200.0]);
    // And out to a file, read back the same.
    let out = dir.join("out");
    let drafted: Vec<(String, bimcraft_core::fills::FillPattern)> = m.fill_patterns.iter().map(|(n, p)| (n.clone(), p.clone())).collect();
    h.state_mut().export_patterns(&out, &drafted);
    let back = bimcraft_core::pat::read_file(&dir.join("out.pat")).unwrap();
    assert!(back.patterns.iter().any(|(n, q)| n == "Herringbone" && q == &h.state().session.model.fill_patterns["Herringbone"]));
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn align_moves_a_regions_model_pattern_onto_the_line_picked_first() {
    let square = r#"[[[1000,1000],[4000,1000]],[[4000,1000],[4000,4000]],[[4000,4000],[1000,4000]],[[1000,4000],[1000,1000]]]"#;
    let mut h = app(&format!(
        "{BOX}\nfilled_region_type {{\"name\": \"Tiles\", \"foreground\": \"Tile 300\"}}\nfilled_region {{\"sketch\": {square}, \"type\": \"Tiles\", \"line_style\": null}}\ndetail_line {{\"start\": [500, 1000], \"end\": [500, 5000]}}"
    ));
    let region = ids(&h, "region")[0];
    shortcut(&mut h, "AL");
    click(&mut h, P2(500.0, 3000.0));
    // A tile line, 2100 mm east: the pattern moves 1600 mm west.
    click(&mut h, P2(2100.0, 2500.0));
    assert_eq!(field(&h, region, "pattern_origin"), json!([-1600.0, 0.0]));
    assert_eq!(h.state().tool, Tool::Align(None));
}

#[test]
fn align_on_a_pattern_asks_the_core_where_it_starts_and_says_what_the_core_refuses() {
    let square = r#"[[[1000,1000],[4000,1000]],[[4000,1000],[4000,4000]],[[4000,4000],[1000,4000]],[[1000,4000],[1000,1000]]]"#;
    let mut h = app(&format!(
        "{BOX}\nfilled_region_type {{\"name\": \"Tiles\", \"foreground\": \"Tile 300\"}}\nfilled_region {{\"sketch\": {square}, \"type\": \"Tiles\", \"line_style\": null}}"
    ));
    let region = ids(&h, "region")[0];
    // A reference of no length: only `Model::align_pattern` refuses it, in its own words, and the tool stays on it.
    let none = (P2(500.0, 3000.0), P2(500.0, 3000.0));
    h.state_mut().tool = Tool::Align(Some(none));
    h.run();
    click(&mut h, P2(2100.0, 2500.0));
    let s = &h.state().status;
    assert!(s.error && s.text.contains("no length"), "{s:?}");
    assert_eq!(field(&h, region, "pattern_origin"), json!([0.0, 0.0]));
    assert_eq!(h.state().tool, Tool::Align(Some(none)));
}

#[test]
fn edit_type_during_a_region_sketch_creates_a_type_with_independent_fill_layers() {
    let mut h = app(BOX);
    shortcut(&mut h, "FR");
    press(&mut h, "Edit Type");
    assert!(h.query_by_label("Type Properties").is_some());
    press(&mut h, "Duplicate…");
    type_into(&mut h, "New type", "Earth on gray");
    press(&mut h, "Create");
    choose(&mut h, "Foreground Pattern", "Diagonal Up");
    choose(&mut h, "Background Pattern", "Solid fill");
    press(&mut h, "Masking");
    let steps = h.state().session.history().len();
    press(&mut h, "OK");
    let ty = &h.state().session.model.region_types["Earth on gray"];
    assert_eq!(ty.foreground.as_deref(), Some("Diagonal Up"));
    assert_eq!(ty.background.as_deref(), Some("Solid fill"));
    assert!(ty.masking);
    assert_eq!(h.state().session.history().len(), steps + 1);
    assert_eq!(h.state().sketch.as_ref().unwrap().region.0, "Earth on gray");
    rectangle(&mut h, P2(1000.0, 1000.0), P2(3000.0, 3000.0));
    press(&mut h, "Finish Edit Mode");
    assert_eq!(field(&h, ids(&h, "region")[0], "type"), json!("Earth on gray"));
}

#[test]
fn region_edit_type_changes_all_instances_renames_and_cancels_a_duplicate() {
    let mut h = app(&format!(
        r#"{BOX}
filled_region {{"sketch": [[[1000,1000],[3000,1000]],[[3000,1000],[3000,3000]],[[3000,3000],[1000,3000]],[[1000,3000],[1000,1000]]]}}
filled_region {{"sketch": [[[4000,1000],[5000,1000]],[[5000,1000],[5000,2000]],[[5000,2000],[4000,2000]],[[4000,2000],[4000,1000]]]}}"#
    ));
    let regions = ids(&h, "region");
    h.state_mut().selection = vec![regions[0]];
    h.run();
    press(&mut h, "Edit Type");
    press(&mut h, "Rename…");
    type_into(&mut h, "New name", "Shared fill");
    press(&mut h, "Rename");
    choose(&mut h, "Foreground Pattern", "<None>");
    choose(&mut h, "Background Pattern", "Crosshatch");
    h.get_all_by_label("Apply").max_by(|a, b| a.rect().left().total_cmp(&b.rect().left())).unwrap().click_accesskit();
    h.run();
    assert!(h.query_by_label("Type Properties").is_some());
    for r in &regions {
        assert_eq!(field(&h, *r, "type"), json!("Shared fill"));
    }
    assert_eq!(h.state().session.model.region_types["Shared fill"].background.as_deref(), Some("Crosshatch"));
    let before = h.state().session.model.to_json().unwrap();
    press(&mut h, "Duplicate…");
    type_into(&mut h, "New type", "Discard me");
    press(&mut h, "Create");
    press(&mut h, "Cancel");
    assert_eq!(h.state().session.model.to_json().unwrap(), before);
    key(&mut h, Key::Escape);
    h.key_press_modifiers(Modifiers::COMMAND, Key::Z);
    h.run();
    assert!(!h.state().session.model.region_types.contains_key("Shared fill"));
}

#[test]
fn region_sketch_snaps_to_detail_lines_and_existing_region_boundaries() {
    use bimcraft_core::snap::Kind;
    let mut h = app(&format!(
        r#"{BOX}
detail_line {{"points": [[1000,1000],[5000,1000]]}}
filled_region {{"sketch": [[[2000,3000],[6000,3000]],[[6000,3000],[6000,5000]],[[6000,5000],[2000,5000]],[[2000,5000],[2000,3000]]]}}"#
    ));
    shortcut(&mut h, "FR");
    let f = hover(&mut h, P2(1030.0, 1020.0)).unwrap();
    assert_eq!((f.kind, f.at), (Kind::Endpoint, P2(1000.0, 1000.0)));
    click(&mut h, P2(1030.0, 1020.0));
    let f = hover(&mut h, P2(4020.0, 3030.0)).unwrap();
    assert_eq!((f.kind, f.at), (Kind::Midpoint, P2(4000.0, 3000.0)));
    click(&mut h, P2(4020.0, 3030.0));
    let line = &h.state().sketch.as_ref().unwrap().lines[0];
    assert_eq!((line.start(), line.end()), (P2(1000.0, 1000.0), P2(4000.0, 3000.0)));
}

#[test]
fn new_region_types_reject_duplicate_names_without_overwriting_existing_types() {
    let mut h = app(BOX);
    shortcut(&mut h, "FR");
    press(&mut h, "Edit Type");
    let before = h.state().session.model.to_json().unwrap();
    // A copy under a name another type has is refused at once, in the dialog, with nothing done.
    press(&mut h, "Duplicate…");
    type_into(&mut h, "New type", "Crosshatch");
    press(&mut h, "Create");
    assert!(h.query_by_label_contains("already in use").is_some());
    press(&mut h, "OK");
    assert!(h.state().fill_patterns_dialog.is_none());
    assert_eq!(h.state().session.model.to_json().unwrap(), before);
    press(&mut h, "Edit Type");
    press(&mut h, "Duplicate…");
    type_into(&mut h, "New type", "My new region");
    press(&mut h, "Create");
    choose(&mut h, "Foreground Pattern", "Sand");
    press(&mut h, "OK");
    assert!(h.state().fill_patterns_dialog.is_none(), "{}", h.state().status.text);
    assert_eq!(h.state().session.model.region_types["My new region"].foreground.as_deref(), Some("Sand"));
}

#[test]
fn edit_type_keeps_annotation_boundary_styles_and_pattern_placement_and_imports_pat_patterns() {
    let mut h = app(BOX);
    shortcut(&mut h, "FR");
    choose(&mut h, "Line Style", "Wide Lines");
    rectangle(&mut h, P2(1000.0, 1000.0), P2(4000.0, 3000.0));
    key(&mut h, Key::Escape);
    click(&mut h, P2(2000.0, 1000.0));
    choose(&mut h, "Line Style", "<Invisible lines>");
    press(&mut h, "Finish Edit Mode");
    let id = ids(&h, "region")[0];
    h.state_mut().session.execute("move", &json!({"ids": [id], "by": [150, 75]})).unwrap();
    h.state_mut().session.execute("rotate", &json!({"ids": [id], "about": [0, 0], "angle": 30})).unwrap();
    h.run();
    let Some(Element::FilledRegion(before)) = h.state().session.model.elements.get(id).cloned() else { panic!("region") };
    assert!(before.sketch.iter().any(|l| l.invisible));
    assert!(before.sketch.iter().any(|l| l.style.as_deref() == Some("Wide Lines")));
    press(&mut h, "Edit Type");
    press(&mut h, "Duplicate…");
    type_into(&mut h, "New type", "Annotation Hatch");
    press(&mut h, "Create");
    press(&mut h, "Foreground Pattern: Edit Patterns");
    let dir = tempfile::tempdir().unwrap();
    let pat = dir.path().join("annotation.pat");
    std::fs::write(&pat, ";%UNITS=MM\n*Annotation Pattern\n;%TYPE=MODEL\n45,0,0,0,100\n").unwrap();
    h.state_mut().import_patterns(&pat);
    h.run();
    press(&mut h, "Annotation Pattern: Edit Lines");
    press(&mut h, "Add Line");
    type_into(&mut h, "Annotation Pattern line 2: Spacing", "200");
    press(&mut h, "‹ Back");
    choose(&mut h, "Foreground Pattern", "Annotation Pattern");
    press(&mut h, "OK");
    assert!(h.state().fill_patterns_dialog.is_none(), "{}", h.state().status.text);
    let Some(Element::FilledRegion(after)) = h.state().session.model.elements.get(id) else { panic!("region") };
    assert_eq!(after.type_name, "Annotation Hatch");
    assert_eq!(
        (&after.sketch, after.pattern_origin, after.pattern_angle, &after.line_style),
        (&before.sketch, before.pattern_origin, before.pattern_angle, &before.line_style)
    );
    let p = &h.state().session.model.fill_patterns["Annotation Pattern"];
    assert_eq!((p.target, p.lines.len()), (Target::Model, 2));
    assert_eq!(p.lines[1].spacing, 200.0);
}

#[test]
fn a_still_section_keeps_its_drawing_and_a_zoom_draws_it_again() {
    let mut h = app(&format!("{BOX}\nsection {{\"start\": [-1000, 3000], \"end\": [9000, 3000]}}"));
    browse(&mut h, "Section 1");
    h.run();
    let drawn = |h: &Harness<BimApp>| h.state().cut.drawings;
    let still = drawn(&h);
    assert!(still >= 1, "the drawing over the picture was made");
    // Frames that change nothing: the pointer resting in the window.
    h.hover_at(pos2(640.0, 400.0));
    h.run();
    let resting = drawn(&h);
    for _ in 0..5 {
        h.step();
    }
    assert_eq!(drawn(&h), resting, "frames that change nothing made the drawing again");
    h.event(Event::MouseWheel {
        unit: MouseWheelUnit::Point,
        delta: vec2(0.0, 120.0),
        phase: TouchPhase::Move,
        modifiers: Modifiers::NONE,
        source: egui::MouseWheelSource::Unknown,
    });
    h.run();
    assert!(drawn(&h) > resting, "a zoom draws it again");
}

#[test]
fn a_pan_or_a_zoom_of_a_section_with_a_region_over_it_draws_the_picture_once_a_frame() {
    let square = r#"[[[1000,1000],[4000,1000]],[[4000,1000],[4000,4000]],[[4000,4000],[1000,4000]],[[1000,4000],[1000,1000]]]"#;
    let mut h = app(&format!(
        "{BOX}\nsection {{\"start\": [-1000, 3000], \"end\": [9000, 3000]}}\nfilled_region_type {{\"name\": \"Tiles\", \"foreground\": \"Tile 300\"}}"
    ));
    let section = ids(&h, "section")[0];
    let sketch: Value = serde_json::from_str(square).unwrap();
    h.state_mut()
        .session
        .execute("filled_region", &json!({"view": section, "type": "Tiles", "line_style": null, "sketch": sketch}))
        .unwrap();
    browse(&mut h, "Section 1");
    h.run();
    let drawn = |h: &Harness<BimApp>| h.state().cut.pictures;
    let still = drawn(&h);
    assert!(still >= 1, "the section's picture was drawn");
    h.run();
    assert_eq!(drawn(&h), still, "a still window draws nothing again");
    // The frames after a wheel notch, which egui spreads over several: a picture each, and one only.
    let centre = pos2(640.0, 400.0);
    h.hover_at(centre);
    h.run();
    h.event(Event::MouseWheel {
        unit: MouseWheelUnit::Point,
        delta: vec2(0.0, 120.0),
        phase: TouchPhase::Move,
        modifiers: Modifiers::NONE,
        source: egui::MouseWheelSource::Unknown,
    });
    let mut zoom = Vec::new();
    for _ in 0..10 {
        let before = drawn(&h);
        h.step();
        zoom.push(drawn(&h) - before);
    }
    assert!(zoom.iter().filter(|n| **n > 0).count() >= 2, "the wheel zoomed over a few frames: {zoom:?}");
    assert!(zoom.iter().all(|n| *n <= 1), "a frame of the zoom drew the picture {zoom:?} times");
    // A pan, by the middle button, frame by frame.
    h.run();
    let to = centre + vec2(80.0, 40.0);
    h.event(Event::PointerButton { pos: centre, button: PointerButton::Middle, pressed: true, modifiers: Modifiers::NONE });
    h.step();
    let mut pan = Vec::new();
    for at in [centre + vec2(20.0, 10.0), centre + vec2(50.0, 25.0), to] {
        let before = drawn(&h);
        h.hover_at(at);
        h.step();
        pan.push(drawn(&h) - before);
    }
    assert!(pan.iter().all(|n| *n == 1), "each frame of the pan drew the picture once: {pan:?}");
}

/// Detail lines drawn in the plan: a brick's bed joint and its head joint, which runs on past the tile.
fn brick_lines(h: &mut Harness<BimApp>) -> Vec<Id> {
    let s = &mut h.state_mut().session;
    let mut made = Vec::new();
    for (a, b) in [([1000, 1000], [3000, 1000]), ([1000, 1000], [1000, 3000])] {
        let r = s.execute("detail_line", &json!({"start": a, "end": b})).unwrap();
        made.push(r["id"].as_u64().unwrap());
    }
    h.run();
    made
}

#[test]
fn a_custom_pattern_is_made_of_the_lines_picked_cut_to_two_corners_previewed_and_kept_on_ok() {
    let mut h = app(BOX);
    let lines = brick_lines(&mut h);
    annotation(&mut h, "Fill Patterns");
    // The Manage dialog is the patterns alone: region types are edited where a region is drawn, with Edit Type.
    assert!(h.query_by_label("Region Types").is_none());
    press(&mut h, "New Pattern");
    pick(&mut h, Role::Button, "Custom");
    // The dialog steps aside for the plan, which says what to do.
    assert!(h.query_by_label("New Pattern").is_none(), "the dialog is hidden while lines are picked");
    assert_eq!(h.state().prompt(), "Select fill pattern lines then press Enter");
    click(&mut h, P2(2000.0, 1000.0));
    click_with(&mut h, P2(1000.0, 2500.0), Modifiers::COMMAND);
    assert_eq!(h.state().selection.len(), 2);
    key(&mut h, Key::Enter);
    assert_eq!(h.state().prompt(), "Click on Bottom Left Corner");
    click(&mut h, P2(1000.0, 1000.0));
    assert_eq!(h.state().prompt(), "Click on Top Right Corner");
    click(&mut h, P2(3000.0, 2000.0));
    // Back in the dialog, the pattern previewed: kept with OK, picked again, or dropped.
    assert!(h.query_by_label("Pick Again").is_some(), "{}", h.state().status.text);
    press(&mut h, "Pick Again");
    assert_eq!(h.state().prompt(), "Select fill pattern lines then press Enter");
    assert_eq!(h.state().selection, lines, "the lines picked are still picked");
    key(&mut h, Key::Enter);
    click(&mut h, P2(3000.0, 2000.0));
    click(&mut h, P2(1000.0, 1000.0));
    press(&mut h, "OK");
    // A row of the list now: named, model or drafting, deleted as any; a custom one has no Edit Lines.
    type_into(&mut h, "Pattern 1: Name", "Drawn Brick");
    assert!(h.query_by_label("Drawn Brick: Edit Lines").is_none());
    assert!(h.query_by_label("Sand: Edit Lines").is_none(), "nor an imported or a starter custom one");
    assert!(h.query_by_label("Crosshatch: Edit Lines").is_some(), "a simple one keeps it");
    assert_eq!(h.state().session.model.fill_patterns.get("Drawn Brick"), None, "nothing is the project's until OK");
    // Drafting, it is the drawing on paper at the plan's scale; Model again, the drawing.
    choose(&mut h, "Drawn Brick: Type", "Drafting");
    choose(&mut h, "Drawn Brick: Type", "Model");
    press(&mut h, "OK");
    let p = h.state().session.model.fill_patterns["Drawn Brick"].clone();
    assert_eq!(p.target, Target::Model);
    // Both joints cross the 2000 x 1000 tile whole: courses 1000 apart, heads 2000 apart.
    let mut spacings: Vec<f64> = p.lines.iter().map(|l| l.spacing).collect();
    spacings.sort_by(f64::total_cmp);
    assert_eq!(spacings, [1000.0, 2000.0]);
    // Made again and kept as a drafting pattern.
    annotation(&mut h, "Fill Patterns");
    press(&mut h, "New Pattern");
    pick(&mut h, Role::Button, "Custom");
    click(&mut h, P2(2000.0, 1000.0));
    click_with(&mut h, P2(1000.0, 2500.0), Modifiers::COMMAND);
    key(&mut h, Key::Enter);
    click(&mut h, P2(1000.0, 1000.0));
    click(&mut h, P2(3000.0, 2000.0));
    press(&mut h, "OK");
    choose(&mut h, "Pattern 1: Type", "Drafting");
    press(&mut h, "OK");
    let p = &h.state().session.model.fill_patterns["Pattern 1"];
    let scale = bimcraft_core::graphics::scale_of(&h.state().session.model, h.state().plan_level().unwrap());
    assert_eq!(p.target, Target::Drafting);
    assert!(p.lines.iter().any(|l| (l.spacing - 1000.0 / scale).abs() < 1e-9), "{p:?}");
}

#[test]
fn a_drawn_tile_is_made_of_lines_arcs_and_regions_picked_and_kept_as_one_step() {
    let mut h = app(BOX);
    brick_lines(&mut h);
    let s = &mut h.state_mut().session;
    // An arc through the tile, and a grey stone.
    s.execute("detail_line", &json!({"start": [1200, 1200], "end": [2800, 1200], "arc": -90, "style": "Wide Lines"})).unwrap();
    s.execute("filled_region_type", &json!({"name": "Grey", "foreground": "Solid fill", "foreground_color": [180, 180, 180]})).unwrap();
    let c = [[1800, 1350], [2200, 1350], [2200, 1450], [1800, 1450]];
    let sketch: Vec<_> = (0..4).map(|i| json!([c[i], c[(i + 1) % 4]])).collect();
    s.execute("filled_region", &json!({"sketch": sketch, "type": "Grey", "line_style": null})).unwrap();
    h.run();
    annotation(&mut h, "Fill Patterns");
    press(&mut h, "New Pattern");
    pick(&mut h, Role::Button, "Drawn Tile");
    assert_eq!(
        h.state().prompt(),
        "Draw or select the tile's detail lines and filled regions, then press Enter. Esc goes back to Fill Patterns."
    );
    click(&mut h, P2(2000.0, 1000.0));
    click_with(&mut h, P2(1000.0, 2500.0), Modifiers::COMMAND);
    click_with(&mut h, P2(2000.0, 1200.0 + 800.0 * (2.0_f64.sqrt() - 1.0)), Modifiers::COMMAND);
    click_with(&mut h, P2(2100.0, 1400.0), Modifiers::COMMAND);
    assert_eq!(h.state().selection.len(), 4);
    key(&mut h, Key::Enter);
    click(&mut h, P2(1000.0, 1000.0));
    click(&mut h, P2(3000.0, 2000.0));
    assert!(h.query_by_label_contains("4 marks, repeating a tile").is_some(), "{}", h.state().status.text);
    press(&mut h, "OK");
    type_into(&mut h, "Pattern 1: Name", "Stone");
    assert!(h.query_by_label("Drawn tile, 4 marks").is_some(), "its swatch says what it is");
    // Drafting and back, it is the same tile.
    choose(&mut h, "Stone: Type", "Drafting");
    choose(&mut h, "Stone: Type", "Model");
    let before = h.state().session.history().len();
    press(&mut h, "OK");
    let m = &h.state().session.model;
    let tile = m.fill_patterns["Stone"].tile.clone().expect("a tile");
    assert_eq!(tile.marks.len(), 4);
    assert!(tile.marks.iter().any(|x| matches!(x, bimcraft_core::fills::Mark::Line { curve, .. } if curve.kind() == "arc")), "{tile:?}");
    assert_eq!(h.state().session.history().len(), before + 1);
    // Redefined, it is a tile still, made of regions too.
    annotation(&mut h, "Fill Patterns");
    press(&mut h, "Stone: Redefine");
    assert_eq!(
        h.state().prompt(),
        "Draw or select the tile's detail lines and filled regions, then press Enter. Esc goes back to Fill Patterns."
    );
    // And Custom after it is of lines again.
    key(&mut h, Key::Escape);
    press(&mut h, "New Pattern");
    pick(&mut h, Role::Button, "Custom");
    assert_eq!(h.state().prompt(), "Select fill pattern lines then press Enter");
}

#[test]
fn a_big_tile_of_one_line_drawn_while_picking_is_said_in_the_singular_and_shows_in_its_sample() {
    let mut h = app(BOX);
    annotation(&mut h, "Fill Patterns");
    press(&mut h, "New Pattern");
    pick(&mut h, Role::Button, "Drawn Tile");
    // Nothing drawn yet: a line is, with its tool, and Esc lets go of the tool, not of the pattern.
    h.state_mut().set_tool(Tool::DetailLine(Vec::new()));
    h.run();
    assert!(h.query_by_label("New Pattern").is_none(), "the dialog stays away while the line is drawn");
    h.state_mut().session.execute("detail_line", &json!({"start": [1000, 2500], "end": [4000, 2500]})).unwrap();
    key(&mut h, Key::Escape);
    assert!(h.state().tool == Tool::Modify && h.state().picking_pattern_lines() && h.state().picking_pattern_tile());
    click(&mut h, P2(2000.0, 2500.0));
    key(&mut h, Key::Enter);
    click(&mut h, P2(1000.0, 1000.0));
    click(&mut h, P2(3800.0, 3800.0));
    assert!(h.query_by_label_contains("1 mark, repeating a tile").is_some(), "{}", h.state().status.text);
    press(&mut h, "OK");
    assert!(h.query_by_label("Drawn tile, 1 mark").is_some());
    press(&mut h, "OK");
    let p = h.state().session.model.fill_patterns["Pattern 1"].clone();
    let size = egui::vec2(110.0, 20.0);
    let k = crate::fillpatterns::sample_scale(&p, size);
    let (w, t) = (110.0 / k, 20.0 / k);
    let ring = vec![P2(0.0, 0.0), P2(w, 0.0), P2(w, t), P2(0.0, t)];
    let ready = bimcraft_core::fills::Ready::new(&p, 1.0, 0.1 / k, false);
    let drawn = ready.drawn(&[ring], (P2(0.0, 0.0), P2(w, t)), 4000, (P2(0.0, 0.0), 0.0)).unwrap();
    assert!(!drawn.is_empty(), "the sample shows its line, 1500 up a tile 2800 high");
}

#[test]
fn a_shape_with_a_hole_is_painted_round_it() {
    let mut h = app(BOX);
    let tile = json!({"repeat": {"kind": "grid", "across": [2000, 0], "up": [0, 2000]}, "marks": [{"kind": "fill", "color": [200, 0, 0], "outline": [
        {"points": [[200, 200], [1800, 200], [1800, 1800], [200, 1800]], "closed": true},
        {"points": [[700, 700], [1300, 700], [1300, 1300], [700, 1300]], "closed": true}]}]});
    let s = &mut h.state_mut().session;
    s.execute("fill_pattern", &json!({"name": "Frames", "target": "model", "tile": tile})).unwrap();
    s.execute("filled_region_type", &json!({"name": "Frames", "foreground": "Frames"})).unwrap();
    let c = [[0, 0], [4000, 0], [4000, 3000], [0, 3000]];
    let sketch: Vec<_> = (0..4).map(|i| json!([c[i], c[(i + 1) % 4]])).collect();
    s.execute("filled_region", &json!({"sketch": sketch, "type": "Frames", "line_style": null})).unwrap();
    h.run();
    let at = |q: P2| h.state().screen(q);
    // Over the triangles painted in its red: on the frame, in the hole, and past the region's top edge through the next row.
    let red = egui::Color32::from_rgb(200, 0, 0);
    let covers = |q: egui::Pos2| {
        h.output().shapes.iter().any(|s| match &s.shape {
            egui::Shape::Mesh(m) => m.triangles().any(|t| {
                let v = t.map(|i| &m.vertices[i as usize]);
                let side = |a: egui::Pos2, b: egui::Pos2| (b.x - a.x) * (q.y - a.y) - (b.y - a.y) * (q.x - a.x);
                let d = [side(v[0].pos, v[1].pos), side(v[1].pos, v[2].pos), side(v[2].pos, v[0].pos)];
                v[0].color == red && (d.iter().all(|x| *x > 0.0) || d.iter().all(|x| *x < 0.0))
            }),
            _ => false,
        })
    };
    assert!(covers(at(P2(450.0, 990.0))) && covers(at(P2(2450.0, 2510.0))), "the frame, whole and cut");
    assert!(!covers(at(P2(1000.0, 1010.0))) && !covers(at(P2(3010.0, 2890.0))), "its hole, whole and cut");
    assert!(!covers(at(P2(2450.0, 3100.0))), "past the region");
}

/// A round terrace's half as a filled region paved in rings, and a fountain's circle beside its centre.
const TERRACE: &str = r#"fill_pattern {"name": "Setts", "target": "model", "tile": {"repeat": {"kind": "rings", "unit": 400, "depth": 200}, "marks": [{"kind": "line", "curve": {"start": [0, 0], "end": [400, 0]}}, {"kind": "line", "curve": {"start": [0, 0], "end": [0, 200]}}]}}
filled_region_type {"name": "Setts", "foreground": "Setts"}
filled_region {"sketch": [[[1500, 1500], [6500, 1500]], [[6500, 1500], [6500, 4500]], [[6500, 4500], [1500, 4500]], [[1500, 4500], [1500, 1500]]], "type": "Setts", "line_style": null}
detail_line {"start": [2500, 2200], "end": [2500, 2600]}"#;

#[test]
fn the_centre_of_rings_is_dragged_by_its_grip_snaps_and_is_reset_from_the_menu() {
    use crate::context::Action;
    let mut h = wide(&format!("{BOX}\n{TERRACE}"));
    let region = ids(&h, "region")[0];
    let center = |h: &Harness<BimApp>| bimcraft_core::fills::rings::center_of(&h.state().session.model, region).unwrap();
    let offered = |h: &Harness<BimApp>| h.state().context_items().iter().flatten().any(|i| i.action == Action::ResetPatternCenter);
    assert_eq!((center(&h).at, center(&h).set), (P2(4000.0, 3000.0), false));
    h.state_mut().selection = vec![region];
    h.run();
    assert!(!offered(&h), "worked out, there is nothing to reset");
    // Dropped near the end of a line, it is on it; the region stays where it is.
    let sketch = field(&h, region, "sketch");
    drag(&mut h, P2(4000.0, 3000.0), P2(2530.0, 2630.0));
    assert_eq!((center(&h).at, center(&h).set), (P2(2500.0, 2600.0), true), "{}", h.state().status.text);
    assert_eq!(field(&h, region, "sketch"), sketch);
    assert_eq!(h.state().selection, [region]);
    assert!(offered(&h));
    h.state_mut().act(Action::ResetPatternCenter);
    h.run();
    assert_eq!((center(&h).at, center(&h).set), (P2(4000.0, 3000.0), false));
    // With a tool in hand, or nothing to go round, there is no grip.
    h.state_mut().selection = ids(&h, "wall")[..1].to_vec();
    h.run();
    assert!(!offered(&h));
}

#[test]
fn a_floors_rings_have_a_grip_only_where_the_plan_draws_them() {
    let mut h = wide(&format!(
        "{BOX}\n{TERRACE}\n{}",
        r#"material {"name": "Setts", "color": [200, 200, 200], "surface": "Setts"}
type {"category": "floor", "name": "Terrace", "layers": [{"function": "finish", "material": "Setts", "thickness": 80}]}
floor {"boundary": [[1500, 1500], [6500, 1500], [6500, 4500], [1500, 4500]], "type": "Terrace"}
detail {"view": "Level 1", "detail": "medium"}"#
    ));
    let floor = ids(&h, "floor").pop().unwrap();
    h.state_mut().selection = vec![floor];
    h.run();
    assert!(bimcraft_core::fills::rings::center_of(&h.state().session.model, floor).is_some());
    assert!(!h.state().has_ring_grip(), "at Medium a floor's surface isn't drawn");
    h.state_mut().run("detail", json!({"view": "Level 1", "detail": "fine"}));
    h.run();
    assert!(h.state().has_ring_grip());
}

#[test]
fn a_drawn_tile_is_laid_in_rings_in_its_preview_and_redefined_as_it_was() {
    let mut h = app(BOX);
    brick_lines(&mut h);
    let make = |h: &mut Harness<BimApp>| {
        click(h, P2(2000.0, 1000.0));
        click_with(h, P2(1000.0, 2500.0), Modifiers::COMMAND);
        key(h, Key::Enter);
        click(h, P2(1000.0, 1000.0));
        click(h, P2(3000.0, 2000.0));
    };
    annotation(&mut h, "Fill Patterns");
    press(&mut h, "New Pattern");
    pick(&mut h, Role::Button, "Drawn Tile");
    make(&mut h);
    assert!(h.query_by_label_contains("marks, repeating a tile").is_some(), "{}", h.state().status.text);
    pick(&mut h, Role::RadioButton, "In rings");
    assert!(h.query_by_label_contains("in the first ring").is_some());
    assert!(h.query_by_label("Copies in each ring").is_none(), "by size, there is no number to give");
    choose(&mut h, "Copies", "Same in every ring (rays)");
    assert!(h.query_by_label("Copies in each ring").is_some());
    // A length that is none is said, and OK waits.
    type_into(&mut h, "First ring at", "far");
    assert!(h.query_by_label_contains("is not a length").is_some());
    type_into(&mut h, "First ring at", "1500");
    assert!(h.query_by_label_contains("is not a length").is_none());
    press(&mut h, "OK");
    assert!(h.query_by_label_contains("Drawn tile in rings").is_some());
    choose(&mut h, "Pattern 1: Type", "Drafting");
    press(&mut h, "OK");
    let rings = |h: &Harness<BimApp>| h.state().session.model.fill_patterns["Pattern 1"].tile.as_ref().unwrap().rings().unwrap().clone();
    let scale = h.state().session.model.fill_patterns["Pattern 1"].drawn.unwrap();
    let made = rings(&h);
    assert_eq!((made.count, made.shift, made.rings), (Some(12), None, None));
    assert!((made.inner * scale - 1500.0).abs() < 1e-6 && (made.unit * scale - 2000.0).abs() < 1e-6, "{made:?}");
    // Redefined, it goes round as it did, from the same radius.
    annotation(&mut h, "Fill Patterns");
    press(&mut h, "Pattern 1: Redefine");
    make(&mut h);
    assert!(h.query_by_label("Copies in each ring").is_some(), "the preview is of rings again");
    press(&mut h, "OK");
    press(&mut h, "OK");
    let again = rings(&h);
    assert!((again.inner - made.inner).abs() < 1e-3 && again.count == made.count, "{again:?}, not {made:?}");
}

#[test]
fn stones_drawn_are_scattered_in_the_preview_and_redefined_as_they_were() {
    let mut h = app(&format!(
        "{BOX}\n{}",
        r#"detail_line {"centre": [1200, 1200], "radius": 80}
detail_line {"centre": [2000, 1500], "radius": 120}
detail_line {"start": [2600, 1200], "end": [2700, 1500]}
detail_line {"start": [2700, 1500], "end": [2800, 1200]}"#
    ));
    let lines = ids(&h, "line");
    assert_eq!(lines.len(), 4);
    let make = |h: &mut Harness<BimApp>| {
        h.state_mut().selection = lines.clone();
        h.run();
        key(h, Key::Enter);
        click(h, P2(1000.0, 1000.0));
        click(h, P2(3000.0, 2000.0));
    };
    annotation(&mut h, "Fill Patterns");
    press(&mut h, "New Pattern");
    pick(&mut h, Role::Button, "Drawn Tile");
    make(&mut h);
    assert!(h.query_by_label_contains("marks, repeating a tile").is_some(), "{}", h.state().status.text);
    pick(&mut h, Role::RadioButton, "Scattered");
    assert!(h.query_by_label_contains("Found 3 shapes, circled below, made of 4 lines").is_some());
    let scatter =
        |h: &Harness<BimApp>| h.state().session.model.fill_patterns["Pattern 1"].tile.as_ref().unwrap().scatter().unwrap().clone();
    // A length that is none is said, and OK waits; the old one back, it is worked out again.
    type_into(&mut h, "Average spacing", "near");
    assert!(h.query_by_label_contains("is not a length").is_some());
    type_into(&mut h, "Average spacing", "900");
    assert!(h.query_by_label_contains("is not a length").is_none());
    press(&mut h, "Another Arrangement");
    pick(&mut h, Role::CheckBox, "Whole at the edges");
    press(&mut h, "OK");
    assert_eq!(h.query_all_by_label_contains("Scattered, 3 shapes").count(), 2, "it and the starter Planting");
    press(&mut h, "OK");
    let made = scatter(&h);
    assert_eq!(
        (made.spacing, made.seed, made.edge, made.each.clone()),
        (900.0, 1, bimcraft_core::fills::scatter::Edge::Whole, vec![1, 1, 2])
    );
    // Redefined, it is scattered as it was.
    annotation(&mut h, "Fill Patterns");
    press(&mut h, "Pattern 1: Redefine");
    make(&mut h);
    assert!(h.query_by_label_contains("Found 3 shapes").is_some(), "{}", h.state().status.text);
    press(&mut h, "OK");
    press(&mut h, "OK");
    assert_eq!(scatter(&h), made);
}

#[test]
fn find_opens_fill_patterns_by_what_people_call_them() {
    let mut h = app(BOX);
    for q in ["radial", "circular", "round pattern", "hatch", "fill patterns"] {
        let found = h.state().find_matches(q);
        assert!(found.iter().any(|(label, ..)| label == "Fill Patterns"), "{q}: {found:?}");
    }
    let ctx = h.ctx.clone();
    assert!(h.state_mut().execute_action(&ctx, "ui.manage.fill_patterns"));
    h.run();
    assert!(h.query_by_label("New Pattern").is_some());
}

#[test]
fn a_bond_is_made_by_size_edited_and_undone() {
    let mut h = app(BOX);
    let steps = h.state().session.history().len();
    annotation(&mut h, "Fill Patterns");
    press(&mut h, "New Pattern");
    press(&mut h, "Bond");
    // The name follows the numbers till one is typed.
    let named = |h: &Harness<BimApp>| text_field(h, "Bond name").value().unwrap_or_default();
    type_into(&mut h, "Length", "215");
    type_into(&mut h, "Height", "65");
    type_into(&mut h, "Joint", "10");
    assert!(named(&h).starts_with("Running 215") && named(&h).contains("x 65"), "{}", named(&h));
    assert!(h.query_by_label_contains("3 courses = 225").is_some(), "the coursing those make");
    choose(&mut h, "Bond", "Flemish");
    assert!(named(&h).starts_with("Flemish 215"), "{}", named(&h));
    type_into(&mut h, "Bond name", "House Brick");
    type_into(&mut h, "Height", "50");
    assert_eq!(named(&h), "House Brick");
    // What can't be laid is said, and not kept.
    type_into(&mut h, "Joint", "80");
    assert!(h.query_by_label_contains("no wider than the unit").is_some());
    press(&mut h, "OK");
    assert!(h.query_by_label("Bond name").is_some(), "the page stays");
    type_into(&mut h, "Joint", "10");
    press(&mut h, "OK");
    assert!(h.query_by_label("House Brick: Edit Bond").is_some());
    press(&mut h, "OK");
    assert!(h.state().fill_patterns_dialog.is_none(), "{}", h.state().status.text);
    let bond = |h: &Harness<BimApp>| h.state().session.model.fill_patterns["House Brick"].bond.unwrap();
    assert_eq!((bond(&h).length, bond(&h).height, bond(&h).joint), (215.0, 50.0, 10.0));
    assert_eq!(h.state().session.history().len(), steps + 1, "one undo step");

    // Edited, by a bond that has a height that fits: its button types it. The name stays.
    annotation(&mut h, "Fill Patterns");
    press(&mut h, "House Brick: Edit Bond");
    choose(&mut h, "Bond", "Basketweave");
    h.get_by_label_contains("Make the height").click();
    h.run();
    press(&mut h, "OK");
    press(&mut h, "OK");
    let b = bond(&h);
    assert!(b.kind == bimcraft_core::fills::bond::Kind::Basketweave && (4.0 * (b.height + 10.0) - 225.0).abs() < 1e-6, "{b:?}");
    h.state_mut().run("undo", json!({}));
    assert_eq!(bond(&h).height, 50.0);

    // Cancel on the page keeps the list as it was, and so do both OKs with nothing changed.
    annotation(&mut h, "Fill Patterns");
    press(&mut h, "House Brick: Edit Bond");
    type_into(&mut h, "Height", "99");
    press(&mut h, "Cancel");
    press(&mut h, "House Brick: Edit Bond");
    press(&mut h, "OK");
    let steps = h.state().session.history().len();
    press(&mut h, "OK");
    assert_eq!((bond(&h).height, h.state().session.history().len()), (50.0, steps));
}

#[test]
fn a_bond_in_feet_and_inches_keeps_the_size_picked_exactly() {
    let mut h = app(BOX);
    h.state_mut().run("units", json!({"length": "ft-in"}));
    annotation(&mut h, "Fill Patterns");
    press(&mut h, "New Pattern");
    press(&mut h, "Bond");
    // Inches alone, as brick is told, and read back when typed so.
    assert_eq!(text_field(&h, "Bond name").value().unwrap_or_default(), "Running 7 5/8\" x 2 1/4\"");
    type_into(&mut h, "Joint", "1/2\"");
    assert!(h.query_by_label_contains("8 1/8\" x 2 3/4\"").is_some(), "with the joint typed");
    type_into(&mut h, "Joint", "3/8\"");
    press(&mut h, "OK");
    press(&mut h, "OK");
    let (name, p) = h.state().session.model.fill_patterns.iter().find(|(n, _)| n.starts_with("Running")).expect("made");
    let b = p.bond.unwrap();
    assert_eq!((b.length, b.height, b.joint), (193.675, 57.15, 9.525), "{name}");
}

#[test]
fn a_refusal_moves_nothing_on_the_bond_page_and_every_common_size_has_its_word() {
    let mut h = app(BOX);
    annotation(&mut h, "Fill Patterns");
    // The starters are bonds, so their sizes are there to change.
    assert!(h.query_by_label("Brick 225 x 75: Edit Bond").is_some());
    press(&mut h, "New Pattern");
    press(&mut h, "Bond");
    let at = |h: &Harness<BimApp>| text_field(h, "Joint").rect();
    let before = at(&h);
    type_into(&mut h, "Joint", "80");
    assert!(h.query_by_label_contains("no wider than the unit").is_some());
    assert_eq!(at(&h), before);
    type_into(&mut h, "Joint", "10");
    type_into(&mut h, "Height", "50");
    choose(&mut h, "Bond", "Basketweave");
    let before = at(&h);
    h.get_by_label_contains("Make the height").click();
    h.run();
    assert_eq!(at(&h), before);
    for s in bimcraft_core::fills::bond::sizes() {
        assert!(crate::fillpatterns::BOND_SIZES.contains(&s.name.as_str()), "{} is not marked to be translated", s.name);
    }
}

/// The window's looks the screenshots below are taken in.
const LOOKS: [(&str, crate::style::Profile, bool); 4] = [
    ("rev-light", crate::style::Profile::Rev, false),
    ("rev-dark", crate::style::Profile::Rev, true),
    ("bimcraft-light", crate::style::Profile::BimCraft, false),
    ("bimcraft-dark", crate::style::Profile::BimCraft, true),
];

/// Screenshots for a look (not a check) of bonds on the canvas and the Bond page, light and dark:
/// `BIMCRAFT_SHOTS=/dir cargo test -p bimcraft-ui-egui bond_shots -- --ignored`.
#[test]
#[ignore]
fn bond_shots() {
    let Ok(folder) = std::env::var("BIMCRAFT_SHOTS") else { return };
    std::fs::create_dir_all(&folder).unwrap();
    let kinds = ["stack", "running", "common", "english", "flemish", "herringbone", "basketweave", "courses"];
    for (name, profile, dark) in LOOKS {
        let mut h = super::software::drawn(BOX, profile, dark, false);
        let s = &mut h.state_mut().session;
        s.execute("units", &json!({"length": "ft-in"})).unwrap();
        for (i, kind) in kinds.iter().chain(["round"].iter()).enumerate() {
            let mut bond = json!({"kind": kind, "length": 193.675, "height": 57.15, "joint": 9.525});
            match *kind {
                "courses" => bond = json!({"kind": kind, "height": 101.6}),
                "basketweave" => bond["height"] = json!(203.2 / 3.0 - 9.525),
                "round" => {
                    bond["kind"] = json!("english");
                    bond["round"] = json!({"inner": 150});
                }
                _ => {}
            }
            s.execute("fill_pattern", &json!({"name": kind, "bond": bond})).unwrap();
            s.execute("filled_region_type", &json!({"name": kind, "foreground": kind})).unwrap();
            let (x, y) = (300.0 + 1700.0 * (i % 5) as f64, 3300.0 - 1900.0 * (i / 5) as f64);
            let c = [[x, y], [x + 1500.0, y], [x + 1500.0, y + 1700.0], [x, y + 1700.0]];
            let sketch: Vec<_> = (0..4).map(|i| json!([c[i], c[(i + 1) % 4]])).collect();
            s.execute("filled_region", &json!({"sketch": sketch, "type": kind})).unwrap();
        }
        let save = |h: &mut Harness<BimApp>, what: &str| {
            h.run();
            h.render().unwrap().save(std::path::Path::new(&folder).join(format!("bond-{what}-{name}.png"))).unwrap();
        };
        save(&mut h, "canvas");
        h.state_mut().open_fill_patterns();
        h.run();
        save(&mut h, "list");
        press(&mut h, "New Pattern");
        press(&mut h, "Bond");
        save(&mut h, "running");
        choose(&mut h, "Bond", "Herringbone");
        press(&mut h, "Turned 45°");
        save(&mut h, "herringbone");
        choose(&mut h, "Bond", "Basketweave");
        save(&mut h, "basketweave");
        choose(&mut h, "Bond", "English");
        press(&mut h, "In rings");
        save(&mut h, "rings");
        choose(&mut h, "Bond", "Courses");
        type_into(&mut h, "Exposure", "4\"");
        type_into(&mut h, "Joint", "0");
        save(&mut h, "courses");
    }
}

/// Screenshots for a look (not a check) of rings on the canvas, their centre's grip, and the dialog, light and dark:
/// `BIMCRAFT_SHOTS=/dir cargo test -p bimcraft-ui-egui ring_shots -- --ignored`.
#[test]
#[ignore]
fn ring_shots() {
    let Ok(folder) = std::env::var("BIMCRAFT_SHOTS") else { return };
    std::fs::create_dir_all(&folder).unwrap();
    for (name, profile, dark) in LOOKS {
        let mut h = super::software::drawn(&format!("{BOX}\n{TERRACE}"), profile, dark, false);
        let save = |h: &mut Harness<BimApp>, what: &str| {
            h.run();
            h.render().unwrap().save(std::path::Path::new(&folder).join(format!("rings-{what}-{name}.png"))).unwrap();
        };
        let region = ids(&h, "region")[0];
        save(&mut h, "canvas");
        h.state_mut().selection = vec![region];
        save(&mut h, "selected");
        h.state_mut().run("modify", json!({"id": region, "pattern_center": [2500, 2600]}));
        save(&mut h, "set");
        h.state_mut().selection.clear();
        brick_lines(&mut h);
        h.state_mut().open_fill_patterns();
        h.run();
        save(&mut h, "list");
        press(&mut h, "New Pattern");
        pick(&mut h, Role::Button, "Drawn Tile");
        click(&mut h, P2(2000.0, 1000.0));
        click_with(&mut h, P2(1000.0, 2500.0), Modifiers::COMMAND);
        key(&mut h, Key::Enter);
        click(&mut h, P2(1000.0, 1000.0));
        click(&mut h, P2(3000.0, 2000.0));
        pick(&mut h, Role::RadioButton, "In rings");
        save(&mut h, "dialog");
        choose(&mut h, "Copies", "Same in every ring (rays)");
        type_into(&mut h, "First ring at", "12000");
        save(&mut h, "dialog-rays");
    }
}

/// Screenshots for a look (not a check) of the starters Gravel and Planting on the canvas, and of stones drawn and scattered in
/// the dialog, light and dark: `BIMCRAFT_SHOTS=/dir cargo test -p bimcraft-ui-egui scatter_shots -- --ignored`.
#[test]
#[ignore]
fn scatter_shots() {
    let Ok(folder) = std::env::var("BIMCRAFT_SHOTS") else { return };
    std::fs::create_dir_all(&folder).unwrap();
    let scene = r#"filled_region {"sketch": [[[200, 200], [4300, 200]], [[4300, 200], [4300, 5800]], [[4300, 5800], [200, 5800]], [[200, 5800], [200, 200]]], "type": "Gravel"}
filled_region {"sketch": [[[4600, 200], [9800, 200]], [[9800, 200], [9800, 5800]], [[9800, 5800], [4600, 5800]], [[4600, 5800], [4600, 200]]], "type": "Planting"}
detail_line {"points": [[1100, 1150], [1300, 1050], [1500, 1150], [1450, 1350], [1200, 1400]], "closed": true}
detail_line {"points": [[1900, 1500], [2200, 1400], [2300, 1600], [2150, 1800], [1950, 1750]], "closed": true}
detail_line {"start": [2500, 1200], "end": [2650, 1550]}
detail_line {"start": [2650, 1550], "end": [2700, 1200]}
detail_line {"start": [2650, 1550], "end": [2850, 1250]}"#;
    for (name, profile, dark) in LOOKS {
        let mut h = super::software::drawn(&format!("{BOX}\n{scene}"), profile, dark, false);
        let save = |h: &mut Harness<BimApp>, what: &str| {
            h.run();
            h.render().unwrap().save(std::path::Path::new(&folder).join(format!("scatter-{what}-{name}.png"))).unwrap();
        };
        save(&mut h, "canvas");
        h.state_mut().open_fill_patterns();
        h.run();
        save(&mut h, "list");
        press(&mut h, "New Pattern");
        pick(&mut h, Role::Button, "Drawn Tile");
        h.state_mut().selection = ids(&h, "line");
        h.run();
        key(&mut h, Key::Enter);
        click(&mut h, P2(1000.0, 1000.0));
        click(&mut h, P2(3000.0, 2000.0));
        pick(&mut h, Role::RadioButton, "Scattered");
        save(&mut h, "dialog");
    }
}

/// Screenshots for a look (not a check) of drawn tiles on the canvas and in the Fill Patterns dialog, light and dark:
/// `BIMCRAFT_SHOTS=/dir cargo test -p bimcraft-ui-egui drawn_tile_shots -- --ignored`.
#[test]
#[ignore]
fn drawn_tile_shots() {
    let Ok(folder) = std::env::var("BIMCRAFT_SHOTS") else { return };
    std::fs::create_dir_all(&folder).unwrap();
    let slate = |x: f64, y: f64| {
        json!({"kind": "fill", "color": [205, 205, 205], "outline": [
        {"points": [[x, y], [x + 560.0, y + 10.0], [x + 550.0, y + 360.0], [x + 10.0, y + 350.0]], "closed": true}]})
    };
    let edge = |x: f64, y: f64| {
        json!({"kind": "line", "pen": 4, "curve": {
        "points": [[x, y], [x + 560.0, y + 10.0], [x + 550.0, y + 360.0], [x + 10.0, y + 350.0]], "closed": true}})
    };
    let stones = json!({"repeat": {"kind": "grid", "across": [600, 0], "up": [200, 400]}, "marks": [slate(20.0, 20.0), edge(20.0, 20.0)]});
    let scales = json!({"repeat": {"kind": "grid", "across": [400, 0], "up": [200, 200]}, "marks": [
        {"kind": "line", "pen": 3, "curve": {"start": [0, 200], "end": [400, 200], "arc": 180}}]});
    for (name, profile, dark) in LOOKS {
        let mut h = super::software::drawn(BOX, profile, dark, false);
        let s = &mut h.state_mut().session;
        for (pattern, tile, x) in [("Stones", &stones, 300), ("Fish Scale", &scales, 2700)] {
            s.execute("fill_pattern", &json!({"name": pattern, "target": "model", "tile": tile})).unwrap();
            s.execute("filled_region_type", &json!({"name": pattern, "foreground": pattern})).unwrap();
            let c = [[x, 300], [x + 2200, 300], [x + 2200, 2700], [x, 2700]];
            let sketch: Vec<_> = (0..4).map(|i| json!([c[i], c[(i + 1) % 4]])).collect();
            s.execute("filled_region", &json!({"sketch": sketch, "type": pattern})).unwrap();
        }
        let save = |h: &mut Harness<BimApp>, what: &str| {
            h.run();
            h.render().unwrap().save(std::path::Path::new(&folder).join(format!("{what}-{name}.png"))).unwrap();
        };
        save(&mut h, "canvas");
        h.state_mut().open_fill_patterns();
        h.run();
        press(&mut h, "New Pattern");
        save(&mut h, "dialog");
    }
}

/// Screenshots for a look (not a check) of a brick house's south elevation under a scale-patterned roof, light and dark, as it
/// is and with a wall selected: `BIMCRAFT_SHOTS=/dir cargo test -p bimcraft-ui-egui surface_pattern_shots -- --ignored`.
#[test]
#[ignore]
fn surface_pattern_shots() {
    let Ok(folder) = std::env::var("BIMCRAFT_SHOTS") else { return };
    std::fs::create_dir_all(&folder).unwrap();
    let house = r#"fill_pattern {"name": "Bond", "target": "model", "lines": [{"angle": 0, "spacing": 75}, {"angle": 90, "spacing": 100, "shift": 75, "dashes": [75, -75]}]}
fill_pattern {"name": "Scale", "target": "model", "tile": {"repeat": {"kind": "grid", "across": [300, 0], "up": [150, 150]}, "marks": [{"kind": "line", "pen": 2, "curve": {"start": [0, 150], "end": [300, 150], "arc": 180}}]}}
material {"name": "Bricks", "color": [190, 110, 90], "surface": "Bond"}
material {"name": "Shingles", "color": [120, 120, 120], "surface": "Scale"}
type {"category": "wall", "name": "Bricks", "layers": [{"function": "finish", "material": "Bricks", "thickness": 100}, {"function": "structure", "thickness": 200}]}
type {"category": "roof", "name": "Shingles", "layers": [{"function": "finish", "material": "Shingles", "thickness": 20}, {"function": "structure", "thickness": 180}]}
wall {"points": [[0, 0], [0, 6000], [9000, 6000], [9000, 0]], "closed": true, "type": "Bricks", "height": 3000}
roof {"boundary": [[0, 0], [9000, 0], [9000, 6000], [0, 6000]], "type": "Shingles", "slope": 35, "overhang": 400, "offset": 0}
window {"at": [2500, 0]}
window {"at": [6500, 0]}
elevation {"facing": "south", "name": "South"}"#;
    for (name, profile, dark) in LOOKS {
        let mut h = super::software::drawn(house, profile, dark, false);
        let elevation = ids(&h, "elevation")[0];
        let wall =
            ids(&h, "wall").into_iter().find(|w| h.state().session.model.wall(*w).is_some_and(|w| w.start.1 == 0.0 && w.end.1 == 0.0));
        h.state_mut().open_sheet(Sheet::Section(elevation));
        for (what, selection) in [("elevation", None), ("selected", wall)] {
            h.state_mut().selection = selection.into_iter().collect();
            // The elevation is drawn on a thread of its own.
            for _ in 0..60 {
                h.step();
                std::thread::sleep(std::time::Duration::from_millis(50));
            }
            h.render().unwrap().save(std::path::Path::new(&folder).join(format!("{what}-{name}.png"))).unwrap();
        }
    }
}

#[test]
fn escape_while_picking_brings_the_dialog_back_and_nothing_picked_says_so() {
    let mut h = app(BOX);
    brick_lines(&mut h);
    annotation(&mut h, "Fill Patterns");
    press(&mut h, "New Pattern");
    pick(&mut h, Role::Button, "Custom");
    // Enter with nothing picked: said, and still picking.
    key(&mut h, Key::Enter);
    assert!(h.state().status.error, "{}", h.state().status.text);
    assert_eq!(h.state().prompt(), "Select fill pattern lines then press Enter");
    key(&mut h, Key::Escape);
    assert!(h.query_by_label("New Pattern").is_some(), "the dialog is back");
    // Corners around nothing: said, and the corners asked again.
    press(&mut h, "New Pattern");
    pick(&mut h, Role::Button, "Custom");
    click(&mut h, P2(2000.0, 1000.0));
    key(&mut h, Key::Enter);
    click(&mut h, P2(5000.0, 4000.0));
    click(&mut h, P2(6000.0, 5000.0));
    assert!(h.state().status.error, "{}", h.state().status.text);
    assert_eq!(h.state().prompt(), "Click on Bottom Left Corner");
    // The right-click menu's Finish does what Enter does.
    key(&mut h, Key::Escape);
    press(&mut h, "New Pattern");
    pick(&mut h, Role::Button, "Custom");
    click(&mut h, P2(2000.0, 1000.0));
    h.state_mut().act(crate::context::Action::FinishPick);
    assert_eq!(h.state().prompt(), "Click on Bottom Left Corner");
    assert!(h.state().context_items()[0].iter().all(|i| i.action != crate::context::Action::FinishPick), "only while lines are picked");
}

#[test]
fn a_pattern_made_of_lines_is_redefined_from_lines_picked_again_keeping_its_name_and_type() {
    let mut h = app(BOX);
    let lines = brick_lines(&mut h);
    h.state_mut()
        .session
        .execute(
            "make_fill_pattern",
            &json!({"ids": lines, "from": [1000, 1000], "to": [3000, 2000], "name": "Bond", "target": "drafting"}),
        )
        .unwrap();
    h.run();
    let count = h.state().session.model.fill_patterns.len();
    annotation(&mut h, "Fill Patterns");
    // Made of lines, saved and opened again: Redefine where a simple one has Edit Lines, as wide.
    assert!(h.query_by_label("Bond: Edit Lines").is_none());
    let (redefine, edit) = (h.get_by_label("Bond: Redefine").rect(), h.get_by_label("Crosshatch: Edit Lines").rect());
    assert!((redefine.width() - edit.width()).abs() < 0.5 && (redefine.left() - edit.left()).abs() < 0.5, "{redefine:?} {edit:?}");
    press(&mut h, "Bond: Redefine");
    assert_eq!(h.state().prompt(), "Select fill pattern lines then press Enter");
    h.state_mut().selection = lines.clone();
    key(&mut h, Key::Enter);
    // A tile half as wide: the head joints 1000 apart.
    click(&mut h, P2(1000.0, 1000.0));
    click(&mut h, P2(2000.0, 2000.0));
    assert!(h.query_by_label_contains("Bond redefined").is_some(), "the preview says what it redefines");
    press(&mut h, "OK");
    press(&mut h, "OK");
    let m = &h.state().session.model;
    assert_eq!(m.fill_patterns.len(), count, "no new pattern");
    let p = &m.fill_patterns["Bond"];
    let scale = p.drawn.unwrap();
    assert_eq!(p.target, Target::Drafting, "drafting still");
    let mut spacings: Vec<f64> = p.lines.iter().map(|l| (l.spacing * scale).round()).collect();
    spacings.sort_by(f64::total_cmp);
    assert_eq!(spacings, [1000.0, 1000.0]);
}

#[test]
fn the_annotation_settings_list_and_the_fill_patterns_window_are_no_wider_than_what_they_hold() {
    let mut h = app(BOX);
    press(&mut h, "Manage");
    press(&mut h, "Annotation Settings");
    assert!(h.get_by_label("Fill Patterns").rect().width() <= 220.0, "{:?}", h.get_by_label("Fill Patterns").rect());
    press(&mut h, "Fill Patterns");
    let r = h.ctx.memory(|m| m.area_rect(egui::Id::unique("fill-patterns"))).unwrap();
    assert!(r.width() <= 760.0, "{r:?}");
    // Import and Export at the right, with what an import does with a name the list has.
    let (import, new) = (h.get_by_label("Import...").rect(), h.get_by_label("New Pattern").rect());
    assert!(import.left() > r.center().x && new.right() < r.center().x);
    assert!(h.query_by_label("Replace imported by same name").is_some());
}

#[test]
fn the_line_editor_stands_twenty_pixels_clear_of_the_row_of_buttons_under_it() {
    let mut h = app(BOX);
    annotation(&mut h, "Fill Patterns");
    press(&mut h, "Crosshatch: Edit Lines");
    let (done, new) = (h.get_by_label("Done").rect(), h.get_by_label("New Pattern").rect());
    assert!(new.top() - done.bottom() >= 20.0, "{done:?} {new:?}");
}

#[test]
fn section_selection_and_hover_reuse_geometry_and_visibility() {
    let mut h = app(&format!("{BOX}\nsection {{\"start\": [-1000, 3000], \"end\": [9000, 3000]}}"));
    browse(&mut h, "Section 1");
    h.run();
    let pictures = h.state().cut.pictures;
    let drawings = h.state().cut.drawings;
    let wall = ids(&h, "wall")[0];
    h.state_mut().selection = vec![wall];
    h.run();
    h.state_mut().selection.clear();
    for at in [pos2(640.0, 400.0), pos2(700.0, 350.0), pos2(800.0, 450.0)] {
        h.hover_at(at);
        h.run();
    }
    assert_eq!(h.state().cut.pictures, pictures, "interaction rebuilt visibility");
    assert_eq!(h.state().cut.drawings, drawings, "interaction rebuilt cut geometry");
}

/// A brick path that runs east and bends north, with a detail line in it, and a round-headed arch of soldier bricks.
const PATH: &str = r#"fill_pattern {"name": "Bricks", "target": "model", "tile": {"repeat": {"kind": "grid", "across": [230, 0], "up": [115, 110]}, "marks": [{"kind": "line", "curve": {"start": [0, 0], "end": [230, 0]}}, {"kind": "line", "curve": {"start": [0, 0], "end": [0, 110]}}]}}
fill_pattern {"name": "Soldiers", "target": "model", "tile": {"repeat": {"kind": "grid", "across": [90, 0], "up": [0, 300]}, "marks": [{"kind": "line", "curve": {"start": [0, 0], "end": [0, 300]}}]}}
filled_region_type {"name": "Bricks", "foreground": "Bricks"}
filled_region_type {"name": "Soldiers", "foreground": "Soldiers"}
filled_region {"type": "Bricks", "sketch": [{"start": [500, 500], "end": [3500, 500]}, {"start": [3500, 500], "end": [6000, 3000], "arc": 90}, {"start": [6000, 3000], "end": [6000, 4500]}, {"start": [6000, 4500], "end": [4900, 4500]}, {"start": [4900, 4500], "end": [4900, 3000]}, {"start": [4900, 3000], "end": [3500, 1600], "arc": -90}, {"start": [3500, 1600], "end": [500, 1600]}, {"start": [500, 1600], "end": [500, 500]}]}
detail_line {"start": [1000, 1000], "end": [2500, 1200]}
filled_region {"type": "Soldiers", "sketch": [{"start": [3700, 3300], "end": [1300, 3300], "arc": 180}, {"start": [1300, 3300], "end": [1000, 3300]}, {"start": [1000, 3300], "end": [4000, 3300], "arc": -180}, {"start": [4000, 3300], "end": [3700, 3300]}]}"#;

#[test]
fn a_pattern_follows_the_line_clicked_and_is_reversed_and_straightened_from_the_ribbon_and_the_menu() {
    use crate::context::Action;
    let mut h = wide(&format!("{BOX}\n{PATH}"));
    let region = ids(&h, "region")[0];
    let line = |h: &Harness<BimApp>| bimcraft_core::fills::along::of(&h.state().session.model, region).map(|a| a.curve.clone());
    let near = |a: P2, x: f64, y: f64| a.dist(P2(x, y)) < 2.0;
    assert!(h.state().follower().is_none());
    h.state_mut().selection = vec![region];
    h.run();
    press(&mut h, "Modify | Filled Regions");
    press(&mut h, "Follow a Line");
    assert_eq!((h.state().selection.as_slice(), &h.state().tool), (&[region][..], &Tool::FollowLine), "it stays selected");
    // The outer edge, as far as it runs without a corner, from the end clicked by.
    click(&mut h, P2(1500.0, 500.0));
    let of = line(&h).expect("follows");
    assert!(near(of.start(), 500.0, 500.0) && near(of.end(), 6000.0, 4500.0), "{of:?}");
    assert_eq!((h.state().selection.as_slice(), &h.state().tool), (&[region][..], &Tool::Modify));
    // How it lies on the line is in Properties, in place of the angle it has when straight.
    assert!(h.query_by_label("Pattern Angle").is_none());
    for (row, typed) in [("Offset from the Line", "55"), ("Start Along the Line", "20"), ("Angle on the Line", "45")] {
        type_into(&mut h, row, typed);
        key(&mut h, Key::Enter);
    }
    let on = bimcraft_core::fills::along::of(&h.state().session.model, region).cloned().unwrap();
    assert_eq!((on.offset, on.angle), (P2(20.0, 55.0), 45.0), "{}", h.state().status.text);
    press(&mut h, "Reverse");
    assert!(near(line(&h).unwrap().start(), 6000.0, 4500.0));
    // A click on nothing leaves the tool, and the line as it is.
    h.state_mut().act(Action::FollowLine);
    h.run();
    click(&mut h, P2(8000.0, 5000.0));
    assert_eq!((h.state().selection.as_slice(), &h.state().tool), (&[region][..], &Tool::Modify));
    assert!(line(&h).is_some());
    // Esc does too.
    h.state_mut().act(Action::FollowLine);
    h.run();
    key(&mut h, Key::Escape);
    assert_eq!((h.state().selection.as_slice(), &h.state().tool), (&[region][..], &Tool::Modify));
    // A detail line of the view.
    h.state_mut().act(Action::FollowLine);
    h.run();
    click(&mut h, P2(2400.0, 1186.0));
    assert!(near(line(&h).unwrap().start(), 2500.0, 1200.0), "{:?}", line(&h));
    h.state_mut().act(Action::LayStraight);
    h.run();
    assert_eq!(line(&h), None);
    let offered = h.state().context_items().iter().flatten().any(|i| i.action == Action::ReverseFollowed);
    assert!(!offered, "there is no line to reverse");
    // A wall has no pattern to lay.
    h.state_mut().selection = ids(&h, "wall")[..1].to_vec();
    h.run();
    assert!(h.query_by_label("Follow a Line").is_none());
}

#[test]
fn a_region_in_a_section_follows_a_line_there_and_a_floors_top_follows_its_edge() {
    let mut h = app(&format!(
        "{BOX}\n{}\n{}",
        r#"section {"start": [-1000, 3000], "end": [9000, 3000]}"#,
        r#"filled_region {"view": "Section 1", "type": "Crosshatch", "sketch": [[[2500, 500], [6000, 500]], [[6000, 500], [6000, 2500]], [[6000, 2500], [2500, 2500]], [[2500, 2500], [2500, 500]]]}
material {"name": "Tiles", "color": [200, 200, 200], "surface": "Crosshatch"}
type {"category": "floor", "name": "Tiled", "layers": [{"function": "finish", "material": "Tiles", "thickness": 80}]}
floor {"boundary": [[500, 500], [7500, 500], [7500, 5500], [500, 5500]], "type": "Tiled"}"#
    ));
    let line = |h: &Harness<BimApp>, id| bimcraft_core::fills::along::of(&h.state().session.model, id).map(|a| a.curve.clone());
    let floor = ids(&h, "floor").pop().unwrap();
    h.state_mut().selection = vec![floor];
    h.state_mut().set_tool(Tool::FollowLine);
    h.run();
    click(&mut h, P2(4000.0, 500.0));
    assert!(line(&h, floor).is_some(), "{}", h.state().status.text);
    // Its outline edited off the line, the window says so there and then.
    h.state_mut().run("modify", json!({"id": floor, "boundary": [[500, 900], [7500, 900], [7500, 5500], [500, 5500]]}));
    assert!(h.state().status.text.contains("Follow a Line") && !h.state().status.error, "{}", h.state().status.text);
    h.run();
    let region = ids(&h, "region")[0];
    browse(&mut h, "Section 1");
    h.run();
    h.state_mut().selection = vec![region];
    h.state_mut().set_tool(Tool::FollowLine);
    h.run();
    click(&mut h, P2(4000.0, 2500.0));
    let of = line(&h, region).expect("follows");
    assert!((of.start().1 - 2500.0).abs() < 1.0 && (of.end().1 - 2500.0).abs() < 1.0, "{of:?}");
    assert_eq!((h.state().selection.as_slice(), &h.state().tool), (&[region][..], &Tool::Modify));
}

/// Screenshots for a look (not a check) of patterns that follow a line, light and dark:
/// `BIMCRAFT_SHOTS=/dir cargo test -p bimcraft-ui-egui follow_shots -- --ignored`.
#[test]
#[ignore]
fn follow_shots() {
    let Ok(folder) = std::env::var("BIMCRAFT_SHOTS") else { return };
    std::fs::create_dir_all(&folder).unwrap();
    for (name, profile, dark) in LOOKS {
        let mut h = super::software::drawn(&format!("{BOX}\n{PATH}"), profile, dark, false);
        let save = |h: &mut Harness<BimApp>, what: &str| {
            h.run();
            h.render().unwrap().save(std::path::Path::new(&folder).join(format!("follow-{what}-{name}.png"))).unwrap();
        };
        let region = ids(&h, "region");
        save(&mut h, "before");
        h.state_mut().run("pattern_along", json!({"id": region[1], "at": [3600, 3700]}));
        h.state_mut().selection = vec![region[0]];
        h.run();
        h.state_mut().set_tool(Tool::FollowLine);
        h.run();
        let q = h.state().screen(P2(1500.0, 500.0));
        h.hover_at(q);
        save(&mut h, "pick");
        click(&mut h, P2(1500.0, 500.0));
        save(&mut h, "after");
    }
}

#[test]
fn align_in_an_elevation_puts_a_brick_course_on_a_window_head_all_round_the_house() {
    let house = r#"fill_pattern {"name": "Grid", "target": "model", "lines": [{"angle": 0, "spacing": 300}, {"angle": 90, "spacing": 700}]}
material {"name": "Gridded", "surface": "Grid"}
type {"category": "wall", "name": "Gridded", "layers": [{"function": "structure", "material": "Gridded", "thickness": 200}]}
wall {"points": [[6000, 0], [0, 0], [0, 5000], [6000, 5000]], "closed": true, "type": "Gridded", "height": 3000}
elevation {"facing": "south", "name": "South"}"#;
    let mut h = app(house);
    let walls = ids(&h, "wall");
    let view = ids(&h, "elevation")[0];
    h.state_mut().session.execute("detail_line", &json!({"view": view, "start": [1000, 2050], "end": [2000, 2050]})).unwrap();
    h.state_mut().open_sheet(Sheet::Section(view));
    for _ in 0..4 {
        h.step();
    }
    let at = |h: &Harness<BimApp>, q: P2| {
        let shown = h.state().canvas.view(view).unwrap_or_else(|| panic!("the elevation isn't drawn"));
        let (x, y) = shown.px(q);
        h.state().canvas.rect.min + egui::vec2(x, y)
    };
    let align = |h: &mut Harness<BimApp>, to: P2, line: P2| {
        h.state_mut().set_tool(Tool::Align(None));
        h.run();
        for (q, asked) in [(to, "Pick what a wall's pattern lines up with"), (line, "Pick the line of a wall's pattern")] {
            assert!(h.state().prompt().starts_with(asked), "{}", h.state().prompt());
            let q = at(h, q);
            click_at(h, q);
        }
    };
    let starts = |h: &Harness<BimApp>| {
        let m = &h.state().session.model;
        walls.iter().filter_map(|w| m.wall(*w)?.pattern_start.exterior).filter_map(|p| Some(p.1?.round())).collect::<Vec<f64>>()
    };
    // The course at 2100 onto the detail line at 2050; the bar's tick starts on, so the whole house goes.
    align(&mut h, P2(1500.0, 2050.0), P2(3000.0, 2100.0));
    assert_eq!(starts(&h), vec![-50.0; 4], "{}", h.state().status.text);
    assert_eq!(h.state().tool, Tool::Align(None), "on for the next");
    h.state_mut().run("undo", json!({}));
    h.run();
    assert!(starts(&h).is_empty(), "one step");
    press(&mut h, "And the walls joined to it");
    align(&mut h, P2(1500.0, 2050.0), P2(3000.0, 2100.0));
    assert_eq!(starts(&h), [-50.0], "this wall alone");
    // An upright line doesn't go onto a level one, and that is said.
    align(&mut h, P2(1500.0, 2050.0), P2(3500.0, 1900.0));
    assert!(h.state().status.error, "{}", h.state().status.text);
    assert!(matches!(h.state().tool, Tool::Align(Some(_))), "still picking");
    // Put back from the wall's own menu, which offers it to no wall that has no start.
    h.state_mut().set_tool(Tool::Modify);
    h.state_mut().selection = walls.clone();
    assert_eq!(h.state().pattern_starts_set().len(), 1);
    h.state_mut().act(crate::context::Action::ResetPatternStart);
    assert!(starts(&h).is_empty() && h.state().pattern_starts_set().is_empty(), "{}", h.state().status.text);
}

#[test]
fn a_pattern_too_dense_to_draw_is_said_once_and_no_longer_when_it_draws() {
    let mut h = app(r#"fill_pattern {"name": "Fine", "target": "model", "lines": [{"angle": 0, "spacing": 200, "dashes": [2, -2]}]}
filled_region_type {"name": "Fine", "foreground": "Fine"}
filled_region {"sketch": [[[0, 0], [30000, 0]], [[30000, 0], [30000, 30000]], [[30000, 30000], [0, 30000]], [[0, 30000], [0, 0]]], "type": "Fine"}"#);
    let region = ids(&h, "region")[0];
    let said = format!("the fill pattern of element {region} has more lines");
    assert!(h.state().status.text.starts_with(&said) && !h.state().status.error, "{}", h.state().status.text);
    // Said once: what comes after it isn't written over.
    h.state_mut().status = crate::Status { text: "Saved".into(), error: false, folders: Vec::new() };
    h.run();
    h.state_mut().status = crate::Status::default();
    h.run();
    assert_eq!(h.state().status.text, "");
    // Taken away and put back, it is said again, and goes when the pattern can be drawn.
    h.state_mut().run("fill_pattern", json!({"name": "Fine", "lines": [{"angle": 0, "spacing": 5000}]}));
    h.run();
    h.state_mut().run("undo", json!({}));
    h.state_mut().status = crate::Status::default();
    h.run();
    assert!(h.state().status.text.starts_with(&said), "{}", h.state().status.text);
    h.state_mut().session.execute("fill_pattern", &json!({"name": "Fine", "lines": [{"angle": 0, "spacing": 5000}]})).unwrap();
    h.run();
    assert_eq!(h.state().status.text, "");
}
