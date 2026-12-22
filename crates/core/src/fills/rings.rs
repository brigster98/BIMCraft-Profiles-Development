//! A drawn tile laid in rings round a centre: round paving, a rose window, the voussoirs of an arch ([`Rings`]). The tile is
//! bent, its x round the ring, clockwise, and its y out from the centre, so at the top of a ring it stands as it was drawn. A ring
//! holds a whole number of copies, so it closes with no odd piece.
//!
//! [`ringed`] draws it over an area. A mark is bent once for each ring, its straight stretches split so that none strays from its
//! arc by more than the drawing shows, then turned for each copy, and kept, left out or cut as a grid's are ([`Cutter`]). Which
//! rings and which copies reach the area is found by arithmetic, so a centre kilometres away costs nothing.

use serde::{Deserialize, Serialize};

use super::tile::{Cutter, Drawn, Flat, Lies, MAX_OUTLINE, MAX_POINTS_DRAWN, Place, extent, inside, meets, ring_of};
use super::{FilledRegion, MAX_SPACING, MAX_WORK, MIN_SPACING, Placed};
use crate::geom::{self, P2};
use crate::graphics::Detail;
use crate::ids::Key;
use crate::model::{Element, Floor, Id, Model, Toposolid};
use crate::render::Drawing;
use crate::sketch::Profile;

/// The most copies in every ring one may ask for. A ring that holds as many as fit may have more, far from the centre.
pub const MAX_COPIES: u32 = 3_600;
/// The most rings one may ask for.
pub const MAX_RINGS: u32 = 10_000;
/// The most pieces a straight stretch of a mark is bent in for each [`SPAN`] it turns.
const MAX_BEND: f64 = 512.0;
/// The furthest a solid shape turns in one piece where it is cut, radians: more, and it is cut a span at a time ([`Ring::spans`]).
const SPAN: f64 = 0.436;
/// About how many pieces a side of a span is bent in at most, as taking a shape apart costs the square of its points.
const SPAN_BEND: f64 = 32.0;
/// The most spans a shape is cut in.
const MAX_SPANS: f64 = 512.0;

/// How a tile repeats in rings. Its lengths are its pattern's.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Rings {
    /// The tile's length round the ring. A copy's own is this or near it, whatever closes the ring, unless `count` says.
    pub unit: f64,
    /// Its height: how deep a ring is.
    pub depth: f64,
    /// The radius the first ring starts at; 0, the centre.
    #[serde(default, skip_serializing_if = "none")]
    pub inner: f64,
    /// How many copies every ring holds, so their edges run out as rays; none, as many as fit, each about `unit` long.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub count: Option<u32>,
    /// How far on from the ring inside it each ring starts, a part of a copy, 0 to under 1. None: scattered, so no joint
    /// runs on through ring after ring, or, with a `count`, nothing.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub shift: Option<f64>,
    /// How many rings; none, as many as reach what they fill.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rings: Option<u32>,
    /// A tile of several courses, laid one to a ring and over again: each its own marks and its own length. None: one, `unit`
    /// long, of all the marks.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub courses: Vec<Course>,
}

/// One of the courses a tile in rings holds, drawn from the tile's own origin as if it were the only one.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Course {
    /// How long it is till it comes again, as [`Rings::unit`] is.
    pub unit: f64,
    /// How many of the tile's marks are its, the ones after the last course's.
    pub marks: u32,
}

/// The most courses a tile in rings holds.
const MAX_RING_COURSES: usize = 64;

fn none(x: &f64) -> bool {
    *x == 0.0
}

impl Rings {
    pub fn scaled(&self, k: f64) -> Rings {
        let courses = self.courses.iter().map(|c| Course { unit: c.unit * k, ..*c }).collect();
        Rings { unit: self.unit * k, depth: self.depth * k, inner: self.inner * k, courses, ..*self }
    }

    /// How far on ring `n` starts, a part of its copy. By size, each ring holds a few copies more than the last, so with any one
    /// step from ring to ring there is a way out from the centre where the joints line up all along it: a different step to each
    /// ring, by the golden ratio, leaves three in line at most. That holds up to ring 1,000,000, where the steps start over: a
    /// square of a larger number has no digits left for its part of a copy.
    fn phase(&self, n: f64) -> f64 {
        let on = match (self.shift, self.count) {
            (Some(shift), _) => shift * n,
            (None, Some(_)) => 0.0,
            (None, None) => {
                let n = n.rem_euclid(1e6);
                0.618_033_988_75 * (n * (n + 1.0) / 2.0)
            }
        };
        on.rem_euclid(1.0)
    }

