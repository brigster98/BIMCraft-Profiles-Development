//! A pattern that follows a line: a soldier course round an elliptical arch, brick along a curved path ([`Along`]). The pattern
//! says how it repeats, the element it fills says where, so any pattern may follow a line, a PAT file's as well as a drawn one,
//! but one in rings, which goes round its own centre.
//!
//! [`followed`] draws it. The line as points is the [`Guide`]: `s` runs along it, and on straight past its ends; `n` out to its
//! left. The strip of `(s, n)` that covers the area is filled straight, as any area is, and what that draws bent back, each point
//! square to the line at its `s`. Where the line bends tighter than the pattern is deep the courses would run over each other, so
//! a point stays only if the line is no nearer to it than its own `n`: courses stop where they meet, as bricks cut at a mitre do.
//! At a corner each side owns the plan up to the line that halves the corner, inside it and out.

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use super::tile::{
    Cutter, Drawn, EAST, Flat, Lies, MAX_POINTS_DRAWN, MAX_THINNING, Near, Place, extent, inside_edges, meets, one, thinned,
};
use super::{MAX_WORK, Placed, Ready, Repeat};
use crate::curves::Curve;
use crate::geom::{self, P2};
use crate::ids::{Changed, Key};
use crate::model::{Element, Id, Model};

/// The most points a line to follow is drawn through.
pub const MAX_GUIDE: usize = 4000;
/// How sharp a turn is a corner, degrees: a curve's points turn 5 at most.
const CORNER: f64 = 10.0;
/// The sharpest corner that is mitred on its outside, degrees: past it the mitre runs out a long way, as a spike.
const SHARPEST: f64 = 150.0;
/// How many boxes the area is looked at in, to find what of the strip covers it, and how many steps the strip's edge has.
const BOXES: usize = 1024;
const STEPS: usize = 32;
/// The most that is looked at to tell how near the line is, over one area.
const MAX_LOOKS: usize = 40_000_000;

/// The line an element's patterns follow, and how they lie on it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Along {
    /// The line, in the terms of what it is on: along runs from its start, out is to its left.
    #[serde(with = "one")]
    pub curve: Curve,
    /// How far on from its start the pattern starts, and how far out.
    #[serde(default, skip_serializing_if = "super::at_origin")]
    pub offset: P2,
    /// How far the pattern is turned on it, degrees counter-clockwise.
    #[serde(default, skip_serializing_if = "zero")]
    pub angle: f64,
    /// Taken from the outline of the element itself, which it is to lie on: see [`Along::strayed`].
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub outline: bool,
}

fn zero(x: &f64) -> bool {
    *x == 0.0
}

impl Along {
    pub fn new(curve: Curve) -> Along {
        Along { curve, offset: P2(0.0, 0.0), angle: 0.0, outline: false }
    }

    /// The same line run the other way, the pattern then on its other side.
    pub fn reversed(&self) -> Along {
        Along { curve: self.curve.reversed(), ..self.clone() }
    }

    /// The same line run from its end nearer to `at`; one that closes, as it is.
    pub fn from_end(self, at: P2) -> Along {
        let other = !self.curve.is_closed() && self.curve.end().dist(at) < self.curve.start().dist(at);
        if other { self.reversed() } else { self }
    }

    /// With its line as `f` moves it: turned, moved or, with `mirror`, turned over, which keeps the pattern on the side it was on
    /// and starts it where it did.
    pub fn moved(&self, f: impl Fn(P2) -> P2, mirror: bool) -> Along {
        let curve = self.curve.map(f);
        if !mirror {
            return Along { curve, ..self.clone() };
        }
        let offset = P2(self.curve.length() - self.offset.0, self.offset.1);
        Along { curve: curve.reversed(), offset, angle: if self.angle == 0.0 { 0.0 } else { -self.angle }, outline: self.outline }
    }

    /// With its line `k` times as big about `about`, the pattern on it the same size.
    pub fn scaled(&self, about: P2, k: f64) -> Along {
        Along { curve: self.curve.scaled(about, k), offset: self.offset * k, ..self.clone() }
    }

    pub fn check(&self, who: &str) -> Result<(), String> {
        self.curve.check(who)?;
        if self.curve.drawn_len() > MAX_GUIDE {
            return Err(format!("{who} is drawn through more than {MAX_GUIDE} points; follow a simpler line"));
        }
        if !self.offset.is_finite() || self.offset.0.abs().max(self.offset.1.abs()) > crate::model::MAX_COORD {
            return Err(format!("{who}: its `offset` is [along, out], mm, up to {}", crate::model::MAX_COORD));
        }
        if !(-360.0..=360.0).contains(&self.angle) {
            return Err(format!("{who}: its `angle` is -360 to 360 degrees"));
        }
        if Guide::new(&self.curve, (P2(0.0, 0.0), P2(0.0, 0.0))).is_none() {
            return Err(format!("{who} has no length"));
        }
        Ok(())
    }

