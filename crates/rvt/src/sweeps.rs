//! Wall sweeps (`OST_Cornices`) as BIMCraft's own wall sweeps, on the wall they run along, where what the file holds says enough.
//!
//! The record's reference lists name the walls a sweep runs along and its profile (rvt-rs RE-69, docs/rvt-provenance.md); what the
//! sweep looks like is the solid its graphics draw where it stands, which `generic.rs` reads. The placement Revit keeps in the
//! sweep's own object is not read (what its fields mean is no finding yet), so the profile and the placement are recovered from the
//! solid: cut square to each face of a named wall it stands out of, the cut is its profile, its origin at the wall's face and the
//! cut's lowest point; how far it is off the face and up from the wall's base, and where it starts and stops along the face, are
//! where the solid lies. One along several walls is a sweep on each, which mitre where they meet. The sweeps made so are built
//! together and each Revit sweep held to its solid (each side of the two boxes within [`BOX_TOL`], and upright cuts along it and
//! near its ends within [`AREA_TOL`]); one that isn't, or that the reader can't describe so, comes in as `generic.rs` brings it
//! in, as its shape, with a note saying why.
//!
//! Left out for now: a vertical sweep, a return, a sweep Revit runs over a door or window (Cut by Inserts off), and a curved,
//! slanted or profiled wall's. Each falls back with its reason.

use std::collections::{BTreeMap, BTreeSet};

use bimcraft_core::family::sketch::{FormCurve, FormLine};
use bimcraft_core::family::{Category, Expr, Family};
use bimcraft_core::geom::P2;
use bimcraft_core::model::{Element, Id};
use bimcraft_core::view3d::P3;
use bimcraft_core::walls::sweeps::{SweepFace, SweepReturns, WallSweep, built_sweep, check, face_run};

use crate::import::{Facts, Import, clip, fresh};
use crate::inventory::Gathered;
use crate::records::Record;

/// `OST_Cornices`: Revit's Walls: Wall Sweeps.
pub(crate) const OST_CORNICES: i64 = -2_000_181;
/// `OST_Reveals`: Revit's Walls: Reveals.
pub(crate) const OST_REVEALS: i64 = -2_000_182;

/// How far, mm, each side of the box round a rebuilt sweep may be from Revit's.
const BOX_TOL: f64 = 2.0;
/// How far what a cut through it holds may be from what the same cut through Revit's holds, as a share of the larger.
const AREA_TOL: f64 = 0.02;
/// The most triangles of a sweep's solid read here.
const MAX_TRIANGLES: usize = 200_000;
/// The most corners a recovered profile may have: the lines a sketch may hold.
const MAX_CORNERS: usize = bimcraft_core::family::sketch::MAX_SKETCH;
/// How far a corner may be off the line between its neighbours, mm, and be left out: a curve Revit faceted finely is drawn again
/// in fewer, longer lines.
const FLAT: f64 = 0.1;
/// The shortest line a recovered profile keeps, mm: a profile family's lines are longer than 1 mm (`sketch::TOL`).
const SHORTEST: f64 = 1.2;
/// How far a sweep's solid may stand into its wall's face, mm, and still be taken as lying along it.
const INTO_FACE: f64 = 1.0;
/// How far out from its face a sweep may stand, mm.
const MAX_DEPTH: f64 = 3000.0;
/// The grid a recovered profile's corners are put on, mm.
const GRID: f64 = 0.01;
/// How close the sizes of two cuts must be for them to be of one profile, mm.
const SAME_SIZE: f64 = 1.0;
/// How close two profiles' corners must be to be the same profile, mm.
const SAME: f64 = 0.1;

/// What a rebuilt sweep's note says.
/// What a rebuilt sweep along more than one wall says.
pub(crate) const REBUILT_ALONG: &str = "comes in as a wall sweep on each wall it runs along, mitred where they meet, its profile cut \
                                        from its shape (the profile's origin at the wall's face and the profile's lowest point)";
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