    /// An error saying what to fix, its tile's sides aside.
    pub fn check(&self, who: &str, marks: usize) -> Result<(), String> {
        if !(self.inner.is_finite() && (0.0..=MAX_SPACING).contains(&self.inner)) {
            return Err(format!("{who}: the rings' `inner`, the radius the first starts at, is 0 to {MAX_SPACING}"));
        }
        if self.count.is_some_and(|n| !(1..=MAX_COPIES).contains(&n)) {
            return Err(format!("{who}: the rings' `count`, the copies in every ring, is 1 to {MAX_COPIES}"));
        }
        if self.shift.is_some_and(|x| !(0.0..1.0).contains(&x)) {
            return Err(format!("{who}: the rings' `shift` is the part of a copy each ring starts on from the last, 0 to under 1"));
        }
        if self.rings.is_some_and(|n| !(1..=MAX_RINGS).contains(&n)) {
            return Err(format!("{who}: the tile goes round in 1 to {MAX_RINGS} `rings`, or none given, as many as fit"));
        }
        if self.courses.len() > MAX_RING_COURSES {
            return Err(format!("{who}: {} `courses` in the rings' tile, more than {MAX_RING_COURSES}", self.courses.len()));
        }
        if let Some(c) = self.courses.iter().find(|c| !(c.unit.is_finite() && (MIN_SPACING..=MAX_SPACING).contains(&c.unit))) {
            return Err(format!(
                "{who}: a course's `unit`, its length till it comes again, is {MIN_SPACING} to {MAX_SPACING}, not {}",
                c.unit
            ));
        }
        let of: usize = self.courses.iter().map(|c| c.marks as usize).fold(0, usize::saturating_add);
        if !self.courses.is_empty() && of != marks {
            return Err(format!("{who}: the rings' `courses` have {of} marks between them, and the tile {marks}"));
        }
        Ok(())
    }

    /// The radius ring `n` starts at.
    fn radius(&self, n: f64) -> f64 {
        self.inner + n * self.depth
    }

    /// The length of a copy in ring `n`, and which of the tile's marks it draws.
    fn course(&self, n: f64, marks: usize) -> (f64, std::ops::Range<usize>) {
        let i = if self.courses.is_empty() { 0 } else { n.rem_euclid(self.courses.len() as f64) as usize };
        let Some(c) = self.courses.get(i) else { return (self.unit, 0..marks) };
        let from = self.courses.iter().take(i).map(|c| c.marks as usize).sum();
        (c.unit, from..from + c.marks as usize)
    }

    /// How many copies ring `n` holds.
    pub fn copies(&self, n: f64) -> f64 {
        match self.count {
            Some(c) => f64::from(c),
            None => (std::f64::consts::TAU * (self.radius(n) + self.depth * 0.5) / self.course(n, 0).0).round().max(1.0),
        }
    }

    /// How long a copy in ring `n` is, round its middle: `unit`, or near it.
    pub fn length(&self, n: f64) -> f64 {
        std::f64::consts::TAU * (self.radius(n) + self.depth * 0.5) / self.copies(n)
    }

    /// The first copy of the first ring (of its first course), all round, its centre at the origin: what a preview marks as the tile.
    pub fn outline(&self) -> Vec<P2> {
        let ring = Ring { foot: self.inner, copies: self.copies(0.0), phase: 0.0, unit: self.unit, fine: 1e-3 * (self.inner + self.depth) };
        let mut out = ring.bend(&[P2(0.0, 0.0), P2(self.unit, 0.0), P2(self.unit, self.depth), P2(0.0, self.depth)], true, 1_000);
        out.extend(out.first().copied());
        out
    }
}