    /// Whether it was taken from the outline `rings` are and no longer lies on it, to a millimetre.
    pub fn strayed(&self, rings: &[Vec<P2>]) -> bool {
        self.outline
            && !self.curve.points().iter().all(|q| rings.iter().flat_map(|r| geom::ring_edges(r)).any(|(a, b)| from_piece(*q, a, b) <= 1.0))
    }
}

/// The line that the patterns on filled region, floor or toposolid `id` follow, if they do.
pub fn of(m: &Model, id: impl Key) -> Option<&Along> {
    match m.elements.get(id)? {
        Element::FilledRegion(r) => r.pattern_along.as_deref(),
        Element::Floor(f) => f.pattern_along.as_deref(),
        Element::Toposolid(t) => t.pattern_along.as_deref(),
        _ => None,
    }
}

/// The outlines of filled region, floor or toposolid `id`, its holes with them.
fn outlines(m: &Model, id: impl Key) -> Vec<Vec<P2>> {
    let all = |outer: &Vec<P2>, holes: &[Vec<P2>]| std::iter::once(outer).chain(holes).cloned().collect();
    match m.elements.get(id) {
        Some(Element::FilledRegion(r)) => crate::sketch::solve(&r.sketch)
            .map(|p| p.regions.iter().flat_map(|r| std::iter::once(&r.outer).chain(&r.holes)).cloned().collect())
            .unwrap_or_default(),
        Some(Element::Floor(f)) => all(&f.boundary, &f.openings),
        Some(Element::Toposolid(t)) => all(&t.boundary, &t.openings),
        _ => Vec::new(),
    }
}

/// Whether `id` is of a kind whose patterns may follow a line.
pub fn may_follow(m: &Model, id: impl Key) -> bool {
    matches!(m.elements.get(id), Some(Element::FilledRegion(_) | Element::Floor(_) | Element::Toposolid(_)))
}

/// Whether `id` has a pattern that a line would bend: not a solid fill, and not one in rings.
pub fn bends(m: &Model, id: impl Key) -> bool {
    let bends = |p: &super::FillPattern| p.tile.as_ref().map_or(!p.lines.is_empty(), |t| t.rings().is_none());
    super::rings::patterns(m, id).into_iter().flatten().filter_map(|n| m.fill_patterns.get(n)).any(bends)
}

/// A line for the patterns of `id` to follow, within `near` of `at`: an edge of its own outline as far as it runs without a
/// corner, or, nearer, one of the view's detail lines (`view` a filled region's own, else the plan's). It runs from its end nearer
/// to `at`, or, closed, as it was drawn. With the detail line it is, if it is one.
pub fn pick(m: &Model, id: Id, view: Option<Id>, at: P2, near: f64) -> Option<(Along, Option<Id>)> {
    let mut best: Option<(f64, (Along, Option<Id>))> = None;
    let mut nearer = |d: f64, of: (Along, Option<Id>)| {
        if d <= near && best.as_ref().is_none_or(|(b, _)| d < *b) {
            best = Some((d, of));
        }
    };
    if let Some(of) = edge(m, id, at) {
        nearer(of.curve.dist(at), (of, None));
    }
    let guid = match m.elements.get(id) {
        Some(Element::FilledRegion(r)) => Some(r.view),
        _ => view.map(|v| m.guid(v)),
    };
    for (line, e) in &m.elements {
        if let Element::DetailLine(l) = e
            && Some(l.view) == guid
        {
            nearer(l.curve.dist(at), (Along::new(l.curve.clone()), Some(*line)));
        }
    }
    best.map(|(_, (of, line))| (of.from_end(at), line))
}

/// The edge of the outline of `id` nearest to `at`: see [`pick`].
pub fn edge(m: &Model, id: Id, at: P2) -> Option<Along> {
    let away = |e: &(P2, P2)| from_piece(at, e.0, e.1);
    let mut best: Option<(f64, Vec<P2>)> = None;
    for ring in outlines(m, id) {
        let edges: Vec<(P2, P2)> = geom::ring_edges(&ring).filter(|(a, b)| a.dist(*b) > 1e-6).collect();
        let Some((i, e)) = edges.iter().enumerate().min_by(|a, b| away(a.1).total_cmp(&away(b.1))) else { continue };
        if best.as_ref().is_none_or(|(d, _)| away(e) < *d) {
            best = Some((away(e), smooth(&edges, i)));
        }
    }
    let mut points = best?.1;
    let closed = points.len() > 3 && points.first() == points.last();
    if closed {
        points.pop();
    }
    Some(Along { outline: true, ..Along::new(Curve::Poly { points, arcs: Vec::new(), closed }) }.from_end(at))
}

