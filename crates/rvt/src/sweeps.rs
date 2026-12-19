//! Wall sweeps (`OST_Cornices`) as BIMCraft's own wall sweeps, on the wall they run along, where what the file holds says enough.
//!
//! The record's reference lists name the walls a sweep runs along and its profile (rvt-rs RE-69, docs/rvt-provenance.md); what the
//! sweep looks like is the solid its graphics draw where it stands, which `generic.rs` reads. The placement Revit keeps in the
//! sweep's own object is not read (what its fields mean is no finding yet), so the profile and the placement are recovered from the
//! solid: cut square to its run on the wall it lies along, the cut is its profile, its origin at the wall's face and the cut's
//! lowest point; how far it is off the face and up from the wall's base, and where it starts and stops along the face, are where
//! the solid lies. The sweep made so is built and held to Revit's solid (each side of the two boxes within [`BOX_TOL`], the volume
//! within [`VOLUME_TOL`]); one that isn't, or that the reader can't describe so, comes in as `generic.rs` brings it in, as its
//! shape, with a note saying why.
//!
//! Left out for now: a sweep along more than one wall, a vertical sweep, a return, a sweep Revit runs over a door or window (Cut by
//! Inserts off), and a curved, slanted or profiled wall's. Each falls back with its reason.

use std::collections::{BTreeMap, BTreeSet};

use bimcraft_core::family::sketch::{FormCurve, FormLine};
use bimcraft_core::family::{Category, Expr, Family};
use bimcraft_core::geom::P2;
use bimcraft_core::model::{Element, Id};
use bimcraft_core::view3d::P3;
use bimcraft_core::walls::sweeps::{SweepFace, SweepReturns, WallSweep, check, face_run, preview};

use crate::import::{Facts, Import, clip, fresh};
use crate::inventory::Gathered;
use crate::records::Record;

/// `OST_Cornices`: Revit's Walls: Wall Sweeps.
pub(crate) const OST_CORNICES: i64 = -2_000_181;
/// `OST_Reveals`: Revit's Walls: Reveals.
pub(crate) const OST_REVEALS: i64 = -2_000_182;

/// How far, mm, each side of the box round a rebuilt sweep may be from Revit's.
const BOX_TOL: f64 = 2.0;
/// How far its volume may be from Revit's, as a share of Revit's.
const VOLUME_TOL: f64 = 0.01;
/// The most triangles of a sweep's solid read here.
const MAX_TRIANGLES: usize = 200_000;
/// The most corners a recovered profile may have.
const MAX_CORNERS: usize = 4 * bimcraft_core::family::MAX_PROFILE;
/// How far a sweep's solid may stand into its wall's face, mm, and still be taken as lying along it.
const INTO_FACE: f64 = 1.0;
/// How far out from its face a sweep may stand, mm.
const MAX_DEPTH: f64 = 3000.0;
/// The grid a recovered profile's corners are put on, mm.
const GRID: f64 = 0.01;
/// How close two profiles' corners must be to be the same profile, mm.
const SAME: f64 = 0.1;

/// What a rebuilt sweep's note says.
pub(crate) const REBUILT: &str = "comes in as a wall sweep on its wall, its profile cut from its shape: the profile's origin is put at the \
                                  wall's face and the profile's lowest point, so its height is the bottom of the sweep over the wall's \
                                  base (Revit's Offset From Level can differ, where its profile family's origin was drawn elsewhere)";

/// The profile families made so far, by the Revit profile's name they were made for, to reuse one of an equal outline.
#[derive(Default)]
struct Profiles {
    made: BTreeMap<String, Vec<Made>>,
}

/// A profile family made: its name (`Cornice`, `Cornice (2)` where outlines differ), its outline, and whether a sweep uses it.
struct Made {
    family: String,
    outline: Vec<Vec<P2>>,
    used: bool,
}

/// The wall sweeps of the file, each rebuilt as a BIMCraft wall sweep on its wall where it can be. Returns the Revit ids of those
/// that were: `generic.rs` brings in the rest as it does every element of a category it reads.
pub(crate) fn import(cx: &mut Import, f: &Facts, g: &Gathered) -> BTreeSet<u32> {
    let mut rebuilt = BTreeSet::new();
    let mut profiles = Profiles::default();
    let mut taken: BTreeSet<String> = cx.model.families.keys().cloned().collect();
    let records: Vec<&Record> = f.of_category(OST_CORNICES).collect();
    for r in records {
        match rebuild(cx, g, r, &mut profiles, &mut taken) {
            Ok(()) => {
                rebuilt.insert(r.id);
                cx.note("wall sweep", r.id, REBUILT);
            }
            Err(why) => cx.note("wall sweep", r.id, &format!("isn't rebuilt as a wall sweep, {why}")),
        }
    }
    rebuilt
}