/// The middle of the area inside `rings`: what the arcs of its outer outlines go round, where they all go round one point and are
/// a quarter of those outlines or more (a round patio's straight side, or a quarter circle's, doesn't move it), else the middle of
/// the box round them. A rounded corner is too little of an outline to say, and a hole, a round column's, says nothing. None of
/// no area.
pub fn middle(rings: &[Vec<P2>]) -> Option<P2> {
    let (lo, hi) = extent(rings.iter().flatten());
    if !(lo.is_finite() && hi.is_finite()) {
        return None;
    }
    let boxes: Vec<(P2, P2)> = rings.iter().map(extent).collect();
    let within = |(a, b): &(P2, P2), q: P2| a.0 <= q.0 && q.0 <= b.0 && a.1 <= q.1 && q.1 <= b.1;
    let outer = |i: usize, q: P2| {
        let others = rings.iter().zip(&boxes).enumerate().filter(|(j, (_, b))| *j != i && within(b, q));
        others.filter(|(_, (r, _))| geom::contains(r, q)).count() % 2 == 0
    };
    let mut arcs = Vec::new();
    let mut length = 0.0;
    for (_, r) in rings.iter().enumerate().filter(|(i, r)| r.first().is_some_and(|q| outer(*i, *q))) {
        arcs.extend(arcs_of(r));
        length += geom::ring_edges(r).map(|(a, b)| a.dist(b)).sum::<f64>();
    }
    let round = arcs.first().filter(|a| arcs.iter().all(|b| a.at.dist(b.at) <= 1.0 + 1e-3 * a.radius.max(b.radius)));
    let round = round.filter(|_| arcs.iter().map(|a| a.length).sum::<f64>() >= 0.25 * length);
    Some(round.map_or((lo + hi) * 0.5, |a| a.at))
}

/// Where the middle of an outline with `openings` is: see [`middle`].
fn middle_of(boundary: &[P2], openings: &[Vec<P2>]) -> Option<P2> {
    let rings: Vec<Vec<P2>> = std::iter::once(boundary.to_vec()).chain(openings.iter().cloned()).collect();
    middle(&rings)
}

impl Floor {
    /// How its top's patterns lie.
    pub fn placed(&self) -> Placed {
        let center = self.pattern_center.or_else(|| middle_of(&self.boundary, &self.openings));
        Placed { origin: self.pattern_origin, angle: self.pattern_angle, center, along: self.pattern_along.clone() }
    }
}

impl Toposolid {
    /// How its top's patterns lie.
    pub fn placed(&self) -> Placed {
        let center = self.pattern_center.or_else(|| middle_of(&self.boundary, &self.openings));
        Placed { origin: self.pattern_origin, angle: self.pattern_angle, center, along: self.pattern_along.clone() }
    }
}

impl FilledRegion {
    /// How its patterns lie, `profile` what its sketch closes into: all its outlines go round one centre.
    pub fn placed(&self, profile: &Profile) -> Placed {
        let rings = || profile.regions.iter().flat_map(|r| std::iter::once(&r.outer).chain(&r.holes)).cloned().collect::<Vec<_>>();
        Placed {
            origin: self.pattern_origin,
            angle: self.pattern_angle,
            center: self.pattern_center.or_else(|| middle(&rings())),
            along: self.pattern_along.clone(),
        }
    }
}

/// What the rings on an element go round, and whether someone put it there: none, it is worked out, and goes with the outline.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Center {
    pub at: P2,
    pub set: bool,
}

/// The centre someone set for the rings on element `id`; none, it is worked out, or `id` has no rings to go round one.
pub fn center_set(m: &Model, id: impl Key) -> Option<P2> {
    match m.elements.get(id)? {
        Element::FilledRegion(r) => r.pattern_center,
        Element::Floor(f) => f.pattern_center,
        Element::Toposolid(t) => t.pattern_center,
        _ => None,
    }
}

/// How the patterns of filled region, floor or toposolid `id` lie.
fn placed(m: &Model, id: impl Key) -> Option<Placed> {
    match m.elements.get(id)? {
        Element::FilledRegion(r) => Some(r.placed(&crate::sketch::solve(&r.sketch).ok()?)),
        Element::Floor(f) => Some(f.placed()),
        Element::Toposolid(t) => Some(t.placed()),
        _ => None,
    }
}

fn ringed_pattern(m: &Model, name: Option<&String>) -> bool {
    name.and_then(|n| m.fill_patterns.get(n)?.tile.as_ref()?.rings()).is_some()
}

