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

    fn other(self) -> Side {
        match self {
            Side::Exterior => Side::Interior,
            Side::Interior => Side::Exterior,
        }
    }
}

/// Where the pattern on each side of a wall starts: mm along the wall from its start end, and up from its base.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Starts {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub exterior: Option<P2>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub interior: Option<P2>,
}

impl Starts {
    pub fn is_none(&self) -> bool {
        self.exterior.is_none() && self.interior.is_none()
    }

    pub fn of(&self, side: Side) -> Option<P2> {
        match side {
            Side::Exterior => self.exterior,
            Side::Interior => self.interior,
        }
    }

    pub fn set(&mut self, side: Side, at: Option<P2>) {
        match side {
            Side::Exterior => self.exterior = at,
            Side::Interior => self.interior = at,
        }
    }

    fn map(self, f: impl Fn(P2) -> P2) -> Starts {
        Starts { exterior: self.exterior.map(&f), interior: self.interior.map(&f) }
    }

    /// Of the wall run back the other way, `length` long: turned over, so its sides change names, or its mirror image.
    pub fn reversed(self, length: f64, turned_over: bool) -> Starts {
        let s = self.map(|q| micron(P2(length - q.0, q.1)));
        if turned_over { Starts { exterior: s.interior, interior: s.exterior } } else { s }
    }

    /// Of a wall that starts `by` further along the same line.
    pub fn from(self, by: f64) -> Starts {
        self.map(|q| micron(P2(q.0 - by, q.1)))
    }

    /// Of the wall `k` times as long.
    pub fn longer(self, k: f64) -> Starts {
        self.map(|q| micron(P2(q.0 * k, q.1)))
    }

    pub fn check(&self, who: &str) -> Result<(), String> {
        if [self.exterior, self.interior].into_iter().flatten().all(|q| [q.0, q.1].iter().all(|x| x.is_finite() && x.abs() <= MAX_COORD)) {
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

/// After a command: the start of each wall it stretched by its start end, where it was on the building, as its doors and
/// windows are kept.
pub(crate) fn keep(s: &mut Session, before: &Model) {
    let Changed::Ids(ids) = s.model.elements.changed_since(&before.elements) else { return };
    let stretched: Vec<(Id, f64)> = ids
        .into_iter()
        .filter_map(|id| {
            let (old, now) = (before.wall(id)?, s.model.wall(id)?);
            let told = old.pattern_start != now.pattern_start || now.pattern_start.is_none();
            if told || old.arc != 0.0 || now.arc != 0.0 || old.end != now.end || old.start == now.start {
                return None;
            }
            Some((id, (now.start - old.start).dot((now.end - now.start).unit())))
        })
        .collect();
    for (id, by) in stretched {
        if let Some(Element::Wall(w)) = s.model_mut().elements.get_mut(id) {
            w.pattern_start = w.pattern_start.from(by);
        }
    }
}

/// The walls whose side carries `side` of wall `id` on round corners, end to end at heights they share, and which side of each
/// it is, `id` itself first: as far as the pattern named `pattern` goes on.
fn round(m: &Model, id: Id, side: Side, pattern: &str) -> Vec<(Id, Side)> {
    let mut out = vec![(id, side)];
    let mut seen = BTreeSet::from([id]);
    let mut at = 0;
    while let Some(&(id, side)) = out.get(at) {
        at += 1;
        let Some(w) = m.wall(id).filter(|w| w.join) else { continue };
        let (lo, hi) = (m.base_z(w), m.top_z(w));
        for (p, ends_here) in [(w.start, false), (w.end, true)] {
            for next in m.lookup().walls_near_at(&[([p.0, p.1, p.0, p.1], lo, hi)], TOL) {
                let Some(n) = m.wall(next).filter(|n| n.join && !seen.contains(&next)) else { continue };
                let starts_here = n.start.dist(p) <= TOL;
                if !(starts_here || n.end.dist(p) <= TOL) || m.base_z(n) >= hi - TOL || m.top_z(n) <= lo + TOL {
                    continue;
                }
                // One that runs on the same way round has the same sides; one drawn to meet it head on, the others.
                let theirs = if starts_here == ends_here { side } else { side.other() };
                if crate::render::surface_pattern(m, next, theirs) == Some(pattern) {
                    seen.insert(next);
                    out.push((next, theirs));
                }
            }
        }
    }
    out
}

/// The side of straight, upright wall `w` that section or elevation `view` sees, and how far across the view a mm along the wall
/// goes: where along and up on the wall a point of the view is, by [`on_wall`].
fn seen(m: &Model, view: Id, id: Id) -> Result<(Side, f64), String> {
    let w = m.wall(id).ok_or_else(|| format!("{} is no wall; in an elevation a wall's pattern is lined up", m.shown(id)))?;
    if w.arc != 0.0 || w.slant != 0.0 {
        return Err(format!("wall {id} is curved or slanted: its pattern starts where `pattern_start` says"));
    }
    let plane = DrawingPlane::of(m, view).filter(|p| p.up[2] == 1.0).ok_or("`view` is a section or an elevation")?;
    let across = (w.end - w.start).unit().dot(P2(plane.right[0], plane.right[1]));
    if across.abs() < 0.17 {
        return Err(format!("wall {id} runs nearly away from this view, which shows none of its pattern"));
    }
    // The exterior is to a wall's left: whoever stands there sees it run to the left.
    Ok((if across < 0.0 { Side::Exterior } else { Side::Interior }, across))
}

/// What lining a pattern up did: each wall, its side and where its pattern now starts.
pub type Aligned = Vec<(Id, Side, P2)>;

/// Where the pattern that section or elevation `view` shows of wall `id` starts once its line `line` passes through `to`, all in
/// the view's terms (along its line, and up). With `joined` and a level line, the walls that carry the pattern on round the
/// building have theirs at the same height, so their courses still meet at the corners.
pub fn align(m: &Model, view: Id, id: Id, line: (P2, P2), to: P2, joined: bool) -> Result<Aligned, String> {
    let (side, across) = seen(m, view, id)?;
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
    let start = micron(w.pattern_start.of(side).unwrap_or_else(|| unset(m, w)) + out * (to - a).dot(out));
    let level = geom::parallel(a, b, P2(0.0, 0.0), P2(1.0, 0.0));
    if !(joined && level) {
        return Ok(vec![(id, side, start)]);
    }
    let height = m.own_base(w) + start.1;
    let one = |(id, side): (Id, Side)| {
        let w = m.wall(id)?;
        Some((id, side, P2(w.pattern_start.of(side).unwrap_or_else(|| micron(unset(m, w))).0, height - m.own_base(w))))
    };
    Ok(round(m, id, side, pattern).into_iter().filter_map(one).collect())
}

#[cfg(test)]
mod tests;
