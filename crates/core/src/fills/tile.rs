//! A fill pattern drawn as a tile: lines, arcs, circles and other curves, each in its own pen and colour if it has them, and
//! solid shapes, repeated on a grid of any two vectors ([`Tile`]). It is what a PAT file's families of parallel lines can't
//! say; a pattern is one or the other ([`FillPattern`]), and a tile's lengths are its pattern's, mm on paper or in the building.
//!
//! [`Ready`] is a pattern made ready to draw at a scale, a tile or families of lines alike, and [`Ready::drawn`] what it draws
//! over an area: lines and solid shapes, cut at the area's edges. A copy of a mark that no edge of the area runs through is kept
//! or left out whole; a line that one does is cut where [`super::strokes`]' lines are, an odd number of crossings in; a solid
//! shape and the area are taken apart into convex pieces, and each of one cut to each of the other. An area's rings are wound by
//! how deep they nest, and a shape's holes against it, so the pieces add up to the shape inside the area when filled by the
//! non-zero rule, as every painter here fills, with no seam between them.

use std::cell::OnceCell;

use serde::{Deserialize, Serialize};

use super::along;
use super::rings::{self, Rings};
use super::scatter::{self, Drawing, Scatter};
use super::{FillPattern, MAX_SPACING, MAX_WORK, MIN_SPACING, Placed, families_placed, placing, reach, spans};
use crate::curves::Curve;
use crate::geom::{self, P2};
use crate::pen::Pen;

/// The most marks a tile has, the most points its curves are drawn through between them, and the most points an outline of a
/// solid shape is.
pub const MAX_MARKS: usize = 1024;
pub const MAX_TILE_POINTS: usize = 20_000;
pub const MAX_OUTLINE: usize = 500;
/// How many tiles from the first a mark may reach, any way.
pub const MAX_REACH: f64 = 4.0;
/// The most points looked at to thin a pattern's curves. Past it the rest of the points stay, which is only slower to draw.
pub(super) const MAX_THINNING: usize = 1_000_000;
/// The most points a pattern draws over one area, all its lines and shapes together.
pub(super) const MAX_POINTS_DRAWN: usize = 400_000;

/// Marks drawn once, and how they repeat.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Tile {
    pub repeat: Repeat,
    /// In the order they are drawn, the first under the rest, in every copy of the tile.
    pub marks: Vec<Mark>,
}

/// How a tile's marks repeat.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "lowercase", deny_unknown_fields)]
pub enum Repeat {
    /// Moved by every whole number of `across` and of `up`: a rectangle's sides, or any two vectors not along one line.
    Grid { across: P2, up: P2 },
    /// Bent into rings round a centre: see [`Rings`].
    Rings(Rings),
    /// Scattered, a drawing to a square: see [`Scatter`].
    Scatter(Scatter),
}

/// One thing a tile draws.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "lowercase", deny_unknown_fields)]
pub enum Mark {
    /// A curve in `pen` (none, as thin as a pattern's lines are) and `color` (none, the colour the pattern is shown in).
    Line {
        #[serde(with = "one")]
        curve: Curve,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pen: Option<Pen>,
        #[serde(default, with = "crate::graphics::rgb", skip_serializing_if = "Option::is_none")]
        color: Option<[u8; 3]>,
    },
    /// The area inside an odd number of closed curves, filled in `color` (none, the colour the pattern is shown in).
    Fill {
        #[serde(with = "many")]
        outline: Vec<Curve>,
        #[serde(default, with = "crate::graphics::rgb", skip_serializing_if = "Option::is_none")]
        color: Option<[u8; 3]>,
    },
}

/// A curve as its fields, as a detail line's are.
pub(super) mod one {
    use super::Curve;
    use crate::curves::Fields;
    use serde::{Deserialize, Deserializer, Serialize, Serializer, de::Error};

    pub fn serialize<S: Serializer>(c: &Curve, s: S) -> Result<S::Ok, S::Error> {
        Fields::of(c).serialize(s)
    }
    pub fn deserialize<'de, D: Deserializer<'de>>(d: D) -> Result<Curve, D::Error> {
        Fields::deserialize(d)?.curve().map_err(D::Error::custom)
    }
}

mod many {
    use super::Curve;
    use crate::curves::Fields;
    use serde::{Deserialize, Deserializer, Serializer, de::Error};

    pub fn serialize<S: Serializer>(c: &[Curve], s: S) -> Result<S::Ok, S::Error> {
        s.collect_seq(c.iter().map(Fields::of))
    }
    pub fn deserialize<'de, D: Deserializer<'de>>(d: D) -> Result<Vec<Curve>, D::Error> {
        Vec::<Fields>::deserialize(d)?.iter().map(|f| f.curve().map_err(D::Error::custom)).collect()
    }
}

impl Mark {
    pub(super) fn curves(&self) -> &[Curve] {
        match self {
            Mark::Line { curve, .. } => std::slice::from_ref(curve),
            Mark::Fill { outline, .. } => outline,
        }
    }

    /// The mark with each of its curves as `f` makes it.
    pub(crate) fn map(&self, f: impl Fn(&Curve) -> Curve) -> Mark {
        match self {
            Mark::Line { curve, pen, color } => Mark::Line { curve: f(curve), pen: *pen, color: *color },
            Mark::Fill { outline, color } => Mark::Fill { outline: outline.iter().map(f).collect(), color: *color },
        }
    }
}

impl Repeat {
    fn scaled(&self, k: f64) -> Repeat {
        match self {
            Repeat::Grid { across, up } => Repeat::Grid { across: *across * k, up: *up * k },
            Repeat::Rings(r) => Repeat::Rings(r.scaled(k)),
            Repeat::Scatter(s) => Repeat::Scatter(s.scaled(k)),
        }
    }
}

const O: P2 = P2(0.0, 0.0);

