//! Gutters (Revit's Roof: Gutter): a profile family's cross-section carried along a roof's level eaves, hung off the fascia
//! that runs there. Each is the roof's own (`Roof::gutters`), names the edges of its footprint it runs along, and is worked
//! out from the roof and its fascias whenever it is drawn, so it follows the roof's footprint, overhang, slope, level and
//! offset, and the fascia's profile and offsets.
//!
//! Its origin sits on the outer top corner of the first of the roof's fascias along that edge (the farthest out and the
//! highest its profile reaches, [`crate::fascia::outer_top`]); where no fascia runs, or `on: edge`, on the roof's outer edge
//! at the underside of its build-up, where a fascia's origin sits. The profile's +x points out from the roof and its +y up.
//!
//! Two gutter runs mitre where their ends meet when they are the same gutter: the same profile family and type, flip, angle,
//! host and offsets, their origins at the same place (x, y and z, the fascia under each counted). They may be runs of one
//! gutter, of two on one roof, or of gutters on two roofs. A gutter never mitres with a fascia or a wall sweep. There is no
//! switch for it: anything else is cut square to the run.

use serde::{Deserialize, Serialize};

use crate::geom::{P2, Region};
use crate::ids::Id;
use crate::model::{Element, Model, Roof, TOL};
use crate::view3d::P3;
use crate::walls::sweeps::{Built, across};

/// How many gutters one roof holds.
pub const MAX_GUTTERS: usize = 64;
/// The most triangles a roof's gutters make together, as many as a family may have: past it, the gutters after are left out.
pub const MAX_GUTTER_TRIANGLES: usize = crate::family::MAX_TRIANGLES;

/// What a gutter hangs off along an eave: the fascia that runs there (the roof's edge where none does), or the roof's edge.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum GutterOn {
    #[default]
    Fascia,
    Edge,
}

/// A gutter along a roof's eaves: profile family `profile`'s type `type_name`, along the footprint's `edges` (numbered as
/// `gables` numbers them), its origin on the fascia there (or the roof's edge, `on`), moved `horizontal` mm out and
/// `vertical` mm up, its profile turned `angle` degrees about its origin (counter-clockwise, looking along the run) and
/// mirrored across its y axis when `flip`, in `material` (none, the roof's look).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Gutter {
    /// Its id and GUID, as a part's: given when it's made, kept while it stays where it is in the roof's list.
    #[serde(default, skip_serializing_if = "crate::ids::unset")]
    pub id: Id,
    #[serde(default, skip_serializing_if = "crate::ids::Guid::is_nil")]
    pub guid: crate::ids::Guid,
    pub profile: String,
    #[serde(rename = "type")]
    pub type_name: String,
    pub edges: Vec<usize>,
    #[serde(default, skip_serializing_if = "is_fascia")]
    pub on: GutterOn,
    #[serde(default, skip_serializing_if = "is_zero")]
    pub horizontal: f64,
    #[serde(default, skip_serializing_if = "is_zero")]
    pub vertical: f64,
    #[serde(default, skip_serializing_if = "is_zero")]
    pub angle: f64,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub flip: bool,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub material: String,
}

fn is_zero(x: &f64) -> bool {
    *x == 0.0
}

fn is_fascia(o: &GutterOn) -> bool {
    *o == GutterOn::Fascia
}

impl crate::library::HasPart for Gutter {
    fn ident(&mut self) -> (&mut Id, &mut crate::ids::Guid) {
        (&mut self.id, &mut self.guid)
    }
}

/// How far a gutter's angle may turn it either way, in degrees.
pub const MAX_ANGLE: f64 = 360.0;

impl Gutter {
    /// Whether it and `o` are the same gutter, so their runs mitre where their origins meet.
    fn same(&self, o: &Gutter) -> bool {
        self.profile == o.profile
            && self.type_name == o.type_name
            && self.flip == o.flip
            && self.on == o.on
            && (self.angle - o.angle).abs() <= 1e-9
            && (self.horizontal - o.horizontal).abs() <= TOL
            && (self.vertical - o.vertical).abs() <= TOL
    }
}

/// One straight run of a gutter: where its edge starts and ends, how far out from it its origin stands (the fascia's), and
/// how high.
#[derive(Clone, Copy)]
struct Run {
    a: P2,
    b: P2,
    out: f64,
    z: f64,
}

/// Gutter `g`'s runs on roof `r`: one for each of its edges that is a level eave of the roof now (one that isn't, a roof
/// edited under it, is left out until it is again), each on the fascia there or the roof's edge.
fn runs(m: &Model, r: &Roof, g: &Gutter) -> Vec<Run> {
    let eave = m.roof_eave_height(r);
    g.edges
        .iter()
        .filter(|k| crate::fascia::not_an_eave(m, r, **k).is_none())
        .filter_map(|k| {
            let (a, b) = crate::fascia::edge_run(r, *k)?;
            let (out, z) = match g.on {
                GutterOn::Fascia => crate::fascia::outer_top(m, r, *k).unwrap_or((0.0, eave)),
                GutterOn::Edge => (0.0, eave),
            };
            (a.dist(b) > TOL).then_some(Run { a, b, out, z })
        })
        .collect()
}