/// The background's and the foreground's pattern of what `id` is made of: its type's, its material's surface's.
pub(super) fn patterns(m: &Model, id: impl Key) -> [Option<&String>; 2] {
    let material = |category: &str, kind: &str, painted: Option<&str>| {
        let layers = m.type_layers(category, kind);
        let x = painted.or_else(|| layers.first().map(|l| l.material.as_str())).and_then(|n| m.materials.get(n));
        // A picture of the surface is drawn in place of its patterns.
        x.filter(|x| x.surface_image.is_none()).map_or([None; 2], |x| {
            let under = x.surface_background.as_ref().filter(|b| b.shows()).and_then(|b| b.fill.as_ref());
            [under, x.surface_pattern.as_ref()]
        })
    };
    match m.elements.get(id) {
        Some(Element::FilledRegion(r)) => {
            m.region_types.get(&r.type_name).map_or([None; 2], |t| [t.background.as_ref(), t.foreground.as_ref()])
        }
        Some(Element::Floor(f)) => material("floor", &f.type_name, None),
        Some(Element::Toposolid(t)) => {
            let painted = t.params.get(crate::paint::KEY).and_then(|p| p.get("top")).and_then(serde_json::Value::as_str);
            material("toposolid", &t.type_name, painted)
        }
        _ => [None; 2],
    }
}

/// Whether the background and the foreground of what `id` is made of go round in rings.
fn own_rings(m: &Model, id: impl Key) -> [bool; 2] {
    patterns(m, id).map(|n| ringed_pattern(m, n))
}

/// The centre of the rings that filled region, floor or toposolid `id` is made of; none, it has none.
pub fn center_of(m: &Model, id: impl Key) -> Option<Center> {
    if own_rings(m, id) == [false; 2] {
        return None;
    }
    Some(Center { at: placed(m, id)?.center?, set: center_set(m, id).is_some() })
}

/// The centre of the rings drawing `d` of the model shows on `id`, in its own pattern or in the view's in place of it; none
/// where it shows none, as at a detail level under Fine a floor's surface isn't drawn.
pub fn center_shown(m: &Model, d: &Drawing, id: Id) -> Option<Center> {
    let region = matches!(m.elements.get(id)?, Element::FilledRegion(_));
    let [under, over] = d.pattern_overrides(id).map(|n| n.map(|n| ringed_pattern(m, n)));
    let own = own_rings(m, id);
    let shown = if region {
        // The view's layer in place of the type's, each by itself.
        under.unwrap_or(own[0]) || over.unwrap_or(own[1])
    } else {
        // Its foreground in place of the material's surface, which is drawn only at Fine; its background under that.
        under == Some(true) || over.unwrap_or(d.detail() == Detail::Fine && own != [false; 2])
    };
    if !(shown && d.shows_pattern(id)) {
        return None;
    }
    Some(Center { at: placed(m, id)?.center?, set: center_set(m, id).is_some() })
}

/// An arc in an outline: what it goes round, its radius and its length.
struct Arc {
    at: P2,
    radius: f64,
    length: f64,
}

/// The arcs among the edges of `ring`, a curve's own points: those that turn 30° or more.
fn arcs_of(ring: &[P2]) -> Vec<Arc> {
    let n = ring.len();
    let at = |i: usize| ring.get(i % n.max(1)).copied().unwrap_or(P2(0.0, 0.0));
    let mut out = Vec::new();
    let mut i = 0;
    while n >= 5 && i < n {
        let through = |from: usize, to: usize| circle(at(from), at(from + (to - from) / 2), at(to));
        let on = |(c, r): (P2, f64), q: P2| (c.dist(q) - r).abs() <= 0.05 + 1e-4 * r;
        let Some(first) = through(i, i + 4).filter(|c| (i..=i + 4).all(|k| on(*c, at(k)))) else {
            i += 1;
            continue;
        };
        let mut to = i + 4;
        while to < i + n && on(first, at(to + 1)) {
            to += 1;
        }
        // From end to end, or, closed, from its start to its middle: the longer it is, the truer.
        let (c, r) = through(i, if to >= i + n { i + n * 2 / 3 } else { to }).unwrap_or(first);
        let turn: f64 = (i..to).map(|k| ((at(k) - c).cross(at(k + 1) - c)).atan2((at(k) - c).dot(at(k + 1) - c)).abs()).sum();
        // A square's corners are on a circle too: an arc's points turn less from one to the next.
        if turn >= 30_f64.to_radians() && turn / (to - i) as f64 <= 50_f64.to_radians() {
            out.push(Arc { at: c, radius: r, length: r * turn });
        }
        i = to;
    }
    out
}

/// The centre and the radius of the circle through three points; none where they are on one line, or nearly.
fn circle(a: P2, b: P2, c: P2) -> Option<(P2, f64)> {
    let (u, v) = (b - a, c - a);
    let det = 2.0 * u.cross(v);
    if det.abs() <= 1e-9 * u.length() * v.length() {
        return None;
    }
    let (uu, vv) = (u.dot(u), v.dot(v));
    let d = P2(v.1 * uu - u.1 * vv, u.0 * vv - v.0 * uu) * (1.0 / det);
    d.is_finite().then(|| (a + d, d.length()))
}

