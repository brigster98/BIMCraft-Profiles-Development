//! A fill pattern made from lines drawn in a view, as pyRevit's Make Pattern makes one: the detail lines picked, cut to a
//! rectangle (the tile), become the families of a pattern that repeats that tile edge to edge.
//!
//! A line of the tile, repeated with it, is a family of parallel lines: one line runs on into the next tile's copy of
//! itself only if its slope is a fraction of the tile's, `j` tiles up for `i` across (a line at any other angle never
//! meets itself again), so a line is turned to a slope `(i W, j H)` with `i` and `j` at most [`MAX_STEPS`]: the simplest
//! within [`TURN`] of its own, else the nearest. Then the family's lines repeat every `L = |(i W, j H)|` along, a dash of the line's length and a
//! space for the rest; and lie `W H / L` apart, each shifted along from the last by the other vector of the tile's
//! lattice, `(c W, d H)` with `i d - j c = 1` (Euclid's). A line on the tile's edge and its copy on the opposite edge are
//! one family, kept once.
//!
//! The same lines, with filled regions among them, make a drawn tile instead ([`tile_from`]): each keeps its curve, its pen and
//! its colour, so arcs stay arcs. And a tile of straight lines alone goes back to families, for a PAT file ([`families_of`]).

use serde::Deserialize;

use crate::curves::Curve;
use crate::fills::scatter::{Edge, Scatter, drawings_of};
use crate::fills::tile::extent;
use crate::fills::{FillPattern, FilledRegion, HatchLine, MAX_FAMILIES, MAX_SPACING, MIN_SPACING, Mark, Repeat, Rings, Target, Tile};
use crate::geom::P2;
use crate::ids::Guid;
use crate::model::{Element, Id, Model};

/// The most tiles across or up a family's line runs before it meets itself again.
pub const MAX_STEPS: i64 = 48;

/// The most points the lines picked may have between them, ends and the points of their curves.
pub const MAX_POINTS: usize = 20_000;

/// The pattern the straight pieces `segments` make of the tile between corners `a` and `b` (any two opposite ones), the
/// pattern's origin at its lowest left corner, its lengths as theirs; a model pattern. What lies outside the tile is cut
/// off. An error says what to fix: a tile too small or too big, no line in it, more lines than a pattern has families.
pub fn from_segments(segments: &[[P2; 2]], a: P2, b: P2) -> Result<FillPattern, String> {
    if !(a.is_finite() && b.is_finite()) {
        return Err("the corners are points".into());
    }
    let (lo, hi) = (P2(a.0.min(b.0), a.1.min(b.1)), P2(a.0.max(b.0), a.1.max(b.1)));
    let (w, h) = (hi.0 - lo.0, hi.1 - lo.1);
    if !(w >= MIN_SPACING && h >= MIN_SPACING && w <= MAX_SPACING && h <= MAX_SPACING) {
        return Err(format!("the tile is {w:.3} by {h:.3}; each side is {MIN_SPACING} to {MAX_SPACING}"));
    }
    let tiny = 1e-6 * w.max(h);
    let sides = (P2(w, 0.0), P2(0.0, h));
    let mut lines: Vec<Run> = Vec::new();
    for s in segments {
        if !(s[0].is_finite() && s[1].is_finite()) {
            continue;
        }
        let Some([p, q]) = clip(*s, lo, hi) else { continue };
        let len = p.dist(q);
        if len <= tiny {
            continue;
        }
        let (i, j, _) = steps(q - p, sides, TURN);
        // Along the family's way: the line starts at its end that lies behind.
        let way = P2(i as f64 * w, j as f64 * h);
        let start = if (q - p).dot(way) >= 0.0 { p } else { q } - lo;
        let origin = P2(start.0.rem_euclid(w), start.1.rem_euclid(h));
        add(&mut lines, (i, j, origin, len), sides, tiny);
    }
    if lines.is_empty() {
        return Err("no line lies inside the tile: pick lines that cross the rectangle between its corners".into());
    }
    if lines.len() > MAX_FAMILIES {
        return Err(format!("{} lines inside the tile; a pattern holds at most {MAX_FAMILIES}", lines.len()));
    }
    let lines = lines.into_iter().map(|run| family(run, sides)).collect();
    let pattern = FillPattern { target: Target::Model, lines, ..Default::default() };
    pattern.check("made").map_err(|e| e.replace("fill pattern `made`", "the pattern"))?;
    Ok(pattern)
}

