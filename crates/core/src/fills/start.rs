//! Where a wall's surface patterns start, and how far they are turned, when it says so itself (`surface_patterns`), and lining one up in an elevation
//! ([`align`]). A face without a start of its own has its pattern start at the project's zero, so that walls in line share
//! their joints and courses run level round a building.
//!
//! A start is measured as the wall's doors and windows are, along it from its start end and up from its base, so a joint put
//! on a window's jamb is still there after the wall is moved, stretched or turned round.

use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};

use super::lock::PatternLock;
use crate::commands::micron;
use crate::drawing_plane::DrawingPlane;
use crate::engine::Session;
use crate::geom::{self, P2};
use crate::ids::Changed;
use crate::model::{Element, Id, MAX_COORD, Model, TOL, Wall};
use crate::walls;

/// A side of a wall.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Side {
    Exterior,
    Interior,
}

impl Side {
    pub fn name(self) -> &'static str {
        match self {
            Side::Exterior => "exterior",
            Side::Interior => "interior",
        }
    }
}

/// Where a pattern starts on a side of a wall: mm along the wall from its start end, and up from its base, `[along, up]`. Either
/// may be null, the project's zero there: a bed joint lined up says nothing of the head joints.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Start(pub Option<f64>, pub Option<f64>);

/// How the pattern on a side of a wall lies there: where it starts, and how far it is turned about that point, degrees
/// counter-clockwise as whoever looks at that side sees it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct SidePattern {
    #[serde(skip_serializing_if = "is_default")]
    pub start: Start,
    #[serde(skip_serializing_if = "is_default")]
    pub angle: f64,
    /// What it is locked to, and follows.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lock: Option<PatternLock>,
}

/// How the pattern on each side of a wall lies.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct SidePatterns {
    #[serde(deserialize_with = "or_none", skip_serializing_if = "is_default")]
    pub exterior: SidePattern,
    #[serde(deserialize_with = "or_none", skip_serializing_if = "is_default")]
    pub interior: SidePattern,
}

fn is_default<T: Default + PartialEq>(x: &T) -> bool {
    *x == T::default()
}

impl SidePatterns {
    pub fn is_none(&self) -> bool {
        is_default(self)
    }

    pub fn of(&self, side: Side) -> SidePattern {
        match side {
            Side::Exterior => self.exterior,
            Side::Interior => self.interior,
        }
    }

    pub fn set(&mut self, side: Side, to: SidePattern) {
        match side {
            Side::Exterior => self.exterior = to,
            Side::Interior => self.interior = to,
        }
    }

    fn each(self, f: impl Fn(SidePattern) -> SidePattern) -> SidePatterns {
        SidePatterns { exterior: f(self.exterior), interior: f(self.interior) }
    }

    /// Its ways along, `f` of what they were.
    fn along(self, f: impl Fn(f64) -> f64) -> SidePatterns {
        self.each(|s| SidePattern { start: Start(s.start.0.map(|a| micron(P2(f(a), 0.0)).0), s.start.1), ..s })
    }

    /// Of the wall run back the other way, `length` long: flipped, its finishes changing places and their patterns with them, or
    /// its mirror image. Either way a side is then seen from behind where it was, so what climbed to the right climbs to the left,
    /// and siding laid along a roof's slope still lies along it.
    pub fn reversed(self, length: f64) -> SidePatterns {
        self.along(|a| length - a).each(|s| SidePattern {
            angle: 0.0 - s.angle,
            lock: s.lock.map(|l| PatternLock { turned: 0.0 - l.turned, ..l }),
            ..s
        })
    }

    /// Of a wall that starts `by` further along the same line.
    pub fn from(self, by: f64) -> SidePatterns {
        self.along(|a| a - by)
    }

    /// Of the wall `k` times as long.
    pub fn longer(self, k: f64) -> SidePatterns {
        self.along(|a| a * k)
    }

    /// Of a wall whose base came up `by` under courses that stay.
    fn over(self, by: f64) -> SidePatterns {
        self.each(|s| SidePattern { start: Start(s.start.0, s.start.1.map(|u| micron(P2(0.0, u - by)).1)), ..s })
    }