/// The box round some points, its lowest and its highest corner.
pub(super) fn extent<'a>(pts: impl IntoIterator<Item = &'a P2>) -> (P2, P2) {
    pts.into_iter().fold((P2(f64::INFINITY, f64::INFINITY), P2(f64::NEG_INFINITY, f64::NEG_INFINITY)), |(lo, hi), q| {
        (P2(lo.0.min(q.0), lo.1.min(q.1)), P2(hi.0.max(q.0), hi.1.max(q.1)))
    })
}

impl Tile {
    /// A tile's two sides, straight: a grid's vectors; one in rings, its length round the ring and its height out; one
    /// scattered, the square that holds a drawing.
    pub fn sides(&self) -> (P2, P2) {
        match &self.repeat {
            Repeat::Grid { across, up } => (*across, *up),
            Repeat::Scatter(s) => (P2(s.spacing, 0.0), P2(0.0, s.spacing)),
            Repeat::Rings(r) => (P2(r.unit, 0.0), P2(0.0, r.depth)),
        }
    }

    /// The rings it repeats in, if it does.
    pub fn rings(&self) -> Option<&Rings> {
        match &self.repeat {
            Repeat::Rings(r) => Some(r),
            Repeat::Grid { .. } | Repeat::Scatter(_) => None,
        }
    }

    /// How it is scattered, if it is.
    pub fn scatter(&self) -> Option<&Scatter> {
        match &self.repeat {
            Repeat::Scatter(s) => Some(s),
            Repeat::Grid { .. } | Repeat::Rings(_) => None,
        }
    }

    /// How far apart its rows are: a tile's area over its longer side. With so many copies in every ring, its rings alone: the
    /// copies are as narrow as one likes by the centre.
    pub fn row(&self) -> f64 {
        let (a, b) = self.sides();
        match self.rings() {
            Some(r) if r.count.is_some() => r.depth,
            _ => a.cross(b).abs() / a.length().max(b.length()),
        }
    }

    /// The same tile `k` times as big. Its pens stay.
    pub fn scaled(&self, k: f64) -> Tile {
        Tile { repeat: self.repeat.scaled(k), marks: self.marks.iter().map(|m| m.map(|c| c.scaled(O, k))).collect() }
    }

    /// How many times its size a tile is measured at: curves are held to lengths in mm of a drawing ([`crate::model::TOL`],
    /// [`crate::curves::FLAT`]), and a tile on paper may be a few mm. Its longer side is then a metre or more.
    fn measure(&self) -> f64 {
        let (a, b) = self.sides();
        (1000.0 / a.length().max(b.length())).max(1.0)
    }

    /// An error saying what to fix, unless it repeats on two vectors apart and its marks are few, near and drawable.
    pub fn check(&self, who: &str) -> Result<(), String> {
        let (a, b) = self.sides();
        if let Some(r) = self.rings() {
            r.check(who, self.marks.len())?;
        }
        if let Some(s) = self.scatter() {
            if !(MIN_SPACING..=MAX_SPACING).contains(&s.spacing) {
                return Err(format!("{who}: the scatter's `spacing` is {MIN_SPACING} to {MAX_SPACING}"));
            }
            s.check(who, self.marks.len())?;
        }
        for (v, what) in [(a, "across"), (b, "up")] {
            if !(v.is_finite() && (MIN_SPACING..=MAX_SPACING).contains(&v.length())) {
                return Err(format!("{who}: the tile's `{what}` is a vector {MIN_SPACING} to {MAX_SPACING} long"));
            }
        }
        // Bent, a mark further off than the next tile would turn inside out by the centre.
        let most = if self.rings().is_some() { 1.0 } else { MAX_REACH };
        // Where a scattered mark is in the tile says nothing: its drawing is laid from its own middle.
        let placed = self.scatter().is_none();
        if self.rings().is_none() && self.row() < MIN_SPACING {
            return Err(format!(
                "{who}: the tile's `across` and `up` run along one line, or nearly: its rows would lie {} apart, and {MIN_SPACING} is the least",
                self.row()
            ));
        }
        if self.marks.is_empty() {
            return Err(format!("{who}: the tile has no marks; give it a line or a solid shape"));
        }
        if self.marks.len() > MAX_MARKS {
            return Err(format!("{who}: {} marks in the tile, more than {MAX_MARKS}", self.marks.len()));
        }
        let k = self.measure();
        let mut points = 0usize;
        let det = a.cross(b);
        for (i, m) in self.marks.iter().enumerate() {
            let who = format!("{who} mark {}", i + 1);
            if m.curves().is_empty() {
                return Err(format!("{who}: a solid shape has an outline, a closed curve or more"));
            }
            let mut rings = Vec::new();
            for c in m.curves() {
                if c.count() > MAX_TILE_POINTS {
                    return Err(format!("{who}: more than {MAX_TILE_POINTS} points"));
                }
                let c = c.scaled(O, k);
                c.sound(&who).map_err(|e| if k > 1.0 { format!("{e} (measured with the tile {k:.0} times its size)") } else { e })?;
                points = points.saturating_add(c.drawn_len());
                if points > MAX_TILE_POINTS {
                    return Err(format!(
                        "{who}: the tile's curves are drawn through more than {MAX_TILE_POINTS} points between them; use fewer"
                    ));
                }
                let pts = c.points();
                // Where it lies, in tiles across and up.
                let far = |x: f64| !(-most - 1e-9..=most + 1.0 + 1e-9).contains(&x);
                if placed && pts.iter().any(|q| far(q.cross(b) / (det * k)) || far(a.cross(*q) / (det * k))) {
                    return Err(format!("{who}: it reaches more than {most} tiles from the first; draw it nearer the origin"));
                }
                if matches!(m, Mark::Fill { .. }) {
                    if !c.is_closed() {
                        return Err(format!("{who}: a solid shape's outline is closed curves; this one is open"));
                    }
                    rings.push(ring_of(pts));
                }
            }
            if let Mark::Fill { .. } = m {
                if let Some(r) = rings.iter().find(|r| r.len() > MAX_OUTLINE) {
                    return Err(format!("{who}: an outline drawn through {} points, more than {MAX_OUTLINE}", r.len()));
                }
                if rings.iter().any(|r| r.len() < 3 || geom::area(r).abs() < 1e-6) {
                    return Err(format!("{who}: an outline with no area inside it"));
                }
                if crossed(&rings) {
                    return Err(format!("{who}: its outlines cross themselves or each other; a solid shape's don't"));
                }
            }
        }
        if let Some(s) = self.scatter() {
            for (i, d) in s.drawings(&self.marks).iter().enumerate() {
                let across = 2.0 * d.radius / s.spacing;
                if !across.is_finite() || across > scatter::MAX_ACROSS {
                    return Err(format!(
                        "{who}: drawing {} of the scatter is {:.3} across, more than {} times the `spacing`; space them wider, or \
                         check `each`, which marks go together",
                        i + 1,
                        2.0 * d.radius,
                        scatter::MAX_ACROSS
                    ));
                }
            }
        }
        Ok(())
    }