/// A line of a tile: how many tiles across and up its way is, where it starts, how long it is.
type Run = (i64, i64, P2, f64);

/// `run` into `runs`, unless one of them is a copy of it, whole tiles of `sides` away.
fn add(runs: &mut Vec<Run>, run: Run, sides: (P2, P2), tiny: f64) {
    let (i, j, origin, len) = run;
    if !runs.iter().any(|&(i2, j2, o, l)| (i2, j2) == (i, j) && (l - len).abs() < tiny && whole(o - origin, sides)) {
        runs.push(run);
    }
}

/// Whether `d` is a whole number of tiles across and up.
fn whole(d: P2, (across, up): (P2, P2)) -> bool {
    let det = across.cross(up);
    let whole = |x: f64| (x - x.round()).abs() < 1e-6;
    whole(d.cross(up) / det) && whole(across.cross(d) / det)
}

/// The way `i` tiles across for `j` up.
fn way_of(i: i64, j: i64, (across, up): (P2, P2)) -> P2 {
    across * i as f64 + up * j as f64
}

/// The family of a line of a tile of `sides`.
fn family((i, j, origin, len): Run, sides: (P2, P2)) -> HatchLine {
    let way = way_of(i, j, sides);
    let area = sides.0.cross(sides.1);
    let period = way.length();
    let u = way * (1.0 / period);
    // i x + j y = 1, so i d - j c = 1 with d = x, c = -y: c tiles across and d up, and the way, span the tile's lattice. It
    // lies to the way's left when up lies to across's left, and else its opposite does.
    let (_, x, y) = euclid(i, j);
    let next = way_of(-y, x, sides) * area.signum();
    let gap = period - len;
    HatchLine {
        angle: way.1.atan2(way.0).to_degrees(),
        origin,
        shift: next.dot(u).rem_euclid(period),
        spacing: area.abs() / period,
        dashes: if gap > 1e-6 * period { vec![len, -gap] } else { Vec::new() },
        pen: None,
    }
}

/// How far a line may be turned, degrees, for a way that repeats sooner: a line drawn by hand a little off a simple slope
/// takes it, rather than one that runs through dozens of tiles before it meets itself.
pub const TURN: f64 = 0.25;

/// The way `i` tiles across for `j` up, coprime, for the way of `d` (either way along it), in a tile of `sides`: the one that
/// repeats soonest of those within `turn` degrees of it, else the nearest; and how far off it is, degrees. Ways whose lines
/// would lie closer than a pattern's may are passed over.
fn steps(d: P2, sides: (P2, P2), turn: f64) -> (i64, i64, f64) {
    let target = d.1.atan2(d.0);
    let turn = turn.to_radians();
    let area = sides.0.cross(sides.1).abs();
    let mut best = (1, 0, f64::INFINITY, f64::INFINITY);
    for j in 0..=MAX_STEPS {
        for i in -MAX_STEPS..=MAX_STEPS {
            if (j == 0 && i <= 0) || euclid(i, j).0 != 1 {
                continue;
            }
            let P2(x, y) = way_of(i, j, sides);
            let len = x.hypot(y);
            if area / len < MIN_SPACING {
                continue;
            }
            // Lines have no way along them: an angle and its opposite are one.
            let off = (y.atan2(x) - target).rem_euclid(std::f64::consts::PI);
            let off = off.min(std::f64::consts::PI - off);
            let better = match (off <= turn, best.2 <= turn) {
                (true, true) => len < best.3,
                (true, false) => true,
                (false, true) => false,
                (false, false) => off < best.2 - 1e-12 || (off <= best.2 + 1e-12 && len < best.3),
            };
            if better {
                best = (i, j, off, len);
            }
        }
    }
    (best.0, best.1, best.2.to_degrees())
}