/// The wall in the model that sweep `r` runs along, and the wall sweep it is there; or why it isn't one.
fn rebuild(cx: &mut Import, g: &Gathered, r: &Record, profiles: &mut Profiles, taken: &mut BTreeSet<String>) -> Result<(), String> {
    let solid = crate::generic::drawn_where_it_stands(g, r).map_err(|e| format!("its shape isn't read ({})", crate::generic::short(&e)))?;
    let tris = solid.triangles;
    if tris.is_empty() || tris.len() > MAX_TRIANGLES {
        return Err(format!("its shape has {} triangles, more than {MAX_TRIANGLES} or none", tris.len()));
    }
    if tris.iter().flatten().flatten().any(|v| !v.is_finite() || v.abs() > bimcraft_core::model::MAX_COORD) {
        return Err("its shape has a point out of the model's limits".into());
    }
    // The walls its lists name that came in, each once.
    let named: BTreeSet<Id> =
        r.refs.iter().chain(&r.refs2).filter_map(|v| u32::try_from(*v).ok()).filter(|n| *n != r.id).filter_map(|n| cx.walls.get(&n).copied()).collect();
    if named.is_empty() {
        return Err("its host wall isn't named or didn't come in".into());
    }
    let mut along: Vec<(Id, SweepFace, Frame)> = Vec::new();
    for &wall in &named {
        for face in [SweepFace::Exterior, SweepFace::Interior] {
            if let Some(frame) = Frame::of(cx, wall, face)
                && frame.holds(&tris)
            {
                along.push((wall, face, frame));
            }
        }
    }
    let (wall, face, frame) = match along.len() {
        1 => along.remove(0),
        0 => return Err("it doesn't lie along one face of a wall it names (a sweep along several walls isn't read yet)".into()),
        _ => return Err("it lies along the faces of more than one wall it names".into()),
    };
    let w = match cx.model.elements.get(wall) {
        Some(Element::Wall(w)) => w.clone(),
        _ => return Err("its host wall didn't come in".into()),
    };
    if w.arc != 0.0 || w.slant != 0.0 || !w.profile.is_empty() {
        return Err("its wall is curved, slanted or profiled, whose sweeps aren't read yet".into());
    }
    // Where along the face to cut: the middle of the longest stretch it runs unbroken, kept twice its depth from each end.
    let (lo, hi) = frame.span(&tris);
    let depth = (hi.1 - lo.1).max(1.0);
    let at = frame.cut_at(&tris, depth).ok_or("it is too short to read its profile from")?;
    let point = frame.a + frame.d * at;
    let loops = bimcraft_core::view3d::cut_upright(&tris, point, frame.n).ok_or("its shape isn't closed where it is cut")?;
    let mut rings: Vec<Vec<P2>> = loops.into_iter().map(|l| tidy(&l)).filter(|l| l.len() >= 3).collect();
    if rings.is_empty() {
        return Err("its shape cut square to its run has no area".into());
    }
    if rings.iter().map(Vec::len).sum::<usize>() > MAX_CORNERS {
        return Err(format!("its profile has more than {MAX_CORNERS} corners"));
    }
    let min_x = rings.iter().flatten().map(|p| p.0).fold(f64::INFINITY, f64::min);
    let min_y = rings.iter().flatten().map(|p| p.1).fold(f64::INFINITY, f64::min);
    let width = rings.iter().flatten().map(|p| p.0).fold(f64::NEG_INFINITY, f64::max) - min_x;
    for ring in &mut rings {
        for p in ring.iter_mut() {
            *p = snap(P2(p.0 - min_x, p.1 - min_y));
        }
    }
    let base = cx.model.own_base(&w);
    // Where it starts and stops along the face: at an end it reaches (within its depth), none.
    let length = frame.a.dist(frame.b);
    let reach = depth + 1.0;
    let start_offset = if lo.0 <= reach { 0.0 } else { round(lo.0) };
    let end_offset = if hi.0 >= length - reach { 0.0 } else { round(length - hi.0) };
    // Its profile: the Revit profile's name where the lists name one, and a type of that family whose outline is this one (or
    // its mirror image, flipped).
    let name = profile_name(g, r).unwrap_or_else(|| format!("Revit sweep profile {}", r.id));
    let (family, flip, new) = profiles.find(&name, &rings, taken);
    let offset = if flip { min_x + width } else { min_x };
    let material = material_of(g, r).unwrap_or_default();
    let sweep = WallSweep {
        id: Default::default(),
        guid: Default::default(),
        profile: family.clone(),
        type_name: name.clone(),
        face,
        height: round(min_y - base),
        offset: round(offset),
        flip,
        material: material.clone(),
        returns: SweepReturns::default(),
        vertical: false,
        along: 0.0,
        start_offset,
        end_offset,
    };
    let fresh_material = !material.is_empty() && !cx.model.materials.contains_key(&material);
    if fresh_material {
        cx.model.materials.entry(material.clone()).or_default();
    }
    if let Some(f) = new {
        cx.model.families.insert(family.clone(), f);
    }
    let mut on = w.clone();
    on.sweeps.push(sweep.clone());
    let fits = check(&cx.model, &on, "its wall")
        .map_err(|e| format!("the model refuses it ({})", e.split_once(": ").map_or(e.as_str(), |(_, why)| why)))
        .and_then(|()| {
            let mut m = cx.model.clone();
            if let Some(Element::Wall(x)) = m.elements.get_mut(wall) {
                x.sweeps = Vec::new();
            }
            same_solid(&preview(&m, wall, &sweep), &tris)
        });
    if let Err(why) = fits {
        if profiles.forget(&name, &family) {
            cx.model.families.remove(&family);
            taken.remove(&family);
        }
        if fresh_material {
            cx.model.materials.remove(&material);
        }
        return Err(why);
    }
    profiles.used(&name, &family);
    if let Some(Element::Wall(w)) = cx.model.elements.get_mut(wall) {
        w.sweeps.push(sweep);
    }
    Ok(())
}