/// A Revit sweep worked out as BIMCraft's: Revit's solid, and the sweep it is on each wall it runs along.
struct Candidate {
    id: u32,
    tris: Vec<[P3; 3]>,
    on: Vec<(Id, WallSweep)>,
    /// Where it is held to Revit's solid: upright cuts square to its faces, each a point on the face and the way out of it.
    stations: Vec<(P2, P2)>,
    /// The profile family and material it names, made for it (to take back if it falls back).
    family: String,
    name: String,
    material: Option<String>,
}

/// The wall sweeps of the file, each rebuilt as BIMCraft wall sweeps on the walls it runs along where it can be. Returns the Revit
/// ids of those that were: `generic.rs` brings in the rest as it does every element of a category it reads.
///
/// Each is worked out first, all are put on their walls, and then each is held to Revit's solid as the model builds it with the
/// others (a sweep mitres with the same sweep it meets, the next wall's or another Revit sweep's); one that isn't is taken off
/// and the rest held again, as taking it off changes its neighbours' ends.
pub(crate) fn import(cx: &mut Import, f: &Facts, g: &Gathered) -> BTreeSet<u32> {
    let mut profiles = Profiles::default();
    let mut taken: BTreeSet<String> = cx.model.families.keys().cloned().collect();
    let records: Vec<&Record> = f.of_category(OST_CORNICES).collect();
    let mut kept: Vec<Candidate> = Vec::new();
    let mut failed: Vec<(Candidate, String)> = Vec::new();
    for r in records {
        match derive(cx, g, r, &mut profiles, &mut taken) {
            Ok(c) => kept.push(c),
            Err(why) => cx.note("wall sweep", r.id, &format!("isn't rebuilt as a wall sweep, {why}")),
        }
    }
    let walls: BTreeSet<Id> = kept.iter().flat_map(|c| c.on.iter().map(|(w, _)| *w)).collect();
    for _ in 0..=kept.len() {
        let at = place(cx, &walls, &kept);
        let verdicts: Vec<Option<String>> = kept
            .iter()
            .zip(&at)
            .map(|(c, here)| {
                let built: Vec<[P3; 3]> = here.iter().flat_map(|(w, i)| built_sweep(&cx.model, *w, *i)).collect();
                same_solid(&built, &c.tris, &c.stations).err()
            })
            .collect();
        if verdicts.iter().all(Option::is_none) {
            break;
        }
        let mut still = Vec::new();
        for (c, v) in kept.into_iter().zip(verdicts) {
            match v {
                Some(why) => failed.push((c, why)),
                None => still.push(c),
            }
        }
        kept = still;
    }
    place(cx, &walls, &kept);
    for (c, why) in failed {
        cx.note("wall sweep", c.id, &format!("isn't rebuilt as a wall sweep, {why}"));
        let used = |f: &str| kept.iter().any(|k| k.family == f);
        if !used(&c.family) && profiles.forget(&c.name, &c.family) {
            cx.model.families.remove(&c.family);
            taken.remove(&c.family);
        }
        if let Some(m) = c.material.filter(|m| !kept.iter().any(|k| k.material.as_deref() == Some(m.as_str()))) {
            cx.model.materials.remove(&m);
        }
    }
    let mut rebuilt = BTreeSet::new();
    for c in &kept {
        profiles.used(&c.name, &c.family);
        rebuilt.insert(c.id);
        cx.note("wall sweep", c.id, if c.on.len() == 1 { REBUILT } else { REBUILT_ALONG });
    }
    rebuilt
}

/// Puts each of `kept`'s sweeps on its wall, in order, the walls' others taken off: where each is, (wall, index), for each.
fn place(cx: &mut Import, walls: &BTreeSet<Id>, kept: &[Candidate]) -> Vec<Vec<(Id, usize)>> {
    for &w in walls {
        if let Some(Element::Wall(x)) = cx.model.elements.get_mut(w) {
            x.sweeps.clear();
        }
    }
    kept.iter()
        .map(|c| {
            let mut here = Vec::new();
            for (w, s) in &c.on {
                if let Some(Element::Wall(x)) = cx.model.elements.get_mut(*w) {
                    here.push((*w, x.sweeps.len()));
                    x.sweeps.push(s.clone());
                }
            }
            here
        })
        .collect()
}

