//! Scratch, not for a pull request: random clicks, drags, keys and buttons.
use super::*;
use std::panic::{AssertUnwindSafe, catch_unwind};

struct Dice(u64);
impl Dice {
    fn below(&mut self, n: usize) -> usize {
        self.0 ^= self.0 >> 12;
        self.0 ^= self.0 << 25;
        self.0 ^= self.0 >> 27;
        (self.0.wrapping_mul(0x2545_f491_4f6c_dd1d) >> 20) as usize % n.max(1)
    }
}

fn act(h: &mut Harness<BimApp>, d: &mut Dice, trail: &mut Vec<String>) {
    let rect = h.state().canvas.rect;
    let anywhere = |d: &mut Dice| rect.min + vec2(rect.width() * d.below(1000) as f32 / 1000.0, rect.height() * d.below(1000) as f32 / 1000.0);
    // Near something drawn, more often than not.
    let spot = |h: &Harness<BimApp>, d: &mut Dice| -> Pos2 {
        if d.below(4) == 0 {
            return anywhere(d);
        }
        let m = &h.state().session.model;
        let n = d.below(m.elements.len());
        let p = m.elements.values().nth(n).and_then(|e| match e {
            Element::Wall(w) => Some([w.start, w.end, (w.start + w.end) * 0.5][d.below(3)]),
            Element::Room(r) => Some(r.point),
            Element::Dimension(x) => Some(x.at),
            Element::Grid(g) => Some(g.start),
            Element::Component(c) => Some(c.at),
            Element::Floor(f) => f.boundary.first().copied(),
            _ => None,
        });
        p.map(|p| h.state().screen(p)).filter(|p| rect.contains(*p)).unwrap_or_else(|| anywhere(d))
    };
    let mods = [Modifiers::NONE, Modifiers::NONE, Modifiers::NONE, Modifiers::COMMAND, Modifiers::SHIFT][d.below(5)];
    match d.below(24) {
        0 => {
            let m = &h.state().session.model;
            let n = d.below(m.elements.len());
            let Some((id, e)) = m.elements.iter().nth(n) else { return };
            let to = match e {
                Element::Level(_) if d.below(5) == 0 => Sheet::Ceiling(*id),
                Element::Level(_) | Element::PlanView(_) => Sheet::Plan(*id),
                Element::Section(_) | Element::Elevation(_) => Sheet::Section(*id),
                Element::DraftingView(_) => Sheet::Drafting(*id),
                Element::Sheet(_) => Sheet::Paper(*id),
                Element::Schedule(_) => Sheet::Table(*id),
                Element::View3D(_) => Sheet::View3D,
                _ => return,
            };
            trail.push(format!("open {to:?}"));
            h.state_mut().open_sheet(to);
            h.run_steps(2);
        }
        1..=6 => {
            let p = spot(h, d);
            trail.push(format!("click {p:?} {mods:?}"));
            h.hover_at(p);
            h.run_steps(1);
            for pressed in [true, false] {
                h.event(Event::PointerButton { pos: p, button: PointerButton::Primary, pressed, modifiers: mods });
            }
            h.run_steps(2);
        }
        7 => {
            let p = spot(h, d);
            trail.push(format!("double {p:?}"));
            h.run_steps(4);
            h.input_mut().events.push(Event::PointerMoved(p));
            for pressed in [true, false, true, false] {
                h.input_mut().events.push(button(p, pressed));
            }
            h.run_steps(3);
        }
        8..=10 => {
            let (a, b) = (spot(h, d), spot(h, d));
            trail.push(format!("drag {a:?} {b:?} {mods:?}"));
            h.hover_at(a);
            h.run_steps(1);
            h.event(Event::PointerButton { pos: a, button: PointerButton::Primary, pressed: true, modifiers: mods });
            for t in [0.3, 0.7, 1.0] {
                h.hover_at(a + (b - a) * t);
                h.run_steps(1);
            }
            if d.below(8) == 0 {
                trail.push("esc in drag".into());
                h.key_press(Key::Escape);
            }
            h.event(Event::PointerButton { pos: b, button: PointerButton::Primary, pressed: false, modifiers: mods });
            h.run_steps(2);
        }
        11 => {
            let p = spot(h, d);
            trail.push(format!("right {p:?}"));
            h.hover_at(p);
            for pressed in [true, false] {
                h.event(Event::PointerButton { pos: p, button: PointerButton::Secondary, pressed, modifiers: Modifiers::NONE });
            }
            h.run_steps(2);
        }
        12..=14 => {
            const KEYS: [&str; 48] = [
                "WA", "DR", "WN", "DI", "CL", "RP", "GR", "LL", "RM", "TX", "MV", "CO", "RO", "MM", "DM", "AL", "TR", "SL", "OF", "AR", "RE", "DE", "PN", "UP",
                "CS", "GP", "DL", "TG", "VG", "VV", "HH", "EH", "HR", "ZF", "ZE", "FF", "SB", "PP", "CM", "BM", "DT", "PI", "CN", "LI", "RH", "EL", "MA", "JG",
            ];
            let k = KEYS[d.below(KEYS.len())];
            trail.push(format!("keys {k}"));
            for c in k.chars() {
                let key = Key::from_name(&c.to_string()).unwrap();
                for pressed in [true, false] {
                    h.input_mut().events.push(Event::Key { key, pressed, modifiers: Modifiers::NONE, repeat: false, physical_key: None });
                }
            }
            h.run_steps(2);
        }
        15 | 16 => {
            let k = [Key::Escape, Key::Enter, Key::Tab, Key::Delete, Key::Space, Key::ArrowLeft, Key::ArrowUp][d.below(7)];
            trail.push(format!("key {k:?}"));
            h.key_press(k);
            h.run_steps(2);
        }
        17 | 18 => {
            let k = [Key::Z, Key::Y, Key::C, Key::V, Key::X, Key::A, Key::Z][d.below(7)];
            trail.push(format!("ctrl {k:?}"));
            match k {
                Key::C => h.event(Event::Copy),
                Key::X => h.event(Event::Cut),
                Key::V => h.event(Event::Paste("1200".into())),
                _ => h.key_press_modifiers(Modifiers::COMMAND, k),
            }
            h.run_steps(2);
        }
        19 => {
            let t = ["1200", "-5", "0", "3' 6\"", "1e9", "abc", "=1+", "90"][d.below(8)];
            trail.push(format!("type {t}"));
            h.event(Event::Text(t.into()));
            h.run_steps(1);
            h.key_press(Key::Enter);
            h.run_steps(2);
        }
        20 => {
            let p = anywhere(d);
            trail.push(format!("wheel {p:?}"));
            h.hover_at(p);
            let y = [3.0, -3.0][d.below(2)];
            h.event(Event::MouseWheel { unit: MouseWheelUnit::Line, delta: vec2(0.0, y), phase: TouchPhase::Move, modifiers: Modifiers::NONE, source: egui::MouseWheelSource::Unknown });
            h.run_steps(2);
        }
        _ => {
            let role = [Role::Button, Role::Button, Role::Button, Role::CheckBox, Role::ComboBox, Role::Tab, Role::MenuItem, Role::Link][d.below(8)];
            let found: Vec<(String, Pos2)> = h
                .query_all_by_role(role)
                .filter(|n| !n.accesskit_node().is_disabled())
                .map(|n| (n.accesskit_node().label().unwrap_or_default(), n.rect().center()))
                .filter(|(l, _)| !["Exit", "Quit", "Save", "Print", "Update", "Check for"].iter().any(|x| l.contains(x)))
                .collect();
            if found.is_empty() {
                return;
            }
            let (l, p) = &found[d.below(found.len())];
            trail.push(format!("press `{l}` {p:?}"));
            h.hover_at(*p);
            h.run_steps(1);
            for pressed in [true, false] {
                h.event(button(*p, pressed));
            }
            h.run_steps(2);
        }
    }
}