/// The edges of an outline that run into edge `i` and on from it with no corner between, as points.
fn smooth(edges: &[(P2, P2)], i: usize) -> Vec<P2> {
    let n = edges.len();
    let at = |k: usize| edges.get(k % n).copied().unwrap_or_default();
    let on = |a: (P2, P2), b: (P2, P2)| {
        let (u, v) = ((a.1 - a.0).unit(), (b.1 - b.0).unit());
        u.cross(v).atan2(u.dot(v)).abs() <= CORNER.to_radians()
    };
    let mut from = 0;
    while from < n - 1 && on(at(i + n - from - 1), at(i + n - from)) {
        from += 1;
    }
    // Smooth all round, it closes.
    let round = from == n - 1 && on(at(i), at(i + 1));
    let mut to = 0;
    while !round && from + to < n - 1 && on(at(i + to), at(i + to + 1)) {
        to += 1;
    }
    let first = i + n - from;
    std::iter::once(at(first).0).chain((first..=i + n + to).map(|k| at(k).1)).collect()
}

/// How far `q` is from the straight piece from `a` to `b`.
fn from_piece(q: P2, a: P2, b: P2) -> f64 {
    let v = b - a;
    let long = v.dot(v);
    let t = if long > 0.0 { ((q - a).dot(v) / long).clamp(0.0, 1.0) } else { 0.0 };
    q.dist(a + v * t)
}

/// How a run of pieces ends.
#[derive(Clone, Copy, Debug, PartialEq)]
enum End {
    /// On without an end, or round to where it starts.
    Open,
    /// At a corner: at `n` out, it reaches past by `n` times this.
    Corner(f64),
}

/// A straight piece of the line: where it starts and ends, and there which way, and how much longer, a step out is.
#[derive(Clone, Copy, Debug)]
struct Straight {
    a: P2,
    b: P2,
    s: f64,
    long: f64,
    out: (P2, P2),
}

impl Straight {
    fn along(&self) -> P2 {
        (self.b - self.a) * (1.0 / self.long)
    }
}

/// Pieces that turn too little from one to the next to be a corner.
struct Run {
    pieces: std::ops::Range<usize>,
    ends: (End, End),
}

/// A line to follow, over an area.
struct Guide {
    pieces: Vec<Straight>,
    runs: Vec<Run>,
    /// Its own length, if it closes.
    round: Option<f64>,
    /// The boxes round its pieces, two and two together: box `i`'s are `2 i` and `2 i + 1`, the pieces' own from `leaves` on.
    boxes: Vec<(P2, P2)>,
    leaves: usize,
}

