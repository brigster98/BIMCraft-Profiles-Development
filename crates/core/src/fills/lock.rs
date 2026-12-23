//! A pattern locked to what it was lined up with ([`PatternLock`]): the siding on a dormer's side that keeps to the slope of the roof
//! it stands on, whatever pitch that roof is given. The pattern follows its reference; the reference never follows the pattern.
//!
//! The lock holds how the pattern lies on its reference's line: how far it is turned from it, and how far across it the pattern
//! starts. On a wall's side that line is where the reference's plane meets the side: a roof's slope, a level, a window's head or jamb.
//! After each command [`by_hand`] ends the locks of the patterns it moved itself, and [`keep`] lays the others again.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use super::start::{Side, SidePattern, Start, half_turn};
use crate::commands::micron;
use crate::engine::Session;
use crate::geom::P2;
use crate::ids::Changed;
use crate::model::{Element, Face, Guid, Id, Line, MAX_COORD, Model, Reference, TOL, Wall};
use crate::walls;

/// How far from where its lock has it a pattern may lie, mm and degrees: numbers are kept to a micron.
const SLACK: f64 = 0.02;

/// What a pattern is locked to, and how it lies on that.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PatternLock {
    /// The line: an element's, as a dimension names it, or a roof's slope, `edge` being the footprint's edge it rises from.
    pub to: Reference,
    /// Degrees counter-clockwise from the line to the pattern.
    #[serde(default, skip_serializing_if = "zero")]
    pub turned: f64,
    /// How far across the line the pattern starts, mm.
    #[serde(default, skip_serializing_if = "zero")]
    pub across: f64,
}

fn zero(x: &f64) -> bool {
    *x == 0.0
}

impl PatternLock {
    pub fn check(&self, who: &str) -> Result<(), String> {
        let ok = self.turned.is_finite() && self.turned.abs() <= 360.0 && self.across.is_finite() && self.across.abs() <= 10.0 * MAX_COORD;
        if !ok {
            return Err(format!("{who}: its pattern's lock is `turned` -360 to 360 degrees and `across` mm within the model's limits"));
        }
        if self.to.link.is_some() || self.to.point.is_some() {
            return Err(format!("{who}: its pattern is locked to a line of an element of this project"));
        }
        Ok(())
    }
}

/// Which of an element's patterns: that of a wall's side, or the one that lies in plan on a region, a floor or a toposolid.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Place {
    Side(Side),
    Plan,
}

/// A reference's line as a pattern is laid: a point of it, its way, and which way across it counts. On a wall's side, across to the
/// right of whoever looks at it from the wall's start end, and up from the wall's base.
#[derive(Clone, Copy, Debug)]
struct Laid {
    at: P2,
    way: P2,
    out: P2,
}

impl Laid {
    fn angle(&self) -> f64 {
        self.way.1.atan2(self.way.0).to_degrees()
    }

    fn across(&self, p: P2) -> f64 {
        (p - self.at).dot(self.out)
    }
}

/// The places of element `e` that have a pattern to lock.
pub fn places(e: &Element) -> &'static [Place] {
    match e {
        Element::Wall(_) => &[Place::Side(Side::Exterior), Place::Side(Side::Interior)],
        Element::FilledRegion(_) | Element::Floor(_) | Element::Toposolid(_) => &[Place::Plan],
        _ => &[],
    }
}

/// The lock of the pattern `at` on `e`.
pub fn of(e: &Element, at: Place) -> Option<&PatternLock> {
    match (e, at) {
        (Element::Wall(w), Place::Side(Side::Exterior)) => w.surface_patterns.exterior.lock.as_ref(),
        (Element::Wall(w), Place::Side(Side::Interior)) => w.surface_patterns.interior.lock.as_ref(),
        (Element::FilledRegion(r), Place::Plan) => r.pattern_lock.as_ref(),
        (Element::Floor(f), Place::Plan) => f.pattern_lock.as_ref(),
        (Element::Toposolid(t), Place::Plan) => t.pattern_lock.as_ref(),
        _ => None,
    }
}