/// Where a wall's face runs: from its end at the wall's start (`a`) to its end at the wall's end (`b`), the way along it (`d`)
/// and the way out of the wall (`n`).
struct Frame {
    a: P2,
    b: P2,
    d: P2,
    n: P2,
}

impl Frame {
    fn of(cx: &Import, wall: Id, face: SweepFace) -> Option<Frame> {
        let (a, b) = face_run(&cx.model, wall, face)?;
        let len = a.dist(b);
        if len.is_nan() || len <= 1.0 {
            return None;
        }
        let d = (b - a) * (1.0 / len);
        // Exterior is to the left of the wall's start to its end, interior to the right.
        let n = match face {
            SweepFace::Exterior => P2(-d.1, d.0),
            SweepFace::Interior => P2(d.1, -d.0),
        };
        Some(Frame { a, b, d, n })
    }

    /// Point `p` as (along the face from `a`, out of the face).
    fn at(&self, p: &P3) -> P2 {
        let q = P2(p[0], p[1]) - self.a;
        P2(q.dot(self.d), q.dot(self.n))
    }

    /// The least and the most of `tris`'s points, (along, out).
    fn span(&self, tris: &[[P3; 3]]) -> (P2, P2) {
        tris.iter().flatten().map(|p| self.at(p)).fold((P2(f64::INFINITY, f64::INFINITY), P2(f64::NEG_INFINITY, f64::NEG_INFINITY)), |(lo, hi), q| {
            (P2(lo.0.min(q.0), lo.1.min(q.1)), P2(hi.0.max(q.0), hi.1.max(q.1)))
        })
    }

    /// Whether `tris` lie along this face: out of it (no deeper into the wall than [`INTO_FACE`]), no further out than
    /// [`MAX_DEPTH`], and along its run (past its ends by no more than how far they stand out).
    fn holds(&self, tris: &[[P3; 3]]) -> bool {
        let (lo, hi) = self.span(tris);
        let length = self.a.dist(self.b);
        lo.1 >= -INTO_FACE && hi.1 <= MAX_DEPTH && hi.1 > lo.1 && lo.0 >= -hi.1 - 1.0 && hi.0 <= length + hi.1 + 1.0
    }

