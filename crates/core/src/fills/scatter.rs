//! A drawn tile scattered: gravel, sand, planting, the stones in concrete ([`Scatter`]). Its marks are a few drawings; the plane
//! is a grid of squares, and each square holds one of them, strayed from its middle, turned and sized by numbers worked out from
//! the square's own place in the grid ([`numbers`]). Nothing is remembered from one square to the next, so every view draws a
//! square alike, a pan costs nothing, an outline that changes moves no stone, and two areas side by side share one field.
//!
//! [`strewn`] draws it over an area, one drawing whole before the next, each kept, left out or cut as a grid's marks are
//! ([`Cutter`]).

use std::ops::Range;

use serde::{Deserialize, Serialize};

use super::MAX_WORK;
use super::tile::{Cutter, Drawn, EAST, Flat, Lies, MAX_POINTS_DRAWN, Mark, Near, Place, Repeat, Tile, extent, inside_edges, meets};
use crate::curves::Curve;
use crate::geom::{self, P2};

/// The most a drawing may be sized up or down by, a part of its size.
pub const MAX_SIZE: f64 = 0.9;
/// How many squares across a drawing may be: more, and each lies over dozens.
pub const MAX_ACROSS: f64 = 4.0;

/// How a tile's drawings are scattered. Its lengths are its pattern's.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Scatter {
    /// How far apart the drawings stand on average: the side of the squares that hold one each.
    pub spacing: f64,
    /// How far a drawing may stray in its square, 0 (its middle in the square's, a plain grid) to 1 (anywhere in it).
    #[serde(default = "loose")]
    pub loose: f64,
    /// How far a drawing may be turned, degrees either way, 0 (upright) to 180 (any way round).
    #[serde(default = "turn")]
    pub turn: f64,
    /// How much bigger or smaller a drawing may be, a part of its size, 0 to [`MAX_SIZE`]: 0.3, from 0.7 to 1.3 times it.
    #[serde(default = "size")]
    pub size: f64,
    /// Another number, another arrangement.
    #[serde(default, skip_serializing_if = "zero")]
    pub seed: u32,
    /// How many of the tile's marks, in order, each drawing is; none given, they are all one.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub each: Vec<u32>,
    #[serde(default, skip_serializing_if = "Edge::cuts")]
    pub edge: Edge,
}

/// What becomes of a drawing the area's edge runs through.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Edge {
    /// Cut there, as gravel is.
    #[default]
    Cut,
    /// Drawn whole where its middle is in the area, over the edge too, and else left out: no half shrubs.
    Whole,
}

impl Edge {
    fn cuts(&self) -> bool {
        *self == Edge::Cut
    }
}

fn loose() -> f64 {
    0.8
}

fn turn() -> f64 {
    180.0
}

fn size() -> f64 {
    0.3
}

fn zero(n: &u32) -> bool {
    *n == 0
}

/// One of a scattered tile's drawings: which marks it is, its middle, which it turns about, and how far it reaches from there.
#[derive(Clone, Debug, PartialEq)]
pub struct Drawing {
    pub marks: Range<usize>,
    pub middle: P2,
    pub radius: f64,
}

impl Scatter {
    /// As a drawn tile is scattered unless told otherwise, `spacing` apart.
    pub fn new(spacing: f64, each: Vec<u32>) -> Scatter {
        Scatter { spacing, loose: loose(), turn: turn(), size: size(), seed: 0, each, edge: Edge::Cut }
    }

    pub fn scaled(&self, k: f64) -> Scatter {
        Scatter { spacing: self.spacing * k, ..self.clone() }
    }

    /// Which of `marks` marks are each drawing.
    fn parts(&self, marks: usize) -> Vec<Range<usize>> {
        if self.each.is_empty() {
            return std::iter::once(0..marks).collect();
        }
        let mut from = 0usize;
        let part = |n: &u32| {
            let to = from.saturating_add(*n as usize).min(marks);
            let part = from..to;
            from = to;
            part
        };
        self.each.iter().map(part).collect()
    }

    /// The drawings `marks` are.
    pub fn drawings(&self, marks: &[Mark]) -> Vec<Drawing> {
        let drawing = |part: Range<usize>| {
            let pts: Vec<P2> = marks.get(part.clone()).unwrap_or_default().iter().flat_map(Mark::curves).flat_map(Curve::points).collect();
            let (lo, hi) = extent(&pts);
            let middle = (lo + hi) * 0.5;
            Drawing { marks: part, middle, radius: pts.iter().map(|q| q.dist(middle)).fold(0.0, f64::max) }
        };
        self.parts(marks.len()).into_iter().map(drawing).collect()
    }

