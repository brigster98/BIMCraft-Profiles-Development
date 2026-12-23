//! Bonds by size: brick, block, tile, paving, siding and shingles as a unit's length and height, the joint and how the units lap
//! ([`Bond`]). A pattern with a bond keeps the bond alone; the lines or the tile it draws are made from it as it is read
//! or changed, so the numbers and the drawing can't disagree.
//!
//! The pattern starts at the bottom left corner of a unit laid along its course, on top of the bed joint under it: that corner
//! goes to `pattern_origin`, and on a line it follows, to the line's own `offset`.

use std::f64::consts::TAU;
use std::sync::OnceLock;

use serde::{Deserialize, Serialize};

use super::rings::{Course, MAX_RINGS, Rings};
use super::{Cut, FillPattern, HatchLine, MAX_SPACING, MIN_SPACING, Mark, Repeat, Target, Tile};
use crate::curves::Curve;
use crate::geom::P2;
use crate::pen::Pen;

/// How units are laid.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    /// Each on the one under it, the head joints in line.
    Stack,
    /// Each course a part of a unit on from the last, half unless told.
    #[default]
    Running,
    /// Running, with a course of headers every so many.
    Common,
    /// A course of stretchers, a course of headers, in turn.
    English,
    /// Stretcher and header in turn along each course, each header on the middle of a stretcher.
    Flemish,
    /// One flat, one upright, stepping up at 45 degrees.
    Herringbone,
    /// Squares of units, flat and upright in turn.
    Basketweave,
    /// Bed joints alone: lap siding, boards, shingles, seams.
    Courses,
}

impl Kind {
    pub const ALL: [Kind; 8] =
        [Kind::Stack, Kind::Running, Kind::Common, Kind::English, Kind::Flemish, Kind::Herringbone, Kind::Basketweave, Kind::Courses];

    /// Whether it is laid in level courses, which may go round in rings.
    pub fn coursed(self) -> bool {
        !matches!(self, Kind::Herringbone | Kind::Basketweave | Kind::Courses)
    }

    fn word(self) -> &'static str {
        match self {
            Kind::Stack => "stack",
            Kind::Running => "running",
            Kind::Common => "common",
            Kind::English => "english",
            Kind::Flemish => "flemish",
            Kind::Herringbone => "herringbone",
            Kind::Basketweave => "basketweave",
            Kind::Courses => "courses",
        }
    }
}

/// How a joint is drawn.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Joints {
    /// Both edges where the joint is [`EDGES`] or more on paper, else one line.
    #[default]
    Scale,
    /// One line down its middle.
    Line,
    /// Both its edges: each unit's own outline.
    Edges,
}

/// How wide a joint is on paper, mm, for both its edges to be drawn by scale.
pub const EDGES: f64 = 0.5;
/// The most courses from one header course to the next.
pub const MAX_COURSES: u32 = 24;
/// How many times as long as it is high a herringbone's unit may be, with its joints: a tile's marks lie near its first copy.
const LONGEST: f64 = 12.0;
/// The fewest units a ring holds: one alone would be a circle with a tick in it.
const FEWEST: f64 = 3.0;
/// How far off a basketweave's length may be from a whole number of units, mm.
const SQUARE: f64 = 0.05;

/// A size of unit in common use, mm, to start a bond from (`data/bond-sizes.json`).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Size {
    pub name: String,
    pub length: f64,
    pub height: f64,
    pub joint: f64,
    /// Where the size comes from.
    pub source: String,
}

/// The sizes in common use.
pub fn sizes() -> &'static [Size] {
    static SIZES: OnceLock<Vec<Size>> = OnceLock::new();
    SIZES.get_or_init(|| serde_json::from_str(include_str!("../../data/bond-sizes.json")).unwrap_or_default())
}

/// A bond in rings, a course to a ring.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Round {
    /// The radius the first ring starts at; 0, as near the centre as [`FEWEST`] units go round.
    pub inner: f64,
    /// How many rings; none, as many as reach what they fill.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rings: Option<u32>,
}