    /// The tile with its solid shapes as their outlines, in their colours: for what shows a pattern in lines alone.
    pub fn outlined(&self) -> Tile {
        let of = |m: &Mark| match m {
            Mark::Fill { outline, color } => outline.iter().map(|c| Mark::Line { curve: c.clone(), pen: None, color: *color }).collect(),
            line => vec![line.clone()],
        };
        let each: Vec<Vec<Mark>> = self.marks.iter().map(of).collect();
        let mut repeat = self.repeat.clone();
        // As many drawings or courses, of more marks.
        let mut counts = each.iter().map(|m| m.len() as u32);
        let mut more = |n: &mut u32| *n = counts.by_ref().take(*n as usize).sum();
        match &mut repeat {
            Repeat::Scatter(s) => s.each.iter_mut().for_each(more),
            Repeat::Rings(r) => r.courses.iter_mut().for_each(|c| more(&mut c.marks)),
            Repeat::Grid { .. } => {}
        }
        Tile { repeat, marks: each.concat() }
    }
}

/// A closed curve's points as a ring, its first not repeated at its end.
pub(super) fn ring_of(mut pts: Vec<P2>) -> Vec<P2> {
    pts.dedup_by(|b, a| a.dist(*b) < 1e-9);
    if pts.len() > 1 && pts.first().zip(pts.last()).is_some_and(|(a, b)| a.dist(*b) < 1e-9) {
        pts.pop();
    }
    pts
}

/// Whether two edges of `rings` cross. Edges that only touch, as neighbours do, don't.
fn crossed(rings: &[Vec<P2>]) -> bool {
    let mut edges: Vec<(P2, P2)> = rings.iter().flat_map(|r| geom::ring_edges(r)).collect();
    let (west, east) = (|e: &(P2, P2)| e.0.0.min(e.1.0), |e: &(P2, P2)| e.0.0.max(e.1.0));
    edges.sort_by(|a, b| west(a).total_cmp(&west(b)));
    let apart = |(a, b): (P2, P2), (c, d): (P2, P2)| {
        let (x, y) = ((b - a).cross(c - a), (b - a).cross(d - a));
        let near = 1e-9 * (b - a).length().max(1.0);
        !((x > near && y < -near) || (x < -near && y > near))
    };
    edges
        .iter()
        .enumerate()
        .any(|(i, e)| edges.iter().skip(i + 1).take_while(|o| west(o) <= east(e)).any(|o| !apart(*e, *o) && !apart(*o, *e)))
}

/// `rings` each turned by how deep it nests in the others: counter-clockwise where it is inside an even number of them, the
/// other way where odd. The area inside an odd number of rings is then wound once and the rest not at all. A ring is inside
/// another when most of three of its edges' middles are: one of them may lie on the other's edge. Rings that cross each other
/// would be told apart wrongly; `check` refuses a shape of them, and `sketch::solve` a boundary.
fn wound(rings: &[Vec<P2>]) -> Vec<Vec<P2>> {
    rings
        .iter()
        .enumerate()
        .map(|(i, r)| {
            let n = r.len();
            let mids: Vec<P2> = geom::ring_edges(r).step_by((n / 3).max(1)).take(3).map(|(a, b)| (a + b) * 0.5).collect();
            let depth = rings
                .iter()
                .enumerate()
                .filter(|(j, o)| *j != i && 2 * mids.iter().filter(|q| geom::contains(o, **q)).count() > mids.len())
                .count();
            if (geom::area(r) > 0.0) == (depth % 2 == 0) { r.clone() } else { r.iter().rev().copied().collect() }
        })
        .collect()
}

/// Whether counter-clockwise `ring`, which doesn't cross itself, never turns right.
fn convex(ring: &[P2]) -> bool {
    let next = ring.iter().cycle().skip(1);
    ring.iter().zip(next.clone()).zip(next.skip(1)).all(|((a, b), c)| (*b - *a).cross(*c - *b) >= 0.0)
}

/// `pts` less those within `tol` of the line drawn without them (Douglas and Peucker's); its ends stay. It looks at no more
/// points than `budget`, which it takes them from, and keeps every one it has not looked at.
pub(super) fn thinned(pts: &[P2], tol: f64, budget: &mut usize) -> Vec<P2> {
    let last = pts.len().saturating_sub(1);
    let mut keep = vec![false; pts.len()];
    // A closed one's ends are one point, so the farthest from it is kept first.
    let mut todo = vec![(0, last)];
    for i in [0, last] {
        if let Some(k) = keep.get_mut(i) {
            *k = true;
        }
    }
    while let Some((i, j)) = todo.pop() {
        let (Some(a), Some(b)) = (pts.get(i).copied(), pts.get(j).copied()) else { continue };
        let Some(left) = budget.checked_sub(j - i) else {
            keep.iter_mut().take(j).skip(i).for_each(|k| *k = true);
            continue;
        };
        *budget = left;
        let u = (b - a).unit();
        let off = |q: P2| {
            let d = q - a;
            // From the piece, not the line it lies along: a curve may double back past its end.
            let t = d.dot(u).clamp(0.0, a.dist(b));
            d.dist(u * t)
        };
        let far = (i + 1..j).filter_map(|k| Some((k, off(*pts.get(k)?)))).max_by(|x, y| x.1.total_cmp(&y.1));
        if let Some((k, _)) = far.filter(|(_, d)| *d > tol) {
            if let Some(x) = keep.get_mut(k) {
                *x = true;
            }
            todo.extend([(i, k), (k, j)]);
        }
    }
    pts.iter().zip(&keep).filter(|(_, k)| **k).map(|(p, _)| *p).collect()
}

