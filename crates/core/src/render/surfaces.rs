//! Surface patterns in sections and elevations: the fill patterns of the materials that the faces past the cut show, the flat ones
//! and the upright curved ones of walls ([`Round`]), whose patterns are laid on the face rolled out and bent back round it.
//!
//! A section's picture is pixels, but its patterns are lines of its drawing, in their own pens, so they stay sharp on paper.
//! Whoever draws the picture, the processor or the card, leaves with it the patterned faces it shows ([`Surfaces`]). The
//! drawing over it lays each pattern in its face's own plane, cuts it to the face exactly, then keeps the stretches whose pixels
//! show that face, so whatever is nearer hides it.

use std::collections::{BTreeMap, HashMap};
use std::sync::Arc;

use super::*;
use crate::fills::start::Side;
use crate::view3d::{P3, PatternedFace, Surfaces, add, cross, dot, mul, sub};

/// How square to the view a face must be to show its pattern, as the cosine of the angle between: past about 80° its lines run
/// together.
const FACING: f64 = 0.17;

/// The place of the material of a face that has none.
const NO_MATERIAL: u32 = u32::MAX;

/// The most lines all the faces of a view draw between them.
const MAX_LINES: usize = 50_000;

/// How long a stretch whose pixels show another face of the same element may be, in pixels, and still be drawn through: a
/// face's edge is a pixel's rounding off its pixels.
const BRIDGE: usize = 2;

/// Whether material `x` draws a pattern of lines on its surface, in front or behind.
fn patterned(m: &Model, x: &Material) -> bool {
    let back = x.surface_background.as_ref().and_then(|b| b.fill.as_ref());
    x.surface_image.is_none() && x.surface_pattern.iter().chain(back).any(|n| m.fill_patterns.get(n).is_some_and(|p| !p.is_solid()))
}

/// The material element `e`'s face `face` shows: what it is painted, else its outermost layer there. None for a face that shows
/// no pattern: an end, a slab's edge, an opening's side; one inside where the face has no material, which a view may yet give a
/// pattern.
fn material_of<'a>(m: &'a Model, id: Id, e: &'a Element, face: &str) -> Option<Option<&'a str>> {
    let layers = match e {
        Element::Wall(w) if matches!(face, "exterior" | "interior") => {
            // A curtain wall's parts and an imported shape are in materials of their own.
            if crate::curtain::pattern(m, w).is_some() || crate::imported::live(m, id).is_some() {
                &[]
            } else {
                m.type_layers("wall", &w.type_name)
            }
        }
        Element::Floor(f) if matches!(face, "top" | "bottom") => m.type_layers("floor", &f.type_name),
        Element::Roof(r) if matches!(face, "top" | "bottom") => m.type_layers("roof", &r.type_name),
        Element::Ceiling(c) if matches!(face, "top" | "bottom") => m.type_layers("ceiling", &c.type_name),
        _ => return None,
    };
    let paint = e.params().and_then(|p| p.get(crate::paint::KEY)).and_then(|p| p.get(face)).and_then(serde_json::Value::as_str);
    let mut thick = layers.iter().filter(|l| l.thickness > 1e-9);
    let outer = if matches!(face, "exterior" | "top") { thick.next() } else { thick.next_back() };
    Some(paint.or_else(|| outer.map(|l| l.material.as_str())))
}

/// What decides which faces of a scene are patterned.
struct Finder<'a> {
    m: &'a Model,
    look: &'a Look,
    /// Toward the camera.
    back: P3,
    /// Whether each of the library's materials is patterned, in its order, and where each is.
    patterned: Vec<bool>,
    place: HashMap<&'a str, u32>,
    /// The elements whose pattern in projection the view overrides.
    overridden: std::collections::BTreeSet<Id>,
    /// The place of the material each element's face shows, found once.
    found: HashMap<(Id, &'static str), Option<u32>>,
}