/// Units laid in a bond, mm.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Bond {
    pub kind: Kind,
    /// A unit's own length, without the joint. Courses have none.
    #[serde(default, skip_serializing_if = "none")]
    pub length: f64,
    /// Its own height; a course's exposure.
    pub height: f64,
    #[serde(default, skip_serializing_if = "none")]
    pub joint: f64,
    /// Running: how far on each course starts, a part of a unit, 0 to under 1; none, half.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub shift: Option<f64>,
    /// Common: a course of headers every so many; none, 6.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub every: Option<u32>,
    /// How far the whole is turned, degrees counter-clockwise: 45 for a herringbone on the diagonal, 90 for upright boards.
    #[serde(default, skip_serializing_if = "none")]
    pub turned: f64,
    #[serde(default, skip_serializing_if = "by_scale")]
    pub joints: Joints,
    /// The pens of the joints along the units and of those at their ends; none, thin.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bed_pen: Option<Pen>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub head_pen: Option<Pen>,
    /// Round a centre; none, straight.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub round: Option<Round>,
}

fn none(x: &f64) -> bool {
    *x == 0.0
}

fn by_scale(j: &Joints) -> bool {
    *j == Joints::Scale
}

/// A unit: where its corner is, its width and height as it stands, and whether it lies along its course.
#[derive(Clone, Copy)]
struct Unit {
    at: P2,
    w: f64,
    h: f64,
    flat: bool,
}

impl Bond {
    pub fn new(kind: Kind, length: f64, height: f64, joint: f64) -> Bond {
        Bond {
            kind,
            length: if kind == Kind::Courses { 0.0 } else { length },
            height,
            joint,
            shift: None,
            every: None,
            turned: 0.0,
            joints: Joints::Scale,
            bed_pen: None,
            head_pen: None,
            round: None,
        }
    }

    pub fn scaled(&self, k: f64) -> Bond {
        let round = self.round.map(|r| Round { inner: r.inner * k, ..r });
        Bond { length: self.length * k, height: self.height * k, joint: self.joint * k, round, ..*self }
    }

    /// An error saying what to fix.
    pub fn check(&self, who: &str) -> Result<(), String> {
        let size = |x: f64| x.is_finite() && (MIN_SPACING..=MAX_SPACING).contains(&x);
        if !size(self.height) {
            return Err(format!("{who}: a unit's `height` is {MIN_SPACING} to {MAX_SPACING} mm"));
        }
        if self.kind == Kind::Courses {
            if self.length != 0.0 {
                return Err(format!("{who}: courses are bed joints alone and have no `length`; Stack has head joints too"));
            }
        } else if !size(self.length) {
            return Err(format!("{who}: a unit's `length` is {MIN_SPACING} to {MAX_SPACING} mm"));
        }
        let least = if self.kind == Kind::Courses { self.height } else { self.height.min(self.length) };
        if !(self.joint.is_finite() && (0.0..=least).contains(&self.joint)) {
            return Err(format!("{who}: the `joint` is 0 to {least} mm, no wider than the unit"));
        }
        for (given, key, kind) in [(self.shift.is_some(), "shift", Kind::Running), (self.every.is_some(), "every", Kind::Common)] {
            if given && self.kind != kind {
                return Err(format!("{who}: `{key}` is for the {} bond only", kind.word()));
            }
        }
        if self.shift.is_some_and(|x| !(0.0..1.0).contains(&x)) {
            return Err(format!("{who}: `shift` is the part of a unit each course starts on from the last, 0 to under 1"));
        }
        if self.every.is_some_and(|n| !(2..=MAX_COURSES).contains(&n)) {
            return Err(format!("{who}: a course of headers comes `every` 2 to {MAX_COURSES} courses"));
        }
        if !(-360.0..=360.0).contains(&self.turned) {
            return Err(format!("{who}: `turned` is -360 to 360 degrees"));
        }
        if matches!(self.kind, Kind::Herringbone | Kind::Basketweave) && self.length < self.height {
            return Err(format!("{who}: a {} unit is longer than it is high", self.kind.word()));
        }
        if self.headers() && self.header() < MIN_SPACING {
            return Err(format!("{who}: a header is half a unit less half a joint, {} mm, too short to draw", self.header()));
        }
        if self.kind == Kind::Basketweave && (self.weave() * self.high() - self.long()).abs() > SQUARE {
            return Err(format!(
                "{who}: a basketweave's units make squares, so {} of them and their joints are as high as one is long: `height` {:.2} does it",
                self.weave(),
                self.square_height()
            ));
        }
        let most = if self.kind == Kind::Herringbone { LONGEST } else { f64::from(MAX_COURSES) };
        if matches!(self.kind, Kind::Herringbone | Kind::Basketweave) && self.long() > most * self.high() {
            return Err(format!("{who}: a {} unit is at most {most} times as long as it is high", self.kind.word()));
        }
        let (_, across, up) = self.units();
        let again = across.length().max(up.length());
        if again > MAX_SPACING {
            return Err(format!(
                "{who}: its units and their joints are too big: they come again after {again:.0} mm, and a pattern does within {MAX_SPACING}"
            ));
        }
        if let Some(r) = self.round {
            if !self.kind.coursed() {
                return Err(format!("{who}: a {} bond has no courses to go `round` one to a ring; lay it straight", self.kind.word()));
            }
            if self.turned != 0.0 {
                return Err(format!("{who}: a bond that goes `round` is not `turned`; `pattern_angle` turns it about its centre"));
            }
            if !(r.inner.is_finite() && (0.0..=MAX_SPACING).contains(&r.inner)) {
                return Err(format!("{who}: `round`'s `inner`, the radius the first ring starts at, is 0 to {MAX_SPACING}"));
            }
            if r.rings.is_some_and(|n| !(1..=MAX_RINGS).contains(&n)) {
                return Err(format!("{who}: it goes round in 1 to {MAX_RINGS} `rings`, or none given, as many as fit"));
            }
        }
        Ok(())
    }