/// The way the run of the same gutter that meets a run of `g` end to end at `at`, `out` from it and at height `z`, runs, if
/// one does: on any roof. `ends_here` looks for one whose run ends at `at` (it comes before), else one that starts there.
fn meeting(m: &Model, g: &Gutter, at: P2, out: f64, z: f64, ends_here: bool) -> Option<P2> {
    for rid in m.rare("roof") {
        let Some(Element::Roof(r)) = m.elements.get(rid) else { continue };
        for o in r.gutters.iter().filter(|o| o.same(g)) {
            for run in runs(m, r, o) {
                let end = if ends_here { run.b } else { run.a };
                if end.dist(at) <= TOL && (run.z - z).abs() <= TOL && (run.out - out).abs() <= TOL {
                    return Some((run.b - run.a).unit());
                }
            }
        }
    }
    None
}

/// Gutter `g` of roof `r`, worked out: one piece for each run, its ends mitred where the same gutter meets them, else square.
fn mesh(m: &Model, r: &Roof, g: &Gutter) -> Result<Vec<Built>, String> {
    let fam = m.families.get(&g.profile).ok_or("no profile")?;
    let regions: Vec<Region> = fam.profile_regions(&g.type_name, &Default::default())?;
    let mut out = Vec::new();
    for run in runs(m, r, g) {
        let placed = crate::family::profile::placed(regions.clone(), P2(run.out + g.horizontal, g.vertical), g.angle, g.flip);
        let (lo, hi, bottom, top) = placed
            .iter()
            .flat_map(|x| x.outer.iter())
            .fold((f64::MAX, f64::MIN, f64::MAX, f64::MIN), |(lo, hi, b, t), q| (lo.min(q.0), hi.max(q.0), b.min(q.1), t.max(q.1)));
        if lo > hi {
            return Err("no profile".into());
        }
        let d = (run.b - run.a).unit();
        let before = meeting(m, g, run.a, run.out, run.z, true);
        let after = meeting(m, g, run.b, run.out, run.z, false);
        let (xa, xb) = (across(before.unwrap_or(d), d), across(d, after.unwrap_or(d)));
        let at = |p: P2| [p.0, p.1, run.z];
        let flat = |v: P2| [v.0, v.1, 0.0];
        let tris = crate::family::forms::sweep_run(&placed, (at(run.a), flat(xa)), (at(run.b), flat(xb)), [0.0, 0.0, 1.0])?;
        let mut footprint = vec![run.a + xa * lo, run.b + xb * lo, run.b + xb * hi, run.a + xa * hi];
        if crate::geom::area(&footprint) < 0.0 {
            footprint.reverse();
        }
        out.push(Built { tris, material: g.material.clone(), footprint, bottom: run.z + bottom, top: run.z + top });
    }
    Ok(out)
}

/// Roof `id`'s gutters worked out ([`Built`], a piece for each run): those that can't be built left out, and those past
/// [`MAX_GUTTER_TRIANGLES`] together.
pub(crate) fn built(m: &Model, id: Id) -> Vec<Built> {
    let Some(Element::Roof(r)) = m.elements.get(id) else { return Vec::new() };
    let mut total = 0;
    let mut out = Vec::new();
    for b in r.gutters.iter().filter_map(|g| mesh(m, r, g).ok()) {
        total += b.iter().map(|x| x.tris.len()).sum::<usize>();
        if total > MAX_GUTTER_TRIANGLES {
            break;
        }
        out.extend(b);
    }
    out
}

/// How many triangles roof `id`'s gutters would make together, uncapped: what a command checks against
/// [`MAX_GUTTER_TRIANGLES`] before it adds one.
pub(crate) fn triangles(m: &Model, id: Id) -> usize {
    let Some(Element::Roof(r)) = m.elements.get(id) else { return 0 };
    r.gutters.iter().filter_map(|g| mesh(m, r, g).ok()).flatten().map(|b| b.tris.len()).sum()
}

/// What gutter `g` would be on roof `id` were it added: its triangles, as a tool shows one before the click.
pub fn preview(m: &Model, id: Id, g: &Gutter) -> Vec<[P3; 3]> {
    let Some(Element::Roof(r)) = m.elements.get(id) else { return Vec::new() };
    mesh(m, r, g).map(|b| b.into_iter().flat_map(|b| b.tris).collect()).unwrap_or_default()
}

/// Where a gutter hung `on` eave `k` of roof `id` would have its origin's line: the fascia's outer top edge there, or the
/// roof's edge at its underside. What the Gutter tool highlights under the cursor.
pub fn host_line(m: &Model, id: Id, k: usize, on: GutterOn) -> Option<[P3; 2]> {
    let Some(Element::Roof(r)) = m.elements.get(id) else { return None };
    crate::fascia::not_an_eave(m, r, k).is_none().then_some(())?;
    let (a, b) = crate::fascia::edge_run(r, k)?;
    let (out, z) = match on {
        GutterOn::Fascia => crate::fascia::outer_top(m, r, k).unwrap_or((0.0, m.roof_eave_height(r))),
        GutterOn::Edge => (0.0, m.roof_eave_height(r)),
    };
    let d = (b - a).unit();
    let n = P2(d.1, -d.0) * out;
    Some([[a.0 + n.0, a.1 + n.1, z], [b.0 + n.0, b.1 + n.1, z]])
}