impl<'a> Finder<'a> {
    /// None where no material or override draws a pattern, as in most models.
    fn new(m: &'a Model, look: &'a Look, back: P3) -> Option<Finder<'a>> {
        let patterned: Vec<bool> = m.materials.values().map(|x| patterned(m, x)).collect();
        let overridden: std::collections::BTreeSet<Id> = look
            .pattern_styles()
            .into_iter()
            .filter(|(_, [projection, _])| projection.foreground.is_some() || projection.background.is_some())
            .map(|(id, _)| id)
            .collect();
        if overridden.is_empty() && !patterned.contains(&true) {
            return None;
        }
        let place = m.materials.keys().enumerate().map(|(i, k)| (k.as_str(), i as u32)).collect();
        Some(Finder { m, look, back, patterned, place, overridden, found: HashMap::new() })
    }

    /// The material triangle `i` of `scene` shows a pattern of, by its place in the library.
    fn of(&mut self, scene: &Scene, i: u32) -> Option<(Id, u32, u32)> {
        let f = scene.face_of(i)?;
        let n = cross(sub(f.corners[1], f.corners[0]), sub(f.corners[2], f.corners[0]));
        let len = dot(n, n).sqrt();
        // A curved wall's courses run to where it turns from the view; the joints that run together there are left out as drawn.
        let round = if f.curved { Some(round_of(self.m, f.owner)?) } else { None };
        if !(len > 1e-9 && dot(n, self.back) >= if round.is_some() { 1e-6 } else { FACING } * len) {
            return None;
        }
        let material = if f.paint != 0 {
            f.paint - 1
        } else {
            let (m, look) = (self.m, self.look);
            let place = &self.place;
            let found = self.found.entry((f.owner, f.face)).or_insert_with(|| {
                let e = m.elements.get(f.owner)?;
                // Where the view hides some of its layers, what shows isn't its outermost.
                if hides_layers_of(m, look, f.owner) {
                    return None;
                }
                material_of(m, f.owner, e, f.face).map(|name| name.and_then(|n| place.get(n).copied()).unwrap_or(NO_MATERIAL))
            });
            // A wall's sweep, a roof's fascia and a framing member are in materials of their own.
            if f.trim {
                return None;
            }
            (*found)?
        };
        let shows = self.patterned.get(material as usize) == Some(&true) || self.overridden.contains(&f.owner);
        // The facets of one side of a curved wall are one face. Another layer's, behind it, lies at another radius.
        let plane = match round.and_then(|a| a.centre()) {
            Some(c) => {
                let p = f.corners[0];
                let out = P2(n[0], n[1]).dot(P2(p[0], p[1]) - c) > 0.0;
                (P2(p[0], p[1]).dist(c).round().clamp(0.0, 1e9) as u32) << 1 | u32::from(out)
            }
            None => f.plane,
        };
        shows.then_some((f.owner, plane, material))
    }
}

/// The line of wall `id` if it is an upright arc, whose sides roll out flat.
fn round_of(m: &Model, id: Id) -> Option<walls::Axis> {
    let w = m.wall(id).filter(|w| w.arc != 0.0 && w.slant == 0.0)?;
    Some(walls::Axis::of(w)).filter(|a| a.arc().is_some())
}

/// The patterned faces among triangles `shown` of `scene`, seen from `back`, each with all of its triangles; and which of them
/// each of those triangles is of.
fn faces_of(m: &Model, scene: &Scene, look: &Look, back: P3, shown: impl Iterator<Item = u32>) -> (Vec<PatternedFace>, BTreeMap<u32, u32>) {
    let Some(mut finder) = Finder::new(m, look, back) else { return Default::default() };
    let mut places: BTreeMap<(Id, u32, u32), u32> = BTreeMap::new();
    let (mut list, mut of): (Vec<PatternedFace>, BTreeMap<u32, u32>) = (Vec::new(), BTreeMap::new());
    for t in shown {
        let Some(key) = finder.of(scene, t) else { continue };
        let at = *places.entry(key).or_insert_with(|| {
            list.push(PatternedFace { owner: key.0, material: key.2, tris: Vec::new() });
            (list.len() - 1) as u32
        });
        of.insert(t, at);
    }
    if list.is_empty() {
        return Default::default();
    }
    let owners: std::collections::BTreeSet<Id> = list.iter().map(|s| s.owner).collect();
    for t in 0..scene.triangles() {
        if scene.face_of(t).is_some_and(|f| owners.contains(&f.owner))
            && let Some(at) = finder.of(scene, t).and_then(|k| places.get(&k))
            && let (Some(s), Some(f)) = (list.get_mut(*at as usize), scene.face_of(t))
        {
            s.tris.push(f.corners);
        }
    }
    (list, of)
}

