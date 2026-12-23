//! Where a section or an elevation stands on a sheet: the middle of its crop region on the point it is placed at, whatever its level
//! heads take beside it, and covering nothing past that region.
#[cfg(test)]
mod tests {
    use bimcraft_core::engine::Session;
    use bimcraft_core::geom::P2;
    use bimcraft_core::model::{Element, Id, Model};
    use bimcraft_core::render::{self, PAPER, Prim};
    use bimcraft_core::sheet;
    use serde_json::{Value, json};

    fn run(s: &mut Session, id: &str, p: Value) -> Value {
        s.execute(id, &p).unwrap_or_else(|e| panic!("{id} {p}: {e}"))
    }

    /// A wall on a floor, two sections through it cropped to 800 by 800 mm, at its top and at its foot, at 1:10.
    fn details() -> Session {
        let mut s = Session::new();
        s.script(
            r#"wall {"points":[[0,0],[6000,0]]}
            floor {"boundary":[[0,0],[6000,0],[6000,4000],[0,4000]]}
            section {"start":[3000,-600],"end":[3000,600],"name":"Wall top","depth":300}
            section {"start":[3000,-600],"end":[3000,600],"name":"Wall base","depth":300}
            crop {"view":"Wall top","region":[[200,2300],[1000,3100]]}
            crop {"view":"Wall base","region":[[200,-300],[1000,500]]}
            scale {"view":"Wall top","scale":10}
            scale {"view":"Wall base","scale":10}
            sheet {"number":"A1","name":"Details","size":"A3","title_block":"none"}"#,
        )
        .unwrap();
        s
    }

    fn place(s: &mut Session, view: &str, at: [f64; 2], angle: f64) -> Id {
        let p = json!({"sheet": "A1", "view": view, "at": at, "angle": angle, "title_visible": false});
        run(s, "place", p)["id"].as_u64().unwrap()
    }

    fn at(m: &Model, id: Id) -> (P2, P2) {
        let Some(Element::Viewport(vp)) = m.elements.get(id) else { panic!("a viewport") };
        (vp.at, vp.title_offset)
    }

    /// Where point `p` of viewport `id`'s view stands on its A3 sheet, mm, before the viewport's turn.
    fn on_paper(m: &Model, id: Id, p: P2) -> P2 {
        let (view, corner) = sheet::frame(m, id).unwrap();
        let q = view.px(p);
        P2(f64::from(q.0 + corner.0) / sheet::DENSITY, 297.0 - f64::from(q.1 + corner.1) / sheet::DENSITY)
    }

    fn near(a: P2, b: P2) -> bool {
        a.dist(b) < 0.15
    }

    #[test]
    fn the_middle_of_a_sections_crop_lands_where_it_is_placed() {
        let mut s = details();
        let id = place(&mut s, "Wall top", [150.0, 220.0], 0.0);
        // Its crop region along its line and up: 0 to 800, 2300 to 3100.
        let middle = P2(400.0, 2700.0);
        assert!(near(on_paper(&s.model, id, middle), P2(150.0, 220.0)), "with its levels' names: {:?}", on_paper(&s.model, id, middle));
        run(&mut s, "graphics", json!({"view": "Wall top", "hide": ["level"]}));
        assert!(near(on_paper(&s.model, id, middle), P2(150.0, 220.0)), "and without");
        assert_eq!(at(&s.model, id).0, P2(150.0, 220.0));
    }