/// Where sweep `r` runs and the sweeps it is on each wall it runs along; or why it isn't any.
fn derive(cx: &mut Import, g: &Gathered, r: &Record, profiles: &mut Profiles, taken: &mut BTreeSet<String>) -> Result<Candidate, String> {
    let solid = crate::generic::drawn_where_it_stands(g, r).map_err(|e| format!("its shape isn't read ({})", crate::generic::short(&e)))?;
    let tris = solid.triangles;
    if tris.is_empty() || tris.len() > MAX_TRIANGLES {
        return Err(format!("its shape has {} triangles, more than {MAX_TRIANGLES} or none", tris.len()));
    }
    if tris.iter().flatten().flatten().any(|v| !v.is_finite() || v.abs() > bimcraft_core::model::MAX_COORD) {
        return Err("its shape has a point out of the model's limits".into());
    }
    // The walls its lists name that came in, each once.
    let named: BTreeSet<Id> = r
        .refs
        .iter()
        .chain(&r.refs2)
        .filter_map(|v| u32::try_from(*v).ok())
        .filter(|n| *n != r.id)
        .filter_map(|n| cx.walls.get(&n).copied())
        .collect();
    if named.is_empty() {
        return Err("its host wall isn't named or didn't come in".into());
    }
    // Each face of a wall it names that it runs along: cut square to the face where it runs on it, a ring that stands out of it.
    let mut carriers: Vec<Carrier> = Vec::new();
    let mut odd = false;
    for &wall in &named {
        let Some(Element::Wall(w)) = cx.model.elements.get(wall) else { continue };
        let plain = w.arc == 0.0 && w.slant == 0.0 && w.profile.is_empty();
        for face in [SweepFace::Exterior, SweepFace::Interior] {
            let Some(frame) = Frame::of(cx, wall, face) else { continue };
            let Some(c) = frame.carries(&tris) else { continue };
            if plain {
                carriers.push(Carrier { wall, face, frame, ..c });
            } else {
                odd = true;
            }
        }
    }
    if odd {
        return Err("it runs along a curved, slanted or profiled wall, whose sweeps aren't read yet".into());
    }
    // Its profile: the cut on the face it runs furthest along.
    let Some(first) = carriers.iter().max_by(|a, b| (a.hi.0 - a.lo.0).total_cmp(&(b.hi.0 - b.lo.0))) else {
        return Err("it doesn't stand out of a face of a wall it names where it runs".into());
    };
    let rings = first.rings.clone();
    if rings.iter().map(Vec::len).sum::<usize>() > MAX_CORNERS {
        return Err(format!("its profile has more than {MAX_CORNERS} corners"));
    }
    let width = rings.iter().flatten().map(|p| p.0).fold(f64::NEG_INFINITY, f64::max);
    let name = profile_name(g, r).unwrap_or_else(|| format!("Revit sweep profile {}", r.id));
    let (family, flip, new) = profiles.find(&name, &rings, taken);
    let material = material_of(g, r).unwrap_or_default();
    let mut on: Vec<(Id, WallSweep)> = Vec::new();
    let mut stations: Vec<(P2, P2)> = Vec::new();
    // The other faces it runs along with the same profile, by its size (each cut's corners can differ by how its curves were
    // faceted; what the rebuilt sweeps are is held to Revit's solid after).
    let size = |r: &[Vec<P2>]| {
        let x = r.iter().flatten().map(|p| p.0).fold(f64::NEG_INFINITY, f64::max);
        let y = r.iter().flatten().map(|p| p.1).fold(f64::NEG_INFINITY, f64::max);
        P2(x, y)
    };
    let own = size(&rings);
    for c in carriers.iter().filter(|c| size(&c.rings).dist(own) <= SAME_SIZE) {
        // Cut along its stretch, and a quarter and three quarters of its width in from each end (its mitres, returns, end cuts).
        let (lo, hi) = (c.lo.0, c.hi.0);
        let mut at: Vec<f64> = [0.1, 0.3, 0.5, 0.7, 0.9].iter().map(|f| lo + (hi - lo) * f).collect();
        if hi - lo > 2.0 * width {
            at.extend([lo + 0.25 * width, lo + 0.75 * width, hi - 0.75 * width, hi - 0.25 * width]);
        }
        stations.extend(at.into_iter().map(|t| (c.frame.a + c.frame.d * t, c.frame.n)));
        let Some(Element::Wall(w)) = cx.model.elements.get(c.wall) else { continue };
        let base = cx.model.own_base(w);
        // Where it starts and stops along the face: at an end it reaches (within its width), none.
        let length = c.frame.a.dist(c.frame.b);
        let reach = width + 1.0;
        let start_offset = if c.lo.0 <= reach { 0.0 } else { round(c.lo.0) };
        let end_offset = if c.hi.0 >= length - reach { 0.0 } else { round(length - c.hi.0) };
        on.push((
            c.wall,
            WallSweep {
                id: Default::default(),
                guid: Default::default(),
                profile: family.clone(),
                type_name: name.clone(),
                face: c.face,
                height: round(c.lo.1 - base),
                offset: round(if flip { c.out + width } else { c.out }),
                flip,
                material: material.clone(),
                returns: SweepReturns::default(),
                vertical: false,
                along: 0.0,
                start_offset,
                end_offset,
            },
        ));
    }
    let fresh_material = !material.is_empty() && !cx.model.materials.contains_key(&material);
    if fresh_material {
        cx.model.materials.entry(material.clone()).or_default();
    }
    if let Some(f) = new {
        cx.model.families.insert(family.clone(), f);
    }
    let refused = on.iter().find_map(|(wall, s)| {
        let Some(Element::Wall(w)) = cx.model.elements.get(*wall) else { return Some("its wall is gone".to_string()) };
        let mut w = w.clone();
        w.sweeps = vec![s.clone()];
        check(&cx.model, &w, "its wall")
            .err()
            .map(|e| format!("the model refuses it ({})", e.split_once(": ").map_or(e.as_str(), |(_, why)| why)))
    });
    if let Some(why) = refused {
        if profiles.forget(&name, &family) {
            cx.model.families.remove(&family);
            taken.remove(&family);
        }
        if fresh_material {
            cx.model.materials.remove(&material);
        }
        return Err(why);
    }
    Ok(Candidate { id: r.id, tris, on, stations, family, name, material: fresh_material.then_some(material) })
}