    /// A unit and its joint, along a course and up.
    fn long(&self) -> f64 {
        self.length + self.joint
    }

    fn high(&self) -> f64 {
        self.height + self.joint
    }

    fn headers(&self) -> bool {
        matches!(self.kind, Kind::Common | Kind::English | Kind::Flemish)
    }

    /// How long a header is: two and a joint are a stretcher.
    pub fn header(&self) -> f64 {
        (self.length - self.joint) * 0.5
    }

    /// How many units a basketweave's square is.
    fn weave(&self) -> f64 {
        (self.long() / self.high()).round().max(1.0)
    }

    /// The height a basketweave of this length and joint takes, nearest the one it has.
    pub fn square_height(&self) -> f64 {
        self.long() / self.weave() - self.joint
    }

    /// The first course's units from `x`, alike all along it, and how far on they come again.
    fn course(&self, at: P2, header: bool) -> ([Option<Unit>; 2], f64) {
        let unit = |x: f64, w: f64| Some(Unit { at: at + P2(x, 0.0), w, h: self.height, flat: true });
        match (self.kind, header) {
            (Kind::Flemish, _) => ([unit(0.0, self.length), unit(self.long(), self.header())], self.long() * 1.5),
            (_, true) => ([unit(0.0, self.header()), None], self.long() * 0.5),
            (_, false) => ([unit(0.0, self.length), None], self.long()),
        }
    }

    /// The units of its tile laid straight, and the vectors it repeats by.
    fn units(&self) -> (Vec<Unit>, P2, P2) {
        let (l, h) = (self.long(), self.high());
        let flat = |x: f64, y: f64| Unit { at: P2(x, y), w: self.length, h: self.height, flat: true };
        let upright = |x: f64, y: f64| Unit { at: P2(x, y), w: self.height, h: self.length, flat: false };
        match self.kind {
            Kind::Courses => (Vec::new(), P2(h, 0.0), P2(0.0, h)),
            Kind::Stack => (vec![flat(0.0, 0.0)], P2(l, 0.0), P2(0.0, h)),
            Kind::Running => (vec![flat(0.0, 0.0)], P2(l, 0.0), P2(l * self.shift.unwrap_or(0.5), h)),
            Kind::Flemish => (self.course(P2(0.0, 0.0), false).0.into_iter().flatten().collect(), P2(l * 1.5, 0.0), P2(l * 0.75, h)),
            Kind::Common | Kind::English => {
                let n = if self.kind == Kind::English { 2 } else { self.every.unwrap_or(6) };
                let mut units: Vec<Unit> = (0..n - 1).map(|i| flat(if i % 2 == 0 { 0.0 } else { l * 0.5 }, f64::from(i) * h)).collect();
                // Headers on the middles of the stretchers under them, a quarter of one on from their joints.
                let header = |x: f64| Unit { at: P2(x, f64::from(n - 1) * h), w: self.header(), h: self.height, flat: true };
                units.extend([header(l * 0.25), header(l * 0.75)]);
                (units, P2(l, 0.0), P2(0.0, f64::from(n) * h))
            }
            Kind::Herringbone => {
                // As many steps back as leave them round the first.
                let back = (l / h * 0.25).round() * -h;
                (vec![flat(back, back), upright(l + back, h - l + back)], P2(h, h), P2(l, -l))
            }
            Kind::Basketweave => {
                let n = self.weave();
                let each = l / n;
                let rows = (0..n as u32).map(f64::from);
                let units = rows.clone().map(|i| flat(0.0, i * each)).chain(rows.map(|i| upright(l + i * each, 0.0))).collect();
                (units, P2(l * 2.0, 0.0), P2(l, l))
            }
        }
    }