/// Leaves with `img`, drawn of `scene` through `cam`, the patterned faces it shows.
pub(super) fn attach(m: &Model, scene: &Scene, look: &Look, cam: &Camera, img: &mut Image) {
    let shown = img.triangles_shown();
    let (list, of) = faces_of(m, scene, look, cam.axes().0, shown.into_iter());
    if !list.is_empty() {
        img.set_surfaces(Surfaces { list, of: of.into_iter().collect() });
    }
}

/// The patterned faces of a card's `scene`, by element and plane, which is all its picture says of a pixel. None where one of
/// those planes shows two things, a pattern and another or nothing: then the processor draws the picture.
pub(super) fn of_card(m: &Model, scene: &Scene, look: &Look, back: P3) -> Option<view3d::PlaneSurfaces> {
    let (list, of) = faces_of(m, scene, look, back, 0..scene.triangles());
    let mut planes: HashMap<(Id, u32), u32> = HashMap::new();
    for (t, at) in &of {
        let f = scene.face_of(*t)?;
        if *planes.entry((f.owner, f.plane)).or_insert(*at) != *at {
            return None;
        }
    }
    if !planes.is_empty() {
        // What faces away shows nowhere but inside what the line cuts, under its fill: a layer's back lies on the next one's front.
        let faces_us = |c: &[P3; 3]| dot(cross(sub(c[1], c[0]), sub(c[2], c[0])), back) > 0.0;
        for f in (0..scene.triangles()).filter(|t| !of.contains_key(t)).filter_map(|t| scene.face_of(t)) {
            if planes.contains_key(&(f.owner, f.plane)) && faces_us(&f.corners) {
                return None;
            }
        }
    }
    Some((list, planes))
}

/// A face's own axes: across, level, to the right of whoever looks at it; up the face; and where up is measured from.
struct Frame {
    across: P3,
    up: P3,
    normal: P3,
    from: f64,
    /// Where across is measured from.
    side: f64,
    off: f64,
    /// How far its pattern is turned about where it starts, degrees.
    angle: f64,
}

impl Frame {
    /// Where a face's pattern starts, the one place that says it: across, from the project's zero, so walls in line share their
    /// joints; up, from the project's zero too, so courses are level round corners, but for a roof from the face's eave (its
    /// lowest point), so its first course starts there and faces with eaves at one height meet along their hips. A wall may say
    /// either itself, and turn it, `told`.
    fn of(tris: &[[P3; 3]], roof: bool, told: Told) -> Option<Frame> {
        let tri = tris.first()?;
        let n = cross(sub(tri[1], tri[0]), sub(tri[2], tri[0]));
        let len = dot(n, n).sqrt();
        let level = n[0].hypot(n[1]);
        if !(len > 1e-9 && level > 1e-6 * len) {
            return None;
        }
        let normal = mul(n, 1.0 / len);
        let across = [-n[1] / level, n[0] / level, 0.0];
        let up = cross(normal, across);
        let zero = if roof { tris.iter().flatten().map(|p| p[2]).fold(f64::INFINITY, f64::min) } else { 0.0 };
        let (at, zero) = (told.at.unwrap_or(P2(0.0, 0.0)), told.up.unwrap_or(zero));
        let from = dot(up, tri[0]) - (tri[0][2] - zero) / up[2];
        let f = Frame { across, up, normal, from, side: across[0] * at.0 + across[1] * at.1, off: dot(normal, tri[0]), angle: told.angle };
        [f.from, f.side, f.off].iter().all(|v| v.is_finite()).then_some(f)
    }

    fn flat(&self, p: P3) -> P2 {
        P2(dot(self.across, p) - self.side, dot(self.up, p) - self.from)
    }

