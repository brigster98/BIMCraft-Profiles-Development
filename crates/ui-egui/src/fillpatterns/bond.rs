//! New Pattern > Bond and Edit Bond, a page of the Fill Patterns dialog: how the units are laid, their size and joint, what
//! those come to, and a preview with one unit measured. The core makes the pattern (`fills::bond`).

use bimcraft_core::fills::bond::{self, Bond, EDGES, Joints, Kind, MAX_COURSES, Round};
use bimcraft_core::fills::rings::MAX_RINGS;
use bimcraft_core::fills::{FillPattern, Placed, Ready, Tile};
use bimcraft_core::geom::P2;
use bimcraft_core::render::{PAPER, Rgb};
use bimcraft_core::units::Units;
use bimcraft_i18n::msg;
use egui::{
    Align2, ComboBox, DragValue, FontId, Grid, RichText, Role, Sense, Shape, Stroke, TextEdit, TextStyle, Ui, WidgetInfo, pos2, vec2,
};

use super::rings;
use serde_json::{Value, json};

use crate::lang::{t, tf};
use crate::style::pal;

/// A unit's length as shown: under a foot, inches alone, as brick is told (7 5/8", not 0'-7 5/8"); in mm, a tenth where it has one.
fn size(units: Units, x: f64) -> String {
    if units == Units::Millimetres && (x - x.round()).abs() >= 0.05 {
        return format!("{x:.1}");
    }
    let shown = units.length(x);
    let Some(inches) = shown.strip_prefix("0'-") else { return shown };
    inches.strip_prefix("0 ").unwrap_or(inches).to_string()
}

/// [`size`] with its unit, for a sentence.
fn told_size(units: Units, x: f64) -> String {
    let shown = size(units, x);
    if units.imperial() { shown } else { format!("{shown} {}", units.name()) }
}

/// The page: the bond as typed, and the pattern's name.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct BondForm {
    /// The row whose bond is edited; none, a new pattern.
    pub row: Option<usize>,
    pub name: String,
    /// The name offered last: while it is what `name` says, the numbers name it again.
    offered: String,
    /// The last pattern the numbers made.
    good: Option<FillPattern>,
    kind: Kind,
    length: String,
    height: String,
    joint: String,
    shift: f64,
    /// Whether the shift is typed, not picked.
    other: bool,
    every: u32,
    turned: f64,
    round: bool,
    inner: String,
    stop: bool,
    rings: u32,
    /// The rest of what an edited one has, kept, and how its joints are drawn.
    rest: Bond,
    /// The lengths as they stood, shown and in mm: a length nobody typed over isn't rounded to what shows.
    exact: Vec<(String, f64)>,
}

/// How the dialog names a kind.
fn called(k: Kind) -> &'static str {
    t(match k {
        Kind::Stack => msg!("Stack"),
        Kind::Running => msg!("Running"),
        Kind::Common => msg!("Common"),
        Kind::English => msg!("English"),
        Kind::Flemish => msg!("Flemish"),
        Kind::Herringbone => msg!("Herringbone"),
        Kind::Basketweave => msg!("Basketweave"),
        Kind::Courses => msg!("Courses"),
    })
}

fn said(k: Kind) -> &'static str {
    t(match k {
        Kind::Stack => msg!("Each unit straight over the one under it"),
        Kind::Running => msg!("Each course starts part of a unit on from the last"),
        Kind::Common => msg!("Running, with a course of headers every few"),
        Kind::English => msg!("A course of stretchers, then a course of headers"),
        Kind::Flemish => msg!("Stretchers and headers in turn along every course"),
        Kind::Herringbone => msg!("One unit flat, the next upright, in steps"),
        Kind::Basketweave => msg!("Squares of units, flat and upright in turn"),
        Kind::Courses => msg!("Level lines alone: siding, shingles, and boards turned upright"),
    })
}