/// The greatest common divisor of `a` and `b`, positive, and `x`, `y` with `a x + b y` it.
fn euclid(a: i64, b: i64) -> (i64, i64, i64) {
    let (mut r0, mut r1, mut x0, mut x1, mut y0, mut y1) = (a, b, 1, 0, 0, 1);
    while r1 != 0 {
        let q = r0 / r1;
        (r0, r1) = (r1, r0 - q * r1);
        (x0, x1) = (x1, x0 - q * x1);
        (y0, y1) = (y1, y0 - q * y1);
    }
    if r0 < 0 { (-r0, -x0, -y0) } else { (r0, x0, y0) }
}

/// The part of the piece from `a` to `b` inside the box from `lo` to `hi` (Liang and Barsky's), if any.
fn clip([a, b]: [P2; 2], lo: P2, hi: P2) -> Option<[P2; 2]> {
    let d = b - a;
    let (mut t0, mut t1) = (0.0_f64, 1.0_f64);
    for (p, q) in [(-d.0, a.0 - lo.0), (d.0, hi.0 - a.0), (-d.1, a.1 - lo.1), (d.1, hi.1 - a.1)] {
        if p.abs() < 1e-15 {
            if q < 0.0 {
                return None;
            }
            continue;
        }
        let r = q / p;
        if p < 0.0 {
            t0 = t0.max(r);
        } else {
            t1 = t1.min(r);
        }
    }
    (t1 > t0).then(|| [a + d * t0, a + d * t1])
}

/// How far a tile's line may be turned, degrees, to be written as a family: what no drawing shows.
const EXACT: f64 = 0.01;

/// The families of lines that draw what `tile` does, its pens and colours aside, or why there are none: a curve, a solid shape,
/// a line at a slope that never meets itself, too many.
pub fn families_of(tile: &Tile) -> Result<Vec<HatchLine>, String> {
    if tile.rings().is_some() {
        return Err("it goes round in rings, and a PAT file holds straight lines only".into());
    }
    if tile.scatter().is_some() {
        return Err("it is scattered, and a PAT file holds lines that repeat only".into());
    }
    let sides = tile.sides();
    let tiny = 1e-6 * sides.0.length().max(sides.1.length());
    let mut runs: Vec<Run> = Vec::new();
    for m in &tile.marks {
        let Mark::Line { curve, .. } = m else { return Err("it has a solid shape, and a PAT file holds straight lines only".into()) };
        let straight = matches!(curve, Curve::Poly { arcs, .. } if arcs.iter().all(|a| *a == 0.0));
        if !straight {
            return Err(format!("it has a curve ({}), and a PAT file holds straight lines only", curve.kind()));
        }
        for s in curve.segments() {
            let d = s.end - s.start;
            if d.length() <= tiny {
                continue;
            }
            let (i, j, off) = steps(d, sides, EXACT);
            if off > EXACT {
                return Err("it has a line at a slope that never meets its own copies, which a PAT file can't hold".into());
            }
            let start = if d.dot(way_of(i, j, sides)) >= 0.0 { s.start } else { s.end };
            add(&mut runs, (i, j, start, d.length()), sides, tiny);
            if runs.len() > MAX_FAMILIES {
                return Err(format!("it has more than {MAX_FAMILIES} straight lines, the most a pattern of lines holds"));
            }
        }
    }
    Ok(runs.into_iter().map(|r| family(r, sides)).collect())
}

/// What a pattern made from lines of a view is made of: the pattern in the view's lengths (a model pattern), and how many
/// of them a mm on paper is, the view's scale (1 on a sheet, whose lines are paper mm already).
#[derive(Clone, Debug, PartialEq)]
pub struct Made {
    pub pattern: FillPattern,
    pub scale: f64,
    /// The tile's width and height, in the view's lengths.
    pub tile: P2,
    /// How many of its marks run in past the centre of the rings it is laid in, and stop there.
    pub trimmed: usize,
    /// How many drawings its marks are, scattered; 0, it isn't.
    pub drawings: usize,
}

/// How a drawn tile repeats: edge to edge in a grid, in rings, or scattered.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum How {
    #[default]
    Grid,
    Rings(Laid),
    Scatter(Strewn),
}

