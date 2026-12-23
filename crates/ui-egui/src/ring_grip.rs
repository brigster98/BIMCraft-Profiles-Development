//! The grip at the centre of a selected region's, floor's or toposolid's rings, where a fill pattern of it goes round in rings:
//! a small target, hollow while the centre is worked out from the outline, solid once someone set it. Dragged, the centre goes
//! where the point snaps (`modify {pattern_center}`); the right-click menu's Reset Pattern Center has it worked out again.

use bimcraft_core::fills::rings::{Center, center_set, center_shown};
use bimcraft_core::geom::P2;
use bimcraft_core::model::{Id, Model};
use bimcraft_core::render::View;
use egui::{Painter, PointerButton, Pos2, Rect, Response, Stroke, Ui, vec2};
use serde_json::json;

use crate::style::{canvas_pal, pal};
use crate::{BimApp, Tool};

/// How near, in pixels, a press must be to the grip to take it.
const REACH: f32 = 9.0;

/// How big the target is, and how far its cross reaches, in pixels from its middle.
const SIZE: f32 = 5.5;
const CROSS: f32 = 11.0;

impl BimApp {
    /// The element selected alone, with Modify, on which the plan's drawing shows rings, and their centre: what has the grip.
    fn ring_gripped(&self) -> Option<(Id, Center)> {
        let (&[id], Tool::Modify, false) = (self.selection.as_slice(), &self.tool, self.sketch.is_some()) else { return None };
        let drawing = self.canvas.drawing.shown_drawing()?;
        Some((id, center_shown(&self.session.model, &drawing, id)?))
    }

    #[cfg(test)]
    pub(crate) fn has_ring_grip(&self) -> bool {
        self.ring_gripped().is_some()
    }

    /// Where the centre dragged to the pointer lands: snapped as a drawn point is, to the element's own outline too.
    fn ring_target(&self, m: &Model, level: Id, view: &View, rect: Rect, q: Pos2) -> P2 {
        self.snap_point(m, level, view, (q.x - rect.min.x, q.y - rect.min.y), &[], false)
    }

    /// A drag from the centre of the selected element's rings: held while it goes, set on release.
    pub(crate) fn ring_grip_drag(&mut self, ui: &Ui, response: &Response, rect: Rect, view: &View, level: Id) {
        let started = response.drag_started_by(PointerButton::Primary);
        if !started && self.ring_grip.is_none() {
            return;
        }
        let Some((id, center)) = self.ring_gripped() else {
            self.ring_grip = None;
            return;
        };
        let (x, y) = view.px(center.at);
        let at = rect.min + vec2(x, y);
        if started && ui.input(|i| i.pointer.press_origin()).is_some_and(|o| at.distance(o) <= REACH) {
            self.ring_grip = Some(id);
        }
        if self.ring_grip != Some(id) {
            self.ring_grip = None;
            return;
        }
        if response.drag_stopped() {
            self.ring_grip = None;
            let Some(q) = ui.input(|i| i.pointer.latest_pos()) else { return };
            let model = std::sync::Arc::clone(&self.session.model);
            let to = self.ring_target(&model, level, view, rect, q);
            self.run("modify", json!({"id": id, "pattern_center": [to.0, to.1]}));
        }
    }

    /// The centre of the selected element's rings, and while it is dragged, where it would go.
    pub(crate) fn ring_grip_overlay(&self, ui: &Ui, p: &Painter, rect: Rect, view: &View, level: Id) {
        let Some((id, center)) = self.ring_gripped() else { return };
        let at = |q: P2| {
            let (x, y) = view.px(q);
            rect.min + vec2(x, y)
        };
        let held = self.ring_grip == Some(id);
        let to = held.then(|| ui.input(|i| i.pointer.latest_pos())).flatten();
        let c = at(to.map_or(center.at, |q| self.ring_target(&self.session.model, level, view, rect, q)));
        let stroke = Stroke::new(1.5, pal().accent);
        if held {
            p.line_segment([at(center.at), c], Stroke::new(1.0, pal().accent));
        }
        // Apart from the rings' own lines, which meet there.
        p.circle_filled(c, CROSS + 3.0, canvas_pal().surface.gamma_multiply(0.8));
        for way in [vec2(1.0, 0.0), vec2(0.0, 1.0), vec2(-1.0, 0.0), vec2(0.0, -1.0)] {
            p.line_segment([c + way * SIZE, c + way * CROSS], stroke);
        }
        p.circle(c, SIZE, if held || center.set { pal().accent } else { canvas_pal().surface }, stroke);
    }

    /// The elements selected whose rings' centre someone set.
    pub(crate) fn ring_centers_set(&self) -> Vec<Id> {
        let m = &self.session.model;
        self.selection.iter().copied().filter(|id| center_set(m, *id).is_some()).collect()
    }

    /// Reset Pattern Center: the centres someone set worked out from the outlines again.
    pub(crate) fn reset_ring_centers(&mut self) {
        let ids = self.ring_centers_set();
        if !ids.is_empty() {
            self.run("modify", json!({"ids": ids, "pattern_center": null}));
        }
    }

    /// The walls selected whose surface patterns start where Align set them to.
    pub(crate) fn pattern_starts_set(&self) -> Vec<Id> {
        let m = &self.session.model;
        self.selection.iter().copied().filter(|id| m.wall(*id).is_some_and(|w| !w.surface_patterns.is_none())).collect()
    }

    /// Reset Pattern Start: those walls' patterns from the project's zero again.
    pub(crate) fn reset_pattern_starts(&mut self) {
        let ids = self.pattern_starts_set();
        if !ids.is_empty() {
            self.run("modify", json!({"ids": ids, "surface_patterns": null}));
        }
    }
}