/// What a pattern draws: a line through its points (back to its first, `closed`), or `rings` filled by the non-zero rule; in
/// its own pen and colour, or, none, a pattern's thin line and the colour it is shown in.
#[derive(Clone, Debug, PartialEq)]
pub enum Drawn {
    Line { pts: Vec<P2>, closed: bool, pen: Option<Pen>, color: Option<[u8; 3]> },
    Fill { rings: Vec<Vec<P2>>, color: Option<[u8; 3]> },
}

impl Drawn {
    pub(super) fn map(self, f: impl Fn(P2) -> P2) -> Drawn {
        match self {
            Drawn::Line { pts, closed, pen, color } => Drawn::Line { pts: pts.into_iter().map(&f).collect(), closed, pen, color },
            Drawn::Fill { rings, color } => {
                Drawn::Fill { rings: rings.into_iter().map(|r| r.into_iter().map(&f).collect()).collect(), color }
            }
        }
    }

    pub(super) fn points(&self) -> usize {
        match self {
            Drawn::Line { pts, .. } => pts.len(),
            Drawn::Fill { rings, .. } => rings.iter().map(Vec::len).sum(),
        }
    }
}

/// A convex ring, counter-clockwise, and whether it is taken away: a piece of a hole.
type Piece = (Vec<P2>, bool);

/// `rings`, wound as [`wound`] winds them, as convex pieces. A ring of more than [`MAX_OUTLINE`] points stays whole, though it
/// turns both ways: taking it apart is slow, and cutting it leaves edges lying on each other, which fill nothing.
fn convex_pieces(rings: &[Vec<P2>]) -> Vec<Piece> {
    let mut out = Vec::new();
    for r in rings {
        let hole = geom::area(r) < 0.0;
        let ring: Vec<P2> = if hole { r.iter().rev().copied().collect() } else { r.clone() };
        if ring.len() > MAX_OUTLINE || convex(&ring) {
            out.push((ring, hole));
        } else {
            let corner = |i: usize| ring.get(i).copied();
            let triangles = geom::triangulate(&ring);
            out.extend(triangles.iter().filter_map(|t| Some((vec![corner(t[0])?, corner(t[1])?, corner(t[2])?], hole))));
        }
    }
    out
}

/// How much work [`convex_pieces`] is.
fn piecing(rings: &[Vec<P2>]) -> usize {
    rings.iter().map(Vec::len).filter(|n| *n <= MAX_OUTLINE).map(|n| n * n).fold(0, usize::saturating_add)
}

/// A mark's points at the size it is drawn, the box round them, and a solid shape's convex pieces once one is asked for.
pub(super) struct Flat {
    pub(super) what: Drawn,
    pub(super) lo: P2,
    pub(super) hi: P2,
    pieces: OnceCell<Vec<Piece>>,
}

impl Flat {
    pub(super) fn new(what: Drawn) -> Flat {
        let (lo, hi) = match &what {
            Drawn::Line { pts, .. } => extent(pts),
            Drawn::Fill { rings, .. } => extent(rings.iter().flatten()),
        };
        Flat { what, lo, hi, pieces: OnceCell::new() }
    }

    fn pieces(&self) -> &[Piece] {
        self.pieces.get_or_init(|| if let Drawn::Fill { rings, .. } = &self.what { convex_pieces(rings) } else { Vec::new() })
    }
}

/// A pattern made ready to draw, over one area or many, at one scale.
pub struct Ready<'a> {
    pub(super) pattern: &'a FillPattern,
    k: f64,
    /// How far a curve drawn may stray from its own, model mm.
    pub(super) fine: f64,
    /// How a tile repeats and its marks, straight, at the size they are drawn.
    pub(super) tile: Option<(Repeat, Vec<Flat>)>,
    /// A scattered tile's drawings, whose marks lie round their middles.
    drawings: Vec<Drawing>,
}