/// How a drawn tile's drawings are scattered: see the fields of [`Scatter`]; what isn't given is as [`Scatter::new`] has it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Strewn {
    /// None: as thick as they were drawn, a square of the tile's area to each.
    pub spacing: Option<f64>,
    pub loose: Option<f64>,
    pub turn: Option<f64>,
    pub size: Option<f64>,
    pub seed: Option<u32>,
    pub edge: Option<Edge>,
}

impl Strewn {
    /// The drawings of a tile of `area`, as many marks to each as `each` says, scattered.
    fn scatter(&self, area: f64, each: Vec<u32>) -> Scatter {
        let new = Scatter::new(self.spacing.unwrap_or((area / each.len().max(1) as f64).sqrt()), each);
        Scatter {
            loose: self.loose.unwrap_or(new.loose),
            turn: self.turn.unwrap_or(new.turn),
            size: self.size.unwrap_or(new.size),
            seed: self.seed.unwrap_or(new.seed),
            edge: self.edge.unwrap_or(new.edge),
            ..new
        }
    }
}

/// How a drawn tile is laid in rings: see the fields of [`Rings`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Laid {
    pub inner: f64,
    pub count: Option<u32>,
    pub shift: Option<f64>,
    pub rings: Option<u32>,
}

impl Made {
    /// The pattern as a `target` one: a drafting pattern is the drawing on paper, at the view's scale. It remembers that
    /// scale (`FillPattern::drawn`).
    pub fn as_target(&self, target: Target) -> FillPattern {
        let k = match target {
            Target::Model => 1.0,
            Target::Drafting => 1.0 / self.scale,
        };
        FillPattern { target, drawn: Some(self.scale), ..self.pattern.scaled(k) }
    }
}

/// The scale of `view` that a drafting pattern made of its lines takes: 1 on a sheet.
fn scale_in(m: &Model, view: Guid) -> f64 {
    let scale = match m.elements.get(view) {
        Some(Element::Sheet(_)) => 1.0,
        _ => crate::graphics::scale_of(m, view),
    };
    if scale.is_finite() && scale > 0.0 { scale } else { 1.0 }
}

/// The one view elements are in, `view` the next one's.
fn same_view(all: &mut Option<Guid>, view: Guid) -> Result<(), String> {
    if all.is_some_and(|v| v != view) {
        return Err("the lines are in different views; a pattern's lines are all in one".into());
    }
    *all = Some(view);
    Ok(())
}

/// The pattern detail lines `ids`, all of one view, make of the tile between corners `a` and `b` (in the view's terms).
pub fn from_lines(m: &Model, ids: &[Id], a: P2, b: P2) -> Result<Made, String> {
    let mut view: Option<Guid> = None;
    let mut segments = Vec::new();
    let mut points = 0usize;
    for &id in ids {
        let Some(e) = m.elements.get(id) else { return Err(format!("no element {id}")) };
        let Element::DetailLine(l) = e else {
            return Err(format!("{} {id} is not a detail line; a pattern is made of detail lines", e.category()));
        };
        same_view(&mut view, l.view)?;
        let pts = l.drawn();
        points = points.saturating_add(pts.len());
        if points > MAX_POINTS {
            return Err(format!("the lines have more than {MAX_POINTS} points between them"));
        }
        segments.extend(pts.windows(2).map(|w| [w[0], w[1]]));
    }
    let Some(view) = view else { return Err("pick the detail lines the pattern is made of".into()) };
    let tile = P2((a.0 - b.0).abs(), (a.1 - b.1).abs());
    Ok(Made { pattern: from_segments(&segments, a, b)?, scale: scale_in(m, view), tile, trimmed: 0, drawings: 0 })
}

/// The pattern detail lines and filled regions `ids`, all of one view, make as a drawn tile between corners `a` and `b` (in the
/// view's terms), its origin the lowest left one. Regions are its solid shapes, under its lines, each in the order given; each
/// mark has its line style's pen, and its colour unless that is black, when it takes the colour the pattern is shown in. An open
/// line is cut at the tile's edges; a closed one, and a region, that reaches over an edge stays whole and lies over the next
/// tile. What is drawn at two edges, a whole tile apart, is kept once.
pub fn tile_from(m: &Model, ids: &[Id], a: P2, b: P2) -> Result<Made, String> {
    tile_laid(m, ids, a, b, How::Grid)
}