/// A tile bent in one ring: the radius its foot is at, the copies the ring holds and the part of one it starts on by.
#[derive(Clone, Copy)]
struct Ring {
    foot: f64,
    copies: f64,
    phase: f64,
    unit: f64,
    fine: f64,
}

impl Ring {
    /// The angle one copy takes, radians.
    fn step(&self) -> f64 {
        std::f64::consts::TAU / self.copies
    }

    /// Where the straight tile's point `q` comes to in the copy that starts at the top.
    fn bent(&self, q: P2) -> P2 {
        let (sin, cos) = (q.0 / self.unit * self.step()).sin_cos();
        (P2(sin, cos)) * (self.foot + q.1).max(0.0)
    }

    /// The straight line through `pts` bent, `closed` or not, in no more than `most` points if it had fewer.
    fn bend(&self, pts: &[P2], closed: bool, most: usize) -> Vec<P2> {
        let turn = |a: P2, b: P2| (b.0 - a.0).abs() / self.unit * self.step();
        // How many pieces a stretch comes in: it strays from its curve by an eighth of how fast that turns off, r a² + 2 |dr| a.
        let pieces = |a: P2, b: P2| {
            let (r, t) = (self.foot + a.1.max(b.1), turn(a, b));
            let n = ((r.max(0.0) * t * t + 2.0 * (b.1 - a.1).abs() * t) / (8.0 * self.fine)).sqrt();
            n.ceil().clamp(1.0, MAX_BEND * (t / SPAN).max(1.0))
        };
        let next = pts.iter().skip(1).chain(if closed { pts.first() } else { None });
        let edges: Vec<(P2, P2)> = pts.iter().copied().zip(next.copied()).collect();
        let all: f64 = edges.iter().map(|(a, b)| pieces(*a, *b) - 1.0).sum();
        // Fewer to each, where there would be too many.
        let spare = most.saturating_sub(pts.len() + 1) as f64;
        let share = if all > spare { spare / all } else { 1.0 };
        let mut out = Vec::with_capacity(pts.len() + (all * share) as usize + 1);
        for (a, b) in &edges {
            let n = 1.0 + ((pieces(*a, *b) - 1.0) * share).floor();
            let mut k = 0.0;
            while k < n {
                out.push(self.bent(*a + (*b - *a) * (k / n)));
                k += 1.0;
            }
        }
        if !closed && let Some(last) = pts.last() {
            out.push(self.bent(*last));
        }
        out
    }

    /// Solid shape `f` in the spans it is cut a copy at a time in, each as long round the ring, straight and with the x it is
    /// from and to: bent whole, one that turns far folds round the centre, in more points than are taken apart. None where it
    /// turns too little to need it.
    fn spans(&self, f: &Flat) -> Option<Vec<Flat>> {
        let Drawn::Fill { rings, color } = &f.what else { return None };
        let turn = (f.hi.0 - f.lo.0) / self.unit * self.step();
        let bends = ((self.foot + f.hi.1).max(0.0) * turn * turn / (8.0 * self.fine)).sqrt();
        if turn <= SPAN && bends <= 2.0 * SPAN_BEND {
            return None;
        }
        let n = (turn / SPAN).max(bends / SPAN_BEND).ceil().clamp(1.0, MAX_SPANS);
        let at = |k: f64| f.lo.0 + (f.hi.0 - f.lo.0) * (k / n);
        let mut out = Vec::with_capacity(n as usize);
        let mut k = 0.0;
        while k < n {
            let (a, b) = (at(k), at(k + 1.0));
            let part = |r: &Vec<P2>| geom::clip(&geom::clip(r, |q| q.0 - a), |q| b - q.0);
            let rings: Vec<Vec<P2>> = rings.iter().map(part).filter(|r| r.len() >= 3 && geom::area(r) != 0.0).collect();
            if !rings.is_empty() {
                out.push(Flat::new(Drawn::Fill { rings, color: *color }));
            }
            k += 1.0;
        }
        Some(out)
    }

