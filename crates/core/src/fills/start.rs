//! Where a wall's surface patterns start, when it says so itself (`pattern_start`), and lining one up in an elevation
//! ([`align`]). A face without a start of its own has its pattern start at the project's zero, so that walls in line share
//! their joints and courses run level round a building.
//!
//! A start is measured as the wall's doors and windows are, along it from its start end and up from its base, so a joint put
//! on a window's jamb is still there after the wall is moved, stretched or turned round.

use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};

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

impl Start {
    fn told(self) -> Option<Start> {
        (self != Start::default()).then_some(self)
    }
}

/// Where the pattern on each side of a wall starts.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Starts {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub exterior: Option<Start>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub interior: Option<Start>,
}

impl Starts {
    pub fn is_none(&self) -> bool {
        self.exterior.is_none() && self.interior.is_none()
    }

    pub fn of(&self, side: Side) -> Option<Start> {
        match side {
            Side::Exterior => self.exterior,
            Side::Interior => self.interior,
        }
    }

    pub fn set(&mut self, side: Side, at: Start) {
        let at = at.told();
        match side {
            Side::Exterior => self.exterior = at,
            Side::Interior => self.interior = at,
        }
    }

    /// Its ways along, `f` of what they were.
    fn along(self, f: impl Fn(f64) -> f64) -> Starts {
        let of = |s: Option<Start>| s.map(|Start(along, up)| Start(along.map(|a| micron(P2(f(a), 0.0)).0), up));
        Starts { exterior: of(self.exterior), interior: of(self.interior) }
    }

    /// Of the wall run back the other way, `length` long: flipped, its finishes changing places and their patterns with them, or
    /// its mirror image.
    pub fn reversed(self, length: f64) -> Starts {
        self.along(|a| length - a)
    }

    /// Of a wall that starts `by` further along the same line.
    pub fn from(self, by: f64) -> Starts {
        self.along(|a| a - by)
    }

    /// Of the wall `k` times as long.
    pub fn longer(self, k: f64) -> Starts {
        self.along(|a| a * k)
    }

    /// Of a wall whose base came up `by` under courses that stay.
    fn over(self, by: f64) -> Starts {
        let of = |s: Option<Start>| s.map(|Start(along, up)| Start(along, up.map(|u| micron(P2(0.0, u - by)).1)));
        Starts { exterior: of(self.exterior), interior: of(self.interior) }
    }

    pub fn check(&self, who: &str) -> Result<(), String> {
        let told = [self.exterior, self.interior].into_iter().flatten().flat_map(|s| [s.0, s.1]).flatten();
        if told.into_iter().all(|x| x.is_finite() && x.abs() <= MAX_COORD) {
            return Ok(());
        }
        Err(format!("{who}: `pattern_start` is [along the wall, up from its base] for a side, numbers within {MAX_COORD} mm"))
    }
}

/// Starts read, null being none.
pub(crate) fn or_none<'de, D: serde::Deserializer<'de>>(d: D) -> Result<Starts, D::Error> {
    Ok(Option::deserialize(d)?.unwrap_or_default())
}

/// Where the project's zero, which a pattern starts at unless told, is on wall `w` as [`Starts`] measures it.
fn unset(m: &Model, w: &Wall) -> P2 {
    P2(-(w.end - w.start).unit().dot(w.start), -m.own_base(w))
}

