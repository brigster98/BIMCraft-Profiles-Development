//! Scratch, not for a pull request.
use super::schedgrid::{doors, heading, names, on_screen};
use super::*;
use crate::Tab;

fn status(h: &Harness<BimApp>) -> String {
    h.state().status.text.clone()
}

#[test]
fn probe_remove_a_styled_column() {
    let mut h = doors();
    h.set_size(vec2(1800.0, 900.0));
    h.run();
    h.state_mut().run("schedule", json!({"name": "Doors", "override": [{"field": "Width", "bold": true}]}));
    h.run();
    assert_eq!(h.state().tab, Tab::Context);
    let at = heading(&h, "Width").left_center() + vec2(12.0, 0.0);
    click_at(&mut h, at);
    press(&mut h, "Remove Column");
    println!("PROBE remove styled column: {:?} status: {}", names(&h), status(&h));
    let sc = on_screen(&h);
    println!("PROBE overrides {}", sc.overrides.len());
}

#[test]
fn probe_new_schedule_with_a_default_style() {
    let mut h = doors();
    h.state_mut().run("schedule", json!({"name": "Doors", "conditional": [{"field": "Width", "op": "less", "value": 850, "bold": true}], "save_style": "House"}));
    h.state_mut().run("schedule_style", json!({"name": "House", "default": true}));
    println!("PROBE default: {}", status(&h));
    for (n, c) in [("Rooms A", "room"), ("Walls A", "wall"), ("Sheets A", "sheet")] {
        h.state_mut().run("schedule", json!({"name": n, "category": c}));
        println!("PROBE new {n}: {}", status(&h));
    }
    let model = std::sync::Arc::clone(&h.state().session.model);
    h.state_mut().new_schedule = Some(crate::properties::NewSchedule::new(&model));
    h.run();
    if h.query_all_by_label("Rooms").next().is_some() { h.query_all_by_label("Rooms").next().unwrap().click(); h.run(); } else { println!("PROBE no Rooms entry"); }
    if h.query_all_by_label("OK").next().is_some() { h.query_all_by_label("OK").next().unwrap().click(); h.run(); }
    println!("PROBE window: open {} status: {}", h.state().new_schedule.is_some(), status(&h));
}