/// What a gutter can hang on nearest pixel `at` of a 3D view seen by `cam`, within `within` pixels, of the roofs `shown`: a
/// fascia's outer top edge (`GutterOn::Fascia`) or a roof's level eave (`GutterOn::Edge`), as the roof's id, the edge's
/// number and which. Of two as near, the nearer the camera; what the Gutter tool picks.
pub fn host_at(
    m: &Model,
    cam: &crate::view3d::Camera,
    at: (f64, f64),
    within: f64,
    shown: &dyn Fn(Id) -> bool,
) -> Option<(Id, usize, GutterOn)> {
    let mut best: Option<(f64, f64, Id, usize, GutterOn)> = None;
    for rid in m.rare("roof") {
        let Some(Element::Roof(r)) = m.elements.get(rid) else { continue };
        if !shown(rid) {
            continue;
        }
        for k in crate::fascia::eaves(m, r) {
            let fascia = crate::fascia::outer_top(m, r, k).is_some();
            let hosts = [Some(GutterOn::Edge), fascia.then_some(GutterOn::Fascia)];
            for on in hosts.into_iter().flatten() {
                let Some([p, q]) = host_line(m, rid, k, on) else { continue };
                let (p, q) = (cam.project(p), cam.project(q));
                if ![p.0, p.1, p.2, q.0, q.1, q.2].iter().all(|v| v.is_finite()) {
                    continue;
                }
                let gap = crate::geom::dist_to_segment(P2(at.0, at.1), P2(p.0, p.1), P2(q.0, q.1));
                let near = p.2.max(q.2);
                if gap <= within && best.is_none_or(|(bg, bn, ..)| gap < bg - 0.5 || (gap <= bg + 0.5 && near > bn)) {
                    best = Some((gap, near, rid, k, on));
                }
            }
        }
    }
    best.map(|(.., id, k, on)| (id, k, on))
}

/// Why roof `r`'s gutters can't be, if they can't: too many, a number out of the model's limits, an edge named twice or
/// none, a profile that isn't a profile family of the project's or a type it hasn't, a material the library hasn't. An edge
/// that isn't a level eave now (the roof edited under it) is no error: that run isn't built until it is one again.
pub(crate) fn check(m: &Model, r: &Roof, who: &str) -> Result<(), String> {
    if r.gutters.is_empty() {
        return Ok(());
    }
    if r.gutters.len() > MAX_GUTTERS {
        return Err(format!("{who}: it has {} gutters; a roof holds up to {MAX_GUTTERS}", r.gutters.len()));
    }
    for (i, g) in r.gutters.iter().enumerate() {
        let what = format!("{who} gutter {i}");
        for (k, v) in [("horizontal", g.horizontal), ("vertical", g.vertical)] {
            if !v.is_finite() || v.abs() > crate::model::MAX_COORD {
                return Err(format!("{what}: `{k}` is an offset in mm within the model's limits, not {v}"));
            }
        }
        if !g.angle.is_finite() || g.angle.abs() > MAX_ANGLE {
            return Err(format!("{what}: `angle` turns its profile from -{MAX_ANGLE}° to {MAX_ANGLE}°, not {}", g.angle));
        }
        if g.edges.is_empty() || g.edges.len() > crate::model::MAX_ROOF_POINTS {
            return Err(format!("{what}: it runs along 1 to {} of the roof's edges", crate::model::MAX_ROOF_POINTS));
        }
        for (n, k) in g.edges.iter().enumerate() {
            if g.edges[..n].contains(k) {
                return Err(format!("{what}: edge {k} is named twice"));
            }
        }
        let fam = m
            .families
            .get(&g.profile)
            .ok_or_else(|| format!("{what}: there's no family `{}`; load a profile family (`category: profile`) first", g.profile))?;
        if !fam.is_profile() {
            return Err(format!("{what}: `{}` isn't a profile family (`category: profile`)", g.profile));
        }
        if !fam.types.contains_key(&g.type_name) {
            let names: Vec<&str> = fam.types.keys().map(String::as_str).collect();
            return Err(format!("{what}: profile `{}` has no type `{}` (there are: {})", g.profile, g.type_name, names.join(", ")));
        }
        match fam.profile_regions(&g.type_name, &Default::default()) {
            Ok(x) if !x.is_empty() => {}
            Ok(_) => {
                return Err(format!("{what}: profile `{}` type `{}` has no outline yet; draw its profile first", g.profile, g.type_name));
            }
            Err(e) => return Err(format!("{what}: profile `{}` type `{}` doesn't make an outline: {e}", g.profile, g.type_name)),
        }
        if !g.material.is_empty() && !m.materials.contains_key(&g.material) {
            return Err(format!("{what}: material `{}` isn't in the library; add it with `material`", g.material));
        }
    }
    Ok(())
}