/// As [`tile_from`], the tile repeating as `how` says. In rings, its width goes round them, its height is their depth, and what
/// is drawn along both its foot and its head is kept at both, since the last ring has no next one. Scattered, it is no tile but
/// a rectangle of drawings, each the marks that touch or lie one in another: those whose middle is in it are taken, whole.
pub fn tile_laid(m: &Model, ids: &[Id], a: P2, b: P2, how: How) -> Result<Made, String> {
    let laid = if let How::Rings(l) = how { Some(l) } else { None };
    let strewn = if let How::Scatter(s) = how { Some(s) } else { None };
    if !(a.is_finite() && b.is_finite()) {
        return Err("the corners are points".into());
    }
    let (lo, hi) = extent(&[a, b]);
    let size = hi - lo;
    if [size.0, size.1].iter().any(|s| !(MIN_SPACING..=MAX_SPACING).contains(s)) {
        return Err(format!("the tile is {:.3} by {:.3}; each side is {MIN_SPACING} to {MAX_SPACING}", size.0, size.1));
    }
    let own = |c: [u8; 3]| Some(c).filter(|c| *c != [0; 3]);
    let line = |curve: Curve, style: &str| {
        let st = m.line_styles.get(style);
        Mark::Line { curve, pen: st.map(|s| s.pen), color: st.and_then(|s| own(s.color)) }
    };
    let mut view: Option<Guid> = None;
    let (mut shapes, mut lines) = (Vec::new(), Vec::new());
    let mut points = 0usize;
    let mut count = |n: usize| {
        points = points.saturating_add(n);
        if points > MAX_POINTS { Err(format!("the lines have more than {MAX_POINTS} points between them")) } else { Ok(()) }
    };
    for &id in ids {
        match m.elements.get(id) {
            Some(Element::DetailLine(l)) => {
                same_view(&mut view, l.view)?;
                count(l.curve.drawn_len())?;
                let curve = if l.insulation.is_some() || l.cloud.is_some() {
                    let mut points = l.drawn();
                    count(points.len())?;
                    points.dedup_by(|b, a| a.dist(*b) <= 1e-6);
                    Curve::Poly { points, arcs: Vec::new(), closed: false }
                } else {
                    l.curve.clone()
                };
                let parts = if strewn.is_some() { vec![curve] } else { cut(&curve, lo, hi) };
                lines.extend(parts.into_iter().map(|c| line(c, &l.style)));
            }
            Some(Element::FilledRegion(r)) => {
                same_view(&mut view, r.view)?;
                count(r.sketch.iter().map(|l| l.curve.drawn_len()).sum())?;
                let color = own(solid_color(m, r).ok_or_else(|| {
                    format!("filled region {id} is of `{}`, which doesn't fill solid; a tile's shapes are solid", r.type_name)
                })?);
                let profile = crate::sketch::solve(&r.sketch).map_err(|_| format!("filled region {id}'s boundary doesn't close"))?;
                for region in profile.regions {
                    let rings = std::iter::once(region.outer).chain(region.holes);
                    let outline = rings.map(|points| Curve::Poly { points, arcs: Vec::new(), closed: true }).collect();
                    shapes.push(Mark::Fill { outline, color });
                }
                for l in r.sketch.iter().filter(|l| !l.invisible) {
                    if let Some(style) = l.style.as_ref().or(r.line_style.as_ref()) {
                        lines.push(line(l.curve.clone(), style));
                    }
                }
            }
            Some(e) => {
                return Err(format!("{} {id} is not a detail line or a filled region; a tile is made of them", e.category()));
            }
            None => return Err(format!("no element {id}")),
        }
    }
    let Some(view) = view else { return Err("pick the detail lines and filled regions the pattern is made of".into()) };
    if let Some(s) = strewn {
        return scattered(shapes.into_iter().chain(lines).collect(), (lo, hi), &s, scale_in(m, view));
    }
    let sides = (P2(size.0, 0.0), P2(0.0, size.1));
    let mut marks: Vec<(Mark, Vec<P2>)> = Vec::new();
    for mark in shapes.into_iter().chain(lines) {
        let pts: Vec<P2> = match &mark {
            Mark::Line { curve, .. } => curve.points(),
            Mark::Fill { outline, .. } => outline.iter().flat_map(Curve::points).collect(),
        };
        // Clear of the tile: a line may lie along its edge, a shape no more than touch it.
        let (from, to) = extent(&pts);
        let edge = if matches!(mark, Mark::Fill { .. }) { 1e-6 } else { -1e-6 } * size.0.max(size.1);
        if from.0 > hi.0 - edge || to.0 < lo.0 + edge || from.1 > hi.1 - edge || to.1 < lo.1 + edge {
            continue;
        }
        if !marks.iter().any(|(m, q)| copies(m, q, &mark, &pts, sides, laid.is_some())) {
            marks.push((mark, pts));
        }
    }
    if marks.is_empty() {
        return Err("nothing lies inside the tile: pick lines and regions in the rectangle between its corners".into());
    }
    let centre = laid.map(|l| lo.1 - l.inner - 1e-6 * size.1);
    let trimmed = marks.iter().filter(|(_, pts)| centre.is_some_and(|y| pts.iter().any(|q| q.1 < y))).count();
    let marks = marks.into_iter().map(|(m, _)| m.map(|c| c.map(|q| q - lo))).collect();
    let repeat = match laid {
        Some(l) => Repeat::Rings(Rings {
            unit: size.0,
            depth: size.1,
            inner: l.inner,
            count: l.count,
            shift: l.shift,
            rings: l.rings,
            courses: Vec::new(),
        }),
        None => Repeat::Grid { across: sides.0, up: sides.1 },
    };
    let pattern = FillPattern { target: Target::Model, tile: Some(Tile { repeat, marks }), ..Default::default() };
    pattern.check("made").map_err(|e| e.replace("fill pattern `made`", "the pattern"))?;
    Ok(Made { pattern, scale: scale_in(m, view), tile: size, trimmed, drawings: 0 })
}