/// The names of the core's common sizes (`bond::sizes`), here to be translated.
pub(crate) const NAMES: [&str; 8] = [
    msg!("Modular brick"),
    msg!("Queen size brick"),
    msg!("Utility brick"),
    msg!("Concrete block, 8 x 16"),
    msg!("Metric brick"),
    msg!("Metric block"),
    msg!("Paver, 4 x 8"),
    msg!("Metric paver"),
];

const THIRD: f64 = 1.0 / 3.0;

impl BondForm {
    pub(super) fn new(units: Units, taken: &[&str]) -> BondForm {
        let first = if units.imperial() { NAMES[0] } else { NAMES[4] };
        let of = bond::sizes().iter().find(|s| s.name == first).map_or([200.0, 65.0, 10.0], |s| [s.length, s.height, s.joint]);
        let mut f = BondForm::of(&Bond::new(Kind::Running, of[0], of[1], of[2]), units);
        f.offer(units, taken);
        f
    }

    /// The form of a bond there is already, `row`'s, called `name`.
    pub(super) fn edit(row: usize, name: &str, b: &Bond, units: Units) -> BondForm {
        BondForm { row: Some(row), name: name.to_string(), ..BondForm::of(b, units) }
    }

    fn of(b: &Bond, units: Units) -> BondForm {
        let round = b.round.unwrap_or_default();
        let shift = b.shift.unwrap_or(0.5);
        // Courses have no length: one of another kind made of them starts from a length that lies.
        let length = if b.length > 0.0 { b.length } else { b.height * 3.0 };
        // Rings start clear of the centre, where whole units would be wedges.
        let inner = if b.round.is_some() { round.inner } else { length };
        let exact: Vec<(String, f64)> = [length, b.height, b.joint, inner].map(|x| (size(units, x), x)).into();
        BondForm {
            row: None,
            name: String::new(),
            offered: String::new(),
            good: None,
            kind: b.kind,
            length: exact[0].0.clone(),
            height: exact[1].0.clone(),
            joint: exact[2].0.clone(),
            shift: shift * 100.0,
            other: ![0.5, THIRD, 0.25].iter().any(|x| (x - shift).abs() < 1e-9),
            every: b.every.unwrap_or(6),
            turned: b.turned,
            round: b.round.is_some(),
            inner: exact[3].0.clone(),
            stop: round.rings.is_some(),
            rings: round.rings.unwrap_or(5),
            rest: *b,
            exact,
        }
    }

    /// The bond asked for, sound or not, or what isn't a length.
    fn asked(&self, units: Units) -> Result<Bond, String> {
        let length = |typed: &str| {
            let typed = typed.trim();
            let kept = self.exact.iter().find(|(shown, _)| shown == typed).map(|(_, x)| *x);
            kept.or_else(|| units.parse(typed)).ok_or_else(|| tf("`{}` is not a length", &[typed]))
        };
        let round = if self.round && self.kind.coursed() {
            Some(Round { inner: length(&self.inner)?, rings: self.stop.then_some(self.rings) })
        } else {
            None
        };
        Ok(Bond {
            kind: self.kind,
            length: if self.kind == Kind::Courses { 0.0 } else { length(&self.length)? },
            height: length(&self.height)?,
            joint: length(&self.joint)?,
            shift: (self.kind == Kind::Running && (self.shift - 50.0).abs() > 1e-9).then_some(self.shift / 100.0),
            every: (self.kind == Kind::Common && self.every != 6).then_some(self.every),
            turned: if round.is_some() { 0.0 } else { self.turned },
            round,
            ..self.rest
        })
    }

    /// The pattern asked for, or what is wrong with it.
    pub(super) fn made(&self, units: Units) -> Result<FillPattern, String> {
        let p = FillPattern::of_bond(self.asked(units)?);
        p.check(self.name.trim())?;
        Ok(p)
    }