    /// `u`'s joints: with `edges` its own outline, else the middles of the joints under it and at its start, each joint then
    /// drawn by one of the two units it lies between.
    fn marks(&self, u: &Unit, edges: bool) -> Vec<Mark> {
        let (along, across) = if u.flat { (self.bed_pen, self.head_pen) } else { (self.head_pen, self.bed_pen) };
        let mark = |a: P2, b: P2, pen| Mark::Line { curve: Curve::line(a, b), pen, color: None };
        let half = if edges { 0.0 } else { self.joint * 0.5 };
        let (a, c) = (u.at - P2(half, half), u.at + P2(u.w + half, u.h + half));
        let (b, d) = (P2(c.0, a.1), P2(a.0, c.1));
        if !edges {
            vec![mark(a, b, along), mark(a, d, across)]
        } else if along == across {
            let curve = Curve::Poly { points: vec![a, b, c, d], arcs: Vec::new(), closed: true };
            vec![Mark::Line { curve, pen: along, color: None }]
        } else {
            vec![mark(a, b, along), mark(b, c, across), mark(c, d, along), mark(d, a, across)]
        }
    }

    /// The joints of a level course of `units`, `long` till they come again: by lines, the one under them all is one line.
    fn course_marks(&self, units: &[Unit], long: f64, edges: bool) -> Vec<Mark> {
        let each = units.iter().flat_map(|u| self.marks(u, edges));
        let Some(first) = units.first().filter(|_| !edges) else { return each.collect() };
        let a = first.at - P2(self.joint * 0.5, self.joint * 0.5);
        let bed = Mark::Line { curve: Curve::line(a, a + P2(long, 0.0)), pen: self.bed_pen, color: None };
        std::iter::once(bed).chain(each.skip(1).step_by(2)).collect()
    }

    /// Whether it draws both edges of its joints where a mm on paper is `scale` mm.
    pub fn edges(&self, scale: f64) -> bool {
        self.joint > 0.0
            && match self.joints {
                // A view's scale is worked out in f32: 10 mm at 1 : 20 is 0.5 on paper, not a hair under.
                Joints::Scale => self.joint >= EDGES * scale * (1.0 - 1e-5),
                Joints::Line => false,
                Joints::Edges => true,
            }
    }

    /// The sine and cosine of how far it is turned.
    fn turning(&self) -> (f64, f64) {
        match self.turned.rem_euclid(360.0) {
            // As exact as they are square.
            0.0 => (0.0, 1.0),
            90.0 => (1.0, 0.0),
            180.0 => (0.0, -1.0),
            270.0 => (-1.0, 0.0),
            t => t.to_radians().sin_cos(),
        }
    }

    /// The lines or the tile it draws, with `edges` both edges of each joint. For one that [`Bond::check`] passes.
    pub fn made(&self, edges: bool) -> (Vec<HatchLine>, Option<Tile>) {
        let (sin, cos) = self.turning();
        let turned = |q: P2| P2(q.0 * cos - q.1 * sin, q.0 * sin + q.1 * cos);
        if self.kind == Kind::Courses {
            let line = |y: f64| HatchLine { origin: turned(P2(0.0, y)), pen: self.bed_pen, ..HatchLine::simple(self.turned, self.high()) };
            let lines = if edges { vec![line(0.0), line(-self.joint)] } else { vec![line(-self.joint * 0.5)] };
            return (lines, None);
        }
        if let Some(r) = self.round {
            return (Vec::new(), Some(self.rings(r, edges)));
        }
        if let Some(steps) = self.steps().filter(|_| !edges) {
            // Whole lines along the beds, and up the heads: a tenth of the strokes a tile of them takes.
            let half = self.joint * 0.5;
            let from = turned(P2(-half, -half));
            let bed = HatchLine { origin: from, pen: self.bed_pen, ..HatchLine::simple(self.turned, self.high()) };
            let head = HatchLine { origin: from, pen: self.head_pen, ..HatchLine::simple(self.turned + 90.0, self.long() / steps) };
            let high = self.high();
            let head = if steps == 1.0 { head } else { HatchLine { shift: -high, dashes: vec![high, -high * (steps - 1.0)], ..head } };
            return (vec![bed, head], None);
        }
        (Vec::new(), Some(self.tile(edges, turned)))
    }