/// The drawings `marks` are, scattered as `how` says: those whose middle is in the box from `lo` to `hi`.
fn scattered(marks: Vec<Mark>, (lo, hi): (P2, P2), how: &Strewn, scale: f64) -> Result<Made, String> {
    let size = hi - lo;
    // Ends that a person sees meet: a thousandth of the rectangle.
    let (marks, each) = drawings_of(marks, 1e-3 * size.0.max(size.1));
    let whole = Scatter::new(1.0, each);
    let (mut taken, mut each) = (Vec::new(), Vec::new());
    for d in whole.drawings(&marks) {
        let q = d.middle;
        if (lo.0..=hi.0).contains(&q.0) && (lo.1..=hi.1).contains(&q.1) {
            let of = marks.get(d.marks).unwrap_or_default();
            each.push(of.len() as u32);
            taken.extend(of.iter().map(|m| m.map(|c| c.map(|q| q - lo))));
        }
    }
    if taken.is_empty() {
        return Err("no drawing has its middle in the rectangle: pick lines and regions between its corners".into());
    }
    let drawings = each.len();
    let repeat = Repeat::Scatter(how.scatter(size.0 * size.1, each));
    let pattern = FillPattern { target: Target::Model, tile: Some(Tile { repeat, marks: taken }), ..Default::default() };
    pattern.check("made").map_err(|e| e.replace("fill pattern `made`", "the pattern"))?;
    Ok(Made { pattern, scale, tile: size, trimmed: 0, drawings })
}

/// The colour region `r` fills solid in: its type's foreground's, else, with none, its background's. None where that isn't solid.
fn solid_color(m: &Model, r: &FilledRegion) -> Option<[u8; 3]> {
    let t = m.region_types.get(&r.type_name)?;
    let (name, color) = match &t.foreground {
        Some(n) => (n, t.foreground_color),
        None => (t.background.as_ref()?, t.background_color),
    };
    m.fill_patterns.get(name).filter(|p| p.is_solid()).map(|_| color)
}