    fn at(&self, q: P2) -> P3 {
        add(add(mul(self.across, q.0 + self.side), mul(self.up, q.1 + self.from)), mul(self.normal, self.off))
    }
}

/// A side of an upright curved wall rolled out flat: across, along its arc, to the right of whoever looks at it; up, its height.
struct Round {
    centre: P2,
    /// The side's own radius: its courses count their units on it, so the inside of a wall has fewer than its outside.
    radius: f64,
    /// The angle across is measured from, and the one halfway along the wall, half a turn either side of which all of it lies.
    from: f64,
    mid: f64,
    /// Whether the side faces out from the centre, 1, or in to it, -1.
    way: f64,
    /// Where up is measured from.
    base: f64,
    /// How far its pattern is turned, degrees.
    angle: f64,
}

impl Round {
    /// The side of wall `w` that `tris` are, its pattern starting where the wall says, else at the wall's start end, as it can't
    /// share its joints with a straight wall, and at the project's zero up, as its courses can.
    fn of(m: &Model, w: &Wall, tris: &[[P3; 3]]) -> Option<Round> {
        let (centre, r, a0, sweep) = walls::Axis::of(w).arc()?;
        let tri = tris.first()?;
        let n = cross(sub(tri[1], tri[0]), sub(tri[2], tri[0]));
        let from = P2(tri[0][0], tri[0][1]) - centre;
        let way = if P2(n[0], n[1]).dot(from) > 0.0 { 1.0 } else { -1.0 };
        // Its exterior is to its left, which is in toward the centre of one that turns left.
        let side = if way * sweep < 0.0 { Side::Exterior } else { Side::Interior };
        let told = w.surface_patterns.of(side);
        let round = Round {
            centre,
            radius: from.dist(P2(0.0, 0.0)),
            from: a0 + sweep.signum() * told.start.0.unwrap_or(0.0) / r,
            mid: a0 + sweep / 2.0,
            way,
            base: told.start.1.map_or(0.0, |up| m.own_base(w) + up),
            angle: told.angle,
        };
        (round.radius > 1.0 && round.from.is_finite() && round.base.is_finite()).then_some(round)
    }

    fn flat(&self, p: P3) -> P2 {
        use std::f64::consts::{PI, TAU};
        let q = P2(p[0], p[1]) - self.centre;
        let angle = self.mid + (q.1.atan2(q.0) - self.mid + PI).rem_euclid(TAU) - PI;
        P2(self.way * (angle - self.from) * self.radius, p[2] - self.base)
    }

    /// The angle of what is `across` on it.
    fn angle(&self, across: f64) -> f64 {
        self.from + self.way * across / self.radius
    }

    fn at(&self, q: P2) -> P3 {
        let (sin, cos) = self.angle(q.0).sin_cos();
        let p = self.centre + P2(cos, sin) * self.radius;
        [p.0, p.1, q.1 + self.base]
    }

    /// How square it is to a view whose camera is toward `back`, `across` on it: the cosine of the angle between.
    fn square(&self, across: f64, back: P3) -> f64 {
        let (sin, cos) = self.angle(across).sin_cos();
        self.way * (cos * back[0] + sin * back[1])
    }

    /// The line through `pts` of the flat laid round it, as points at most `step` radians apart. Where it isn't level it is left out
    /// of what is less than `least` square to the view, as such lines run together there.
    fn bent(&self, pts: &[P2], step: f64, least: f64, back: P3) -> Vec<Vec<P3>> {
        let mut out: Vec<Vec<P3>> = Vec::new();
        let mut open = false;
        for (a, b) in pts.iter().zip(pts.iter().skip(1)) {
            let level = (a.1 - b.1).abs() < 1e-6;
            let n = if level { 1 } else { ((b.0 - a.0).abs() / (self.radius * step)).ceil().clamp(1.0, 720.0) as usize };
            for k in 0..n {
                let at = |k: usize| if k == n { *b } else { *a + (*b - *a) * (k as f64 / n as f64) };
                let (p, q) = (at(k), at(k + 1));
                if !level && self.square((p.0 + q.0) / 2.0, back) < least {
                    open = false;
                    continue;
                }
                if !std::mem::replace(&mut open, true) {
                    out.push(vec![self.at(p)]);
                }
                if let Some(line) = out.last_mut() {
                    line.push(self.at(q));
                }
            }
        }
        out
    }