impl Guide {
    /// `curve` run on straight past its ends, as far as it may be what is nearest to a point of the box `area`. None of no length.
    fn new(curve: &Curve, area: (P2, P2)) -> Option<Guide> {
        let mut pts: Vec<P2> = Vec::new();
        for q in curve.points() {
            if !q.is_finite() {
                return None;
            }
            if pts.last().is_none_or(|p| p.dist(q) > 1e-3) {
                pts.push(q);
            }
        }
        let (first, last) = (*pts.first()?, *pts.last()?);
        let closed = pts.len() > 3 && first.dist(last) <= 1e-2;
        if closed {
            pts.pop();
            pts.push(first);
        }
        if pts.len() < 2 {
            return None;
        }
        // The way it sets off and the way it comes in: the curve's own, not its first and last chords'.
        let way = |t: f64, chord: P2| {
            let (of, chord) = (curve.tangent(t).unit(), chord.unit());
            if of.is_finite() && of.dot(chord) > 0.9 { of } else { chord }
        };
        let ends = curve.domain();
        let ways = (way(ends.0, *pts.get(1)? - first), way(ends.1, last - *pts.get(pts.len().checked_sub(2)?)?));
        let mut s = 0.0;
        if !closed {
            let far = |q: P2| corners(area).iter().map(|c| c.dist(q)).fold(1.0, f64::max);
            pts.insert(0, first - ways.0 * far(first));
            pts.push(last + ways.1 * far(last));
            s = -far(first);
        }
        let mut pieces: Vec<Straight> = Vec::with_capacity(pts.len());
        for (a, b) in pts.iter().zip(pts.iter().skip(1)) {
            let (long, out) = (a.dist(*b), (*b - *a).unit().perp());
            pieces.push(Straight { a: *a, b: *b, s, long, out: (out, out) });
            s += long;
        }
        // Each point where two pieces meet: a corner, or a bend both lean into, or an end, square to the curve itself.
        let n = pieces.len();
        let mut runs = Vec::new();
        let (mut from, mut start) = (0, End::Open);
        let joints = if closed { n } else { n - 1 };
        let mut last_end = End::Open;
        for i in 0..joints {
            let j = (i + 1) % n;
            let (p, q) = (*pieces.get(i)?, *pieces.get(j)?);
            let (u, v) = (p.along(), q.along());
            let turn = u.cross(v).atan2(u.dot(v));
            if turn.abs() <= CORNER.to_radians() {
                let out = match i {
                    _ if closed => (p.out.1 + q.out.0).unit(),
                    0 => ways.0.perp(),
                    _ if j == n - 1 => ways.1.perp(),
                    _ => (p.out.1 + q.out.0).unit(),
                };
                pieces.get_mut(i)?.out.1 = out * (1.0 / out.dot(p.out.1));
                pieces.get_mut(j)?.out.0 = out * (1.0 / out.dot(q.out.0));
                continue;
            }
            let end = End::Corner(-(turn.clamp(-SHARPEST.to_radians(), SHARPEST.to_radians()) * 0.5).tan());
            if j == 0 {
                // The corner it closes at: the first run's start.
                last_end = end;
            } else {
                runs.push(Run { pieces: from..j, ends: (start, end) });
                (from, start) = (j, end);
            }
        }
        runs.push(Run { pieces: from..n, ends: (start, last_end) });
        if last_end != End::Open {
            runs.first_mut()?.ends.0 = last_end;
        }
        let leaves = n.next_power_of_two();
        let none = (P2(f64::INFINITY, f64::INFINITY), P2(f64::NEG_INFINITY, f64::NEG_INFINITY));
        let mut boxes = vec![none; leaves * 2];
        for (b, p) in boxes.iter_mut().skip(leaves).zip(&pieces) {
            *b = extent(&[p.a, p.b]);
        }
        for i in (1..leaves).rev() {
            let (a, b) = (*boxes.get(2 * i)?, *boxes.get(2 * i + 1)?);
            *boxes.get_mut(i)? = (P2(a.0.0.min(b.0.0), a.0.1.min(b.0.1)), P2(a.1.0.max(b.1.0), a.1.1.max(b.1.1)));
        }
        Some(Guide { pieces, runs, round: closed.then_some(s), boxes, leaves })
    }

    /// The pieces nearer to `q` than `near` says, asked as each is found with how near it is and whether to stop there.
    fn look(&self, q: P2, looks: &mut usize, mut near: impl FnMut(usize, f64) -> (f64, bool), start: f64) {
        let mut most = start;
        let mut left = vec![1usize];
        while let Some(i) = left.pop() {
            *looks += 1;
            let Some((lo, hi)) = self.boxes.get(i) else { continue };
            let d = P2((lo.0 - q.0).max(q.0 - hi.0).max(0.0), (lo.1 - q.1).max(q.1 - hi.1).max(0.0)).length();
            if d >= most || d.is_nan() {
                continue;
            }
            if i < self.leaves {
                left.extend([2 * i, 2 * i + 1]);
            } else if let Some(p) = self.pieces.get(i - self.leaves) {
                let d = from_piece(q, p.a, p.b);
                if d < most {
                    let (next, stop) = near(i - self.leaves, d);
                    if stop {
                        return;
                    }
                    most = next;
                }
            }
        }
    }

    fn distance(&self, q: P2, looks: &mut usize) -> f64 {
        let mut best = f64::INFINITY;
        self.look(
            q,
            looks,
            |_, d| {
                best = d;
                (d, false)
            },
            f64::INFINITY,
        );
        best
    }

    /// Whether what `run` has at `(s, n)`, which is at `q`, is its own to draw.
    fn owns(&self, run: &Run, (s, n): (f64, f64), q: P2, looks: &mut usize) -> bool {
        let (Some(first), Some(last)) = (self.pieces.get(run.pieces.start), self.pieces.get(run.pieces.end.saturating_sub(1))) else {
            return false;
        };
        let past = |end: End, by: f64| matches!(end, End::Corner(k) if by > n * k + 1e-9);
        if past(run.ends.0, first.s - s) || past(run.ends.1, s - last.s - last.long) {
            return false;
        }
        let hair = 1e-4 + 1e-7 * n.abs();
        let mut nearer = false;
        let most = n.abs() - hair;
        self.look(
            q,
            looks,
            |_, _| {
                nearer = true;
                (most, true)
            },
            most,
        );
        !nearer
    }

    /// Which piece of `run` is at `s`, the first or the last past them.
    fn piece(&self, run: &Run, s: f64) -> usize {
        let pieces = self.pieces.get(run.pieces.clone()).unwrap_or_default();
        run.pieces.start + pieces.partition_point(|p| p.s <= s).saturating_sub(1)
    }