    /// Mark `f` bent, the part of it at the centre or past it left out: nothing where that is all of it. A solid shape has no
    /// more than `most` points to a ring, if it had fewer.
    fn mark(&self, f: &Flat, most: usize) -> Vec<Flat> {
        let floor = -self.foot;
        match &f.what {
            Drawn::Line { pts, closed, pen, color } => {
                let runs = if f.lo.1 < floor { above(pts, *closed, floor) } else { vec![(pts.clone(), *closed)] };
                // Clockwise, as the copies come, so that a line all along the tile runs on from one into the next ([`join`]).
                let line = |(mut pts, closed): (Vec<P2>, bool)| {
                    if !closed && pts.first().zip(pts.last()).is_some_and(|(a, b)| a.0 > b.0) {
                        pts.reverse();
                    }
                    Drawn::Line { pts: self.bend(&pts, closed, usize::MAX), closed, pen: *pen, color: *color }
                };
                runs.into_iter().map(|r| Flat::new(line(r))).collect()
            }
            Drawn::Fill { rings, color } => {
                let rings: Vec<Vec<P2>> = (rings.iter())
                    .map(|r| if f.lo.1 < floor { geom::clip(r, |q| q.1 - floor) } else { r.clone() })
                    .map(|r| ring_of(self.bend(&r, true, most)))
                    .filter(|r| r.len() >= 3 && geom::area(r) != 0.0)
                    .collect();
                if rings.is_empty() { Vec::new() } else { vec![Flat::new(Drawn::Fill { rings, color: *color })] }
            }
        }
    }

    /// The box round what lies between radii `r0` and `r1` over the straight tile's `x0` to `x1`, in copy `i`.
    fn boxed(&self, (r0, r1): (f64, f64), (x0, x1): (f64, f64), i: f64) -> (P2, P2) {
        let at = |x: f64| (i + self.phase + x / self.unit) * self.step();
        let (a0, a1) = (at(x0), at(x1));
        let quarter = std::f64::consts::FRAC_PI_2;
        let mut pts = Vec::with_capacity(8);
        let mut ray = |a: f64| {
            let (sin, cos) = a.sin_cos();
            pts.extend([P2(sin, cos) * r0, P2(sin, cos) * r1]);
        };
        ray(a0);
        ray(a1);
        // Where it runs through north, east, south or west it reaches further than its ends.
        let mut q = (a0 / quarter).ceil();
        for _ in 0..4 {
            if q * quarter < a1 {
                ray(q * quarter);
            }
            q += 1.0;
        }
        extent(&pts)
    }
}

/// The parts of the line through `pts` where y is over `floor`, and whether each is closed.
fn above(pts: &[P2], closed: bool, floor: f64) -> Vec<(Vec<P2>, bool)> {
    if pts.iter().all(|q| q.1 >= floor) {
        return vec![(pts.to_vec(), closed)];
    }
    let mut out: Vec<Vec<P2>> = Vec::new();
    let mut on = false;
    let next = pts.iter().skip(1).chain(if closed { pts.first() } else { None });
    for (a, b) in pts.iter().zip(next) {
        let (fa, fb) = (a.1 - floor, b.1 - floor);
        if fa <= 0.0 && fb <= 0.0 {
            on = false;
            continue;
        }
        let meet = *a + (*b - *a) * (fa / (fa - fb));
        let (from, to) = (if fa < 0.0 { meet } else { *a }, if fb < 0.0 { meet } else { *b });
        match out.last_mut().filter(|_| on && fa >= 0.0) {
            Some(run) => run.push(to),
            None => out.push(vec![from, to]),
        }
        on = fb >= 0.0;
    }
    out.into_iter().map(|r| (r, false)).collect()
}

/// Line `next` put on at the end of `last`, where it starts within `near` of it: a line all along the tile is one round the ring,
/// not a piece to each copy. Given back where it isn't, or isn't an open line.
fn join(last: Option<&mut Drawn>, next: Drawn, near: f64) -> Option<Drawn> {
    if let Some(Drawn::Line { pts, closed: false, .. }) = last
        && let Drawn::Line { pts: more, closed: false, .. } = &next
        && let (Some(end), Some(start)) = (pts.last(), more.first())
        && end.dist(*start) <= near
    {
        pts.extend(more.iter().skip(1));
        return None;
    }
    Some(next)
}

/// The solid shapes `parts`, of one mark, as one.
fn joined(parts: Vec<Drawn>) -> Option<Drawn> {
    let mut all = Vec::new();
    let mut of = None;
    for part in parts {
        if let Drawn::Fill { rings, color } = part {
            all.extend(rings);
            of = Some(color);
        }
    }
    of.map(|color| Drawn::Fill { rings: all, color })
}

