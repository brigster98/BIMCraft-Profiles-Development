//! A drawn tile laid in rings, in the Fill Patterns dialog: how the preview asks for it (the copies in a
//! ring, where the first starts, how many) and what part of the rings a sample or the preview shows.

use bimcraft_core::fills::make::Laid;
use bimcraft_core::fills::rings::{MAX_COPIES, MAX_RINGS, Rings};
use bimcraft_core::geom::P2;
use bimcraft_core::units::Units;
use bimcraft_i18n::msg;
use egui::{ComboBox, DragValue, Grid, Role, TextEdit, Ui, WidgetInfo, vec2};

use crate::lang::{t, tf};

/// The rings of the tile being made, as typed.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct RingForm {
    /// The radius the first ring starts at, a length as typed.
    pub inner: String,
    /// The same copies in every ring, `count` of them, rather than as many as fit.
    pub rays: bool,
    pub count: u32,
    /// How far on each ring starts from the last, percent of a copy, where every ring holds the same.
    pub shift: f64,
    /// What an existing pattern of copies by size has, kept.
    by_size: Option<f64>,
    /// Stop after `rings` of them, rather than fill the area.
    pub stop: bool,
    pub rings: u32,
}

impl RingForm {
    pub(super) fn new(units: Units) -> RingForm {
        RingForm { inner: units.with_unit(0.0), rays: false, count: 12, shift: 0.0, by_size: None, stop: false, rings: 5 }
    }

    /// The form of a pattern that has rings already, its lengths `k` times as long in the view.
    pub(super) fn of(r: &Rings, k: f64, units: Units) -> RingForm {
        let new = RingForm::new(units);
        RingForm {
            inner: units.with_unit(r.inner * k),
            rays: r.count.is_some(),
            count: r.count.unwrap_or(new.count),
            shift: r.shift.filter(|_| r.count.is_some()).unwrap_or(0.0) * 100.0,
            by_size: r.shift.filter(|_| r.count.is_none()),
            stop: r.rings.is_some(),
            rings: r.rings.unwrap_or(new.rings),
        }
    }

    pub(super) fn laid(&self, units: Units) -> Result<Laid, String> {
        let inner = units.parse(self.inner.trim()).ok_or_else(|| tf("`{}` is not a length", &[self.inner.trim()]))?;
        let shift = if self.rays { Some(self.shift / 100.0).filter(|x| *x != 0.0) } else { self.by_size };
        Ok(Laid { inner, count: self.rays.then_some(self.count), shift, rings: self.stop.then_some(self.rings) })
    }
}

/// Asks how the rings are laid.
pub(super) fn ask(f: &mut RingForm, ui: &mut Ui) {
    let named = |r: egui::Response, kind: Role, name: &'static str| r.widget_info(|| WidgetInfo::labeled(kind, true, t(name)));
    Grid::new("pattern-rings").num_columns(4).spacing(vec2(12.0, 6.0)).show(ui, |ui| {
        ui.label(t("Copies:"));
        let (paving, rays) = (t("By size (paving)"), t("Same in every ring (rays)"));
        let c = ComboBox::from_id_salt("ring-copies").selected_text(if f.rays { rays } else { paving }).width(190.0).show_ui(ui, |ui| {
            ui.selectable_value(&mut f.rays, false, paving);
            ui.selectable_value(&mut f.rays, true, rays);
        });
        named(c.response, Role::ComboBox, msg!("Copies"));
        if f.rays {
            ui.label(t("In each ring:"));
            let r = ui.add(DragValue::new(&mut f.count).range(1..=MAX_COPIES).speed(0.2));
            named(r, Role::SpinButton, msg!("Copies in each ring"));
        }
        ui.end_row();
        ui.label(t("First ring at:"));
        let r = ui.add_sized(vec2(100.0, 20.0), TextEdit::singleline(&mut f.inner));
        named(
            r.on_hover_text(t("How far from the center the first ring starts: 0 fills to the center")),
            Role::TextInput,
            msg!("First ring at"),
        );
        if f.rays {
            ui.label(t("Each ring shifts by:"));
            let r = ui.add(DragValue::new(&mut f.shift).range(0.0..=99.0).speed(0.5).max_decimals(0).suffix("%"));
            named(
                r.on_hover_text(t("How far on from the ring inside it each ring starts, as part of a copy: 50% is like brickwork")),
                Role::SpinButton,
                msg!("Each ring shifts by"),
            );
        }
        ui.end_row();
        ui.checkbox(&mut f.stop, t("Stop after:")).on_hover_text(t("How many rings; unchecked, as many as fill the area"));
        if f.stop {
            let r = ui.add(DragValue::new(&mut f.rings).range(1..=MAX_RINGS).speed(0.1));
            named(r, Role::SpinButton, msg!("Number of rings"));
        }
        ui.end_row();
    });
}

/// What to show of `r` in a sample that shows `shown` rings: where its middle is from the centre, and half its height. Rings
/// that start near their centre are shown whole; those far out, the top of them.
pub(super) fn view(r: &Rings, shown: u32) -> (P2, f64) {
    let deep = f64::from(r.rings.unwrap_or(shown).min(shown)) * r.depth;
    if r.inner <= 2.0 * deep { (P2(0.0, 0.0), r.inner + deep) } else { (P2(0.0, r.inner + deep / 2.0), deep * 0.6) }
}