    /// Where `(s, n)` comes to on its piece `i`.
    fn at(&self, i: usize, (s, n): (f64, f64)) -> P2 {
        let Some(p) = self.pieces.get(i) else { return P2(s, n) };
        let t = (s - p.s) / p.long;
        let k = t.clamp(0.0, 1.0);
        p.a + (p.b - p.a) * t + (p.out.0 * (1.0 - k) + p.out.1 * k) * n
    }
}

fn corners((lo, hi): (P2, P2)) -> [P2; 4] {
    [lo, P2(hi.0, lo.1), hi, P2(lo.0, hi.1)]
}

/// An outline's edges, by how high they are.
struct Rows {
    edges: Vec<(P2, P2)>,
    low: f64,
    step: f64,
    rows: Vec<Vec<u32>>,
}

impl Rows {
    fn new(rings: &[Vec<P2>]) -> Rows {
        let edges: Vec<(P2, P2)> = rings.iter().flat_map(|r| geom::ring_edges(r)).collect();
        let (lo, hi) = extent(rings.iter().flatten());
        let count = (edges.len() / 4).clamp(1, 256);
        let step = ((hi.1 - lo.1) / count as f64).max(f64::MIN_POSITIVE);
        let mut of = Rows { edges, low: lo.1, step, rows: vec![Vec::new(); count] };
        for i in 0..of.edges.len() {
            let Some((a, b)) = of.edges.get(i).copied() else { continue };
            let span = of.span(a.1.min(b.1), a.1.max(b.1));
            for row in of.rows.get_mut(span).unwrap_or_default() {
                row.push(i as u32);
            }
        }
        of
    }

    fn span(&self, lo: f64, hi: f64) -> std::ops::Range<usize> {
        let last = self.rows.len() - 1;
        let row = |y: f64| (((y - self.low) / self.step).max(0.0) as usize).min(last);
        row(lo)..row(hi) + 1
    }

    /// The edges that reach a box's height, each once.
    fn near(&self, (lo, hi): (P2, P2)) -> Vec<(P2, P2)> {
        let rows = self.rows.get(self.span(lo.1, hi.1)).unwrap_or_default();
        let edge = |i: &u32| self.edges.get(*i as usize).copied();
        let reach = |(a, b): &(P2, P2)| a.1.max(b.1) >= lo.1 && a.1.min(b.1) <= hi.1;
        if let [row] = rows {
            return row.iter().filter_map(edge).filter(reach).collect();
        }
        let mut all: Vec<u32> = rows.concat();
        all.sort_unstable();
        all.dedup();
        all.iter().filter_map(edge).filter(reach).collect()
    }
}

fn lying(near: &[(P2, P2)], (a, b): (P2, P2)) -> Lies {
    if near.iter().any(|e| meets(*e, a, b)) {
        Lies::Cut
    } else if inside_edges(near, (a + b) * 0.5) {
        Lies::Inside
    } else {
        Lies::Outside
    }
}