    /// The part of it that `cam` shows, rolled out: that of the triangles in the picture, and the heights that are.
    fn window(&self, tris: &[[P3; 3]], cam: &Camera) -> Option<(P2, P2)> {
        let (w, h) = (f64::from(cam.width), f64::from(cam.height));
        let shown = tris.iter().filter(|t| {
            let px = t.map(|p| cam.project(p));
            let spans = |of: fn(&(f64, f64, f64)) -> f64, most: f64| px.iter().any(|p| of(p) >= 0.0) && px.iter().any(|p| of(p) <= most);
            spans(|p| p.0, w) && spans(|p| p.1, h)
        });
        let (lo, hi) = bounds(&shown.flatten().map(|p| self.flat(*p)).collect::<Vec<P2>>())?;
        let [low, high] = [h, 0.0].map(|y| cam.point_at((0.0, y), 0.0)[2] - self.base);
        let (lo, hi) = (P2(lo.0, lo.1.max(low)), P2(hi.0, hi.1.min(high)));
        ([lo.0, lo.1, hi.0, hi.1].iter().all(|v| v.is_finite()) && lo.1 < hi.1).then_some((lo, hi))
    }
}

/// A face as its pattern is laid on it.
enum Laid {
    Flat(Frame),
    Round(Round),
}

impl Laid {
    fn flat(&self, p: P3) -> P2 {
        match self {
            Laid::Flat(f) => f.flat(p),
            Laid::Round(r) => r.flat(p),
        }
    }

    fn angle(&self) -> f64 {
        match self {
            Laid::Flat(f) => f.angle,
            Laid::Round(r) => r.angle,
        }
    }
}

/// What a wall says of the pattern on a face of it: the point in plan and the height it starts at, either or neither, and how far
/// it is turned, degrees.
#[derive(Default)]
struct Told {
    at: Option<P2>,
    up: Option<f64>,
    angle: f64,
}

/// What wall `w` says of the pattern on its face of `tris`.
fn told(m: &Model, w: &Wall, tris: &[[P3; 3]]) -> Told {
    let Some(tri) = tris.first().filter(|_| !w.surface_patterns.is_none()) else { return Told::default() };
    let n = cross(sub(tri[1], tri[0]), sub(tri[2], tri[0]));
    let along = (w.end - w.start).unit();
    // Its exterior is to its left.
    let side = if along.cross(P2(n[0], n[1])) > 0.0 { Side::Exterior } else { Side::Interior };
    let is = w.surface_patterns.of(side);
    Told { at: is.start.0.map(|a| w.start + along * a), up: is.start.1.map(|up| m.own_base(w) + up), angle: is.angle }
}

/// The fill pattern of lines wall `id` shows on `side`, the one in front where there are two.
pub(crate) fn surface_pattern(m: &Model, id: Id, side: Side) -> Option<&str> {
    let x = m.materials.get(material_of(m, id, m.elements.get(id)?, side.name())??)?;
    let back = x.surface_background.as_ref().and_then(|b| b.fill.as_ref());
    let lines = |n: &&String| m.fill_patterns.get(*n).is_some_and(|p| !p.is_solid());
    x.surface_pattern.iter().chain(back).find(lines).filter(|_| x.surface_image.is_none()).map(String::as_str)
}

/// The part of the face's plane that `cam` shows, as a box of it.
fn window(f: &Frame, cam: &Camera) -> Option<(P2, P2)> {
    let (back, ..) = cam.axes();
    let square = dot(f.normal, back);
    let (w, h) = (f64::from(cam.width), f64::from(cam.height));
    let corners: Vec<P2> = [(0.0, 0.0), (w, 0.0), (w, h), (0.0, h)]
        .into_iter()
        .map(|q| {
            let p = cam.point_at(q, 0.0);
            f.flat(add(p, mul(back, (f.off - dot(f.normal, p)) / square)))
        })
        .collect();
    bounds(&corners).filter(|(lo, hi)| [lo.0, lo.1, hi.0, hi.1].iter().all(|v| v.is_finite()))
}