impl<'a> Ready<'a> {
    /// `pattern` at `k` model mm to each of its own (the view's scale for a drafting pattern, 1 for a model one), its curves
    /// drawn within `fine` model mm; with `outlines`, solid shapes as their outlines.
    pub fn new(pattern: &'a FillPattern, k: f64, fine: f64, outlines: bool) -> Ready<'a> {
        let mut drawings = Vec::new();
        let tile = pattern.tile.as_ref().filter(|_| k.is_finite() && k > 0.0).map(|t| {
            let outlined = outlines.then(|| t.outlined());
            let t = outlined.as_ref().unwrap_or(t);
            let up_to = t.measure();
            let budget = std::cell::Cell::new(MAX_THINNING);
            // Scattered, a mark may be drawn bigger, and so must be finer.
            let fine = t.scatter().map_or(fine, |s| fine / (1.0 + s.size));
            let repeat = t.repeat.scaled(k);
            // From the whole curves, not the thinned, so that a drawing turns about one point at every scale.
            if let Some(s) = t.scatter() {
                let big = t.scaled(up_to);
                drawings = s.drawings(&big.marks);
                for d in &mut drawings {
                    (d.middle, d.radius) = (d.middle * (k / up_to), d.radius * (k / up_to));
                }
            }
            let middle = |i: usize| drawings.iter().find(|d| d.marks.contains(&i)).map(|d| d.middle);
            let points = |c: &Curve| {
                let pts: Vec<P2> = c.scaled(O, up_to).points().into_iter().map(|q| q * (k / up_to)).collect();
                let mut left = budget.get();
                let thin = if fine > 0.0 { thinned(&pts, fine, &mut left) } else { pts.clone() };
                budget.set(left);
                // A ring thinned to a line is kept as it was.
                if thin.len() < 4 && c.is_closed() { pts } else { thin }
            };
            let flat = |(i, m): (usize, &Mark)| {
                let what = match m {
                    Mark::Line { curve, pen, color } => {
                        let pts = points(curve);
                        let closed = curve.is_closed();
                        Drawn::Line { pts: if closed { ring_of(pts) } else { pts }, closed, pen: *pen, color: *color }
                    }
                    Mark::Fill { outline, color } => {
                        Drawn::Fill { rings: wound(&outline.iter().map(|c| ring_of(points(c))).collect::<Vec<_>>()), color: *color }
                    }
                };
                Flat::new(match middle(i) {
                    Some(c) => what.map(|q| q - c),
                    None => what,
                })
            };
            let marks = t.marks.iter().enumerate().map(flat).collect();
            (repeat, marks)
        });
        Ready { pattern, k, fine, tile, drawings }
    }

    /// What the pattern draws over the area inside `rings` (outlines and holes, either way round: inside is inside an odd
    /// number of them), within `window`, started at `placed`'s origin and turned its degrees counter-clockwise: at most `max`
    /// lines and shapes; none when it would take more, or more work than a drawing does for one pattern. Nothing for a solid one.
    /// Rings go round `placed`'s centre, or, none, the middle of the area ([`rings::middle`]).
    pub fn drawn(&self, rings: &[Vec<P2>], window: (P2, P2), max: usize, placed: impl Into<Placed>) -> Option<Vec<Drawn>> {
        let placed = placed.into();
        let rings_of = matches!(&self.tile, Some((Repeat::Rings(_), _)));
        if let Some(along) = placed.along.as_ref().filter(|_| !rings_of) {
            return along::followed(self, along, rings, window, max);
        }
        let start = (placed.origin, placed.angle);
        let Some((repeat, marks)) = &self.tile else {
            let (strokes, ends) = families_placed(self.pattern, rings, self.k, window, max, start)?;
            let mut of = self.pattern.lines.iter().zip(ends).peekable();
            let line = |(i, s): (usize, [P2; 2])| {
                while of.next_if(|(_, end)| *end <= i).is_some() {}
                Drawn::Line { pts: s.to_vec(), closed: false, pen: of.peek().and_then(|(l, _)| l.pen), color: None }
            };
            return Some(strokes.into_iter().enumerate().map(line).collect());
        };
        let (across, up) = match repeat {
            Repeat::Grid { across, up } => (*across, *up),
            Repeat::Rings(r) => {
                let centre = placed.center.or_else(|| rings::middle(rings)).unwrap_or(O);
                let (rings, window, back) = placing(rings, window, (centre, placed.angle));
                let drawn = rings::ringed(r, marks, self.fine, &rings, window, max)?;
                return Some(drawn.into_iter().map(|x| x.map(&back)).collect());
            }
            Repeat::Scatter(s) => {
                let (rings, window, back) = placing(rings, window, start);
                let drawn = scatter::strewn(s, &self.drawings, marks, &rings, window, max)?;
                return Some(drawn.into_iter().map(|x| x.map(&back)).collect());
            }
        };
        if super::at_origin(&start.0) && start.1 == 0.0 {
            return tiled((across, up), marks, rings, window, max);
        }
        let (rings, window, back) = placing(rings, window, start);
        Some(tiled((across, up), marks, &rings, window, max)?.into_iter().map(|x| x.map(&back)).collect())
    }
}

/// Whether the piece from `a` to `b` has a point in the box from `lo` to `hi`.
pub(super) fn meets((a, b): (P2, P2), lo: P2, hi: P2) -> bool {
    let within = |q: P2| (lo.0..=hi.0).contains(&q.0) && (lo.1..=hi.1).contains(&q.1);
    if a.0.max(b.0) < lo.0 || a.0.min(b.0) > hi.0 || a.1.max(b.1) < lo.1 || a.1.min(b.1) > hi.1 {
        return false;
    }
    if within(a) || within(b) {
        return true;
    }
    // Neither end inside: it runs through when the box's corners lie on both sides of it.
    let d = b - a;
    let sides = [lo, P2(hi.0, lo.1), hi, P2(lo.0, hi.1)].map(|c| d.cross(c - a));
    sides.iter().any(|s| *s >= 0.0) && sides.iter().any(|s| *s <= 0.0)
}

/// Where the copies of a box lie that reach another: a grid's vectors and the box they reach.
struct Reach {
    across: P2,
    up: P2,
    lo: P2,
    hi: P2,
}

impl Reach {
    /// The rows in which a copy of the box from `a` to `b` may reach, the first and the last.
    fn rows(&self, (a, b): (P2, P2)) -> (f64, f64) {
        let det = self.across.cross(self.up);
        let (a, b) = (self.lo - b, self.hi - a);
        let (first, last) = [a, P2(b.0, a.1), b, P2(a.0, b.1)]
            .iter()
            .map(|q| self.across.cross(*q) / det)
            .fold((f64::INFINITY, f64::NEG_INFINITY), |(x, y), j| (x.min(j), y.max(j)));
        (first.ceil(), last.floor())
    }

    /// The copies in row `j` that do, the first and the last; none where the row passes it by.
    fn copies(&self, (a, b): (P2, P2), j: f64) -> Option<(f64, f64)> {
        let side = self.across.length();
        let (t0, t1) = reach(self.up * j, self.across * (1.0 / side), self.lo - b, self.hi - a)?;
        Some(((t0 / side).ceil(), (t1 / side).floor()))
    }
}

/// How a whole tile's box, all its marks', lies in the area.
#[derive(Clone, Copy, PartialEq)]
pub(super) enum Lies {
    Inside,
    Outside,
    /// An edge runs through it: each of its marks is tried by itself.
    Cut,
}

/// The tiles that reach an area, a row each: the first one's place along it, and how each lies.
struct Tiles {
    first: f64,
    rows: Vec<(f64, Vec<Lies>)>,
    /// The area's edges that reach each row's boxes.
    near: Vec<Vec<(P2, P2)>>,
    /// The way the rows run.
    way: P2,
}

/// The edges of an area that reach a strip which runs the way `way`, a unit, all of them: enough to tell what in the strip is
/// inside the area, by looking along it.
#[derive(Clone, Copy)]
pub(super) struct Near<'a> {
    pub(super) edges: &'a [(P2, P2)],
    pub(super) way: P2,
}