    /// Names a new pattern after its numbers, unless another name was typed.
    fn offer(&mut self, units: Units, taken: &[&str]) {
        if self.row.is_some() || self.name != self.offered {
            return;
        }
        let Ok(b) = self.asked(units) else { return };
        let (l, h) = (size(units, b.length), size(units, b.height));
        let base = if b.kind == Kind::Courses { format!("{} {h}", called(b.kind)) } else { format!("{} {l} x {h}", called(b.kind)) };
        let name = if taken.contains(&base.as_str()) { super::fresh(&base, taken) } else { base };
        (self.offered, self.name) = (name.clone(), name);
    }

    /// The page. Whether what it asks for can be kept.
    pub(super) fn ask(&mut self, ui: &mut Ui, units: Units, taken: &[&str]) -> bool {
        ui.add_space(6.0);
        ui.label(RichText::new(t(if self.row.is_some() { msg!("Edit Bond") } else { msg!("New Bond") })).strong());
        ui.add_space(4.0);
        self.fields(ui, units);
        self.offer(units, taken);
        ui.add_space(4.0);
        let (asked, made) = (self.asked(units), self.made(units));
        // Units that nearly make a square: the height that does.
        let fix = (asked.as_ref().ok())
            .filter(|b| b.kind == Kind::Basketweave && made.is_err())
            .map(|b| Bond { height: b.square_height(), ..*b })
            .filter(|b| b.check("").is_ok());
        let top = ui.cursor().top();
        match (&asked, &made) {
            (Ok(b), Ok(_)) => {
                ui.label(coursing(b, units));
            }
            (_, Err(e)) | (Err(e), _) => {
                let e = if fix.is_some() { squares(asked.as_ref().ok()) } else { super::reason(self.name.trim(), e).to_string() };
                ui.add(egui::Label::new(RichText::new(e).color(pal().error)).wrap());
            }
        }
        if let Some(b) = fix {
            let shown = size(units, b.height);
            if ui.button(tf("Make the height {}", &[&shown])).clicked() {
                self.exact.insert(0, (shown.clone(), b.height));
                self.height = shown;
            }
        }
        // The room a refusal and its button take, kept always, so that nothing moves under the pointer as numbers are typed.
        let room = 2.0 * ui.text_style_height(&TextStyle::Body) + ui.spacing().interact_size.y + 2.0 * ui.spacing().item_spacing.y;
        ui.add_space((top + room - ui.cursor().top()).max(0.0) + 4.0);
        if let Ok(p) = &made {
            self.good = Some(p.clone());
        }
        // While what is typed makes no bond, the last that was one, faint, rather than an empty window.
        preview(ui, self.good.as_ref(), made.is_err(), units);
        ui.label(
            RichText::new(t(if self.round && self.kind.coursed() {
                msg!("The rings go round the center of what is filled, or one set on it.")
            } else {
                msg!("The pattern starts at the bottom left corner of a unit, on top of the joint under it.")
            }))
            .small()
            .weak(),
        );
        made.is_ok()
    }