/// Whether mark `b`, drawn through `q`, is mark `a`, through `p`, a whole number of tiles of `sides` away, and, `along`, only to
/// its side, not over it: drawn either way round.
fn copies(a: &Mark, p: &[P2], b: &Mark, q: &[P2], sides: (P2, P2), along: bool) -> bool {
    let alike = match (a, b) {
        (Mark::Line { pen: x, color: c, .. }, Mark::Line { pen: y, color: d, .. }) => x == y && c == d,
        (Mark::Fill { color: c, .. }, Mark::Fill { color: d, .. }) => c == d,
        _ => false,
    };
    let tiny = 1e-6 * sides.0.length().max(sides.1.length());
    let same = |q: &mut dyn Iterator<Item = &P2>| {
        let mut off = None;
        p.iter().zip(q).all(|(p, q)| {
            let d = *q - *p;
            let o = *off.get_or_insert(d);
            o.dist(d) <= tiny
        }) && off.is_some_and(|d| whole(d, sides) && !(along && d.1.abs() > tiny))
    };
    alike && p.len() == q.len() && (same(&mut q.iter()) || same(&mut q.iter().rev()))
}

/// The parts of open curve `c` in the box from `lo` to `hi`, cut where it crosses the box's edges; a closed one whole.
fn cut(c: &Curve, lo: P2, hi: P2) -> Vec<Curve> {
    if c.is_closed() {
        return vec![c.clone()];
    }
    // Cut at a size its cuts are fine at: a curve isn't cut within 1 mm of its end, and a tile on a sheet is a few mm.
    let k = (1000.0 / (hi.0 - lo.0).max(hi.1 - lo.1)).max(1.0);
    let c = c.scaled(lo, k);
    let hi = lo + (hi - lo) * k;
    let sides: [&dyn Fn(P2) -> bool; 4] = [&|q| q.0 >= lo.0, &|q| q.0 <= hi.0, &|q| q.1 >= lo.1, &|q| q.1 <= hi.1];
    let mut at: Vec<P2> = Vec::new();
    for w in c.samples().windows(2) {
        let ((t0, p), (t1, q)) = (w[0], w[1]);
        for inside in sides {
            if inside(p) == inside(q) {
                continue;
            }
            // Halved down to where it crosses.
            let (mut a, mut b) = (t0, t1);
            for _ in 0..60 {
                let mid = (a + b) / 2.0;
                if inside(c.at(mid)) == inside(p) { a = mid } else { b = mid }
            }
            at.push(c.at((a + b) / 2.0));
        }
    }
    let mut parts = vec![c];
    for q in at {
        parts = parts
            .into_iter()
            .flat_map(|c| match if c.nearest(q).1 <= 1e-3 { c.split_at(q) } else { None } {
                Some((a, b)) => std::iter::once(a).chain(b).collect(),
                None => vec![c],
            })
            .collect();
    }
    let near = 1e-6 * (hi - lo).length();
    parts.retain(|c| {
        let q = c.middle();
        q.0 >= lo.0 - near && q.0 <= hi.0 + near && q.1 >= lo.1 - near && q.1 <= hi.1 + near
    });
    parts.into_iter().map(|c| c.scaled(lo, 1.0 / k)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: f64, b: f64) -> bool {
        (a - b).abs() < 1e-9
    }

    #[test]
    fn a_line_across_the_tile_is_a_whole_family_and_its_copy_on_the_far_edge_is_left_out() {
        let tile = (P2(0.0, 0.0), P2(300.0, 200.0));
        let lines = [[P2(0.0, 0.0), P2(300.0, 0.0)], [P2(0.0, 200.0), P2(300.0, 200.0)]];
        let p = from_segments(&lines, tile.0, tile.1).unwrap();
        assert_eq!(p.target, Target::Model);
        assert_eq!(p.lines, vec![HatchLine::simple(0.0, 200.0)]);
    }

    #[test]
    fn a_short_line_is_a_dash_and_a_space_repeating_with_the_tile() {
        // A brick of 200 x 100, its bed joint along the bottom and its head joint at the left: the joint's lines dash.
        let lines = [[P2(1000.0, 500.0), P2(1200.0, 500.0)], [P2(1000.0, 500.0), P2(1000.0, 550.0)]];
        let p = from_segments(&lines, P2(1200.0, 600.0), P2(1000.0, 500.0)).unwrap();
        let [bed, head] = p.lines.as_slice() else { panic!("two families: {p:?}") };
        assert_eq!(*bed, HatchLine::simple(0.0, 100.0), "whole along");
        assert!(close(head.angle, 90.0) && close(head.spacing, 200.0), "{head:?}");
        assert_eq!(head.dashes, vec![50.0, -50.0]);
        assert_eq!(head.origin, P2(0.0, 0.0));
    }

    #[test]
    fn what_hangs_out_of_the_tile_is_cut_off() {
        let lines = [[P2(-50.0, 30.0), P2(40.0, 30.0)]];
        let p = from_segments(&lines, P2(0.0, 0.0), P2(100.0, 100.0)).unwrap();
        let l = &p.lines[0];
        assert_eq!((l.origin, l.dashes.clone()), (P2(0.0, 30.0), vec![40.0, -60.0]));
        assert!(from_segments(&[[P2(200.0, 0.0), P2(300.0, 0.0)]], P2(0.0, 0.0), P2(100.0, 100.0)).is_err(), "none inside");
    }

    #[test]
    fn a_diagonal_repeats_through_the_tiles_corners_and_its_families_lie_the_tiles_lattice_apart() {
        // The diagonal of a 300 x 100 tile runs through the next tile's corner: one tile across for one up.
        let p = from_segments(&[[P2(0.0, 0.0), P2(300.0, 100.0)]], P2(0.0, 0.0), P2(300.0, 100.0)).unwrap();
        let l = &p.lines[0];
        let diag = 300.0_f64.hypot(100.0);
        assert!(close(l.angle, 100.0_f64.atan2(300.0).to_degrees()));
        assert!(close(l.spacing, 300.0 * 100.0 / diag), "the area of a tile over the length of a repeat");
        assert!(l.dashes.is_empty(), "the diagonal is whole");
        // Its lines' strokes over the tile and the next: each lies along a copy of the diagonal.
        let ring = vec![P2(0.0, 0.0), P2(600.0, 0.0), P2(600.0, 200.0), P2(0.0, 200.0)];
        let strokes = crate::fills::strokes(&p, &[ring], 1.0, (P2(0.0, 0.0), P2(600.0, 200.0)), 1000).unwrap();
        for [a, b] in strokes {
            for q in [a, b] {
                // Every point of a copy is (x, y) with x/300 - y/100 a whole number.
                let k = q.0 / 300.0 - q.1 / 100.0;
                assert!((k - k.round()).abs() < 1e-6, "{q:?} off the copies");
            }
        }
    }

    #[test]
    fn a_line_at_an_odd_angle_is_turned_to_the_nearest_that_repeats_and_reversed_lines_are_one() {
        let p = from_segments(&[[P2(0.0, 0.0), P2(100.0, 50.3)]], P2(0.0, 0.0), P2(100.0, 100.0)).unwrap();
        // Two across for one up, the nearest slope with small steps.
        assert!(close(p.lines[0].angle, 0.5_f64.atan().to_degrees()), "{:?}", p.lines[0]);
        let once = from_segments(&[[P2(0.0, 10.0), P2(50.0, 10.0)], [P2(50.0, 10.0), P2(0.0, 10.0)]], P2(0.0, 0.0), P2(100.0, 100.0));
        assert_eq!(once.unwrap().lines.len(), 1);
    }

    #[test]
    fn euclid_finds_the_lattices_other_vector() {
        for (a, b) in [(1, 0), (0, 1), (3, 2), (-5, 3), (7, 48)] {
            let (g, x, y) = euclid(a, b);
            assert_eq!((g, a * x + b * y), (1, 1), "{a} {b}");
        }
    }

    #[test]
    fn a_tile_too_small_or_not_a_number_is_refused() {
        let l = [[P2(0.0, 0.0), P2(1.0, 0.0)]];
        assert!(from_segments(&l, P2(0.0, 0.0), P2(0.0, 10.0)).is_err());
        assert!(from_segments(&l, P2(f64::NAN, 0.0), P2(10.0, 10.0)).is_err());
        assert!(from_segments(&l, P2(0.0, 0.0), P2(1e9, 10.0)).is_err());
    }
}