    /// In how many courses a bond of stretchers alone comes round again, if in a whole number of steps along a unit.
    fn steps(&self) -> Option<f64> {
        match self.kind {
            Kind::Stack => Some(1.0),
            Kind::Running => {
                let shift = self.shift.unwrap_or(0.5);
                let steps = (1.0 / shift).round();
                ((2.0..=f64::from(MAX_COURSES)).contains(&steps) && (steps * shift - 1.0).abs() < 1e-9).then_some(steps)
            }
            _ => None,
        }
    }

    /// Its units laid straight, as a tile, each point put where `turned` says.
    fn tile(&self, edges: bool, turned: impl Fn(P2) -> P2) -> Tile {
        let (units, across, up) = self.units();
        let marks = if self.kind.coursed() && !edges {
            // Level courses, the units of each together.
            units.chunk_by(|a, b| a.at.1 == b.at.1).flat_map(|c| self.course_marks(c, across.0, false)).collect()
        } else {
            units.iter().flat_map(|u| self.marks(u, edges)).collect::<Vec<_>>()
        };
        let marks = marks.iter().map(|m| m.map(|c| c.map(&turned))).collect();
        Tile { repeat: Repeat::Grid { across: turned(across), up: turned(up) }, marks }
    }

    /// The bond in rings: each course's units come as many times as fit its own ring.
    fn rings(&self, r: Round, edges: bool) -> Tile {
        let n = match self.kind {
            Kind::English => 2,
            Kind::Common => self.every.unwrap_or(6),
            _ => 1,
        };
        // Each ring takes its joint with it, half under and half over.
        let from = P2(self.joint * 0.5, self.joint * 0.5);
        let (mut marks, mut courses) = (Vec::new(), Vec::new());
        for i in 0..n {
            let (units, unit) = self.course(from, i > 0 && i == n - 1);
            let units: Vec<Unit> = units.into_iter().flatten().collect();
            let of = self.course_marks(&units, unit, edges);
            courses.push(Course { unit, marks: of.len() as u32 });
            marks.extend(of);
        }
        let unit = courses.first().map_or(self.long(), |c| c.unit);
        // As many rings on from where it is told to start as leave no fewer than so many units in the first.
        let least = FEWEST * self.long() / TAU - self.high() * 0.5;
        let inner = r.inner + ((least - r.inner) / self.high()).ceil().max(0.0) * self.high();
        // In a stack the joints line up as near as whole units let them; else no joint runs on through ring after ring.
        let shift = if self.kind == Kind::Stack { Some(0.0) } else { None };
        let courses = if n > 1 { courses } else { Vec::new() };
        let rings = Rings { unit, depth: self.high(), inner, count: None, shift, rings: r.rings, courses };
        Tile { repeat: Repeat::Rings(rings), marks }
    }
}

impl FillPattern {
    /// The model pattern `bond` draws.
    pub fn of_bond(bond: Bond) -> FillPattern {
        // What a check will refuse makes nothing: its numbers may be anything.
        let (lines, tile) = if bond.check("").is_ok() { bond.made(false) } else { (Vec::new(), None) };
        FillPattern { target: Target::Model, lines, drawn: None, tile, bond: Some(bond), cut: Cut::Through }
    }

    /// The pattern as it follows a line: a bond of whole units, a tile, so that one round a closed line can close.
    pub fn following(&self) -> std::borrow::Cow<'_, FillPattern> {
        match &self.bond {
            Some(b) if self.tile.is_none() && b.kind != Kind::Courses && b.check("").is_ok() => {
                let (sin, cos) = b.turning();
                let tile = b.tile(false, |q| P2(q.0 * cos - q.1 * sin, q.0 * sin + q.1 * cos));
                std::borrow::Cow::Owned(FillPattern { lines: Vec::new(), tile: Some(tile), ..self.clone() })
            }
            _ => std::borrow::Cow::Borrowed(self),
        }
    }

    /// The pattern as it is drawn where a mm on paper is `scale` mm: a bond's joints may show both their edges.
    pub fn at_scale(&self, scale: f64) -> std::borrow::Cow<'_, FillPattern> {
        match &self.bond {
            Some(b) if b.edges(scale) && b.check("").is_ok() => {
                let (lines, tile) = b.made(true);
                std::borrow::Cow::Owned(FillPattern { lines, tile, ..self.clone() })
            }
            _ => std::borrow::Cow::Borrowed(self),
        }
    }
}

#[cfg(test)]
mod tests;