    fn fields(&mut self, ui: &mut Ui, units: Units) {
        let named = |r: egui::Response, kind: Role, name: &'static str| r.widget_info(|| WidgetInfo::labeled(kind, true, t(name)));
        let text = |ui: &mut Ui, s: &mut String, name: &'static str, tip: &str| {
            let r = ui.add_sized(vec2(100.0, 20.0), TextEdit::singleline(s));
            named(r.on_hover_text(tip), Role::TextInput, name);
        };
        Grid::new("pattern-bond").num_columns(4).spacing(vec2(12.0, 6.0)).show(ui, |ui| {
            ui.label(t("Name:"));
            let r = ui.add_sized(vec2(190.0, 20.0), TextEdit::singleline(&mut self.name));
            named(r, Role::TextInput, msg!("Bond name"));
            ui.label("");
            ui.menu_button(t("Common Sizes"), |ui| {
                for s in bond::sizes() {
                    let mm = [s.length, s.height, s.joint];
                    let [l, h, j] = mm.map(|x| size(units, x));
                    let button = ui.button(tf("{}: {} x {}, joint {}", &[t(&s.name), &l, &h, &j]));
                    if button.on_hover_text(&s.source).clicked() {
                        self.exact.splice(0..0, [(l.clone(), mm[0]), (h.clone(), mm[1]), (j.clone(), mm[2])]);
                        self.exact.truncate(16);
                        (self.length, self.height, self.joint) = (l, h, j);
                        ui.close();
                    }
                }
            });
            ui.end_row();

            ui.label(t("Bond:"));
            let was = self.kind;
            let c = ComboBox::from_id_salt("bond-kind").selected_text(called(self.kind)).width(190.0).height(260.0).show_ui(ui, |ui| {
                for k in Kind::ALL {
                    ui.selectable_value(&mut self.kind, k, called(k)).on_hover_text(said(k));
                }
            });
            named(c.response.on_hover_text(said(self.kind)), Role::ComboBox, msg!("Bond"));
            if self.kind != was {
                // A herringbone's 45 and boards' 90 are each their own.
                self.turned = 0.0;
            }
            match self.kind {
                Kind::Running => {
                    ui.label(t("Each course shifts by:"));
                    self.shifts(ui);
                }
                Kind::Common => {
                    ui.label(t("Headers every:"));
                    let r = ui.add(DragValue::new(&mut self.every).range(2..=MAX_COURSES).speed(0.1));
                    named(
                        r.on_hover_text(t("How many courses from one course of headers to the next")),
                        Role::SpinButton,
                        msg!("Headers every"),
                    );
                }
                Kind::Herringbone => self.turn(ui, 45.0, msg!("Turned 45°"), t("Its zigzags run straight up, rather than at 45°")),
                Kind::Courses => {
                    self.turn(ui, 90.0, msg!("Upright"), t("Boards or seams on end: for board and batten, the joint is the batten"))
                }
                _ => {}
            }
            ui.end_row();

            if self.kind == Kind::Courses {
                ui.label(t("Exposure:"));
                text(ui, &mut self.height, msg!("Exposure"), t("How much of each course shows, without the joint"));
            } else {
                ui.label(t("Length:"));
                let headers = matches!(self.kind, Kind::Common | Kind::English | Kind::Flemish);
                let tip = match self.asked(units) {
                    Ok(b) if headers => tf(
                        "A unit's own length, without the joint. A header is half of it less half a joint: {}",
                        &[&size(units, b.header().max(0.0))],
                    ),
                    _ => t("A unit's own length, without the joint").to_string(),
                };
                text(ui, &mut self.length, msg!("Length"), &tip);
                ui.label(t("Height:"));
                text(ui, &mut self.height, msg!("Height"), t("A unit's own height, without the joint"));
            }
            ui.end_row();

            ui.label(t("Joint:"));
            text(ui, &mut self.joint, msg!("Joint"), t("How wide the joints are; 0, units that touch"));
            ui.label(t("Joints drawn as:"));
            let shown = |j: Joints| {
                t(match j {
                    Joints::Scale => msg!("By scale"),
                    Joints::Line => msg!("One line"),
                    Joints::Edges => msg!("Both edges"),
                })
            };
            let c = ComboBox::from_id_salt("bond-joints").selected_text(shown(self.rest.joints)).width(110.0).show_ui(ui, |ui| {
                for j in [Joints::Scale, Joints::Line, Joints::Edges] {
                    ui.selectable_value(&mut self.rest.joints, j, shown(j));
                }
            });
            let tip = tf("By scale: both edges where the joint is {} mm or more on paper, else one line", &[&EDGES.to_string()]);
            named(c.response.on_hover_text(tip), Role::ComboBox, msg!("Joints drawn as"));
            ui.end_row();

            if self.kind.coursed() {
                ui.checkbox(&mut self.round, t("In rings"))
                    .on_hover_text(t("Round a center, a course to each ring: a round patio, a well"));
                ui.end_row();
                if self.round {
                    ui.label(t("First ring at:"));
                    text(
                        ui,
                        &mut self.inner,
                        msg!("First ring at"),
                        t("How far from the center the first ring starts: 0, as near it as three units go round"),
                    );
                    ui.checkbox(&mut self.stop, t("Stop after:")).on_hover_text(t("How many rings; unchecked, as many as fill the area"));
                    if self.stop {
                        let r = ui.add(DragValue::new(&mut self.rings).range(1..=MAX_RINGS).speed(0.1));
                        named(r, Role::SpinButton, msg!("Number of rings"));
                    }
                    ui.end_row();
                }
            }
        });
    }

    /// A tick that turns the whole by `by` degrees.
    fn turn(&mut self, ui: &mut Ui, by: f64, name: &'static str, tip: &str) {
        let mut on = (self.turned - by).abs() < 1e-9;
        if ui.checkbox(&mut on, t(name)).on_hover_text(tip).changed() {
            self.turned = if on { by } else { 0.0 };
        }
    }

    /// How far on each course starts: the usual parts of a unit, or any.
    fn shifts(&mut self, ui: &mut Ui) {
        let parts = [(50.0, t("Half a unit")), (100.0 * THIRD, t("A third")), (25.0, t("A quarter"))];
        ui.horizontal(|ui| {
            let of = parts.iter().find(|(x, _)| !self.other && (x - self.shift).abs() < 1e-6);
            let c = ComboBox::from_id_salt("bond-shift").selected_text(of.map_or(t("Other"), |(_, n)| *n)).width(90.0).show_ui(ui, |ui| {
                for (x, name) in parts {
                    if ui.selectable_label(of.is_some_and(|(y, _)| *y == x), name).clicked() {
                        (self.shift, self.other) = (x, false);
                    }
                }
                if ui.selectable_label(of.is_none(), t("Other")).clicked() {
                    self.other = true;
                }
            });
            c.response.widget_info(|| WidgetInfo::labeled(Role::ComboBox, true, t("Each course shifts by")));
            if self.other {
                let r = ui.add(DragValue::new(&mut self.shift).range(0.0..=99.0).speed(0.5).max_decimals(1).suffix("%"));
                r.widget_info(|| WidgetInfo::labeled(Role::SpinButton, true, t("Percent of a unit")));
            }
        });
    }
}