/// East, the way the rows of an upright grid run.
pub(super) const EAST: P2 = P2(1.0, 0.0);

impl Near<'_> {
    /// Whether `q`, in the strip, is inside an odd number of the rings the edges are of.
    fn inside(&self, q: P2) -> bool {
        if self.way == EAST {
            return inside_edges(self.edges, q);
        }
        let to = |q: P2| P2(self.way.dot(q), self.way.cross(q));
        geom::crossings(self.edges.iter().map(|(a, b)| (to(*a), to(*b))), to(q)) % 2 == 1
    }
}

impl Tiles {
    /// The area's edges by row `j`.
    fn near(&self, j: f64) -> Near<'_> {
        let edges = self.near.get((j - self.first) as usize).filter(|_| j >= self.first);
        Near { edges: edges.map_or(&[], Vec::as_slice), way: self.way }
    }

    /// How tile `(i, j)` lies; one not worked out is as good as cut.
    fn at(&self, i: f64, j: f64) -> Lies {
        let row = self.rows.get((j - self.first) as usize).filter(|_| j >= self.first);
        row.and_then(|(first, all)| all.get((i - first) as usize).filter(|_| i >= *first)).copied().unwrap_or(Lies::Cut)
    }

    /// The tiles whose box `all` reaches, against `rings`; and the work a drawing of `marks` marks in them then is, counted
    /// before any of it is done. None when it is more than a drawing does.
    fn new(reach: &Reach, all: (P2, P2), rings: &[Vec<P2>], marks: usize) -> Option<(Tiles, usize)> {
        let (first, last) = reach.rows(all);
        if !(first.is_finite() && last.is_finite()) || last - first > MAX_WORK as f64 {
            return None;
        }
        let (mut spans, mut work, mut j) = (Vec::new(), 0usize, first);
        while j <= last {
            let (a, b) = reach.copies(all, j).unwrap_or((0.0, -1.0));
            let n = (b - a + 1.0).max(0.0) as usize;
            // Each of the marks of every tile is stepped over.
            work = work.saturating_add(1).saturating_add(n.saturating_mul(marks));
            if work > MAX_WORK {
                return None;
            }
            spans.push((a, n));
            j += 1.0;
        }
        // The rows each edge reaches: how far across them it lies, and how far across the first row's boxes do, a hair over,
        // since a box is rounded on its own.
        let way = if reach.across.1 == 0.0 && reach.across.0 > 0.0 { EAST } else { reach.across.unit() };
        let off = |q: P2| way.cross(q);
        let apart = off(reach.up);
        let boxed = [all.0, P2(all.1.0, all.0.1), all.1, P2(all.0.0, all.1.1)].map(off);
        let (low, high) = boxed.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(l, h), x| (l.min(*x), h.max(*x)));
        let hair = 1e-9 * (high - low + reach.lo.length() + reach.hi.length());
        let mut near = vec![Vec::new(); spans.len()];
        for (a, b) in rings.iter().flat_map(|r| geom::ring_edges(r)) {
            let (e0, e1) = (off(a).min(off(b)), off(a).max(off(b)));
            let (x, y) = ((e0 - high - hair) / apart, (e1 - low + hair) / apart);
            let (from, to) = ((x.min(y).ceil() - first).max(0.0), x.max(y).floor() - first);
            if !(from.is_finite() && to >= from) {
                continue;
            }
            for row in near.iter_mut().skip(from as usize).take((to - from) as usize + 1) {
                work = work.saturating_add(1);
                row.push((a, b));
            }
            if work > MAX_WORK {
                return None;
            }
        }
        // Every tile is tried against every edge by its row.
        for ((_, n), edges) in spans.iter().zip(&near) {
            work = work.saturating_add(n.saturating_mul(edges.len()));
        }
        if work > MAX_WORK {
            return None;
        }
        let mut rows = Vec::with_capacity(spans.len());
        let mut j = first;
        for ((from, n), edges) in spans.into_iter().zip(&near) {
            let by = Near { edges, way };
            let mut row = Vec::with_capacity(n);
            for i in 0..n {
                let off = reach.across * (from + i as f64) + reach.up * j;
                let (a, b) = (all.0 + off, all.1 + off);
                #[cfg(test)]
                super::done(edges.len());
                row.push(if edges.iter().any(|e| meets(*e, a, b)) {
                    // Each of its marks against every edge.
                    work = work.saturating_add(marks.saturating_mul(edges.len()));
                    if work > MAX_WORK {
                        return None;
                    }
                    Lies::Cut
                } else if by.inside((a + b) * 0.5) {
                    Lies::Inside
                } else {
                    Lies::Outside
                });
            }
            rows.push((from, row));
            j += 1.0;
        }
        Some((Tiles { first, rows, near, way }, work))
    }
}

/// Whether `q` is inside an odd number of `rings`.
pub(super) fn inside(rings: &[Vec<P2>], q: P2) -> bool {
    rings.iter().filter(|r| geom::contains(r, q)).count() % 2 == 1
}

/// Whether a point is inside an odd number of the rings `edges` are of, when they are all of those that reach its height.
pub(super) fn inside_edges(edges: &[(P2, P2)], q: P2) -> bool {
    geom::crossings(edges.iter().copied(), q) % 2 == 1
}

