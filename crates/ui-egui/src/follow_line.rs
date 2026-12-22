//! Pattern Follows a Line: the fill patterns of a selected region, or of a selected floor's or toposolid's top, run along a line
//! (`pattern_along`). The tool lights the line under the cursor, an edge of the element's own outline or a detail line of the view,
//! and a click takes it, from the end nearer the click; a click on nothing, or Esc, ends it. While such an element is selected the
//! line it follows is shown dashed, with an arrow at its start. The buttons are on the Modify tab, the right-click menu and the
//! element's Pattern Follows in Properties.

use bimcraft_core::fills::along::{self, Along};
use bimcraft_core::geom::P2;
use bimcraft_core::model::{Id, Model};
use bimcraft_core::render::View;
use bimcraft_i18n::msg;
use egui::{Painter, Pos2, Rect, Shape, Stroke, Ui, vec2};
use serde_json::{Value, json};

use crate::canvas::PICK;
use crate::icons::Icon;
use crate::ribbon::panel;
use crate::style::{canvas_pal, pal};
use crate::{BimApp, Tool, big_button};

impl BimApp {
    /// The one element selected, if it has a pattern that can follow a line, or follows one.
    pub(crate) fn follower(&self) -> Option<Id> {
        let m = &self.session.model;
        let &[id] = self.selection.as_slice() else { return None };
        (along::bends(m, id) || along::of(m, id).is_some()).then_some(id)
    }

    /// The line the pattern of the element selected follows.
    pub(crate) fn followed(&self) -> Option<&Along> {
        along::of(&self.session.model, self.follower()?)
    }

    /// The line a click `at` (the view's mm) would take in `view`, and the detail line it is, if it is one.
    fn line_to_follow(&self, m: &Model, view: Id, scale: f64, at: P2) -> Option<(Along, Option<Id>)> {
        along::pick(m, self.follower()?, Some(view), at, f64::from(PICK) / scale)
    }

    /// The tool's click: the line under it followed, or, on none, the tool left.
    pub(crate) fn follow_click(&mut self, m: &Model, view: Id, scale: f64, at: P2) {
        if let Some((_, line)) = self.line_to_follow(m, view, scale, at) {
            let mut p = json!({"at": [at.0, at.1]});
            if let Some(line) = line {
                p["line"] = json!(line);
            }
            self.follow_with(p);
        }
        self.tool = Tool::Modify;
    }

    /// `pattern_along` on the element selected.
    fn follow_with(&mut self, mut p: Value) {
        if let Some(id) = self.follower() {
            p["id"] = json!(id);
            self.run("pattern_along", p);
        }
    }

    pub(crate) fn reverse_followed(&mut self) {
        self.follow_with(json!({"reverse": true}));
    }

    pub(crate) fn lay_straight(&mut self) {
        self.follow_with(json!({"straight": true}));
    }

    /// The line followed, dashed, an arrow where it starts; with the tool, the line a click at `local` would take.
    pub(crate) fn follow_overlay(&self, p: &Painter, rect: Rect, view: &View, id: Id, local: Option<(f32, f32)>) {
        let picking = self.tool == Tool::FollowLine;
        if !picking && (self.tool != Tool::Modify || self.sketch.is_some()) {
            return;
        }
        let screen = |q: P2| -> Pos2 {
            let (x, y) = view.px(q);
            rect.min + vec2(x, y)
        };
        let arrow = |pts: &[Pos2], ink| {
            let Some(from) = pts.first() else { return };
            // The way it sets off, over the first few pixels.
            let to = pts.iter().find(|q| q.distance(*from) > 12.0).or(pts.last()).unwrap_or(from);
            let u = (*to - *from).normalized();
            let side = vec2(-u.y, u.x) * 5.0;
            p.add(Shape::convex_polygon(vec![*from + u * 13.0, *from + side, *from - side], ink, Stroke::new(1.0, canvas_pal().surface)));
        };
        if let Some(of) = self.followed().filter(|_| self.shown_here(id)) {
            let pts: Vec<Pos2> = of.curve.points().into_iter().map(screen).collect();
            p.add(Shape::line(pts.clone(), Stroke::new(3.0, canvas_pal().surface.gamma_multiply(0.8))));
            p.extend(Shape::dashed_line(&pts, Stroke::new(1.5, pal().accent), 7.0, 4.0));
            arrow(&pts, pal().accent);
        }
        if picking && let Some((of, _)) = local.and_then(|q| self.line_to_follow(&self.session.model, id, view.scale, view.mm(q))) {
            let pts: Vec<Pos2> = of.curve.points().into_iter().map(screen).collect();
            p.add(Shape::line(pts.clone(), Stroke::new(8.0, canvas_pal().hover.gamma_multiply(0.35))));
            p.add(Shape::line(pts.clone(), Stroke::new(4.0, canvas_pal().hover)));
            arrow(&pts, canvas_pal().hover);
        }
    }

    /// Whether the element selected lies in view `id` in the view's own terms: a region in its own, a floor in a plan.
    fn shown_here(&self, id: Id) -> bool {
        use bimcraft_core::model::Element;
        let m = &self.session.model;
        match self.follower().and_then(|f| m.elements.get(f)) {
            Some(Element::FilledRegion(r)) => m.same(r.view, id),
            Some(_) => m.elements.get(id).is_some_and(|e| matches!(e, Element::Level(_) | Element::PlanView(_))),
            None => false,
        }
    }

    /// The Modify tab's Pattern panel.
    pub(crate) fn follow_panel(&mut self, ui: &mut Ui) {
        if self.follower().is_none() || !matches!(self.tool, Tool::Modify | Tool::FollowLine) {
            return;
        }
        panel(ui, msg!("Pattern"), |ui| {
            let tip = msg!(
                "Pattern Follows a Line: pick an edge of the element's outline or a detail line for its fill pattern to run along, as bricks do round an arch or along a curved path"
            );
            if big_button(ui, Icon::PatternAlong, msg!("Follow a Line"), self.tool == Tool::FollowLine, tip).clicked() {
                self.set_tool(Tool::FollowLine);
            }
            if self.followed().is_some() {
                let tip = msg!("Reverse: the pattern runs from the line's other end, on its other side");
                if big_button(ui, Icon::Flip, msg!("Reverse"), false, tip).clicked() {
                    self.reverse_followed();
                }
                let tip = msg!("Straight Again: the pattern no longer follows a line");
                if big_button(ui, Icon::FillPatterns, msg!("Straight Again"), false, tip).clicked() {
                    self.lay_straight();
                }
            }
        });
    }
}