/// `marks`, straight, laid in rings round the origin over the area inside `rings`: see [`super::Ready::drawn`].
pub(super) fn ringed(of: &Rings, marks: &[Flat], fine: f64, rings: &[Vec<P2>], window: (P2, P2), max: usize) -> Option<Vec<Drawn>> {
    let mut out: Vec<Drawn> = Vec::new();
    let (lo, hi) = extent(rings.iter().flatten());
    let (lo, hi) = (P2(lo.0.max(window.0.0), lo.1.max(window.0.1)), P2(hi.0.min(window.1.0), hi.1.min(window.1.1)));
    let good = [of.unit, of.depth].iter().all(|x| x.is_finite() && *x > 0.0) && of.inner.is_finite();
    if !(lo.0 < hi.0 && lo.1 < hi.1 && good) || marks.is_empty() {
        return Some(out);
    }
    let edges = rings.iter().map(Vec::len).sum::<usize>().max(1);
    let corners: Vec<P2> = marks.iter().flat_map(|f| [f.lo, f.hi]).collect();
    let whole = extent(&corners);
    // How near the centre the area comes, how far it goes, and the way round it takes, clockwise from the top.
    let near = P2(0.0_f64.clamp(lo.0, hi.0), 0.0_f64.clamp(lo.1, hi.1)).length();
    let far = P2(lo.0.abs().max(hi.0.abs()), lo.1.abs().max(hi.1.abs())).length();
    let round = (near > 0.0).then(|| {
        let mid = (lo + hi) * 0.5;
        let off = |q: P2| q.cross(mid).atan2(q.dot(mid));
        let offs = [lo, P2(hi.0, lo.1), hi, P2(lo.0, hi.1)].map(off);
        let way = mid.0.atan2(mid.1);
        (way + offs.iter().fold(0.0, |x: f64, y| x.min(*y)), way + offs.iter().fold(0.0, |x: f64, y| x.max(*y)))
    });
    let first = ((near - of.inner - whole.1.1) / of.depth).ceil().max(0.0);
    let mut last = ((far - of.inner - whole.0.1) / of.depth).floor();
    if let Some(n) = of.rings {
        last = last.min(f64::from(n) - 1.0);
    }
    if !(first.is_finite() && last.is_finite()) || last - first > MAX_WORK as f64 {
        return None;
    }
    // Counted before any mark is bent, so that too dense a pattern costs nothing: every ring's marks bent, and every copy tried
    // against every edge, each of its marks stepped over.
    let straight: usize = marks.iter().map(|f| f.what.points()).sum();
    let each = edges.saturating_add(marks.len());
    let mut work = 0usize;
    let mut rows: Vec<(Ring, f64, usize, std::ops::Range<usize>)> = Vec::new();
    let mut n = first;
    while n <= last {
        let (unit, its) = of.course(n, marks.len());
        let ring = Ring { foot: of.radius(n), copies: of.copies(n), phase: of.phase(n), unit, fine: fine.max(1e-3) };
        let (from, count) = match round {
            None => (0.0, ring.copies),
            Some((a, b)) => {
                let turn = |a: f64, x: f64| a / ring.step() - ring.phase - x / ring.unit;
                let (from, to) = (turn(a, whole.1.0).ceil(), turn(b, whole.0.0).floor());
                (from, (to - from + 1.0).clamp(0.0, ring.copies))
            }
        };
        work = work.saturating_add(1).saturating_add(straight).saturating_add((count as usize).saturating_mul(each));
        if work > MAX_WORK {
            return None;
        }
        rows.push((ring, from, count as usize, its));
        n += 1.0;
    }
    let apart = |(a, b): (P2, P2)| a.0 > hi.0 || b.0 < lo.0 || a.1 > hi.1 || b.1 < lo.1;
    let lying = |(a, b): (P2, P2)| {
        if rings.iter().flat_map(|r| geom::ring_edges(r)).any(|e| meets(e, a, b)) {
            Lies::Cut
        } else if inside(rings, (a + b) * 0.5) {
            Lies::Inside
        } else {
            Lies::Outside
        }
    };
    let radii = |ring: &Ring, a: P2, b: P2| ((ring.foot + a.1).max(0.0), (ring.foot + b.1).max(0.0));
    // How each whole tile lies.
    let mut lies: Vec<Vec<Lies>> = Vec::with_capacity(rows.len());
    for (ring, from, count, _) in &rows {
        let mut row = Vec::with_capacity(*count);
        for i in 0..*count {
            let b = ring.boxed(radii(ring, whole.0, whole.1), (whole.0.0, whole.1.0), from + i as f64);
            #[cfg(test)]
            super::done(edges);
            let l = if apart(b) { Lies::Outside } else { lying(b) };
            if l == Lies::Cut {
                work = work.saturating_add(marks.len().saturating_mul(edges));
                if work > MAX_WORK {
                    return None;
                }
            }
            row.push(l);
        }
        lies.push(row);
    }
    let cutter = Cutter::new(rings, (lo, hi));
    let mut points = 0usize;
    for (k, f) in marks.iter().enumerate() {
        for ((ring, from, _, its), row) in rows.iter().zip(&lies) {
            if !its.contains(&k) || row.iter().all(|l| *l == Lies::Outside) {
                continue;
            }
            // A solid shape that turns far: its spans, straight, and bent once a copy is cut.
            let spans = ring.spans(f);
            let mut cuts: Option<Vec<(Flat, Vec<Flat>)>> = None;
            for bent in ring.mark(f, if spans.is_some() { usize::MAX } else { MAX_OUTLINE }) {
                // The copy last drawn, if the line may go on into the next.
                let mut on = None;
                let near = (1e-6 * (ring.foot + of.depth)).min(1e-3 * of.unit);
                work = work.saturating_add(bent.what.points());
                for (i, whole) in row.iter().enumerate().filter(|(_, l)| **l != Lies::Outside) {
                    let i = from + i as f64;
                    let around = ring.boxed(radii(ring, f.lo, f.hi), (f.lo.0, f.hi.0), i);
                    if apart(around) {
                        continue;
                    }
                    let l = if *whole == Lies::Cut {
                        #[cfg(test)]
                        super::done(edges);
                        lying(around)
                    } else {
                        *whole
                    };
                    let (sin, cos) = (-(i + ring.phase) * ring.step()).sin_cos();
                    let place = Place { turn: Some((sin, cos)), size: 1.0, off: P2(0.0, 0.0) };
                    let had = out.len();
                    match l {
                        Lies::Inside => {
                            let copy = bent.what.clone().map(|q| place.to(q));
                            let last = out.last_mut().filter(|_| on == Some(i - 1.0));
                            if let Some(copy) = join(last, copy, near) {
                                out.push(copy);
                            }
                            on = Some(i);
                        }
                        Lies::Cut => match &spans {
                            None => cutter.cut(&bent, place, around, &mut work, &mut out)?,
                            Some(spans) => {
                                let cuts = cuts.get_or_insert_with(|| {
                                    let bent = |s: &Flat| (Flat::new(s.what.clone()), ring.mark(s, MAX_OUTLINE));
                                    spans.iter().map(bent).collect()
                                });
                                let around = |s: &Flat| ring.boxed(radii(ring, s.lo, s.hi), (s.lo.0, s.hi.0), i);
                                work = work.saturating_add(cuts.len().saturating_mul(edges));
                                let lies: Vec<Lies> = (cuts.iter().map(|(s, _)| around(s)))
                                    .map(|b| if apart(b) { Lies::Outside } else { lying(b) })
                                    .collect();
                                // One shape, of its spans where it is cut, so that no seam shows between them.
                                if lies.iter().all(|l| *l == Lies::Inside) {
                                    out.push(bent.what.clone().map(|q| place.to(q)));
                                } else {
                                    let mut parts = Vec::new();
                                    for ((s, bent), l) in cuts.iter().zip(&lies) {
                                        for bent in bent {
                                            match l {
                                                Lies::Inside => parts.push(bent.what.clone().map(|q| place.to(q))),
                                                Lies::Cut => cutter.cut(bent, place, around(s), &mut work, &mut parts)?,
                                                Lies::Outside => {}
                                            }
                                        }
                                    }
                                    out.extend(joined(parts));
                                }
                            }
                        },
                        Lies::Outside => {}
                    }
                    points = points.saturating_add(match l {
                        Lies::Inside => bent.what.points(),
                        _ => out.iter().skip(had).map(Drawn::points).sum(),
                    });
                    if out.len() > max || points > MAX_POINTS_DRAWN || work > MAX_WORK {
                        return None;
                    }
                }
            }
        }
    }
    Some(out)
}

#[cfg(test)]
mod tests;