/// The runs of the line from `a` along unit `u`, `len` long, that lie inside the rings whose edges `near` has, all of those that
/// reach the strip it is in; only the ones that meet the box from `lo` to `hi`, which holds the line, are taken across it.
fn runs(near: Near<'_>, (lo, hi): (P2, P2), a: P2, u: P2, len: f64) -> Vec<(f64, f64)> {
    #[cfg(test)]
    super::done(near.edges.len());
    let n = u.perp();
    let mut ts = vec![0.0, len];
    for (c, d) in near.edges.iter().filter(|e| meets(**e, lo, hi)) {
        let (sc, sd) = ((*c - a).dot(n), (*d - a).dot(n));
        if (sc > 0.0) != (sd > 0.0) {
            ts.push((*c + (*d - *c) * (sc / (sc - sd)) - a).dot(u).clamp(0.0, len));
        }
    }
    ts.sort_by(f64::total_cmp);
    let mut out: Vec<(f64, f64)> = Vec::new();
    for (x, y) in ts.iter().copied().zip(ts.iter().copied().skip(1)).filter(|(x, y)| y > x) {
        if near.inside(a + u * ((x + y) * 0.5)) {
            match out.last_mut().filter(|(_, to)| *to == x) {
                Some((_, to)) => *to = y,
                None => out.push((x, y)),
            }
        }
    }
    out
}

/// Where a copy of a mark lies: sized and turned about the origin, then moved.
#[derive(Clone, Copy)]
pub(super) struct Place {
    /// The sine and the cosine of its turn, counter-clockwise; none, not turned.
    pub(super) turn: Option<(f64, f64)>,
    /// How many times as big it is, over 0.
    pub(super) size: f64,
    pub(super) off: P2,
}

impl Place {
    pub(super) fn to(&self, q: P2) -> P2 {
        let q = q * self.size;
        match self.turn {
            Some((sin, cos)) => P2(q.0 * cos - q.1 * sin, q.0 * sin + q.1 * cos) + self.off,
            None => q + self.off,
        }
    }

    fn back(&self, q: P2) -> P2 {
        let q = (q - self.off) * (1.0 / self.size);
        self.turn.map_or(q, |(sin, cos)| P2(q.0 * cos + q.1 * sin, q.1 * cos - q.0 * sin))
    }
}

/// An area to cut copies of marks to, within the box from `lo` to `hi`.
pub(super) struct Cutter<'a> {
    rings: &'a [Vec<P2>],
    within: (P2, P2),
    edges: usize,
    /// The area's convex pieces, each with the box round it, once a shape is cut.
    area: OnceCell<Vec<(Piece, (P2, P2))>>,
}