    /// An error saying what to fix, its spacing and its `marks` marks themselves aside.
    pub fn check(&self, who: &str, marks: usize) -> Result<(), String> {
        for (x, most, what) in [
            (self.loose, 1.0, "`loose`, how far a drawing may stray in its square,"),
            (self.turn, 180.0, "`turn`, how far a drawing may be turned either way, degrees,"),
            (self.size, MAX_SIZE, "`size`, how much bigger or smaller a drawing may be, a part of it,"),
        ] {
            if !(0.0..=most).contains(&x) {
                return Err(format!("{who}: the scatter's {what} is 0 to {most}"));
            }
        }
        let sum = self.each.iter().fold(0usize, |n, x| n.saturating_add(*x as usize));
        if !self.each.is_empty() && (sum != marks || self.each.contains(&0)) {
            return Err(format!(
                "{who}: the scatter's `each` is how many marks each drawing has, one or more, {marks} between them (the tile's marks); it adds up to {sum}"
            ));
        }
        Ok(())
    }

    /// Where the drawing in square `(i, j)` stands, how it is turned, radians, and sized, and which of `drawings` it is.
    fn at(&self, i: f64, j: f64, drawings: usize) -> (P2, f64, f64, usize) {
        let [x, y, turned, sized, which] = numbers(i as i64, j as i64, self.seed);
        // Out of 2^53, all a float holds: 0 to under 1.
        let part = |n: u64| (n >> 11) as f64 / (1u64 << 53) as f64;
        let off = |n: u64| 0.5 + self.loose * (part(n) - 0.5);
        let either = |n: u64| 2.0 * part(n) - 1.0;
        let which = ((u128::from(which) * drawings as u128) >> 64) as usize;
        (P2(i + off(x), j + off(y)) * self.spacing, (self.turn * either(turned)).to_radians(), 1.0 + self.size * either(sized), which)
    }
}