    pub fn check(&self, who: &str) -> Result<(), String> {
        for s in [self.exterior, self.interior] {
            if ![s.start.0, s.start.1].into_iter().flatten().all(|x| x.is_finite() && x.abs() <= MAX_COORD) {
                return Err(format!(
                    "{who}: a side's `start` in `surface_patterns` is [along the wall, up from its base], numbers within {MAX_COORD} mm"
                ));
            }
            if !(s.angle.is_finite() && s.angle.abs() <= 360.0) {
                return Err(format!("{who}: a side's `angle` in `surface_patterns` is degrees between -360 and 360"));
            }
            s.lock.map_or(Ok(()), |l| l.check(who))?;
        }
        Ok(())
    }
}

/// What may be null read, null being none of it.
pub(crate) fn or_none<'de, D: serde::Deserializer<'de>, T: Default + Deserialize<'de>>(d: D) -> Result<T, D::Error> {
    Ok(Option::deserialize(d)?.unwrap_or_default())
}

/// Where the project's zero, which a pattern starts at unless told, is on wall `w` as a [`Start`] measures it.
pub(super) fn unset(m: &Model, w: &Wall) -> P2 {
    P2(-(w.end - w.start).unit().dot(w.start), -m.own_base(w))
}

/// After a command: the starts of each wall whose start end or whose base alone it moved, where they were on the building, as
/// its doors and windows are kept. A wall moved or raised whole takes them along. (A curved one's are along its arc, and
/// stay where they are on it.)
pub(crate) fn keep(s: &mut Session, before: &Model) {
    let Changed::Ids(ids) = s.model.elements.changed_since(&before.elements) else { return };
    let kept: Vec<(Id, SidePatterns)> = ids
        .into_iter()
        .filter_map(|id| {
            let (old, now) = (before.wall(id)?, s.model.wall(id)?);
            let mut starts = now.surface_patterns;
            if starts.is_none() || old.surface_patterns != starts {
                return None;
            }
            if old.arc == 0.0 && now.arc == 0.0 && old.end == now.end && old.start != now.start {
                starts = starts.from((now.start - old.start).dot((now.end - now.start).unit()));
            }
            let (was, is) = (before.own_base(old), s.model.own_base(now));
            if (was - is).abs() > 1e-6 && (before.top_z(old) - s.model.top_z(now)).abs() < 1e-6 {
                starts = starts.over(is - was);
            }
            (starts != now.surface_patterns).then_some((id, starts))
        })
        .collect();
    for (id, starts) in kept {
        if let Some(Element::Wall(w)) = s.model_mut().elements.get_mut(id) {
            w.surface_patterns = starts;
        }
    }
}

/// Wall `id` and those that touch it, themselves or through others: end to end, butting, side by side, above or below.
fn touching(m: &Model, id: Id) -> Vec<Id> {
    let thickest = m.types.wall.values().map(|t| t.thickness).fold(0.0, f64::max);
    let mut out = vec![id];
    let mut seen = BTreeSet::from([id]);
    let mut at = 0;
    while let Some(&id) = out.get(at) {
        at += 1;
        let Some(w) = m.wall(id) else { continue };
        let (line, thick) = (walls::centre_line(m, id), m.thickness(w));
        let (lo, hi) = (m.base_z(w) - TOL, m.top_z(w) + TOL);
        let over = |of: fn(&P2) -> f64, start: f64, pick: fn(f64, f64) -> f64| line.iter().map(of).fold(start, pick);
        let at_most = [over(|p| p.0, f64::NEG_INFINITY, f64::max), over(|p| p.1, f64::NEG_INFINITY, f64::max)];
        let at_least = [over(|p| p.0, f64::INFINITY, f64::min), over(|p| p.1, f64::INFINITY, f64::min)];
        let near = [at_least[0], at_least[1], at_most[0], at_most[1]];
        for next in m.lookup().walls_near_at(&[(near, lo, hi)], thick + thickest) {
            let Some(n) = m.wall(next).filter(|_| !seen.contains(&next)) else { continue };
            let reach = (thick + m.thickness(n)) / 2.0 + TOL;
            if m.base_z(n) <= hi && m.top_z(n) >= lo && nearer(&line, &walls::centre_line(m, next), reach) {
                seen.insert(next);
                out.push(next);
            }
        }
    }
    out
}