/// What of the strip `guide` runs by covers the area `rows` are the edges of, in the box `area`: a run's outlines for each. Any
/// point is covered on the piece of the line that is nearest to it.
fn strips(guide: &Guide, rows: &Rows, area: (P2, P2), looks: &mut usize) -> Vec<Vec<Vec<P2>>> {
    // Boxes that hold the area, quartered until there are enough.
    let mut boxes = vec![area];
    while boxes.len() < BOXES {
        let quarters = |(lo, hi): &(P2, P2)| {
            let size = *hi - *lo;
            // Halved the long way only, where it is long.
            let (across, up) = (size.0 * 2.0 > size.1, size.1 * 2.0 > size.0);
            let mid = P2(if across { lo.0 + size.0 * 0.5 } else { hi.0 }, if up { lo.1 + size.1 * 0.5 } else { hi.1 });
            let mut all = vec![(*lo, mid)];
            if across {
                all.push((P2(mid.0, lo.1), P2(hi.0, mid.1)));
            }
            if up {
                all.push((P2(lo.0, mid.1), P2(mid.0, hi.1)));
            }
            if across && up {
                all.push((mid, *hi));
            }
            all
        };
        let next: Vec<(P2, P2)> = boxes.iter().flat_map(quarters).filter(|b| lying(&rows.near(*b), *b) != Lies::Outside).collect();
        let small = next.first().is_none_or(|(lo, hi)| lo.dist(*hi) < 1.0);
        boxes = next;
        if small {
            break;
        }
    }
    // How far along and how far out each piece is needed.
    let mut need = vec![(P2(f64::INFINITY, f64::INFINITY), P2(f64::NEG_INFINITY, f64::NEG_INFINITY)); guide.pieces.len()];
    for (lo, hi) in &boxes {
        let (middle, r) = ((*lo + *hi) * 0.5, lo.dist(*hi) * 0.5);
        let d = guide.distance(middle, looks);
        let most = d + 2.0 * r + 1e-3;
        guide.look(
            middle,
            looks,
            |i, _| {
                if let (Some(p), Some(n)) = (guide.pieces.get(i), need.get_mut(i)) {
                    let (s, out) = ((middle - p.a).dot(p.along()), (middle - p.a).dot(p.along().perp()));
                    // Leaning out, the piece is longer or shorter there.
                    let lean = |o: P2| o.dot(p.along()).abs();
                    let slack = r + lean(p.out.0).max(lean(p.out.1)) * (out.abs() + r);
                    n.0 = P2(n.0.0.min(p.s + s - slack), n.0.1.min(out - r));
                    n.1 = P2(n.1.0.max(p.s + s + slack), n.1.1.max(out + r));
                }
                (most, false)
            },
            most,
        );
    }
    guide
        .runs
        .iter()
        .map(|run| {
            let pieces = guide.pieces.get(run.pieces.clone()).unwrap_or_default();
            let need = need.get(run.pieces.clone()).unwrap_or_default();
            let last = pieces.len().saturating_sub(1);
            let clipped = pieces.iter().zip(need).enumerate().filter(|(_, (_, (lo, hi)))| lo.0 <= hi.0).map(|(i, (p, (lo, hi)))| {
                // Past a corner only the run's end pieces go on.
                let from = if i == 0 && run.ends.0 != End::Open { lo.0 } else { lo.0.clamp(p.s, p.s + p.long) };
                let to = if i == last && run.ends.1 != End::Open { hi.0 } else { hi.0.clamp(p.s, p.s + p.long) };
                (P2(from, lo.1), P2(to, hi.1))
            });
            let needed: Vec<(P2, P2)> = clipped.filter(|(lo, hi)| lo.0 < hi.0).collect();
            stepped(&needed)
        })
        .collect()
}

/// The outlines, in [`STEPS`] steps, of what holds all of `boxes`.
fn stepped(boxes: &[(P2, P2)]) -> Vec<Vec<P2>> {
    let all: Vec<P2> = boxes.iter().flat_map(|(a, b)| [*a, *b]).collect();
    let (lo, hi) = extent(&all);
    if !(lo.0 < hi.0 && lo.1 < hi.1) {
        return Vec::new();
    }
    let step = (hi.0 - lo.0) / STEPS as f64;
    let mut spans: Vec<Option<(f64, f64)>> = vec![None; STEPS];
    for (a, b) in boxes {
        let row = |x: f64| (((x - lo.0) / step) as usize).min(STEPS - 1);
        for s in spans.get_mut(row(a.0)..row(b.0) + 1).unwrap_or_default() {
            *s = Some(s.map_or((a.1, b.1), |(x, y)| (x.min(a.1), y.max(b.1))));
        }
    }
    let mut out: Vec<Vec<P2>> = Vec::new();
    let mut open: Option<(Vec<P2>, Vec<P2>)> = None;
    for (i, s) in spans.iter().chain([&None]).enumerate() {
        let (x0, x1) = (lo.0 + step * i as f64, lo.0 + step * (i + 1) as f64);
        match s {
            Some((y0, y1)) => {
                let (under, over) = open.get_or_insert_with(Default::default);
                under.extend([P2(x0, *y0), P2(x1, *y0)]);
                over.extend([P2(x0, *y1), P2(x1, *y1)]);
            }
            None => {
                if let Some((mut under, over)) = open.take() {
                    under.extend(over.into_iter().rev());
                    // Not a step where two are as high: an outline of few edges is quick to fill.
                    let flat = |i: usize| {
                        let n = under.len();
                        let at = |k: usize| under.get(k % n).copied().unwrap_or_default();
                        let (a, b, c) = (at(i + n - 1), at(i), at(i + 1));
                        b.dist(a) == 0.0 || (a.1 == b.1 && b.1 == c.1)
                    };
                    let kept: Vec<P2> = (0..under.len()).filter(|i| !flat(*i)).filter_map(|i| under.get(i).copied()).collect();
                    out.push(kept);
                }
            }
        }
    }
    out
}

/// What bends the strip of one run back into the plan.
struct Bender<'a> {
    guide: &'a Guide,
    run: &'a Run,
    /// How much longer the strip's pattern is than the line, and how far apart, at most, a line is looked at.
    stretch: f64,
    step: f64,
    fine: f64,
}

