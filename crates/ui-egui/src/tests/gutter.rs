//! Roof: Gutter in the 3D view: the edge under the cursor (a fascia's or the roof's) lights along its length, with no
//! halftone; clicks hang the gutter on it and add eaves to it, a click on an eave that has it takes it off, and Restart
//! Gutter starts another. In plan it says where it works; it is offered under Roof in the Build panel, after Fascia.
use super::*;
use bimcraft_core::gutter::GutterOn;

const ROOF: &str = r#"family {"name": "Cornice", "category": "profile", "types": {"Small": {}}, "profile": [{"start": [0, 0], "end": [0, -200]}, {"start": [0, -200], "end": [100, -200]}, {"start": [100, -200], "end": [100, 0]}, {"start": [100, 0], "end": [0, 0]}]}
family {"name": "K Gutter", "category": "profile", "types": {"5 in": {}}, "profile": [{"start": [0, 0], "end": [0, -100]}, {"start": [0, -100], "end": [125, -100]}, {"start": [125, -100], "end": [125, 0]}, {"start": [125, 0], "end": [0, 0]}]}
roof {"boundary": [[0, 0], [8000, 0], [8000, 6000], [0, 6000]], "slope": 30}"#;

fn the_roof(h: &Harness<BimApp>) -> bimcraft_core::model::Roof {
    let id = ids(h, "roof")[0];
    match h.state().session.model.elements.get(id) {
        Some(bimcraft_core::model::Element::Roof(r)) => r.clone(),
        _ => panic!("no roof"),
    }
}

fn hover(h: &mut Harness<BimApp>, q: [f64; 3]) -> Pos2 {
    let at = h.state().screen3(q);
    for _ in 0..3 {
        h.hover_at(at);
        h.run();
    }
    at
}

#[test]
fn gutter_lights_the_fascia_or_eave_under_the_cursor_and_clicks_add_and_take_off_its_eaves() {
    let mut h = app(ROOF);
    let id = ids(&h, "roof")[0];
    h.state_mut().run("fascia", json!({"roof": id, "edges": [0, 1], "profile": "Cornice", "type": "Small"}));
    press(&mut h, "Default 3D View");
    h.state_mut().set_tool(Tool::Gutter);
    h.run();
    h.state_mut().gutter_pick = Some(("K Gutter".into(), "5 in".into()));
    let z = h.state().session.model.roof_eave_height(&the_roof(&h));
    // On the south fascia's outer top edge: that edge lights, its whole length, and nothing of the gutter is drawn.
    let at = hover(&mut h, [4000.0, -100.0, z]);
    let (line, on, corner, removing) = h.state().gutter_lit().expect("the fascia's edge lit");
    assert_eq!((on, removing), (GutterOn::Fascia, false));
    assert!(corner.is_some(), "one corner of the fascia's outline");
    assert!(line.iter().all(|q| (q[1] + 100.0).abs() < 1e-6 && (q[2] - z).abs() < 1e-6), "{line:?}");
    assert!((line[0][0] - line[1][0]).abs() > 7999.0, "along the whole eave");
    let undo = h.state().session.history().len();
    click_at(&mut h, at);
    assert_eq!(h.state().session.history().len(), undo + 1, "one command");
    let g = the_roof(&h).gutters;
    assert_eq!((g.len(), g[0].edges.clone(), g[0].on), (1, vec![0], GutterOn::Fascia));
    // The east fascia joins the same gutter.
    let at = hover(&mut h, [8100.0, 3000.0, z]);
    click_at(&mut h, at);
    let g = the_roof(&h).gutters;
    assert_eq!((g.len(), g[0].edges.clone()), (1, vec![0, 1]));
    // Back on the south fascia, which has it: it lights to say a click takes it off.
    let at = hover(&mut h, [4000.0, -100.0, z]);
    assert_eq!(h.state().gutter_lit().map(|g| g.3), Some(true), "it says it would take it off");
    click_at(&mut h, at);
    assert_eq!(the_roof(&h).gutters[0].edges, vec![1]);
    // The north eave has no fascia: the roof's edge at its underside lights, and after Restart Gutter the click hangs a new
    // gutter on it.
    press(&mut h, "Restart Gutter");
    let at = hover(&mut h, [4000.0, 6000.0, z]);
    let (line, on, corner, _) = h.state().gutter_lit().expect("the roof's edge lit");
    assert_eq!((on, corner), (GutterOn::Bottom, None));
    assert!(line.iter().all(|q| (q[1] - 6000.0).abs() < 1e-6 && (q[2] - z).abs() < 1e-6), "{line:?}");
    click_at(&mut h, at);
    let g = the_roof(&h).gutters;
    assert_eq!(g.len(), 2);
    assert_eq!((g[1].edges.clone(), g[1].on), (vec![2], GutterOn::Bottom));
}

