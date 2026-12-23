//! A drawn tile scattered, in the Fill Patterns dialog: how the preview asks for it (how far apart, how loosely, turned and sized
//! by how much), and the drawings it was made of, each ringed, beside what they come to.

use bimcraft_core::fills::make::{Made, Strewn};
use bimcraft_core::fills::scatter::{Edge, MAX_SIZE, Scatter};
use bimcraft_core::fills::{FillPattern, Ready, Repeat, Tile};
use bimcraft_core::geom::P2;
use bimcraft_core::units::Units;
use bimcraft_i18n::msg;
use egui::{Color32, DragValue, Grid, Painter, Rect, Role, Shape, Stroke, TextEdit, Ui, WidgetInfo, pos2, vec2};

use crate::lang::{t, tf};
use crate::style::pal;

/// The scatter being made, as typed.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct ScatterForm {
    /// How far apart, a length as typed.
    pub spacing: String,
    /// The spacing worked out from what was drawn, as shown: while it is what `spacing` says, it is worked out again.
    worked: String,
    /// How far a drawing strays in its square, and how much its size varies, percent; how far it is turned, degrees.
    pub loose: f64,
    pub turn: f64,
    pub size: f64,
    pub seed: u32,
    pub whole: bool,
}

impl ScatterForm {
    pub(super) fn new() -> ScatterForm {
        ScatterForm::of(&Scatter::new(0.0, Vec::new()), String::new())
    }

    fn of(s: &Scatter, spacing: String) -> ScatterForm {
        ScatterForm {
            spacing,
            worked: String::new(),
            loose: s.loose * 100.0,
            turn: s.turn,
            size: s.size * 100.0,
            seed: s.seed,
            whole: s.edge == Edge::Whole,
        }
    }

    /// The form of a pattern that is scattered already, its lengths `k` times as long in the view.
    pub(super) fn from(s: &Scatter, k: f64, units: Units) -> ScatterForm {
        ScatterForm::of(s, units.length(s.spacing * k))
    }

    pub(super) fn laid(&self, units: Units) -> Result<Strewn, String> {
        let typed = self.spacing.trim();
        let spacing =
            if typed == self.worked { None } else { Some(units.parse(typed).ok_or_else(|| tf("`{}` is not a length", &[typed]))?) };
        Ok(Strewn {
            spacing,
            loose: Some(self.loose / 100.0),
            turn: Some(self.turn),
            size: Some(self.size / 100.0),
            seed: Some(self.seed),
            edge: Some(if self.whole { Edge::Whole } else { Edge::Cut }),
        })
    }

    /// Shows the spacing worked out for `made`, unless another was typed.
    pub(super) fn told(&mut self, made: &Made, units: Units) {
        if self.spacing.trim() == self.worked
            && let Some(s) = made.pattern.tile.as_ref().and_then(Tile::scatter)
        {
            self.worked = units.with_unit(s.spacing);
            self.spacing.clone_from(&self.worked);
        }
    }

    pub(super) fn ask(&mut self, ui: &mut Ui) {
        let named = |r: egui::Response, kind: Role, name: &'static str| r.widget_info(|| WidgetInfo::labeled(kind, true, t(name)));
        Grid::new("pattern-scatter").num_columns(4).spacing(vec2(12.0, 6.0)).show(ui, |ui| {
            ui.label(t("Average spacing:"));
            let r = ui.add_sized(vec2(100.0, 20.0), TextEdit::singleline(&mut self.spacing));
            let tip = t("How far apart the shapes stand on average. It starts as close as you drew them");
            named(r.on_hover_text(tip), Role::TextInput, msg!("Average spacing"));
            ui.label(t("Looseness:"));
            let r = ui.add(DragValue::new(&mut self.loose).range(0.0..=100.0).speed(0.5).max_decimals(0).suffix("%"));
            named(r.on_hover_text(t("0% stands them in straight rows")), Role::SpinButton, msg!("Looseness"));
            ui.end_row();
            ui.label(t("Turned up to:"));
            let r = ui.add(DragValue::new(&mut self.turn).range(0.0..=180.0).speed(0.5).max_decimals(0).suffix("°"));
            named(
                r.on_hover_text(t("Either way: 0° leaves them upright, 180° turns them any way round")),
                Role::SpinButton,
                msg!("Turned up to"),
            );
            ui.label(t("Size varies by:"));
            let r = ui.add(DragValue::new(&mut self.size).range(0.0..=MAX_SIZE * 100.0).speed(0.5).max_decimals(0).suffix("%"));
            named(r.on_hover_text(t("Bigger or smaller than drawn, up to this much")), Role::SpinButton, msg!("Size varies by"));
            ui.end_row();
            ui.checkbox(&mut self.whole, t("Whole at the edges"))
                .on_hover_text(t("For planting: a shape the edge runs through is drawn whole or left out, not cut"));
            ui.label("");
            if ui.button(t("Another Arrangement")).on_hover_text(t("The same shapes, scattered another way")).clicked() {
                self.seed = self.seed.wrapping_add(1);
            }
            ui.end_row();
        });
    }
}