#[test]
fn hunt_monkey() {
    let env = |k: &str, or: u64| std::env::var(k).ok().and_then(|v| v.parse().ok()).unwrap_or(or);
    let (mut seed, secs, steps) = (env("HUNT_SEED", 1), env("HUNT_SECS", 50), env("HUNT_STEPS", 60));
    let one = std::env::var("HUNT_ONE").is_ok();
    let file = std::env::var("HUNT_FILE").ok();
    std::panic::set_hook(Box::new(|i| {
        if let Some(l) = i.location() {
            if l.file().contains("ui-egui") || l.file().contains("crates/") || std::env::var("HUNT_LOUD").is_ok() {
                println!("  panicked at {l}: {}", i.payload_as_str().unwrap_or("?").chars().take(300).collect::<String>());
            }
        }
    }));
    let start = std::time::Instant::now();
    let (mut runs, mut acts) = (0, 0);
    while start.elapsed().as_secs() < secs {
        let mut d = Dice(seed.wrapping_mul(0x9e37_79b9_7f4a_7c15) | 1);
        let mut trail: Vec<String> = Vec::new();
        let mut said = String::new();
        let r = catch_unwind(AssertUnwindSafe(|| {
            let mut h = app_at(if file.is_some() { "" } else { SAMPLE }, 0.05);
            if let Some(f) = &file {
                h.state_mut().session.execute("open", &json!({"path": f})).unwrap();
                h.run_steps(3);
            }
            for _ in 0..steps {
                act(&mut h, &mut d, &mut trail);
                acts += 1;
                let s = &h.state().status.text;
                if s.contains("internal error") || s.contains("panick") {
                    said = format!("SAID {s}");
                    break;
                }
                if acts % 10 == 0 {
                    if let Err(e) = h.state().session.model.check() {
                        said = format!("CHECK {e}");
                        break;
                    }
                }
            }
            if said.is_empty() {
                let m = &h.state().session.model;
                match m.to_json().map(|j| Model::read(&j)) {
                    Ok(Ok(_)) => {}
                    Ok(Err(e)) => said = format!("REOPEN {e}"),
                    Err(e) => said = format!("SAVE {e}"),
                }
            }
        }));
        if r.is_err() {
            said = "PANIC".into();
        }
        if !said.is_empty() {
            println!("FOUND seed {seed} after {}: {said}\n    {}", trail.len(), trail.iter().rev().take(14).rev().cloned().collect::<Vec<_>>().join("\n    "));
        }
        runs += 1;
        if one {
            break;
        }
        seed += 1;
    }
    println!("monkey: {runs} runs, {acts} acts, next seed {seed}");
}
use bimcraft_core::model::Model;