#[test]
fn gutter_is_listed_under_roof_and_says_where_it_works_in_plan() {
    let mut h = bimcraft(ROOF);
    press(&mut h, "Roof: Gutter");
    assert_eq!(h.state().tool, Tool::Gutter);
    click(&mut h, P2(4000.0, 0.0));
    assert!(h.state().status.text.contains("3D"), "{}", h.state().status.text);
    assert!(the_roof(&h).gutters.is_empty());
}

/// Screenshots of Roof: Gutter for a look (not a check), in Rev and BIMCraft, light and dark and Dark UI with a Light Canvas:
/// `BIMCRAFT_SHOTS=/dir cargo test -p bimcraft-ui-egui gutter_shots -- --ignored`.
#[test]
#[ignore]
fn gutter_shots() {
    use crate::style::Profile;
    let Ok(folder) = std::env::var("BIMCRAFT_SHOTS") else { return };
    let script = r#"wall {"points": [[0,0],[8000,0],[8000,6000],[0,6000],[0,0]], "height": 3000}
family {"name": "Cornice", "category": "profile", "types": {"Classical": {}}, "profile": [{"start": [40, 0], "end": [40, -50]}, {"start": [40, -50], "end": [25, -80]}, {"start": [25, -80], "end": [25, -220]}, {"start": [25, -220], "end": [-250, -220]}, {"start": [-250, -220], "end": [-250, -200]}, {"start": [-250, -200], "end": [-20, -200]}, {"start": [-20, -200], "end": [-20, 0]}, {"start": [-20, 0], "end": [40, 0]}]}
family {"name": "K Gutter", "category": "profile", "types": {"5 in": {}}, "profile": [{"start": [0, -10], "end": [0, -110]}, {"start": [0, -110], "end": [80, -110]}, {"start": [80, -110], "end": [110, -80]}, {"start": [110, -80], "end": [100, -60]}, {"start": [100, -60], "end": [125, -30]}, {"start": [125, -30], "end": [127, 0]}, {"start": [127, 0], "end": [120, 0]}, {"start": [120, 0], "end": [118, -30]}, {"start": [118, -30], "end": [92, -60]}, {"start": [92, -60], "end": [102, -80]}, {"start": [102, -80], "end": [77, -102]}, {"start": [77, -102], "end": [8, -102]}, {"start": [8, -102], "end": [8, -10]}, {"start": [8, -10], "end": [0, -10]}]}
roof {"boundary": [[-600, -600], [8600, -600], [8600, 6600], [-600, 6600]], "slope": 35}"#;
    let looks = [
        ("rev-light", Profile::Rev, false, false),
        ("rev-dark", Profile::Rev, true, false),
        ("bimcraft-dark", Profile::BimCraft, true, false),
        ("bimcraft-dark-light-canvas", Profile::BimCraft, true, true),
        ("bimcraft-light", Profile::BimCraft, false, false),
    ];
    for (name, profile, dark, light_canvas) in looks {
        let mut h = super::software::drawn(script, profile, dark, light_canvas);
        let id = ids(&h, "roof")[0];
        h.state_mut().run("fascia", json!({"roof": id, "profile": "Cornice", "type": "Classical"}));
        press(&mut h, "Default 3D View");
        for _ in 0..4 {
            h.run();
        }
        h.state_mut().set_tool(Tool::Gutter);
        h.state_mut().gutter_pick = Some(("K Gutter".into(), "5 in".into()));
        h.run();
        let z = h.state().session.model.roof_eave_height(&the_roof(&h));
        // On the cornice's outer top edge, 40 out from the roof's.
        for q in [[4000.0, -640.0, z], [8640.0, 3000.0, z]] {
            let at = hover(&mut h, q);
            click_at(&mut h, at);
        }
        // Painted so the close-up tells them apart: the cornice white, the gutter copper.
        h.state_mut().run("material", json!({"name": "Trim White", "color": [240, 240, 236]}));
        h.state_mut().run("fascia_modify", json!({"roof": id, "fascia": 0, "material": "Trim White"}));
        h.state_mut().run("gutter_modify", json!({"roof": id, "gutter": 0, "material": "Copper"}));
        hover(&mut h, [-640.0, 3000.0, z]);
        let shot = h.render().unwrap();
        let _ = shot.save(std::path::Path::new(&folder).join(format!("gutter-{name}.png")));
        if let Some(cam) = h.state().orbit.camera {
            h.state_mut().orbit.camera =
                Some(bimcraft_core::view3d::Camera { target: [8600.0, -600.0, z - 100.0], scale: cam.scale * 7.0, elevation: 12.0, ..cam });
        }
        hover(&mut h, [8640.0, 3000.0, z]);
        let shot = h.render().unwrap();
        let _ = shot.save(std::path::Path::new(&folder).join(format!("gutter-corner-{name}.png")));
    }
}