    /// Where along the face to cut `tris` (`depth` out): the middle of the longest stretch they cover unbroken, less twice their
    /// depth at each end, so the cut misses mitres, returns and the jambs of what stops them. None where none is left.
    fn cut_at(&self, tris: &[[P3; 3]], depth: f64) -> Option<f64> {
        let mut spans: Vec<(f64, f64)> = tris
            .iter()
            .map(|t| {
                let u = t.map(|p| self.at(&p).0);
                (u[0].min(u[1]).min(u[2]), u[0].max(u[1]).max(u[2]))
            })
            .collect();
        spans.sort_by(|x, y| x.0.total_cmp(&y.0));
        let mut merged: Vec<(f64, f64)> = Vec::new();
        for (a, b) in spans {
            match merged.last_mut() {
                Some(last) if a <= last.1 + 0.001 => last.1 = last.1.max(b),
                _ => merged.push((a, b)),
            }
        }
        let keep = 2.0 * depth;
        merged
            .into_iter()
            .map(|(a, b)| (a + keep, b - keep))
            .filter(|(a, b)| b - a > 1.0)
            .max_by(|x, y| (x.1 - x.0).total_cmp(&(y.1 - y.0)))
            .map(|(a, b)| (a + b) / 2.0)
    }
}

/// A ring with each corner on the grid, repeated corners and corners on a straight line between their neighbours left out.
fn tidy(ring: &[P2]) -> Vec<P2> {
    let mut out: Vec<P2> = Vec::new();
    for p in ring.iter().map(|p| snap(*p)) {
        if out.last().is_none_or(|q| q.dist(p) > GRID / 2.0) {
            out.push(p);
        }
    }
    while out.len() > 1 && out.first().zip(out.last()).is_some_and(|(a, b)| a.dist(*b) <= GRID / 2.0) {
        out.pop();
    }
    loop {
        let n = out.len();
        if n < 3 {
            return out;
        }
        let straight = (0..n).find(|&i| {
            let (a, b, c) = (out[(i + n - 1) % n], out[i], out[(i + 1) % n]);
            let (u, v) = (b - a, c - b);
            (u.0 * v.1 - u.1 * v.0).abs() <= 1e-6 * u.dist(P2(0.0, 0.0)).max(1.0) * v.dist(P2(0.0, 0.0)).max(1.0) && u.dot(v) > 0.0
        });
        match straight {
            Some(i) => {
                out.remove(i);
            }
            None => return out,
        }
    }
}

fn snap(p: P2) -> P2 {
    P2((p.0 / GRID).round() * GRID, (p.1 / GRID).round() * GRID)
}

/// A length to a tenth of a millimetre.
fn round(v: f64) -> f64 {
    (v * 10.0).round() / 10.0
}

/// The name of the profile sweep `r`'s lists name (RE-69: a family type with a name entry), where they name one name.
fn profile_name(g: &Gathered, r: &Record) -> Option<String> {
    let names: BTreeSet<String> = r
        .refs
        .iter()
        .chain(&r.refs2)
        .filter_map(|v| u32::try_from(*v).ok())
        .filter(|n| *n != r.id)
        .filter_map(|n| g.names.get(&n).map(|(name, _)| clip(name)))
        .filter(|n| !n.trim().is_empty())
        .collect();
    (names.len() == 1).then(|| names.into_iter().next()).flatten()
}

/// The material sweep `r`'s lists name (RE-69), where they name one the import read.
fn material_of(g: &Gathered, r: &Record) -> Option<String> {
    let names: BTreeSet<&String> = r.refs.iter().chain(&r.refs2).filter_map(|v| u32::try_from(*v).ok()).filter_map(|n| g.materials.get(&n)).collect();
    (names.len() == 1).then(|| names.into_iter().next().cloned()).flatten()
}