/// A face a sweep runs along, where it runs on it: the cut square to it there (each ring's corners from the profile's origin), how
/// far out of the face its origin is, and the least and most of its points on the face, (along, up).
struct Carrier {
    wall: Id,
    face: SweepFace,
    frame: Frame,
    rings: Vec<Vec<P2>>,
    out: f64,
    lo: P2,
    hi: P2,
}

/// Where a wall's face runs: from its end at the wall's start (`a`) to its end at the wall's end (`b`), the way along it (`d`)
/// and the way out of the wall (`n`).
#[derive(Clone, Copy)]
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
        tris.iter()
            .flatten()
            .map(|p| self.at(p))
            .fold((P2(f64::INFINITY, f64::INFINITY), P2(f64::NEG_INFINITY, f64::NEG_INFINITY)), |(lo, hi), q| {
                (P2(lo.0.min(q.0), lo.1.min(q.1)), P2(hi.0.max(q.0), hi.1.max(q.1)))
            })
    }

    /// Whether `tris` run along this face, and where: the cut square to the face at the middle of the longest stretch the
    /// triangles standing out of it cover (kept twice their depth from its ends), the rings of that cut that stand out of the face,
    /// and the stretch of the points of `tris` within those rings' reach. None where none stand out of it there.
    fn carries(&self, tris: &[[P3; 3]]) -> Option<Carrier> {
        let length = self.a.dist(self.b);
        let near = |q: P2| q.1 >= -INTO_FACE && q.1 <= MAX_DEPTH && q.0 >= -1.0 && q.0 <= length + 1.0;
        let standing: Vec<[P3; 3]> = tris.iter().filter(|t| t.iter().all(|p| near(self.at(p)))).copied().collect();
        if standing.is_empty() {
            return None;
        }
        let (lo, hi) = self.span(&standing);
        let at = self.cut_at(&standing, (hi.1 - lo.1).max(1.0))?;
        let loops = bimcraft_core::view3d::cut_upright(tris, self.a + self.d * at, self.n)?;
        let loops: Vec<Vec<P2>> = loops.into_iter().filter(|l| l.iter().all(|p| p.0 >= -INTO_FACE && p.0 <= MAX_DEPTH)).collect();
        let (rings, out, bottom, top, width) = profile_rings(&loops)?;
        // Its stretch on this face: the points within its profile's reach of it, past the face's ends by up to its width (a mitre).
        let mut along = (f64::INFINITY, f64::NEG_INFINITY);
        for p in tris.iter().flatten() {
            let q = self.at(p);
            if q.1 >= out - 1.0
                && q.1 <= out + width + 1.0
                && p[2] >= bottom - 1.0
                && p[2] <= top + 1.0
                && q.0 >= -width - 1.0
                && q.0 <= length + width + 1.0
            {
                along = (along.0.min(q.0), along.1.max(q.0));
            }
        }
        if along.0 > along.1 {
            return None;
        }
        Some(Carrier {
            wall: Default::default(),
            face: SweepFace::Exterior,
            frame: *self,
            rings,
            out,
            lo: P2(along.0, bottom),
            hi: P2(along.1, top),
        })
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
        merged
            .into_iter()
            .map(|(a, b)| {
                let keep = (2.0 * depth).min((b - a) / 3.0);
                (a + keep, b - keep)
            })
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

/// A cut's profile rings, from the profile's origin, with the origin's out and up, the top, and the width.
type Cut = (Vec<Vec<P2>>, f64, f64, f64, f64);

/// The profile `loops` (a cut, (out, up)) are, as a profile family's outline takes it: each ring tidied and simplified, the least
/// simplification that makes an outline the family takes (a ring simplified too little keeps lines under a millimetre, too much
/// can cross itself), its corners from the profile's origin (the least out and the least up); with the origin's out and up, the
/// top, and the width.
fn profile_rings(loops: &[Vec<P2>]) -> Option<Cut> {
    let mut last = None;
    for flat in [FLAT, 3.0 * FLAT, 10.0 * FLAT] {
        let mut rings: Vec<Vec<P2>> = loops.iter().map(|l| simplify(tidy(l), flat)).filter(|l| l.len() >= 3).collect();
        if rings.is_empty() {
            return None;
        }
        let out = rings.iter().flatten().map(|p| p.0).fold(f64::INFINITY, f64::min);
        let bottom = rings.iter().flatten().map(|p| p.1).fold(f64::INFINITY, f64::min);
        let top = rings.iter().flatten().map(|p| p.1).fold(f64::NEG_INFINITY, f64::max);
        let width = rings.iter().flatten().map(|p| p.0).fold(f64::NEG_INFINITY, f64::max) - out;
        for ring in &mut rings {
            for p in ring.iter_mut() {
                *p = snap(P2(p.0 - out, p.1 - bottom));
            }
        }
        let takes = profile_family(&rings, "profile").profile_regions("profile", &Default::default()).is_ok_and(|r| !r.is_empty());
        last = Some((rings, out, bottom, top, width));
        if takes {
            break;
        }
    }
    last
}

/// A profile family whose outline is `rings`, of one type, `name`.
fn profile_family(rings: &[Vec<P2>], name: &str) -> Family {
    let profile = rings
        .iter()
        .flat_map(|ring| {
            (0..ring.len()).map(move |k| {
                let (p, q) = (ring[k], ring[(k + 1) % ring.len()]);
                FormLine {
                    id: Default::default(),
                    guid: Default::default(),
                    curve: FormCurve::Line {
                        start: [Expr::Number(p.0), Expr::Number(p.1)],
                        end: [Expr::Number(q.0), Expr::Number(q.1)],
                        turn: None,
                    },
                    axis: false,
                }
            })
        })
        .collect();
    Family { category: Category::Profile, profile, types: BTreeMap::from([(name.to_string(), BTreeMap::new())]), ..Default::default() }
}

/// A ring with the corners left out that lie within `flat` of the line between their neighbours, the least off first, and then,
/// while a line is shorter than [`SHORTEST`], the end of it that is least off its neighbours' line: what Revit's faceting of a
/// curve leaves, drawn again as lines a profile family takes. What that changes is held to Revit's solid after (`same_solid`).
fn simplify(mut ring: Vec<P2>, flat: f64) -> Vec<P2> {
    let off = |r: &[P2], i: usize| {
        let n = r.len();
        let (a, b, c) = (r[(i + n - 1) % n], r[i], r[(i + 1) % n]);
        let (u, v) = (c - a, b - a);
        let len = u.dot(u).sqrt();
        if len <= 1e-9 { b.dist(a) } else { (u.0 * v.1 - u.1 * v.0).abs() / len }
    };
    while ring.len() > 3 {
        let least = (0..ring.len()).map(|i| (i, off(&ring, i))).min_by(|x, y| x.1.total_cmp(&y.1));
        match least {
            Some((i, d)) if d <= flat => {
                ring.remove(i);
            }
            _ => break,
        }
    }
    while ring.len() > 3 {
        let n = ring.len();
        let short = (0..n).map(|i| (i, ring[i].dist(ring[(i + 1) % n]))).min_by(|x, y| x.1.total_cmp(&y.1));
        match short {
            Some((i, d)) if d < SHORTEST => {
                let j = (i + 1) % n;
                ring.remove(if off(&ring, i) <= off(&ring, j) { i } else { j });
            }
            _ => break,
        }
    }
    ring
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
    let names: BTreeSet<&String> =
        r.refs.iter().chain(&r.refs2).filter_map(|v| u32::try_from(*v).ok()).filter_map(|n| g.materials.get(&n)).collect();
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
        let f = profile_family(rings, name);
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
/// what upright cuts at `stations` cut of each. Revit's triangles don't all face the same way (its faces are drawn on their own),
/// so what a cut holds is read from the loops the cut makes, not from the triangles' sides.
fn same_solid(built: &[[P3; 3]], revit: &[[P3; 3]], stations: &[(P2, P2)]) -> Result<(), String> {
    if built.is_empty() {
        return Err("the sweep it would be doesn't build on its wall".into());
    }
    let (a, b) = (extent(built), extent(revit));
    if (0..6).any(|k| (a[k] - b[k]).abs() > BOX_TOL) {
        return Err("the sweep rebuilt from it doesn't stand where Revit's does (returns, end cuts and a sweep over a door or window \
                    aren't read yet)"
            .into());
    }
    let area = |tris: &[[P3; 3]], (p, u): (P2, P2)| {
        bimcraft_core::view3d::cut_upright(tris, p, u).map(|loops| loops.iter().map(|l| bimcraft_core::geom::area(l).abs()).sum::<f64>())
    };
    for &st in stations {
        let (x, y) = (area(built, st), area(revit, st));
        let same = match (x, y) {
            (Some(x), Some(y)) => (x - y).abs() <= AREA_TOL * x.max(y) + 1.0,
            _ => false,
        };
        if !same {
            return Err("the sweep rebuilt from it doesn't hold what Revit's does (returns, end cuts and a sweep over a door or window \
                        aren't read yet)"
                .into());
        }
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