/// Sebastiano Vigna's splitmix64, which is in the public domain: each number to another, no pattern of the first left in it.
fn splitmix64(x: u64) -> u64 {
    let z = x.wrapping_add(0x9E37_79B9_7F4A_7C15);
    let z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    let z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

/// What square `(i, j)` of arrangement `seed` is drawn by: the same on every machine, and every version, or people's gravel would
/// move.
fn numbers(i: i64, j: i64, seed: u32) -> [u64; 5] {
    let square = splitmix64(i as u64 ^ splitmix64(j as u64 ^ splitmix64(u64::from(seed))));
    [0u64, 1, 2, 3, 4].map(|k| splitmix64(square.wrapping_add(k)))
}

/// The starter Gravel: stones in outline, no two sides alike, mm on paper.
pub(super) fn gravel() -> Tile {
    let stones: [&[(f64, f64)]; 4] = [
        &[(0.0, 0.3), (0.5, 0.0), (1.2, 0.1), (1.5, 0.6), (1.1, 1.0), (0.4, 0.9)],
        &[(0.0, 0.4), (0.4, 0.0), (0.9, 0.2), (0.9, 0.7), (0.4, 0.8)],
        &[(0.0, 0.2), (0.3, 0.0), (0.6, 0.2), (0.4, 0.5), (0.1, 0.5)],
        &[(0.0, 0.5), (0.2, 0.1), (0.8, 0.0), (1.2, 0.3), (1.0, 0.8), (0.5, 0.9)],
    ];
    let marks = stones.iter().enumerate().map(|(i, stone)| {
        let points = stone.iter().map(|(x, y)| P2(*x + 2.0 * i as f64, *y)).collect();
        Mark::Line { curve: Curve::Poly { points, arcs: Vec::new(), closed: true }, pen: None, color: None }
    });
    Tile { marks: marks.collect(), repeat: Repeat::Scatter(Scatter { loose: 0.7, ..Scatter::new(1.9, vec![1; 4]) }) }
}

/// The starter Planting: shrubs as a planting plan shows them, mm in the building: a crown of scallops round its stem, a rosette
/// of leaves, and a small round one.
pub(super) fn planting() -> Tile {
    let line = |curve| Mark::Line { curve, pen: None, color: None };
    let round = |c: P2, r: f64, n: u32| {
        (0..n).map(move |k| (f64::from(k) * std::f64::consts::TAU / f64::from(n)).sin_cos()).map(move |(y, x)| c + P2(x, y) * r)
    };
    let (crown, rosette, small) = (P2(400.0, 400.0), P2(1200.0, 400.0), P2(1900.0, 400.0));
    let mut marks = vec![
        line(Curve::Poly { points: round(crown, 330.0, 9).collect(), arcs: vec![110.0; 9], closed: true }),
        line(Curve::Circle { centre: crown, radius: 25.0 }),
    ];
    // Its leaves reach the stem's edge, not its middle, where they'd run together into a blot.
    let leaves = round(rosette, 40.0, 11).zip(round(rosette, 260.0, 11));
    marks.extend(leaves.map(|(a, b)| line(Curve::line(a, b))));
    marks.push(line(Curve::Circle { centre: small, radius: 170.0 }));
    marks.push(line(Curve::Circle { centre: small, radius: 20.0 }));
    let of = Scatter { loose: 0.6, size: 0.25, edge: Edge::Whole, ..Scatter::new(800.0, vec![2, 11, 2]) };
    Tile { marks, repeat: Repeat::Scatter(of) }
}

/// `drawings`, whose marks among `marks` lie round their middles, scattered as `of` says over the area inside `rings`: see
/// [`super::Ready::drawn`].
pub(super) fn strewn(
    of: &Scatter,
    drawings: &[Drawing],
    marks: &[Flat],
    rings: &[Vec<P2>],
    window: (P2, P2),
    max: usize,
) -> Option<Vec<Drawn>> {
    let mut out: Vec<Drawn> = Vec::new();
    let (lo, hi) = extent(rings.iter().flatten());
    let (lo, hi) = (P2(lo.0.max(window.0.0), lo.1.max(window.0.1)), P2(hi.0.min(window.1.0), hi.1.min(window.1.1)));
    let good = of.spacing.is_finite() && of.spacing > 0.0;
    if !(lo.0 < hi.0 && lo.1 < hi.1 && good) || drawings.is_empty() {
        return Some(out);
    }
    // The squares whose drawings may reach the area, strayed as far, and as big, as they come.
    let reach = drawings.iter().map(|d| d.radius).fold(0.0, f64::max) * (1.0 + of.size);
    let squares = |lo: f64, hi: f64| {
        let first = ((lo - reach) / of.spacing - 0.5 - of.loose * 0.5).ceil();
        (first, ((hi + reach) / of.spacing - 0.5 + of.loose * 0.5).floor())
    };
    let ((i0, i1), (j0, j1)) = (squares(lo.0, hi.0), squares(lo.1, hi.1));
    let edges: Vec<(P2, P2)> = rings.iter().flat_map(|r| geom::ring_edges(r)).collect();
    // Counted before any is drawn, so that too dense a pattern costs nothing: every edge is tried against every row of squares,
    // and a square only against the edges that reach its row.
    let rows = (j1 - j0 + 1.0).max(0.0);
    let count = rows * ((i1 - i0 + 1.0).max(0.0) + edges.len() as f64);
    if !count.is_finite() || count > MAX_WORK as f64 {
        return None;
    }
    let mut work = count as usize;
    let lying = |near: &[(P2, P2)], (a, b): (P2, P2), q: P2| {
        #[cfg(test)]
        super::done(near.len());
        if a.0 > hi.0 || b.0 < lo.0 || a.1 > hi.1 || b.1 < lo.1 {
            Lies::Outside
        } else if of.edge == Edge::Cut && near.iter().any(|e| meets(*e, a, b)) {
            Lies::Cut
        } else if inside_edges(near, q) {
            Lies::Inside
        } else {
            Lies::Outside
        }
    };
    let cutter = Cutter::new(rings, (lo, hi));
    let mut points = 0usize;
    let mut j = j0;
    while j <= j1 {
        // As high and as low as a drawing of this row reaches, a hair over: its box is rounded on its own.
        let (middle, half) = ((j + 0.5) * of.spacing, of.loose * 0.5 * of.spacing + reach * (1.0 + 1e-9));
        let row = |(a, b): &(P2, P2)| a.1.max(b.1) >= middle - half && a.1.min(b.1) <= middle + half;
        let near: Vec<(P2, P2)> = edges.iter().copied().filter(row).collect();
        let mut i = i0;
        while i <= i1 {
            let (at, turned, size, which) = of.at(i, j, drawings.len());
            i += 1.0;
            let Some(d) = drawings.get(which) else { continue };
            let r = P2(d.radius, d.radius) * size;
            work = work.saturating_add(near.len());
            let whole = lying(&near, (at - r, at + r), at);
            if work > MAX_WORK {
                return None;
            }
            if whole == Lies::Outside {
                continue;
            }
            let place = Place { turn: Some(turned.sin_cos()), size, off: at };
            let had = out.len();
            for f in marks.get(d.marks.clone()).unwrap_or_default() {
                let mut lies = whole;
                let corners = [f.lo, P2(f.hi.0, f.lo.1), f.hi, P2(f.lo.0, f.hi.1)].map(|q| place.to(q));
                let around = extent(&corners);
                if whole == Lies::Cut {
                    work = work.saturating_add(near.len());
                    lies = lying(&near, around, (around.0 + around.1) * 0.5);
                }
                match lies {
                    Lies::Inside => out.push(f.what.clone().map(|q| place.to(q))),
                    Lies::Cut => cutter.cut_near(f, place, around, Some(Near { edges: &near, way: EAST }), &mut work, &mut out)?,
                    Lies::Outside => {}
                }
            }
            points = points.saturating_add(out.iter().skip(had).map(Drawn::points).sum());
            if out.len() > max || points > MAX_POINTS_DRAWN || work > MAX_WORK {
                return None;
            }
        }
        j += 1.0;
    }
    Some(out)
}

/// Which of `marks` go together as one drawing: those that touch, within `near`, or lie one inside another. The marks with each
/// drawing's side by side, in the order they came, and how many each is.
pub(super) fn drawings_of(marks: Vec<Mark>, near: f64) -> (Vec<Mark>, Vec<u32>) {
    struct Shape {
        lines: Vec<Vec<P2>>,
        edges: Vec<(P2, P2)>,
        /// Which of its lines are closed: what lies in one is in it.
        rings: bool,
        lo: P2,
        hi: P2,
    }
    let shape = |m: &Mark| {
        let lines: Vec<Vec<P2>> = m.curves().iter().map(Curve::points).collect();
        let (lo, hi) = extent(lines.iter().flatten());
        let edges = lines.iter().flat_map(|l| l.iter().copied().zip(l.iter().copied().skip(1))).collect();
        Shape { rings: m.curves().iter().all(Curve::is_closed), lines, edges, lo, hi }
    };
    let shapes: Vec<Shape> = marks.iter().map(shape).collect();
    // The first mark of the drawing each is in.
    let mut first: Vec<usize> = (0..marks.len()).collect();
    let touch = |a: &Shape, b: &Shape| {
        let far = P2(near, near);
        let apart = |lo: P2, hi: P2, c: P2, d: P2| lo.0 > d.0 || hi.0 < c.0 || lo.1 > d.1 || hi.1 < c.1;
        if apart(a.lo - far, a.hi + far, b.lo, b.hi) {
            return false;
        }
        let holds = |a: &Shape, b: &Shape| {
            a.rings && b.lines.first().and_then(|l| l.first()).is_some_and(|q| a.lines.iter().any(|r| geom::contains(r, *q)))
        };
        holds(a, b) || holds(b, a) || {
            a.edges.iter().any(|&(p, q)| {
                let (lo, hi) = extent(&[p, q]);
                let (lo, hi) = (lo - far, hi + far);
                b.edges.iter().any(|o| meets(*o, lo, hi) && close((p, q), *o, near))
            })
        }
    };
    for (i, a) in shapes.iter().enumerate() {
        for (j, b) in shapes.iter().enumerate().take(i) {
            let of = |k: usize| first.get(k).copied().unwrap_or(k);
            let (x, y) = (of(i), of(j));
            if x != y && touch(a, b) {
                let (low, high) = (x.min(y), x.max(y));
                first.iter_mut().filter(|f| **f == high).for_each(|f| *f = low);
            }
        }
    }
    let mut each: std::collections::BTreeMap<usize, u32> = std::collections::BTreeMap::new();
    for f in &first {
        *each.entry(*f).or_default() += 1;
    }
    let mut all: Vec<(usize, Mark)> = first.into_iter().zip(marks).collect();
    all.sort_by_key(|(f, _)| *f);
    (all.into_iter().map(|(_, m)| m).collect(), each.into_values().collect())
}

/// Whether two straight pieces cross, or come within `near` of each other.
fn close((a, b): (P2, P2), (c, d): (P2, P2), near: f64) -> bool {
    let from = |q: P2, a: P2, b: P2| {
        let v = b - a;
        let t = if v.dot(v) > 0.0 { ((q - a).dot(v) / v.dot(v)).clamp(0.0, 1.0) } else { 0.0 };
        q.dist(a + v * t)
    };
    let across = |a: P2, b: P2, c: P2, d: P2| ((b - a).cross(c - a) > 0.0) != ((b - a).cross(d - a) > 0.0);
    (across(a, b, c, d) && across(c, d, a, b)) || [from(a, c, d), from(b, c, d), from(c, a, b), from(d, a, b)].iter().any(|x| *x <= near)
}

#[cfg(test)]
mod tests;