impl Profiles {
    /// The family for `rings` (each ring's corners from the profile's origin), made for Revit profile `name`, whose one type is
    /// `name`: one made already whose outline is the same, or its mirror image (then flipped), else a new family of that outline
    /// (a profile family's lines are the family's, so a second outline of one name is a second family, `Name (2)`). Returns the
    /// family's name, whether it is flipped, and the family to add when it is new.
    fn find(&mut self, name: &str, rings: &[Vec<P2>], taken: &mut BTreeSet<String>) -> (String, bool, Option<Family>) {
        let mirrored = mirror(rings);
        for made in self.made.get(name).into_iter().flatten() {
            if same_outline(&made.outline, rings) {
                return (made.family.clone(), false, None);
            }
            if same_outline(&made.outline, &mirrored) {
                return (made.family.clone(), true, None);
            }
        }
        let family = fresh(taken, name);
        self.made.entry(name.to_string()).or_default().push(Made { family: family.clone(), outline: rings.to_vec(), used: false });
        let profile = rings
            .iter()
            .flat_map(|ring| {
                (0..ring.len()).map(move |k| {
                    let (p, q) = (ring[k], ring[(k + 1) % ring.len()]);
                    FormLine {
                        id: Default::default(),
                        guid: Default::default(),
                        curve: FormCurve::Line { start: [Expr::Number(p.0), Expr::Number(p.1)], end: [Expr::Number(q.0), Expr::Number(q.1)], turn: None },
                        axis: false,
                    }
                })
            })
            .collect();
        let f = Family { category: Category::Profile, profile, types: BTreeMap::from([(name.to_string(), BTreeMap::new())]), ..Default::default() };
        (family, false, Some(f))
    }

    /// Takes family `family` back if no sweep uses it yet: whether it did (so the model's copy goes too).
    fn forget(&mut self, name: &str, family: &str) -> bool {
        let Some(made) = self.made.get_mut(name) else { return false };
        let before = made.len();
        made.retain(|m| m.used || m.family != family);
        made.len() < before
    }

    fn used(&mut self, name: &str, family: &str) {
        for m in self.made.get_mut(name).into_iter().flatten().filter(|m| m.family == family) {
            m.used = true;
        }
    }
}

/// `rings` mirrored across their origin's upright line, moved back to stand on it.
fn mirror(rings: &[Vec<P2>]) -> Vec<Vec<P2>> {
    let width = rings.iter().flatten().map(|p| p.0).fold(f64::NEG_INFINITY, f64::max);
    rings.iter().map(|r| r.iter().rev().map(|p| snap(P2(width - p.0, p.1))).collect()).collect()
}

/// Whether two outlines are the same: the same rings, each with the same corners within [`SAME`], whatever corner each starts at
/// and whichever way it runs.
fn same_outline(a: &[Vec<P2>], b: &[Vec<P2>]) -> bool {
    a.len() == b.len() && a.iter().all(|r| b.iter().any(|s| same_ring(r, s)))
}

fn same_ring(a: &[P2], b: &[P2]) -> bool {
    if a.len() != b.len() || a.is_empty() {
        return false;
    }
    let n = a.len();
    let rev: Vec<P2> = b.iter().rev().copied().collect();
    [b.to_vec(), rev].iter().any(|b| (0..n).any(|s| (0..n).all(|k| a[k].dist(b[(k + s) % n]) <= SAME)))
}

/// Why `built` (a rebuilt sweep's triangles) isn't Revit's solid `revit`, if it isn't: the boxes round them, side by side, and
/// their volumes.
fn same_solid(built: &[[P3; 3]], revit: &[[P3; 3]]) -> Result<(), String> {
    if built.is_empty() {
        return Err("the sweep it would be doesn't build on its wall".into());
    }
    let (a, b) = (extent(built), extent(revit));
    if (0..6).any(|k| (a[k] - b[k]).abs() > BOX_TOL) {
        return Err("the sweep rebuilt from it doesn't stand where Revit's does (returns, end cuts and a sweep over a door or window \
                    aren't read yet)"
            .into());
    }
    let (va, vb) = (volume(built).abs(), volume(revit).abs());
    if vb.is_nan() || vb <= 0.0 || (va - vb).abs() > VOLUME_TOL * vb {
        return Err("the sweep rebuilt from it doesn't hold what Revit's does (returns, end cuts and a sweep over a door or window \
                    aren't read yet)"
            .into());
    }
    Ok(())
}

fn extent(tris: &[[P3; 3]]) -> [f64; 6] {
    let mut b = [f64::INFINITY, f64::INFINITY, f64::INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY];
    for p in tris.iter().flatten() {
        for k in 0..3 {
            b[k] = b[k].min(p[k]);
            b[k + 3] = b[k + 3].max(p[k]);
        }
    }
    b
}

/// The volume a closed mesh holds (signed tetrahedra from the origin).
fn volume(tris: &[[P3; 3]]) -> f64 {
    tris.iter()
        .map(|[a, b, c]| (a[0] * (b[1] * c[2] - b[2] * c[1]) - a[1] * (b[0] * c[2] - b[2] * c[0]) + a[2] * (b[0] * c[1] - b[1] * c[0])) / 6.0)
        .sum()
}