impl Bender<'_> {
    /// The line through `pts`, `closed` or not, bent: the stretches of it that are the run's own, and whether that is all of it.
    fn bend(&self, pts: &[P2], closed: bool, looks: &mut usize) -> (Vec<Vec<P2>>, bool) {
        let mut out: Vec<Vec<P2>> = Vec::new();
        // Whether the last stretch runs on, and the last point looked at and whether it is the run's own.
        let (mut open, mut whole) = (false, true);
        let mut last: Option<(P2, bool)> = None;
        let next = pts.iter().skip(1).chain(if closed { pts.first() } else { None });
        for (a, b) in pts.iter().zip(next) {
            let (a, b) = (P2(a.0 / self.stretch, a.1), P2(b.0 / self.stretch, b.1));
            for (piece, t0, t1) in self.stretches(a, b) {
                let at = |t: f64| self.guide.at(piece, (a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t));
                let owns =
                    |t: f64, looks: &mut usize| self.guide.owns(self.run, (a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t), at(t), looks);
                let (from, to) = (at(t0), at(t1));
                let was = match last {
                    Some((q, was)) if q.dist(from) < 1e-6 => was,
                    _ => owns(t0, looks),
                };
                let is = owns(t1, looks);
                last = Some((to, is));
                whole &= was && is;
                if was && !open {
                    out.push(vec![from]);
                }
                open = is;
                if was || is {
                    let mut to = to;
                    if was != is {
                        let (mut x, mut y) = (t0, t1);
                        for _ in 0..24 {
                            let m = (x + y) * 0.5;
                            if owns(m, looks) == was { x = m } else { y = m }
                        }
                        if was {
                            to = at(x);
                        } else {
                            out.push(vec![at(y)]);
                        }
                    }
                    if let Some(run) = out.last_mut() {
                        run.push(to);
                    }
                }
                if *looks > MAX_LOOKS {
                    return (out, false);
                }
            }
        }
        if closed && whole {
            // Round to where it starts, which is there already.
            out.iter_mut().for_each(|r| {
                r.pop();
            });
        }
        (out, whole)
    }

    /// The straight line from `a` to `b` a piece of the guide at a time, and no longer than a step: which piece, and from where
    /// to where of the line.
    fn stretches(&self, a: P2, b: P2) -> Vec<(usize, f64, f64)> {
        let (first, last) = (self.guide.piece(self.run, a.0), self.guide.piece(self.run, b.0));
        let long = b.0 - a.0;
        let mut out = Vec::new();
        let (mut i, mut t) = (first, 0.0);
        loop {
            let piece = self.guide.pieces.get(i);
            // Where it leaves the piece, unless it ends on it.
            let end = match piece {
                Some(p) if i != last => ((if last > first { p.s + p.long } else { p.s }) - a.0) / long,
                _ => 1.0,
            };
            let end = end.clamp(t, 1.0);
            if end > t || (first == last && t == 0.0) {
                // Aslant on a piece that leans, it is not quite straight.
                let lean = piece.map_or(0.0, |p| (p.out.1 - p.out.0).length());
                let bow = (lean * (b.1 - a.1).abs() * (end - t) / (8.0 * self.fine)).sqrt();
                let n = (a.dist(b) * (end - t) / self.step).max(bow).ceil().clamp(1.0, 1000.0);
                let mut k = 0.0;
                while k < n {
                    out.push((i, t + (end - t) * (k / n), t + (end - t) * ((k + 1.0) / n)));
                    k += 1.0;
                }
            }
            if i == last {
                return out;
            }
            t = end;
            i = if last > first { i + 1 } else { i.saturating_sub(1) };
        }
    }
}