/// Whether two lines come within `reach` of each other.
fn nearer(a: &[P2], b: &[P2], reach: f64) -> bool {
    let near = |p: P2, l: &[P2]| l.windows(2).any(|s| geom::dist_to_segment(p, s[0], s[1]) <= reach);
    let crosses = || a.windows(2).any(|s| b.windows(2).any(|t| geom::crossing(s[0], s[1], t[0], t[1]).is_some()));
    a.iter().any(|p| near(*p, b)) || b.iter().any(|p| near(*p, a)) || crosses()
}

/// The side of upright wall `id` that section or elevation `view` sees `at` across it, and how far across the view a mm along the
/// wall goes there. Of a curved wall that crosses it twice, the nearer.
fn seen(m: &Model, view: Id, id: Id, at: f64) -> Result<(Side, f64), String> {
    let w = m.wall(id).ok_or_else(|| format!("{} is no wall; in an elevation a wall's pattern is lined up", m.shown(id)))?;
    if w.slant != 0.0 {
        return Err(format!("wall {id} is slanted: its pattern starts where `surface_patterns` says"));
    }
    let plane = DrawingPlane::of(m, view).filter(|p| p.up[2] == 1.0).ok_or("`view` is a section or an elevation")?;
    let right = P2(plane.right[0], plane.right[1]);
    let axis = walls::Axis::of(w);
    let mut along = axis.tangent(0.0);
    if axis.arc().is_some() {
        // Away from whoever looks is to the left of the view's right.
        let place = |s: f64| (plane.project([axis.at(s, 0.0).0, axis.at(s, 0.0).1, 0.0]).0 - at, axis.at(s, 0.0).dot(right.perp()));
        let stations = axis.stations(0.0, axis.length());
        let nearest = (stations.iter().zip(stations.iter().skip(1)))
            .map(|(a, b)| ((a + b) / 2.0, place(*a), place(*b)))
            .filter(|(_, a, b)| a.0.min(b.0) <= 0.0 && a.0.max(b.0) >= 0.0)
            .min_by(|(_, a, b), (_, c, d)| (a.1 + b.1).total_cmp(&(c.1 + d.1)));
        along = nearest.map(|(s, ..)| axis.tangent(s)).ok_or_else(|| format!("wall {id} isn't where that line is"))?;
    }
    let across = along.dot(right);
    if across.abs() < 0.17 {
        return Err(format!("wall {id} runs nearly away from this view there, which shows none of its pattern"));
    }
    // The exterior is to a wall's left: whoever stands there sees it run to the left.
    Ok((if across < 0.0 { Side::Exterior } else { Side::Interior }, across))
}

/// The side of straight upright wall `id` that section or elevation `view` sees.
pub fn side_seen(m: &Model, view: Id, id: Id) -> Result<Side, String> {
    if m.wall(id).is_some_and(|w| w.arc != 0.0) {
        return Err(format!("wall {id} is curved: say which side"));
    }
    seen(m, view, id, 0.0).map(|(side, _)| side)
}

/// What lining a pattern up did: each wall, its side and how its pattern now lies.
pub type Aligned = Vec<(Id, Side, SidePattern)>;