/// [`of`], to change: none where `e` has no such pattern.
pub(crate) fn of_mut(e: &mut Element, at: Place) -> Option<&mut Option<PatternLock>> {
    match (e, at) {
        (Element::Wall(w), Place::Side(Side::Exterior)) => Some(&mut w.surface_patterns.exterior.lock),
        (Element::Wall(w), Place::Side(Side::Interior)) => Some(&mut w.surface_patterns.interior.lock),
        (Element::FilledRegion(r), Place::Plan) => Some(&mut r.pattern_lock),
        (Element::Floor(f), Place::Plan) => Some(&mut f.pattern_lock),
        (Element::Toposolid(t), Place::Plan) => Some(&mut t.pattern_lock),
        _ => None,
    }
}

/// Whether a pattern of `e` is locked.
pub(crate) fn locked(e: &Element) -> bool {
    places(e).iter().any(|at| of(e, *at).is_some())
}

/// Of `e`, a copy: the locks to what `copy` has a copy of, on that copy; the others gone, as a copy elsewhere isn't on the line.
pub(crate) fn copied(e: &mut Element, copy: impl Fn(&Guid) -> Option<Guid>) {
    for at in places(e) {
        if let Some(lock) = of_mut(e, *at) {
            *lock = lock.and_then(|l| Some(PatternLock { to: Reference { id: copy(&l.to.id)?, ..l.to }, ..l }));
        }
    }
}

/// Where the pattern `at` on `e` starts, and its angle, in the terms its reference is laid in.
fn lies(m: &Model, e: &Element, at: Place) -> Option<(P2, f64)> {
    match (e, at) {
        (Element::Wall(w), Place::Side(side)) => {
            let is = w.surface_patterns.of(side);
            let zero = super::start::unset(m, w);
            Some((P2(way(side) * is.start.0.unwrap_or(zero.0), is.start.1.unwrap_or(zero.1)), is.angle))
        }
        (Element::FilledRegion(r), Place::Plan) => Some((r.pattern_origin, r.pattern_angle)),
        (Element::Floor(f), Place::Plan) => Some((f.pattern_origin, f.pattern_angle)),
        (Element::Toposolid(t), Place::Plan) => Some((t.pattern_origin, t.pattern_angle)),
        _ => None,
    }
}

/// Whoever looks at a wall's exterior sees it run to the left.
fn way(side: Side) -> f64 {
    if side == Side::Exterior { -1.0 } else { 1.0 }
}

/// The plane reference `r` stands in: a point of it, and square to it.
fn plane(m: &Model, r: &Reference) -> Result<([f64; 3], [f64; 3]), String> {
    let e = m.elements.get(r.id).ok_or("it is locked to an element that is gone")?;
    let what = || format!("{} {}", e.category(), m.shown(r.id));
    match (e, r.face) {
        (Element::Roof(roof), Face::Edge(k)) => {
            let faces = m.roof_faces_by_edge(roof)?;
            let (_, (_, p)) =
                faces.into_iter().find(|(edge, _)| *edge == k as usize).ok_or_else(|| format!("{} has no slope from edge {k}", what()))?;
            Ok(([0.0, 0.0, p.z + m.roof_rise(roof, &p)], [-p.g.0, -p.g.1, 1.0]))
        }
        (Element::Roof(_), _) => Err(format!("{}: name a slope of it by its footprint's edge, `face: {{edge}}`", what())),
        (Element::Level(l), Face::Centre) => Ok(([0.0, 0.0, l.elevation], [0.0, 0.0, 1.0])),
        (_, Face::Top | Face::Bottom) => {
            let (_, (low, high)) =
                crate::drawing_plane::extent(m, r.id, e).ok_or_else(|| format!("{} has no level top or bottom", what()))?;
            Ok(([0.0, 0.0, if r.face == Face::Top { high } else { low }], [0.0, 0.0, 1.0]))
        }
        _ => {
            let (a, b) = m.reference_line(r)?;
            let out = (b - a).unit().perp();
            Ok(([a.0, a.1, 0.0], [out.0, out.1, 0.0]))
        }
    }
}