/// Straight lines that carry on from the one before made one: where a face is of several pieces, its lines come in as many.
fn joined(drawn: Vec<crate::fills::Drawn>) -> Vec<crate::fills::Drawn> {
    use crate::fills::Drawn::Line;
    let mut out: Vec<crate::fills::Drawn> = Vec::with_capacity(drawn.len());
    for next in drawn {
        if let (Some(Line { pts: a, closed: false, pen: p, color: c }), Line { pts: b, closed: false, pen: q, color: e }) =
            (out.last_mut(), &next)
            && let ([a0, a1], [b0, b1]) = (a.as_mut_slice(), b.as_slice())
            && (*p, *c) == (*q, *e)
            && a1.dist(*b0) < 1e-6
            && geom::dist_to_segment(*a1, *a0, *b1) < 1e-6
        {
            *a1 = *b1;
            continue;
        }
        out.push(next);
    }
    out
}

/// What a pixel of a face's line shows: the face, another of its element's, or something else.
#[derive(Clone, Copy, PartialEq)]
enum Seen {
    Face,
    Element,
    Other,
}

/// About a pixel of a line: where it starts and ends, what shows there, and whether it starts after a gap in the line.
struct Step {
    from: (f64, f64),
    to: (f64, f64),
    shows: Seen,
    fresh: bool,
}

/// The stretches of the line through pixels `pts` that `seen` says show, tried a pixel apart. One that shows the rest of its
/// element for no more than [`BRIDGE`] of them goes on through, and so does its last pixel at either end, whatever it shows:
/// the line ends at its face's edge exactly, and the pixel there may be the next thing's. Anything nearer, however thin, cuts it.
fn stretches(pts: &[(f64, f64)], size: (f64, f64), seen: impl Fn(f64, f64) -> Seen) -> Vec<Vec<(f32, f32)>> {
    let mut steps: Vec<Step> = Vec::new();
    for (a, b) in pts.iter().zip(pts.iter().skip(1)) {
        let at = |t: f64| (a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t);
        // The part of it in the picture.
        let (mut lo, mut hi) = (0.0_f64, 1.0_f64);
        for (from, by, most) in [(a.0, b.0 - a.0, size.0), (a.1, b.1 - a.1, size.1)] {
            if by.abs() < 1e-12 {
                if !(0.0..=most).contains(&from) {
                    hi = -1.0;
                }
            } else {
                let (s, t) = (-from / by, (most - from) / by);
                (lo, hi) = (lo.max(s.min(t)), hi.min(s.max(t)));
            }
        }
        // A gap in the line where part of it lies outside.
        let mut fresh = lo > 0.0 || steps.last().is_some_and(|s| s.to != *a);
        if lo.partial_cmp(&hi) != Some(std::cmp::Ordering::Less) {
            continue;
        }
        let len = (b.0 - a.0).hypot(b.1 - a.1) * (hi - lo);
        let n = len.ceil().clamp(1.0, 1e6) as usize;
        for k in 0..n {
            let t = |k: f64| lo + (hi - lo) * k / n as f64;
            let end = if k + 1 == n { t(n as f64) } else { t((k + 1) as f64) };
            let middle = at(t(k as f64 + 0.5));
            let to = if end >= 1.0 { *b } else { at(end) };
            steps.push(Step { from: at(t(k as f64)), to, shows: seen(middle.0, middle.1), fresh: std::mem::take(&mut fresh) });
        }
    }
    if !steps.iter().any(|s| s.shows == Seen::Face) {
        return Vec::new();
    }
    let mut at = 0;
    while at < steps.len() {
        let run = steps[at..].iter().take_while(|s| s.shows != Seen::Face).count();
        let own = steps[at..at + run].iter().all(|s| s.shows == Seen::Element);
        let end = at == 0 || at + run == steps.len();
        if (own && run <= BRIDGE) || (end && run <= 1) {
            steps[at..at + run].iter_mut().for_each(|s| s.shows = Seen::Face);
        }
        at += run.max(1);
    }
    let px = |q: (f64, f64)| (q.0 as f32, q.1 as f32);
    let mut out: Vec<Vec<(f32, f32)>> = Vec::new();
    let mut open = false;
    for Step { from, to, shows, fresh } in steps {
        if shows != Seen::Face {
            open = false;
            continue;
        }
        if !open || fresh {
            out.push(vec![px(from)]);
            open = true;
        }
        let Some(line) = out.last_mut() else { continue };
        // Straight on from the step before: the same stroke, longer.
        if let [.., p, q] = line.as_slice() {
            let (u, v) = ((q.0 - p.0, q.1 - p.1), (px(to).0 - q.0, px(to).1 - q.1));
            if (f64::from(u.0) * f64::from(v.1) - f64::from(u.1) * f64::from(v.0)).abs() < 2e-3 * f64::from(u.0.hypot(u.1))
                && u.0 * v.0 + u.1 * v.1 > 0.0
            {
                line.pop();
            }
        }
        line.push(px(to));
    }
    out
}