/// `ready` along `of` over the area inside `rings`: see [`Ready::drawn`].
pub(super) fn followed(ready: &Ready, of: &Along, rings: &[Vec<P2>], window: (P2, P2), max: usize) -> Option<Vec<Drawn>> {
    let mut out: Vec<Drawn> = Vec::new();
    let (lo, hi) = extent(rings.iter().flatten());
    let area = (P2(lo.0.max(window.0.0), lo.1.max(window.0.1)), P2(hi.0.min(window.1.0), hi.1.min(window.1.1)));
    if !(area.0.0 < area.1.0 && area.0.1 < area.1.1) {
        return Some(out);
    }
    let Some(guide) = Guide::new(&of.curve, area) else { return Some(out) };
    let rows = Rows::new(rings);
    let mut looks = 0usize;
    let cutter = Cutter::new(rings, area);
    let stretch = guide.round.zip(ready.length()).filter(|_| of.angle == 0.0).map_or(1.0, |(round, unit)| {
        let copies = (round / unit).round().max(1.0);
        copies * unit / round
    });
    let (mut work, mut points) = (0usize, 0usize);
    // Looked at a step at a time, a straight line has points it doesn't need.
    let mut left = MAX_THINNING;
    let mut thin = |r: Vec<P2>| thinned(&r, ready.fine * 0.25, &mut left);
    let still = Place { turn: None, size: 1.0, off: P2(0.0, 0.0) };
    for (run, strip) in guide.runs.iter().zip(strips(&guide, &rows, area, &mut looks)) {
        if strip.is_empty() {
            continue;
        }
        let strip: Vec<Vec<P2>> = strip.iter().map(|r| r.iter().map(|q| P2(q.0 * stretch, q.1)).collect()).collect();
        // The strip holds more than the area does, so more may be drawn on it than is left of it.
        let straight = ready.drawn(
            &strip,
            extent(strip.iter().flatten()),
            max.saturating_mul(4),
            Placed { origin: of.offset, angle: of.angle, ..Placed::default() },
        )?;
        let step = area.0.dist(area.1) / 64.0;
        let bender = Bender { guide: &guide, run, stretch, step, fine: ready.fine.max(1e-6) };
        for x in straight {
            let bent: Vec<Drawn> = match x {
                Drawn::Line { pts, closed, pen, color } => {
                    let (runs, whole) = bender.bend(&pts, closed, &mut looks);
                    let line = |pts| Drawn::Line { pts, closed: closed && whole, pen, color };
                    runs.into_iter().filter(|r| r.len() > 1).map(&mut thin).map(line).collect()
                }
                Drawn::Fill { rings, color } => {
                    // Closed across where it is not the run's own: straight, as a cut brick is.
                    let ring = |r: &Vec<P2>| bender.bend(r, true, &mut looks).0.concat();
                    let rings: Vec<Vec<P2>> = rings.iter().map(ring).filter(|r| r.len() > 2).collect();
                    if rings.is_empty() { Vec::new() } else { vec![Drawn::Fill { rings, color }] }
                }
            };
            if looks > MAX_LOOKS {
                return None;
            }
            for x in bent {
                let f = Flat::new(x);
                let around = (f.lo, f.hi);
                if around.0.0 > area.1.0 || around.1.0 < area.0.0 || around.0.1 > area.1.1 || around.1.1 < area.0.1 {
                    continue;
                }
                let near = rows.near(around);
                work = work.saturating_add(near.len());
                let had = out.len();
                match lying(&near, around) {
                    Lies::Inside => out.push(f.what),
                    Lies::Cut => cutter.cut_near(&f, still, around, Some(Near { edges: &near, way: EAST }), &mut work, &mut out)?,
                    Lies::Outside => {}
                }
                points = points.saturating_add(out.iter().skip(had).map(Drawn::points).sum());
                if out.len() > max || points > MAX_POINTS_DRAWN || work > MAX_WORK {
                    return None;
                }
            }
        }
    }
    Some(out)
}

impl Ready<'_> {
    /// How long a copy is along a line it follows, if one starts straight on from another: a grid's only.
    fn length(&self) -> Option<f64> {
        match &self.tile.as_ref()?.0 {
            Repeat::Grid { across, .. } if across.1 == 0.0 && across.0 != 0.0 => Some(across.0.abs()),
            Repeat::Grid { up, .. } if up.1 == 0.0 && up.0 != 0.0 => Some(up.0.abs()),
            _ => None,
        }
    }
}

/// Whether the patterns on `id` follow a line taken from its outline that an edit has left off it.
fn strayed(m: &Model, id: Id) -> bool {
    of(m, id).is_some_and(|a| a.strayed(&outlines(m, id)))
}

fn say(m: &Model, id: Id) -> String {
    format!(
        "the pattern of {} {id} follows a line that is no longer on its outline: pick the edge again with `pattern_along`, or lay \
         it `straight`",
        m.elements.get(id).map_or("element", Element::category)
    )
}

/// A warning for each element whose patterns follow a line taken from its outline that an edit has left off it.
pub fn stale(m: &Model) -> Vec<String> {
    m.elements.keys().copied().filter(|id| strayed(m, *id)).map(|id| say(m, id)).collect()
}

/// Reply `v` of a command that made `m` of `before`, with the elements whose pattern's line it left behind as `patterns_left`
/// and a warning for each.
pub(crate) fn say_left(mut v: Value, m: &Model, before: &Model) -> Value {
    let Changed::Ids(ids) = m.changed_since(before) else { return v };
    let left: Vec<Id> = ids.into_iter().filter(|id| strayed(m, *id) && !strayed(before, *id)).collect();
    if let Some(o) = v.as_object_mut().filter(|_| !left.is_empty()) {
        let said = left.iter().map(|id| json!(say(m, *id)));
        match o.get_mut("warnings").and_then(Value::as_array_mut) {
            Some(w) => w.extend(said),
            None => {
                o.insert("warnings".into(), said.collect());
            }
        }
        o.insert("patterns_left".into(), json!(left));
    }
    v
}

#[cfg(test)]
mod tests;