    #[test]
    fn a_view_covers_nothing_past_its_crop_region() {
        // The base's detail goes 100 mm under the top's: their crops are 20 mm apart, their frames run into each other.
        let mut s = details();
        let top = place(&mut s, "Wall top", [150.0, 220.0], 0.0);
        let sheet_id = s.model.sheet_numbered("A1").unwrap();
        let ink = |s: &Session| {
            let d = sheet::draw(&s.model, sheet_id).unwrap();
            let pm = tiny_skia::Pixmap::decode_png(&render::png(&d).unwrap()).unwrap();
            // The top's crop region, 110 to 190 by 180 to 260 mm.
            let px = |x: f64, y: f64| pm.pixel((x * sheet::DENSITY) as u32, ((297.0 - y) * sheet::DENSITY) as u32).unwrap();
            let mut dark = 0;
            for i in 0..400 {
                for j in 0..400 {
                    let c = px(110.0 + f64::from(i) * 0.2, 180.0 + f64::from(j) * 0.2);
                    dark += usize::from(c.red() < 200);
                }
            }
            dark
        };
        let alone = ink(&s);
        assert!(alone > 1_000);
        let base = place(&mut s, "Wall base", [150.0, 120.0], 0.0);
        assert_eq!(ink(&s), alone, "nothing of it is covered");
        // What each covers is its crop region, and a click beside that, in its frame, still picks it.
        let d = sheet::draw(&s.model, sheet_id).unwrap();
        for (id, y, beside) in [(top, 220.0, 250.0), (base, 120.0, 90.0)] {
            assert_eq!(d.pick((107.0 * 5.0, (297.0_f32 - beside) * 5.0), 1.0), Some(id));
            let papers: Vec<&Vec<(f32, f32)>> = d
                .prims
                .iter()
                .zip(&d.owners)
                .filter_map(|(p, o)| match p {
                    Prim::Fill { rings, color } if *o == Some(id) && *color == PAPER => rings.first(),
                    _ => None,
                })
                .collect();
            let last = papers.last().unwrap();
            let (lo, hi) = (last[0], last[2]);
            assert!((lo.0 - 550.0).abs() < 1.0 && (hi.0 - 950.0).abs() < 1.0, "80 mm across round 150: {lo:?} {hi:?}");
            assert!((lo.1 - ((297.0 - y) as f32 - 40.0) * 5.0).abs() < 1.0 && (hi.1 - lo.1 - 400.0).abs() < 1.0, "80 mm up: {lo:?} {hi:?}");
        }
    }

    #[test]
    fn the_frame_goes_out_further_on_the_side_its_levels_are_named() {
        let mut s = details();
        // Cropped where Level 2, at 3000, is seen: named at the right.
        let id = place(&mut s, "Wall top", [150.0, 220.0], 0.0);
        let [west, east] = [0, 1].map(|k| sheet::corners(&s.model, id).unwrap()[k].0);
        assert!(150.0 - west < 53.0 && east - 150.0 > 60.0, "{west} {east}");
    }

    #[test]
    fn a_file_from_before_opens_with_its_views_where_they_were() {
        for (angle, format) in [(0.0, 22), (90.0, 23), (30.0, 22)] {
            let mut s = details();
            let id = place(&mut s, "Wall top", [150.0, 180.0], angle);
            run(&mut s, "modify", json!({"id": id, "title_visible": true}));
            let mut file: Value = serde_json::from_str(&s.model.to_json().unwrap()).unwrap();
            file["format"] = json!(format);
            let (m, left_out) = Model::read(&file.to_string()).unwrap();
            assert!(left_out.is_empty(), "{left_out:?}");
            // A build before 24 put the frame's middle at `at`, and turned it about there: that is still where the frame's middle is.
            let (view, corner) = sheet::frame(&m, id).unwrap();
            let middle = P2(
                f64::from(corner.0 + view.width as f32 / 2.0) / sheet::DENSITY,
                297.0 - f64::from(corner.1 + view.height as f32 / 2.0) / sheet::DENSITY,
            );
            let (now, _) = at(&m, id);
            assert!(!near(now, P2(150.0, 180.0)), "it is placed by another point");
            let (sin, cos) = angle.to_radians().sin_cos();
            let d = middle - now;
            let turned = now + P2(d.0 * cos - d.1 * sin, d.0 * sin + d.1 * cos);
            assert!(near(turned, P2(150.0, 180.0)), "{angle}°: the frame's middle went to {turned:?}");
            // Its title hung from the lower left of the turned frame.
            let (w, h) = (f64::from(view.width) / sheet::DENSITY, f64::from(view.height) / sheet::DENSITY);
            let (across, up) = ((w * cos.abs() + h * sin.abs()) / 2.0, (w * sin.abs() + h * cos.abs()) / 2.0);
            let title = sheet::title_bounds(&m, id).unwrap();
            assert!((title[0].0 - (150.0 - across + 12.0)).abs() < 0.3, "{angle}°: {title:?}");
            assert!((title[1].1 - (180.0 - up - 3.5)).abs() < 0.3, "{angle}°: {title:?}");
            // Read again, now in this format, nothing moves.
            let (again, _) = Model::read(&m.to_json().unwrap()).unwrap();
            assert_eq!(at(&again, id), at(&m, id));
        }
    }
}