impl<'a> Cutter<'a> {
    pub(super) fn new(rings: &'a [Vec<P2>], within: (P2, P2)) -> Cutter<'a> {
        Cutter { rings, within, edges: rings.iter().map(Vec::len).sum::<usize>().max(1), area: OnceCell::new() }
    }

    /// Puts in `out` what of the copy of `f` at `place`, in the box from `a` to `b`, is in the area, and adds what that takes to
    /// `work`: none, with nothing more done, once it is more than a drawing does.
    pub(super) fn cut(&self, f: &Flat, place: Place, around: (P2, P2), work: &mut usize, out: &mut Vec<Drawn>) -> Option<()> {
        self.cut_near(f, place, around, None, work, out)
    }

    /// [`Cutter::cut`], a line against no more than `near`, if given: the area's edges that reach a strip the box is in.
    pub(super) fn cut_near(
        &self,
        f: &Flat,
        place: Place,
        (a, b): (P2, P2),
        near: Option<Near<'_>>,
        work: &mut usize,
        out: &mut Vec<Drawn>,
    ) -> Option<()> {
        // What cutting this copy takes, before it's done.
        let cost = match &f.what {
            Drawn::Line { pts, .. } => pts.len().saturating_mul(near.map_or(self.edges, |n| n.edges.len())),
            Drawn::Fill { rings: shape, .. } => {
                // Taking the shape and the area apart, the first time.
                let first = if f.pieces.get().is_none() { piecing(shape) } else { 0 };
                let area = match self.area.get() {
                    Some(pieces) => pieces.len(),
                    None => piecing(self.rings).saturating_add(self.edges.saturating_mul(self.rings.len())),
                };
                first.saturating_add(area)
            }
        };
        *work = work.saturating_add(cost);
        if *work > MAX_WORK {
            return None;
        }
        match &f.what {
            Drawn::Line { pts, closed, pen, color } => {
                let cut = match near {
                    Some(near) => line_inside(pts, *closed, place, self.within, |q, u, len| runs(near, (a, b), q, u, len)),
                    None => line_inside(pts, *closed, place, self.within, |q, u, _| spans(self.rings, q, u, u.perp())),
                };
                out.extend(cut.into_iter().map(|pts| Drawn::Line { pts, closed: false, pen: *pen, color: *color }));
            }
            Drawn::Fill { color, .. } => {
                let area = self.area.get_or_init(|| {
                    convex_pieces(&wound(self.rings)).into_iter().map(|p| (extent(&p.0), p)).map(|(b, p)| (p, b)).collect()
                });
                // The area by this copy, moved to where the shape was drawn; then cut to each piece of the shape.
                let near: Vec<Piece> = (area.iter())
                    .filter(|(_, (lo, hi))| lo.0 < b.0 && hi.0 > a.0 && lo.1 < b.1 && hi.1 > a.1)
                    .map(|((r, hole), _)| (boxed(r, a, b).into_iter().map(|q| place.back(q)).collect::<Vec<P2>>(), *hole))
                    .filter(|(r, _)| r.len() >= 3)
                    .collect();
                let size: usize = near.iter().map(|(r, _)| r.len()).sum();
                let sides: usize = f.pieces().iter().map(|(p, _)| p.len()).sum();
                *work = work.saturating_add(size.saturating_mul(sides));
                if *work > MAX_WORK {
                    return None;
                }
                let rings: Vec<Vec<P2>> = (f.pieces().iter())
                    .flat_map(|(piece, hole)| near.iter().filter_map(move |(r, out)| within(r, piece, hole != out)))
                    .map(|r| r.into_iter().map(|q| place.to(q)).collect())
                    .collect();
                if !rings.is_empty() {
                    out.push(Drawn::Fill { rings, color: *color });
                }
            }
        }
        Some(())
    }
}

/// `marks` at every whole number of `across` and `up` over the area inside `rings`: see [`Ready::drawn`]. A tile clear of every
/// edge is in or out whole; only the marks of one an edge runs through are tried against the edges, each by itself.
fn tiled((across, up): (P2, P2), marks: &[Flat], rings: &[Vec<P2>], window: (P2, P2), max: usize) -> Option<Vec<Drawn>> {
    let mut out: Vec<Drawn> = Vec::new();
    let (lo, hi) = extent(rings.iter().flatten());
    let (lo, hi) = (P2(lo.0.max(window.0.0), lo.1.max(window.0.1)), P2(hi.0.min(window.1.0), hi.1.min(window.1.1)));
    let det = across.cross(up);
    if !(lo.0 < hi.0 && lo.1 < hi.1 && det.is_finite() && det != 0.0 && across.length() > 0.0) {
        return Some(out);
    }
    let grid = Reach { across, up, lo, hi };
    let corners: Vec<P2> = marks.iter().flat_map(|f| [f.lo, f.hi]).collect();
    let whole = extent(&corners);
    // Counted before any mark is drawn, so that too dense a pattern costs nothing.
    let (tiles, mut work) = Tiles::new(&grid, whole, rings, marks.len())?;
    let cutter = Cutter::new(rings, (lo, hi));
    let mut points = 0usize;
    for f in marks {
        let (first, last) = grid.rows((f.lo, f.hi));
        let mut j = first;
        while j <= last {
            let near = tiles.near(j);
            let Some((mut i, to)) = grid.copies((f.lo, f.hi), j) else {
                j += 1.0;
                continue;
            };
            while i <= to {
                let off = across * i + up * j;
                let mut lies = tiles.at(i, j);
                i += 1.0;
                let (a, b) = (f.lo + off, f.hi + off);
                if lies == Lies::Cut {
                    #[cfg(test)]
                    super::done(near.edges.len());
                    if !near.edges.iter().any(|e| meets(*e, a, b)) {
                        lies = if near.inside((a + b) * 0.5) { Lies::Inside } else { Lies::Outside };
                    }
                }
                let from = out.len();
                if lies == Lies::Inside {
                    out.push(f.what.clone().map(|q| q + off));
                } else if lies == Lies::Cut {
                    cutter.cut_near(f, Place { turn: None, size: 1.0, off }, (a, b), Some(near), &mut work, &mut out)?;
                }
                points = points.saturating_add(out.iter().skip(from).map(Drawn::points).sum());
                if out.len() > max || points > MAX_POINTS_DRAWN {
                    return None;
                }
            }
            j += 1.0;
        }
    }
    Some(out)
}

/// The part of `ring` in the box from `lo` to `hi`, wound as it is.
fn boxed(ring: &[P2], lo: P2, hi: P2) -> Vec<P2> {
    let r = geom::clip(ring, |q| q.0 - lo.0);
    let r = geom::clip(&r, |q| hi.0 - q.0);
    let r = geom::clip(&r, |q| q.1 - lo.1);
    geom::clip(&r, |q| hi.1 - q.1)
}

/// The part of `ring` in convex counter-clockwise `piece`, wound as it is, or the other way when it is taken away; none if it
/// has no area.
fn within(ring: &[P2], piece: &[P2], away: bool) -> Option<Vec<P2>> {
    let mut r = ring.to_vec();
    for (a, b) in geom::ring_edges(piece) {
        r = geom::clip(&r, |q| (b - a).cross(q - a));
        if r.len() < 3 {
            return None;
        }
    }
    r.dedup();
    if away {
        r.reverse();
    }
    (r.len() >= 3 && geom::area(&r) != 0.0).then_some(r)
}

/// The stretches of the line through `pts` put at `place` that lie inside an area and the box `lo` to `hi`, each through as many
/// of its points as it runs on by. `inside` is where a line from a point along a unit, so long, is in the area.
fn line_inside(
    pts: &[P2],
    closed: bool,
    place: Place,
    (lo, hi): (P2, P2),
    inside: impl Fn(P2, P2, f64) -> Vec<(f64, f64)>,
) -> Vec<Vec<P2>> {
    let mut out: Vec<Vec<P2>> = Vec::new();
    // Whether the last stretch ends at the last point, and so runs on into the next piece.
    let mut on = false;
    let last = if closed { pts.first() } else { None };
    for (a, b) in pts.iter().zip(pts.iter().skip(1).chain(last)) {
        let (a, b) = (place.to(*a), place.to(*b));
        let (len, u) = (a.dist(b), (b - a).unit());
        if len <= 0.0 {
            continue;
        }
        let (w0, w1) = reach(a, u, lo, hi).map_or((0.0, 0.0), |(x, y)| (x.max(0.0), y.min(len)));
        let mut runs_on = false;
        for (t0, t1) in inside(a, u, len).into_iter().map(|(x, y)| (x.max(w0), y.min(w1))).filter(|(x, y)| y > x) {
            let end = if t1 >= len { b } else { a + u * t1 };
            match out.last_mut().filter(|_| on && t0 <= 0.0) {
                Some(run) => run.push(end),
                None => out.push(vec![if t0 <= 0.0 { a } else { a + u * t0 }, end]),
            }
            runs_on = t1 >= len;
        }
        on = runs_on;
    }
    // A closed line's last stretch runs on into its first.
    if closed && on && out.len() > 1 && out.first().and_then(|r| r.first()).zip(pts.first()).is_some_and(|(q, p)| *q == place.to(*p)) {
        let first = out.remove(0);
        if let Some(run) = out.last_mut() {
            run.extend(first.into_iter().skip(1));
        }
    }
    out
}

#[cfg(test)]
mod tests;