/// The patterns of the faces that `img`, the picture section `id` is drawn over, shows: under what `d` holds, the section's cut
/// and its levels.
pub(super) fn draw(d: &mut Drawing, m: &Model, id: Id, img: &Image) {
    if let Some(under) = lines(d, m, id, img) {
        d.put_under(&under);
    }
}

/// The pattern lines last drawn over a picture, kept for as long as that picture's faces are what is drawn over: a selection
/// repaints the picture and moves none of them.
#[derive(Default)]
pub(super) struct Kept(std::sync::Mutex<Option<(Arc<Surfaces>, Drawing)>>);

impl Kept {
    /// [`draw`], of the model and at the view `d` always has here, its lines made again only for another picture.
    pub(super) fn draw(&self, d: &mut Drawing, m: &Model, id: Id, img: &Image) {
        let Some(of) = img.surfaces() else { return };
        let mut kept = self.0.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        if !kept.as_ref().is_some_and(|(k, _)| Arc::ptr_eq(k, of)) {
            *kept = lines(d, m, id, img).map(|under| (Arc::clone(of), under));
        }
        if let Some((_, under)) = &*kept {
            d.put_under(under);
        }
    }
}

/// How square to the view pattern `p`, `k` px to its unit, must lie for its lines to stand apart: the cosine of the angle.
fn least_square(p: &crate::fills::FillPattern, k: f64) -> f64 {
    let (mut lo, mut hi) = (0.0, 1.0);
    for _ in 0..16 {
        let mid = (lo + hi) / 2.0;
        if p.legible(k * mid) { hi = mid } else { lo = mid }
    }
    hi
}

