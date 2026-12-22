//! Lengths while a form or a profile is sketched in the Family Editor: the numbers of the shape being drawn beside the pointer,
//! typed as in the project's views (Tab to the other, Enter or a click to place the point), and the length of a line picked,
//! typed on the Options Bar.

use super::sketch::FormSketch;
use super::*;
use bimcraft_core::curves::Curve;
use bimcraft_core::draw::{self as shapes, Shape};
use bimcraft_core::geom::P2;
use bimcraft_core::snap;
use bimcraft_core::units::Units;

/// Points this near, mm, are one.
const NEAR: f64 = 0.01;

/// What a line's two numbers are.
const LINE: [&str; 2] = ["Length", "Angle"];

/// The numbers typed for the point to come, the one the digits go to, and where the pointer was last.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Typed {
    pub(crate) texts: [String; 2],
    pub(crate) field: usize,
    aim: Option<P2>,
}

impl FormSketch {
    /// The numbers the shape being drawn takes for its next point; none when no point is begun.
    fn numbers(&self) -> &'static [&'static str] {
        let (Some(shape), false) = (self.tool, self.points.is_empty()) else { return &[] };
        if self.edit.is_some() || self.pasting.is_some() || matches!(shape, Shape::Fillet | Shape::PickLines) {
            return &[];
        }
        match shapes::numbers(shape, self.points.len()) {
            [] => &LINE,
            names => names,
        }
    }

    /// What number `i` typed comes to: mm, or degrees.
    fn number(&self, i: usize, units: Units) -> Option<f64> {
        let text = self.typing.texts.get(i)?.trim();
        if text.is_empty() {
            return None;
        }
        let v = if self.numbers().get(i) == Some(&"Angle") { crate::canvas::parse_angle(text) } else { units.parse(text) };
        v.filter(|v| v.is_finite() && v.abs() <= bimcraft_core::model::MAX_COORD)
    }

    /// The next point with the pointer at `cursor`: where the numbers typed put it, the pointer's own for what isn't typed.
    pub(super) fn typed_point(&mut self, cursor: P2, units: Units) -> P2 {
        self.typing.aim = Some(cursor);
        self.point_at(cursor, units)
    }

    fn point_at(&self, cursor: P2, units: Units) -> P2 {
        let names = self.numbers();
        let typed: Vec<Option<f64>> = (0..names.len()).map(|i| self.number(i, units)).collect();
        if typed.iter().all(Option::is_none) {
            return cursor;
        }
        if names != LINE {
            let shape = self.tool.unwrap_or(Shape::Line);
            return shapes::typed(shape, &self.points, cursor, &typed).unwrap_or(cursor);
        }
        let Some(&from) = self.points.last() else { return cursor };
        let toward = match typed[1] {
            Some(deg) => P2(deg.to_radians().cos(), deg.to_radians().sin()),
            None if cursor.dist(from) > NEAR => (cursor - from).unit(),
            None => P2(1.0, 0.0),
        };
        from + toward * typed[0].unwrap_or_else(|| (cursor - from).dot(toward).abs())
    }

    /// The keys that type the numbers, taken before a shortcut or a tool reads them; on Enter the point is placed. What is
    /// wrong with what is typed, if it doesn't read.
    pub(super) fn type_numbers(&mut self, ctx: &Context, units: Units) -> Option<String> {
        let names = self.numbers();
        if names.is_empty() {
            self.typing = Typed::default();
            return None;
        }
        let field = self.typing.field.min(names.len() - 1);
        let begun = self.typing.texts.iter().any(|t| !t.is_empty());
        let (mut tab, mut enter, mut back, mut escape) = (false, false, false, false);
        let mut text = String::new();
        ctx.input_mut(|i| {
            i.events.retain(|e| match e {
                egui::Event::Text(s) => {
                    let started = begun || !text.is_empty();
                    let number =
                        s.chars().all(|c| c.is_ascii_digit() || matches!(c, '.' | '-' | '\'' | '"') || started && matches!(c, ' ' | '/'));
                    if number {
                        text.push_str(s);
                    }
                    !number
                }
                egui::Event::Key { key, pressed: true, modifiers, .. } if modifiers.is_none() => {
                    match key {
                        egui::Key::Tab => tab = true,
                        egui::Key::Enter if begun => enter = true,
                        egui::Key::Backspace if begun => back = true,
                        egui::Key::Escape if begun => escape = true,
                        _ => return true,
                    }
                    false
                }
                _ => true,
            });
        });
        if escape {
            self.typing.texts = Default::default();
            return None;
        }
        let room = 32usize.saturating_sub(self.typing.texts[field].len());
        self.typing.texts[field].extend(text.chars().take(room));
        if back {
            self.typing.texts[field].pop();
        }
        self.typing.field = if tab { (field + 1) % names.len() } else { field };
        if !enter {
            return None;
        }
        for (i, name) in names.iter().enumerate() {
            let typed = self.typing.texts[i].trim();
            if !typed.is_empty() && self.number(i, units).is_none_or(|v| v <= 0.0 && *name != "Angle") {
                return Some(match *name {
                    "Angle" => tf("`{}` is not an angle", &[typed]),
                    _ => tf("`{}` is not a length", &[typed]),
                });
            }
        }
        let aim = self.typing.aim.or(self.points.last().copied())?;
        let p = self.point_at(aim, units);
        let said = self.click(p, 0.0, false, &|| Err(String::new()));
        self.typing.texts = Default::default();
        self.typing.field = 0;
        said
    }

    /// Whether digits, Tab and Enter are the numbers' now.
    pub(super) fn types_numbers(&self) -> bool {
        !self.numbers().is_empty()
    }

    /// The point clicked spends what was typed for it.
    pub(super) fn numbers_spent(&mut self) {
        self.typing.texts = Default::default();
        self.typing.field = 0;
    }

    /// The numbers as they read with the next point at `next`, the one the digits go to in brackets once one is typed.
    pub(crate) fn reading(&self, next: P2, units: Units) -> Option<String> {
        let names = self.numbers();
        let &from = self.points.last()?;
        let now = match names {
            [] => return None,
            n if *n == LINE => vec![from.dist(next), snap::ruler(from, next).angle],
            _ => shapes::reading(self.tool?, &self.points, next),
        };
        let begun = self.typing.texts.iter().any(|t| !t.is_empty());
        let said = names.iter().zip(now).enumerate().map(|(i, (name, v))| {
            let text = self.typing.texts[i].trim();
            let shown = match *name {
                _ if !text.is_empty() => text.to_string(),
                "Angle" => format!("{}°", (v * 100.0).round() / 100.0 + 0.0),
                "Radius" => format!("R {}", units.with_unit(v)),
                _ => units.with_unit(v),
            };
            if begun && i == self.typing.field { format!("[{shown}]") } else { shown }
        });
        let said: Vec<String> = said.collect();
        Some(said.join(if names == ["Width", "Height"] { " × " } else { "  " }))
    }

    /// The one straight line picked with Modify, and its length.
    pub(crate) fn picked_length(&self) -> Option<(usize, f64)> {
        let mut picked = self.sketch.picked.iter();
        let (Some(&i), None) = (picked.next(), picked.next()) else { return None };
        if self.tool.is_some() || self.edit.is_some() {
            return None;
        }
        let c = &self.sketch.lines.get(i)?.curve;
        (c.kind() == "line").then(|| (i, c.start().dist(c.end())))
    }

    /// Line `i` made `length` long: its end farther from the family's origin moves, and what joins it there goes along whole,
    /// so a rectangle stays one and the shape stays on its origin.
    pub(crate) fn set_length(&mut self, i: usize, length: f64) -> Result<(), String> {
        if !(length.is_finite() && length > NEAR && length <= bimcraft_core::model::MAX_COORD) {
            return Err(t("A line's length has to be over 0.").to_string());
        }
        let Some((a, b)) = self.sketch.lines.get(i).map(|l| (l.start(), l.end())) else { return Ok(()) };
        let origin = P2(0.0, 0.0);
        let (held, end) = if a.dist(origin) <= b.dist(origin) + NEAR { (a, b) } else { (b, a) };
        let by = (end - held).unit() * (length - a.dist(b));
        let mut going = vec![end];
        for (_, l) in self.sketch.lines.iter().enumerate().filter(|(j, _)| *j != i) {
            let ends = [l.start(), l.end()];
            for (at, other) in [(ends[0], ends[1]), (ends[1], ends[0])] {
                if at.dist(end) <= NEAR && other.dist(held) > NEAR {
                    going.push(other);
                }
            }
        }
        let goes = |p: P2| going.iter().any(|q| q.dist(p) <= NEAR);
        for l in &mut self.sketch.lines {
            let (a, b) = (l.start(), l.end());
            let mut c: Curve = l.curve.clone();
            for p in [a, b].into_iter().filter(|p| goes(*p)) {
                c = c.moved(p, p + by);
            }
            l.curve = c;
        }
        self.sketch.changed();
        Ok(())
    }
}

/// The Options Bar's Length of the one line picked while sketching: typed, the line takes it on Enter or when it is left.
pub(super) fn length_bar(ui: &mut Ui, s: &mut FormSketch) -> Option<String> {
    let (i, now) = s.picked_length()?;
    ui.separator();
    let l = ui.label(t("Length"));
    let mut length = now;
    let size = [90.0, ui.spacing().interact_size.y];
    ui.add_sized(size, crate::length::model(&mut length, 0.0..=bimcraft_core::model::MAX_COORD)).labelled_by(l.id);
    if (length - now).abs() > 1e-9 { s.set_length(i, length).err() } else { None }
}