/// `b` as the `fill_pattern` command takes it, what it hasn't as null, so that what the project's has goes.
pub(super) fn told(b: &Bond) -> Value {
    let mut all = json!({"length": null, "joint": null, "shift": null, "every": null, "turned": null, "joints": null, "bed_pen": null,
        "head_pen": null, "round": null});
    if let (Some(all), Value::Object(b)) = (all.as_object_mut(), json!(b)) {
        all.extend(b);
    }
    all
}

/// Why a basketweave of `b`'s units isn't one.
fn squares(b: Option<&Bond>) -> String {
    let n = b.map_or(1.0, |b| ((b.length + b.joint) / (b.height + b.joint)).round().max(1.0));
    tf("A basketweave's units make squares: {} of them and their joints must be as high as one is long.", &[&n.to_string()])
}

/// What the numbers make: a unit with its joint, and three courses, which brick is checked by.
pub(super) fn coursing(b: &Bond, units: Units) -> String {
    let (long, high) = (told_size(units, b.length + b.joint), told_size(units, b.height + b.joint));
    let three = told_size(units, 3.0 * (b.height + b.joint));
    match b.kind {
        Kind::Courses => tf("Repeats every {}; 3 courses = {}.", &[&high, &three]),
        Kind::Herringbone | Kind::Basketweave => tf("A unit and its joint are {} x {}.", &[&long, &high]),
        _ => tf("A unit and its joint are {} x {}; 3 courses = {}.", &[&long, &high, &three]),
    }
}

/// How tall the preview is.
const HEIGHT: f32 = 230.0;