/// Reference `r` as the pattern `at` on element `id` is laid on it.
fn laid(m: &Model, id: Id, at: Place, r: &Reference) -> Result<Laid, String> {
    if r.link.is_some() || r.point.is_some() {
        return Err("a pattern is locked to a line of an element of this project".into());
    }
    let e = m.elements.get(id).ok_or_else(|| format!("no element {id}"))?;
    let of_view = |e: &Element| if let Element::DetailLine(l) = e { Some(l.view) } else { None };
    // A detail line is one view's: only what is drawn in that view goes by it.
    if let Some(view) = m.elements.get(r.id).and_then(of_view)
        && !matches!(e, Element::FilledRegion(x) if x.view == view)
    {
        return Err("a detail line belongs to one view, so only a filled region of that view is locked to it".into());
    }
    let laid = match (e, at) {
        (Element::Wall(w), Place::Side(side)) => on_side(m, w, side, plane(m, r)?).ok_or_else(|| {
            if w.arc != 0.0 || w.slant != 0.0 {
                format!("wall {id} is curved or slanted: its pattern can't be locked")
            } else {
                format!("{} runs along wall {id}'s side and never meets it", m.shown(r.id))
            }
        })?,
        (Element::Wall(_), Place::Plan) => return Err(format!("wall {id}'s patterns are on its sides: say which, `side`")),
        (_, Place::Side(_)) => return Err(format!("{id} is no wall")),
        (_, Place::Plan) => {
            let (a, b) = m.reference_line(r)?;
            let way = (b - a).unit();
            Laid { at: a, way, out: way.perp() }
        }
    };
    let ok = [laid.at, laid.way, laid.out].iter().all(|p| p.is_finite()) && laid.way.dot(laid.way) > 0.5;
    ok.then_some(laid).ok_or_else(|| format!("{} gives no line there", m.shown(r.id)))
}

/// Where the plane through `p` square to `n` meets `side` of straight upright wall `w`.
fn on_side(m: &Model, w: &Wall, side: Side, (p, n): ([f64; 3], [f64; 3])) -> Option<Laid> {
    if w.arc != 0.0 || w.slant != 0.0 {
        return None;
    }
    let (exterior, interior) = walls::faces(m, w);
    let start = walls::Axis::of(w).at(0.0, if side == Side::Exterior { exterior } else { interior });
    let along = P2(n[0], n[1]).dot((w.end - w.start).unit()) * way(side);
    let across = along.hypot(n[2]);
    if !(across > 1e-9 && across.is_finite()) {
        return None;
    }
    // Every point of the side is `along * x + n[2] * y = far`.
    let far = (0..3).map(|i| n[i] * (p[i] - [start.0, start.1, m.own_base(w)][i])).sum::<f64>() / across;
    let out = P2(along / across, n[2] / across);
    // Up is out, but of an upright line, whose out goes with what it is of and so is the same from either side.
    let (out, far) = if out.1 < -1e-9 { (out * -1.0, -far) } else { (out, far) };
    let way = P2(out.1, -out.0);
    let way = if way.0.abs() < 1e-9 { P2(0.0, 1.0) } else { way };
    Some(Laid { at: out * far, way, out })
}

/// The pattern `at` on element `id` locked to `to` as it lies now.
pub fn lock(m: &Model, id: Id, at: Place, to: Reference) -> Result<PatternLock, String> {
    let e = m.elements.get(id).ok_or_else(|| format!("no element {id}"))?;
    if at == Place::Plan && (super::along::of(m, id).is_some() || super::rings::center_of(m, id).is_some()) {
        return Err(format!("{id}'s pattern follows a line or goes round in rings: it isn't laid by its lines"));
    }
    let on = laid(m, id, at, &to)?;
    let (start, angle) = lies(m, e, at).ok_or_else(|| format!("{id} has no pattern to lock"))?;
    Ok(PatternLock { to, turned: half_turn(angle - on.angle()), across: micron(P2(on.across(start), 0.0)).0 })
}