/// After a command: the starts of each wall whose start end or whose base alone it moved, where they were on the building, as
/// its doors and windows are kept. A wall moved or raised whole takes them along. (A curved one's are along its arc, and
/// stay where they are on it.)
pub(crate) fn keep(s: &mut Session, before: &Model) {
    let Changed::Ids(ids) = s.model.elements.changed_since(&before.elements) else { return };
    let kept: Vec<(Id, Starts)> = ids
        .into_iter()
        .filter_map(|id| {
            let (old, now) = (before.wall(id)?, s.model.wall(id)?);
            let mut starts = now.pattern_start;
            if starts.is_none() || old.pattern_start != starts {
                return None;
            }
            if old.arc == 0.0 && now.arc == 0.0 && old.end == now.end && old.start != now.start {
                starts = starts.from((now.start - old.start).dot((now.end - now.start).unit()));
            }
            let (was, is) = (before.own_base(old), s.model.own_base(now));
            if (was - is).abs() > 1e-6 && (before.top_z(old) - s.model.top_z(now)).abs() < 1e-6 {
                starts = starts.over(is - was);
            }
            (starts != now.pattern_start).then_some((id, starts))
        })
        .collect();
    for (id, starts) in kept {
        if let Some(Element::Wall(w)) = s.model_mut().elements.get_mut(id) {
            w.pattern_start = starts;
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
        return Err(format!("wall {id} is slanted: its pattern starts where `pattern_start` says"));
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

/// What lining a pattern up did: each wall, its side and where its pattern now starts.
pub type Aligned = Vec<(Id, Side, Start)>;

/// Where the pattern that section or elevation `view` shows of wall `id` starts once its line `line` passes through `to`, all in
/// the view's terms (along its line, and up). A level line moves the pattern up or down alone, and an upright one along. With
/// `joined` a level line sets the height on every face that shows this pattern of every wall touching this one ([`touching`]), as a
/// mason runs the courses through.
pub fn align(m: &Model, view: Id, id: Id, line: (P2, P2), to: P2, joined: bool) -> Result<Aligned, String> {
    let (side, across) = seen(m, view, id, (line.0.0 + line.1.0) / 2.0)?;
    let (Some(w), Some(plane)) = (m.wall(id), DrawingPlane::of(m, view)) else { return Err(format!("no wall {id}")) };
    let pattern =
        crate::render::surface_pattern(m, id, side).ok_or_else(|| format!("wall {id}'s {} shows no pattern of lines here", side.name()))?;
    if m.fill_patterns.get(pattern).and_then(|p| p.tile.as_ref()).is_some_and(|t| t.rings().is_some()) {
        return Err("this pattern goes round in rings, which start at the middle of what they fill".into());
    }
    if ![line.0, line.1, to].iter().all(|p| p.is_finite()) || line.0.dist(line.1) < TOL {
        return Err("a line of no length, or no number, can't be lined up".into());
    }
    let from = plane.project([w.start.0, w.start.1, m.own_base(w)]);
    let on_wall = |p: P2| P2((p.0 - from.0) / across, p.1 - from.1);
    let (a, b, to) = (on_wall(line.0), on_wall(line.1), on_wall(to));
    let out = (b - a).unit().perp();
    let was = w.pattern_start.of(side).unwrap_or_default();
    let zero = unset(m, w);
    let now = micron(P2(was.0.unwrap_or(zero.0), was.1.unwrap_or(zero.1)) + out * (to - a).dot(out));
    let across = |q: P2, r: P2| geom::parallel(a, b, q, r);
    let (level, upright) = (across(P2(0.0, 0.0), P2(1.0, 0.0)), across(P2(0.0, 0.0), P2(0.0, 1.0)));
    if !level && w.arc != 0.0 {
        return Err(format!("wall {id} is curved: a level line of its pattern can be lined up here, and `pattern_start` moves the rest"));
    }
    if !level {
        return Ok(vec![(id, side, Start(Some(now.0), if upright { was.1 } else { Some(now.1) }))]);
    }
    if !joined {
        return Ok(vec![(id, side, Start(was.0, Some(now.1)))]);
    }
    let height = m.own_base(w) + now.1;
    let mut set = Vec::new();
    for id in touching(m, id) {
        let Some(w) = m.wall(id) else { continue };
        for side in [Side::Exterior, Side::Interior] {
            if crate::render::surface_pattern(m, id, side) == Some(pattern) {
                let along = w.pattern_start.of(side).and_then(|s| s.0);
                set.push((id, side, Start(along, Some(micron(P2(0.0, height - m.own_base(w))).1))));
            }
        }
    }
    Ok(set)
}

#[cfg(test)]
mod tests;