/// The pattern on the canvas's paper (`faint`, washed out: no longer what is asked), one unit outlined and measured; in rings, their first few.
fn preview(ui: &mut Ui, p: Option<&FillPattern>, faint: bool, units: Units) {
    let (rect, r) = ui.allocate_exact_size(vec2(ui.available_width(), HEIGHT), Sense::hover());
    r.widget_info(|| WidgetInfo::labeled(Role::Image, true, t("Pattern preview")));
    let (paper, ink) = (crate::canvas::color(PAPER), crate::canvas::color(Rgb(0, 0, 0)));
    let painter = ui.painter_at(rect);
    painter.rect_filled(rect, 0.0, paper);
    let Some((p, b)) = p.and_then(|p| Some((p, p.bond?))) else { return };
    let laid = p.tile.as_ref().and_then(Tile::rings).map(|r| rings::view(r, super::PREVIEW_RINGS));
    let (w, h) = (f64::from(rect.width()), f64::from(rect.height()));
    let (long, high) = (b.length + b.joint, b.height + b.joint);
    let px = match laid {
        Some((_, half)) => h / (2.1 * half),
        None if b.kind == Kind::Courses => h / (5.0 * high),
        None => (w / (4.0 * long)).min(h / (4.5 * high)),
    };
    if !(px.is_finite() && px > 0.0) {
        return;
    }
    let turn = |q: P2| {
        let (sin, cos) = b.turned.to_radians().sin_cos();
        P2(q.0 * cos - q.1 * sin, q.0 * sin + q.1 * cos)
    };
    let centre = laid.map_or_else(|| turn(P2(b.length, b.height) * 0.5), |(middle, _)| middle);
    let half = P2(w, h) * (0.5 / px);
    let (lo, hi) = (centre - half, centre + half);
    let at = |q: P2| pos2(rect.center().x + ((q.0 - centre.0) * px) as f32, rect.center().y - ((q.1 - centre.1) * px) as f32);
    let ring = vec![lo, P2(hi.0, lo.1), hi, P2(lo.0, hi.1)];
    let shown = p.at_scale(super::PAPER_PX / px);
    let placed = Placed { center: Some(P2(0.0, 0.0)), ..Placed::default() };
    let drawn = Ready::new(&shown, 1.0, 0.1 / px, false).drawn(std::slice::from_ref(&ring), (lo, hi), 40_000, placed);
    super::paint_drawn(&painter, &drawn.unwrap_or_default(), at, ink);
    if faint {
        painter.rect_filled(rect, 0.0, paper.gamma_multiply(0.75));
    }
    if laid.is_some() || faint {
        return;
    }
    let accent = pal().accent;
    let wide = if b.kind == Kind::Courses { 0.0 } else { b.length };
    let corners = [P2(0.0, 0.0), P2(wide, 0.0), P2(wide, b.height), P2(0.0, b.height), P2(0.0, 0.0)].map(|q| at(turn(q)));
    painter.add(Shape::line(corners.to_vec(), Stroke::new(2.0, accent)));
    // Each length beside its side of the unit, on a ground of the paper so that no joint runs through it.
    let label = |q: P2, out: P2, x: f64| {
        let (q, out) = (at(turn(q)), turn(out));
        let galley = painter.layout_no_wrap(size(units, x), FontId::proportional(12.0), accent);
        let size = galley.size() + vec2(6.0, 2.0);
        let clear = 4.0 + 0.5 * (size.x * (out.0 as f32).abs() + size.y * (out.1 as f32).abs());
        let mid = q + vec2(out.0 as f32, -out.1 as f32) * clear;
        let ground = Align2::CENTER_CENTER.anchor_size(mid, size);
        painter.rect_filled(ground, 2.0, paper);
        painter.galley(ground.min + vec2(3.0, 1.0), galley, accent);
    };
    if wide > 0.0 {
        label(P2(wide * 0.5, 0.0), P2(0.0, -1.0), wide);
    }
    label(P2(0.0, b.height * 0.5), P2(-1.0, 0.0), b.height);
}