/// The line of element `id` that `line` in plan lies along, as a reference.
pub fn along(m: &Model, id: Id, line: Line) -> Option<Reference> {
    let (u, len) = ((line.1 - line.0).unit(), line.0.dist(line.1));
    let on = |l: Line| len > TOL && l.0.dist(l.1) > TOL && [l.0, l.1].iter().all(|q| (*q - line.0).cross(u).abs() <= TOL);
    m.reference_lines(id).into_iter().find(|(r, l)| r.point.is_none() && on(*l)).map(|(r, _)| r)
}

/// The pattern `at` on element `id` where `lock` has it: turned to its line, then as near where it started as its distance across
/// lets it be, so its joints stay where they were as well as they can.
fn relaid(m: &Model, id: Id, at: Place, lock: &PatternLock) -> Result<(P2, f64), String> {
    let on = laid(m, id, at, &lock.to)?;
    let e = m.elements.get(id).ok_or_else(|| format!("no element {id}"))?;
    let (start, now) = lies(m, e, at).ok_or_else(|| format!("{id} has no pattern"))?;
    let angle = on.angle() + lock.turned;
    // A line runs both ways: the way that turns the pattern least.
    let angle = if half_turn(angle - now).abs() > 90.0 + SLACK { angle + 180.0 } else { angle };
    Ok((micron(start - on.out * (on.across(start) - lock.across)), half_turn(angle)))
}

/// Whether two angles are the same but for noise.
fn same(a: f64, b: f64) -> bool {
    half_turn(a - b).abs() < SLACK
}

/// The elements whose patterns are locked.
fn holders(m: &Model) -> Vec<Id> {
    m.lookup().pattern_locked().collect()
}

/// After a command, before anything follows it: a lock ends where all the command changed of its element was the pattern, and the
/// pattern no longer lies as the lock has it. Slid along its line, it still does.
pub(crate) fn by_hand(s: &mut Session, before: &Model) {
    let Changed::Ids(ids) = s.model.elements.changed_since(&before.elements) else { return };
    let mut ended = Vec::new();
    for id in ids {
        let m = &*s.model;
        let (Some(was), Some(now)) = (before.elements.get(id), m.elements.get(id)) else { continue };
        for at in places(now) {
            let Some(lock) = of(now, *at).filter(|l| of(was, *at) == Some(l)) else { continue };
            let (Some(a), Some(b)) = (lies(before, was, *at), lies(m, now, *at)) else { continue };
            if (a == b) || !only_patterns(was, now) {
                continue;
            }
            let kept = relaid(m, id, *at, lock).is_ok_and(|(start, angle)| start.dist(b.0) < SLACK && same(angle, b.1));
            if !kept {
                ended.push((id, *at));
            }
        }
    }
    end(s, &ended);
}

/// Whether `now` is `was` but for how its patterns lie.
fn only_patterns(was: &Element, now: &Element) -> bool {
    let mut now = now.clone();
    match (&mut now, was) {
        (Element::Wall(n), Element::Wall(w)) => n.surface_patterns = w.surface_patterns,
        (Element::FilledRegion(n), Element::FilledRegion(w)) => {
            (n.pattern_origin, n.pattern_angle) = (w.pattern_origin, w.pattern_angle);
        }
        (Element::Floor(n), Element::Floor(w)) => (n.pattern_origin, n.pattern_angle) = (w.pattern_origin, w.pattern_angle),
        (Element::Toposolid(n), Element::Toposolid(w)) => (n.pattern_origin, n.pattern_angle) = (w.pattern_origin, w.pattern_angle),
        _ => return false,
    }
    now == *was
}

fn end(s: &mut Session, ended: &[(Id, Place)]) {
    for (id, at) in ended {
        if let Some(lock) = s.model_mut().elements.get_mut(*id).and_then(|e| of_mut(e, *at)) {
            *lock = None;
        }
    }
}