/// How the pattern that section or elevation `view` shows of wall `id` lies once its line `line` lies on the line `to`, all in the
/// view's terms (along its line, and up); `to` of one point twice, once it passes through that point as steep as it was. A line that
/// isn't as steep as `to` turns the whole pattern the short way, about the line's middle. A level line moves the pattern up or down
/// alone, and an upright one along. With `joined` a level line sets the height on every face that shows this pattern, turned as much,
/// of every wall touching this one ([`touching`]), as a mason runs the courses through; the
/// count is of the faces that show it turned otherwise, which stay.
pub fn align(m: &Model, view: Id, id: Id, line: (P2, P2), to: (P2, P2), joined: bool) -> Result<(Aligned, usize), String> {
    let (side, across) = seen(m, view, id, (line.0.0 + line.1.0) / 2.0)?;
    let (Some(w), Some(plane)) = (m.wall(id), DrawingPlane::of(m, view)) else { return Err(format!("no wall {id}")) };
    let pattern =
        crate::render::surface_pattern(m, id, side).ok_or_else(|| format!("wall {id}'s {} shows no pattern of lines here", side.name()))?;
    if m.fill_patterns.get(pattern).and_then(|p| p.tile.as_ref()).is_some_and(|t| t.rings().is_some()) {
        return Err("this pattern goes round in rings, which start at the middle of what they fill".into());
    }
    if ![line.0, line.1, to.0, to.1].iter().all(|p| p.is_finite()) || line.0.dist(line.1) < TOL {
        return Err("a line of no length, or no number, can't be lined up".into());
    }
    let from = plane.project([w.start.0, w.start.1, m.own_base(w)]);
    let on_wall = |p: P2| P2((p.0 - from.0) / across, p.1 - from.1);
    let (a, b, to) = (on_wall(line.0), on_wall(line.1), (on_wall(to.0), on_wall(to.1)));
    let was = w.surface_patterns.of(side);
    let zero = unset(m, w);
    let at = P2(was.start.0.unwrap_or(zero.0), was.start.1.unwrap_or(zero.1));
    let level = |a: P2, b: P2| geom::parallel(a, b, P2(0.0, 0.0), P2(1.0, 0.0));
    let curved = || {
        format!("wall {id} is curved: a level line of its pattern can be lined up here, and `surface_patterns` moves and turns the rest")
    };
    let (now, turn) = onto(at, (a, b), to);
    if turn != 0.0 {
        if w.arc != 0.0 {
            return Err(curved());
        }
        // Along the wall is to the left on its exterior.
        let turn = if side == Side::Exterior { -turn } else { turn };
        let is = SidePattern { start: Start(Some(now.0), Some(now.1)), angle: half_turn(was.angle + turn), ..was };
        return Ok((vec![(id, side, is)], 0));
    }
    if !level(a, b) {
        if w.arc != 0.0 {
            return Err(curved());
        }
        let upright = geom::parallel(a, b, P2(0.0, 0.0), P2(0.0, 1.0));
        let start = Start(Some(now.0), if upright { was.start.1 } else { Some(now.1) });
        return Ok((vec![(id, side, SidePattern { start, ..was })], 0));
    }
    if !joined {
        return Ok((vec![(id, side, SidePattern { start: Start(was.start.0, Some(now.1)), ..was })], 0));
    }
    let height = m.own_base(w) + now.1;
    let (mut set, mut skipped) = (Vec::new(), 0);
    for id in touching(m, id) {
        let Some(w) = m.wall(id) else { continue };
        for side in [Side::Exterior, Side::Interior] {
            let is = w.surface_patterns.of(side);
            if crate::render::surface_pattern(m, id, side) != Some(pattern) {
                continue;
            }
            if is.angle != was.angle {
                skipped += 1;
            } else {
                set.push((id, side, SidePattern { start: Start(is.start.0, Some(micron(P2(0.0, height - m.own_base(w))).1)), ..is }));
            }
        }
    }
    Ok((set, skipped))
}

/// Where a pattern that starts at `at` starts once its line `line` lies on the line `to`, and how far it is turned for that, degrees:
/// the short way, about the middle of `line`, then across `to` alone. Not turned where they run the same way, or where `to` is one
/// point twice.
pub(crate) fn onto(at: P2, line: (P2, P2), to: (P2, P2)) -> (P2, f64) {
    use std::f64::consts::{FRAC_PI_2, PI};
    let way = line.1 - line.0;
    if to.0.dist(to.1) < TOL || geom::parallel(line.0, line.1, to.0, to.1) {
        let out = way.unit().perp();
        return (micron(at + out * (to.0 - line.0).dot(out)), 0.0);
    }
    let onto = to.1 - to.0;
    let turn = (way.cross(onto).atan2(way.dot(onto)) + FRAC_PI_2).rem_euclid(PI) - FRAC_PI_2;
    let (about, (sin, cos)) = ((line.0 + line.1) * 0.5, turn.sin_cos());
    let (v, out) = (at - about, onto.unit().perp());
    let turned = about + P2(v.0 * cos - v.1 * sin, v.0 * sin + v.1 * cos);
    (micron(turned + out * (to.0 - about).dot(out)), turn.to_degrees())
}

/// `angle` degrees between half a turn either way, without float noise.
pub(crate) fn half_turn(angle: f64) -> f64 {
    let a = (angle + 180.0).rem_euclid(360.0) - 180.0;
    (a * 1e6).round() / 1e6 + 0.0
}

#[cfg(test)]
mod tests;