/// What [`draw`] puts under `d`.
fn lines(d: &Drawing, m: &Model, id: Id, img: &Image) -> Option<Drawing> {
    let surfaces = img.surfaces()?;
    let (cam, _) = section_camera(m, id, d.view)?;
    let (back, ..) = cam.axes();
    let size = (f64::from(d.view.width), f64::from(d.view.height));
    let mut under = Drawing::new(d.view);
    (under.k, under.paper, under.detail, under.weights) = (d.k, d.paper, d.detail, d.weights);
    let materials: Vec<&Material> = m.materials.values().collect();
    for (at, s) in surfaces.list.iter().enumerate() {
        let of = m.elements.get(s.owner);
        let (laid, window) = match of {
            Some(Element::Wall(w)) if w.arc != 0.0 => {
                let Some(r) = Round::of(m, w, &s.tris) else { continue };
                let window = r.window(&s.tris, &cam);
                (Laid::Round(r), window)
            }
            _ => {
                let start = if let Some(Element::Wall(w)) = of { told(m, w, &s.tris) } else { Told::default() };
                let Some(f) = Frame::of(&s.tris, matches!(of, Some(Element::Roof(_))), start) else { continue };
                let window = window(&f, &cam);
                (Laid::Flat(f), window)
            }
        };
        let Some(window) = window else { continue };
        let x = materials.get(s.material as usize);
        let style = d.pattern_styles.get(&s.owner).map(|[projection, _]| projection);
        let colour = |c: Option<[u8; 3]>| c.map_or(FAINT, |[r, g, b]| Rgb(r, g, b));
        // Behind, then in front, each the view's own where it overrides it.
        let layers = [
            match style.and_then(|s| s.background.as_ref()) {
                Some(l) => l.pattern.as_ref().map(|p| (p, colour(Some(l.color)))),
                None => x.and_then(|x| x.surface_background.as_ref()).and_then(|b| Some((b.fill.as_ref()?, colour(b.color)))),
            },
            match style.and_then(|s| s.foreground.as_ref()) {
                Some(l) => l.pattern.as_ref().map(|p| (p, colour(Some(l.color)))),
                None => x.and_then(|x| Some((x.surface_pattern.as_ref()?, colour(x.surface_color)))),
            },
        ];
        let tris: Vec<[P2; 3]> = s.tris.iter().map(|t| t.map(|p| laid.flat(p))).collect();
        let rings = crate::component_geometry::boundary(&tris);
        let square = match &laid {
            Laid::Flat(f) => dot(f.normal, back),
            Laid::Round(_) => 1.0,
        };
        let seen = |x: f64, y: f64| {
            let (x, y) = (x / size.0, y / size.1);
            match () {
                _ if img.surface_at(x, y) == Some(at as u32) => Seen::Face,
                _ if img.element_at(x, y) == Some(s.owner) => Seen::Element,
                _ => Seen::Other,
            }
        };
        under.owner = Some(s.owner);
        under.part = Part::Pattern;
        for (pattern, color) in layers.into_iter().flatten() {
            let Some(p) = m.fill_patterns.get(pattern).filter(|p| !p.is_solid()) else { continue };
            let on_paper = sheet::DENSITY * f64::from(d.paper) / d.view.scale;
            let k = match p.target {
                crate::fills::Target::Drafting => on_paper,
                crate::fills::Target::Model => 1.0,
            };
            if !p.legible(k * d.view.scale * square) {
                continue;
            }
            // Round a curved wall, how square to the view its lines still stand apart, and how near points keep a line within a
            // quarter pixel of where it curves.
            let least = if matches!(laid, Laid::Round(_)) { least_square(p, k * d.view.scale) } else { 0.0 };
            // A tile's solid shapes as their outlines: what is hidden is found along lines.
            let shown = p.at_scale(on_paper);
            let ready = crate::fills::Ready::new(&shown, k, CURVE_STRAY / d.view.scale, true);
            let left = MAX_LINES.saturating_sub(under.prims.len());
            let Some(drawn) = ready.drawn(&rings, window, left, (P2(0.0, 0.0), laid.angle())) else {
                let scattered = p.tile.as_ref().is_some_and(|t| t.scatter().is_some());
                let note = format!(
                    "{} {}'s surface pattern {pattern} {} for this view at this scale and is left out: zoom in, or space {} wider",
                    m.elements.get(s.owner).map_or("element", Element::category),
                    s.owner,
                    if scattered { "has too many drawings" } else { "is too fine" },
                    if scattered { "them" } else { "its lines" }
                );
                if under.notes.len() < 32 {
                    under.notes.push(note);
                }
                continue;
            };
            for mark in joined(drawn) {
                let crate::fills::Drawn::Line { mut pts, closed, pen, color: own } = mark else { continue };
                if closed && let Some(first) = pts.first().copied() {
                    pts.push(first);
                }
                let paths = match &laid {
                    Laid::Flat(f) => vec![pts.into_iter().map(|q| f.at(q)).collect()],
                    Laid::Round(r) => r.bent(&pts, (2.0 / (r.radius * d.view.scale)).sqrt().clamp(0.005, 0.1), least, back),
                };
                for path in paths {
                    let pts: Vec<(f64, f64)> = path
                        .into_iter()
                        .map(|p| {
                            let (x, y, _) = cam.project(p);
                            (x, y)
                        })
                        .collect();
                    for line in stretches(&pts, size, seen) {
                        under.stroke(line, pen.unwrap_or(Pen::FINE), own.map_or(color, |c| colour(Some(c))), None, false);
                    }
                }
            }
        }
    }
    Some(under)
}