/// After a command and all that follows it: each locked pattern laid again on its line, wherever that is now. A lock whose line is
/// gone (its element deleted, the slope made a gable) ends, the pattern staying as it lies. A roof the command changed the footprint
/// of has its edges numbered again ([`crate::fascia::remap_edges`], `redrawn` where the command gave the outline again).
pub(crate) fn keep(s: &mut Session, before: &Model, redrawn: bool) {
    let ids = holders(&s.model);
    if ids.is_empty() || std::ptr::eq(&*s.model, before) {
        return;
    }
    let mut edges: BTreeMap<(Guid, u32), Option<u32>> = BTreeMap::new();
    let mut set: Vec<(Id, Place, Option<PatternLock>, Option<(P2, f64)>)> = Vec::new();
    for id in ids {
        let m = &*s.model;
        let Some(e) = m.elements.get(id) else { continue };
        for at in places(e) {
            let Some(lock) = of(e, *at).copied() else { continue };
            let mut to = Some(lock);
            if let Face::Edge(k) = lock.to.face
                && before.elements.get(id).and_then(|e| of(e, *at)).is_some_and(|was| was.to == lock.to)
                && let (Some(Element::Roof(old)), Some(Element::Roof(now))) = (before.elements.get(lock.to.id), m.elements.get(lock.to.id))
                && (old.boundary != now.boundary || old.courtyards != now.courtyards)
            {
                let k = *edges
                    .entry((lock.to.id, k))
                    .or_insert_with(|| crate::fascia::remap_edges(old, now, &[k as usize], redrawn).first().map(|k| *k as u32));
                to = k.map(|k| PatternLock { to: Reference { face: Face::Edge(k), ..lock.to }, ..lock });
            }
            let put = to.and_then(|l| relaid(m, id, *at, &l).ok());
            let to = to.filter(|_| put.is_some());
            let moved = put.filter(|(start, angle)| lies(m, e, *at).is_none_or(|(p, a)| start.dist(p) >= SLACK || !same(*angle, a)));
            if to != Some(lock) || moved.is_some() {
                set.push((id, *at, to, moved));
            }
        }
    }
    for (id, at, to, moved) in set {
        let zero = s.model.wall(id).map(|w| super::start::unset(&s.model, w));
        let Some(e) = s.model_mut().elements.get_mut(id) else { continue };
        if let Some(lock) = of_mut(e, at) {
            *lock = to;
        }
        let Some((start, angle)) = moved else { continue };
        match (e, at) {
            (Element::Wall(w), Place::Side(side)) => {
                let was = w.surface_patterns.of(side);
                let along = way(side) * start.0;
                // What it doesn't move goes on from the project's zero, if it did.
                let still = |told: Option<f64>, zero: Option<f64>, now: f64| {
                    if told.is_none() && same(angle, was.angle) && zero.is_some_and(|z| (z - now).abs() < SLACK) { None } else { Some(now) }
                };
                let start = Start(still(was.start.0, zero.map(|z| z.0), along), still(was.start.1, zero.map(|z| z.1), start.1));
                w.surface_patterns.set(side, SidePattern { start, angle, lock: to });
            }
            (Element::FilledRegion(r), _) => (r.pattern_origin, r.pattern_angle) = (start, angle),
            (Element::Floor(f), _) => (f.pattern_origin, f.pattern_angle) = (start, angle),
            (Element::Toposolid(t), _) => (t.pattern_origin, t.pattern_angle) = (start, angle),
            _ => {}
        }
    }
}

/// `v`, a command's reply, saying which patterns the command unlocked, and from what: `unlocked`, `{id, side?, from}`.
pub(crate) fn say_unlocked(mut v: Value, m: &Model, before: &Model) -> Value {
    let mut out = Vec::new();
    for id in holders(before) {
        let (Some(was), Some(now)) = (before.elements.get(id), m.elements.get(id)) else { continue };
        for at in places(was) {
            let Some(lock) = of(was, *at).filter(|_| of(now, *at).is_none()) else { continue };
            let mut one = json!({"id": id, "from": before.elements.id(lock.to.id)});
            if let Place::Side(side) = at {
                one["side"] = json!(side);
            }
            out.push(one);
        }
    }
    if let (false, Some(o)) = (out.is_empty(), v.as_object_mut()) {
        o.insert("unlocked".into(), json!(out));
    }
    v
}

#[cfg(test)]
mod tests;
