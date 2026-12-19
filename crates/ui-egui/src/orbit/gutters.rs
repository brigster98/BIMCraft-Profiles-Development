//! Roof: Gutter in the 3D view, as Revit's Place Gutter: the edge under the cursor that a gutter can hang on, a fascia's
//! outer top edge or a roof's level eave, lights as a strip in the pre-selection colour along its whole length (no preview
//! of the gutter itself, as in Revit); a click hangs the gutter there, and a click on an edge that has it already takes it
//! off (Revit's Add/Remove Segments). The edges a click adds join the roof's gutter of the same profile and host, so one
//! gutter runs round a roof; it mitres only with another gutter of the same profile whose origin meets its own (`gutter.rs`,
//! in the core). The Options Bar picks the profile family and type.

use super::*;
use bimcraft_core::gutter::{self, GutterOn};
use bimcraft_core::walls::sweeps;
use egui::ComboBox;
use serde_json::Value;

/// How near the eave's line, in pixels, the cursor must be to pick it.
const REACH: f64 = 10.0;

/// Where a click would give or take a gutter: the line it hangs on and what that is, the command and what it is given.
pub(crate) struct GutterAim {
    pub(crate) line: [P3; 2],
    pub(crate) on: GutterOn,
    pub(crate) command: &'static str,
    pub(crate) params: Value,
    pub(crate) removing: bool,
}

/// How wide the strip that lights the edge to be picked is, in points, and its halo.
const STRIP: f32 = 6.0;
const HALO: f32 = 12.0;

impl BimApp {
    /// The profile family and type Roof: Gutter places: the one picked in the Options Bar while the project still has it,
    /// else its first profile's first type.
    pub(crate) fn gutter_profile(&self) -> Option<(String, String)> {
        let all = sweeps::profiles(&self.session.model);
        let picked = self.gutter_pick.as_ref().filter(|(f, t)| all.iter().any(|(name, types)| name == f && types.contains(t)));
        picked.cloned().or_else(|| all.into_iter().find_map(|(f, types)| types.into_iter().next().map(|t| (f, t))))
    }

    /// Roof: Gutter's aim at pixel `at` of the 3D view showing `base`; none while another tool is on or off every eave.
    pub(super) fn gutter_hover(&mut self, base: &Model, at: Option<(f64, f64)>) {
        if self.tool != Tool::Gutter {
            self.orbit.gutter = None;
            return;
        }
        let cam = self.orbit.camera;
        self.orbit.gutter = at.zip(cam).and_then(|(at, cam)| {
            let (roof, edge, on) = gutter::host_at(base, &cam, at, REACH, &|_| true)?;
            self.gutter_aim(base, roof, edge, on)
        });
    }

    /// What a click on eave `edge` of roof `roof`, on its fascia or its edge (`on`), would run: a gutter of the picked profile
    /// hung there, or the eave added to the roof's gutter of that profile and host, or taken off it where it has the eave.
    fn gutter_aim(&self, base: &Model, roof: Id, edge: usize, on: GutterOn) -> Option<GutterAim> {
        let Some(Element::Roof(r)) = base.elements.get(roof) else { return None };
        let (profile, type_name) = self.gutter_profile()?;
        let line = gutter::host_line(base, roof, edge, on)?;
        // The roof's own gutter of this profile, as the tool places it: what a click adds to or takes from.
        let own = r.gutters.iter().position(|g| {
            g.profile == profile
                && g.type_name == type_name
                && g.on == on
                && g.horizontal == 0.0
                && g.vertical == 0.0
                && g.angle == 0.0
                && !g.flip
                && g.material.is_empty()
        });
        let on_word = if on == GutterOn::Edge { "edge" } else { "fascia" };
        let (command, params, removing) = match own.and_then(|j| r.gutters.get(j).map(|g| (j, g))) {
            Some((j, g)) if g.edges.contains(&edge) && g.edges.len() == 1 => ("gutter_remove", json!({"roof": roof, "gutter": j}), true),
            Some((j, g)) if g.edges.contains(&edge) => {
                let edges: Vec<usize> = g.edges.iter().copied().filter(|k| *k != edge).collect();
                ("gutter_modify", json!({"roof": roof, "gutter": j, "edges": edges}), true)
            }
            Some((j, g)) => {
                let mut edges = g.edges.clone();
                edges.push(edge);
                ("gutter_modify", json!({"roof": roof, "gutter": j, "edges": edges}), false)
            }
            None => ("gutter", json!({"roof": roof, "edges": [edge], "profile": profile, "type": type_name, "on": on_word}), false),
        };
        Some(GutterAim { line, on, command, params, removing })
    }

    /// The edge the gutter would hang on, lit along its whole length as a strip in the pre-selection colour (the error
    /// colour where a click would take the gutter off), over the picture.
    pub(crate) fn paint_gutter(&self, p: &egui::Painter, screen: &dyn Fn(P3) -> Pos2) {
        let Some(aim) = self.orbit.gutter.as_ref() else { return };
        let [a, b] = aim.line.map(screen);
        if a.is_finite() && b.is_finite() {
            let ink = if aim.removing { pal().error } else { crate::style::canvas_pal().hover };
            p.line_segment([a, b], Stroke::new(HALO, ink.gamma_multiply(0.3)));
            p.line_segment([a, b], Stroke::new(STRIP, ink));
        }
    }

    /// A click of Roof: Gutter in the 3D view: the eave under the cursor given its gutter, or one it has taken off. Says why
    /// where it can't be.
    pub(crate) fn place_gutter_3d(&mut self) {
        if self.gutter_profile().is_none() {
            self.status = Status {
                text: t("Load or make a profile family first (Family Editor, category Profile).").into(),
                error: true,
                folders: Vec::new(),
            };
            return;
        }
        let Some(aim) = self.orbit.gutter.take() else {
            self.status =
                Status { text: t("Click a roof's level eave to hang the gutter along it.").into(), error: true, folders: Vec::new() };
            return;
        };
        self.run(aim.command, aim.params);
    }

    /// The edge lit for a click: its line, what it is, and whether the click would take the gutter off.
    #[cfg(test)]
    pub(crate) fn gutter_lit(&self) -> Option<([P3; 2], GutterOn, bool)> {
        self.orbit.gutter.as_ref().map(|a| (a.line, a.on, a.removing))
    }

    /// Roof: Gutter's Options Bar: the profile and its type. What it hangs on is what the click picks.
    pub(crate) fn gutter_options(&mut self, ui: &mut Ui) {
        let all = sweeps::profiles(&self.session.model);
        let now = self.gutter_profile();
        let l = ui.label(t("Profile:"));
        let shown = now.as_ref().map_or_else(|| t("none in the project").to_string(), |(f, ty)| format!("{f} : {ty}"));
        let c = ComboBox::from_id_salt("gutter-profile").selected_text(shown).width(160.0).show_ui(ui, |ui| {
            for (f, types) in &all {
                for ty in types {
                    let on = now.as_ref().is_some_and(|(a, b)| a == f && b == ty);
                    if ui.selectable_label(on, format!("{f} : {ty}")).clicked() {
                        self.gutter_pick = Some((f.clone(), ty.clone()));
                    }
                }
            }
        });
        c.response.labelled_by(l.id);
    }
}