/// What the preview says of scattered `tile`, `made`.
pub(super) fn said(made: &Made, tile: &Tile) -> String {
    let (found, lines) = (made.drawings.to_string(), tile.marks.len().to_string());
    match (made.drawings, tile.marks.len()) {
        (1, 1) => t("Found 1 shape, circled below, made of 1 line.").to_string(),
        (1, _) => tf("Found 1 shape, circled below, made of {} lines. Lines that touch count as one shape.", &[&lines]),
        _ => tf("Found {} shapes, circled below, made of {} lines. Lines that touch count as one shape.", &[&found, &lines]),
    }
}

/// Paints the drawings `made` was made of in the left of `rect`, as they were drawn, a ring round each; gives back the rest of
/// `rect`, for what they come to, and how many points a mm is.
pub(super) fn drawings(painter: &Painter, rect: Rect, made: &Made, ink: Color32) -> Option<(Rect, f64)> {
    let tile = made.pattern.tile.as_ref()?;
    let found = tile.scatter()?.drawings(&tile.marks);
    let P2(w, h) = made.tile;
    let (left, right) = rect.split_left_right_at_fraction(0.36);
    let px = (f64::from(left.width()) / (1.15 * w)).min(f64::from(left.height()) / (1.15 * h));
    if !(px.is_finite() && px > 0.0) {
        return None;
    }
    let middle = P2(w / 2.0, h / 2.0);
    let half = P2(f64::from(left.width()), f64::from(left.height())) * (0.5 / px);
    let at = |q: P2| pos2(left.center().x + ((q.0 - middle.0) * px) as f32, left.center().y - ((q.1 - middle.1) * px) as f32);
    let (lo, hi) = (middle - half, middle + half);
    // Once: the next copy is far out of sight.
    let far = 4.0 * (half.0 + half.1 + w + h);
    let once = Tile { repeat: Repeat::Grid { across: P2(far, 0.0), up: P2(0.0, far) }, marks: tile.marks.clone() };
    let once = FillPattern { tile: Some(once), ..made.pattern.clone() };
    let ring = vec![lo, P2(hi.0, lo.1), hi, P2(lo.0, hi.1)];
    let drawn = Ready::new(&once, 1.0, 0.1 / px, false).drawn(&[ring], (lo, hi), 40_000, (P2(0.0, 0.0), 0.0)).unwrap_or_default();
    let painter = painter.with_clip_rect(left.intersect(painter.clip_rect()));
    super::paint_drawn(&painter, &drawn, at, ink);
    for d in found {
        let r = d.radius + 4.0 / px;
        let round = (0..=48).map(|k| (f64::from(k) * std::f64::consts::TAU / 48.0).sin_cos()).map(|(y, x)| at(d.middle + P2(x, y) * r));
        painter.extend(Shape::dashed_line(&round.collect::<Vec<_>>(), Stroke::new(1.5, pal().accent), 6.0, 4.0));
    }
    painter.vline(left.right(), left.y_range(), Stroke::new(1.0, pal().accent));
    Some((right, px))
}
