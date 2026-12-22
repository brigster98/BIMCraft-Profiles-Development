//! Sizes as window and door tags letter them: feet and inches run together, 3'-0" x 5'-0" as 3⁰5⁰, the inches smaller and
//! raised so the two never read as one number. A label's part asks for it (`LabelPart::format`), [`feet_inches`] says it, and
//! [`layout`] letters it in any text type: the text type's size is the inches' and the other words', and the feet are taller.
//! The gaps are measured from ink to ink, so they hold in any font.

use serde::{Deserialize, Serialize};

use crate::text::{LINE_PITCH, Layout, Placed, TextType};

/// The inches' height, of the feet's.
const INCH_HEIGHT: f64 = 0.70;
/// How far the inches stand above the feet's baseline, of the feet's height.
const INCH_RAISE: f64 = 0.27;
/// From the feet to their inches, ink to ink, of the feet's height.
const FEET_TO_INCHES: f64 = 0.15;
/// From the inches to the next feet, ink to ink, of the feet's height.
const INCHES_TO_FEET: f64 = 0.25;
/// Between two digits of one number, ink to ink, of their own height: the 1s of an 11 stand closer than two numbers do.
const DIGIT_GAP: f64 = 0.15;
/// How far an opaque label's background reaches past its lettering, mm on paper.
pub(crate) const BACKGROUND_OFFSET: f64 = 0.5;
/// The finest fraction of an inch a size shows, 1/64.
const FINEST: i64 = 64;

/// How a label's part says its value.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PartFormat {
    /// A length in feet and small raised inches: 3⁰, 2¹⁰.
    FeetInches,
    /// A yes or no by the part's own words, its prefix and suffix: there when it is yes, and nothing when it is no.
    IfYes,
}

/// What lies behind a label's lettering.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LabelBackground {
    /// Whatever is drawn there.
    #[default]
    Transparent,
    /// The paper, a box round each line.
    Opaque,
}

impl LabelBackground {
    pub fn is_transparent(&self) -> bool {
        *self == LabelBackground::Transparent
    }
}

/// A length, mm, as feet and raised inches: 3⁰, 2¹⁰, and 3⁰⁻³⁄⁴ for 3'-0 3/4", to 1/64", so a size between two whole inches is
/// never said to be one of them. `?` for what is no size.
pub fn feet_inches(mm: f64) -> String {
    let parts = mm / 25.4 * FINEST as f64;
    if !(parts.is_finite() && parts > 0.0 && parts < 1e12) {
        return "?".into();
    }
    let parts = parts.round() as i64;
    let (feet, rest) = (parts / (12 * FINEST), parts % (12 * FINEST));
    let (inches, mut top) = (rest / FINEST, rest % FINEST);
    let mut out = format!("{feet}{}", raised(&inches.to_string()));
    if top > 0 {
        let mut bottom = FINEST;
        while top % 2 == 0 {
            (top, bottom) = (top / 2, bottom / 2);
        }
        out.push_str(&raised(&format!("-{top}/{bottom}")));
    }
    out
}

/// The small raised characters, beside what each is lettered as.
const RAISED: [(char, char); 12] = [
    ('⁰', '0'),
    ('¹', '1'),
    ('²', '2'),
    ('³', '3'),
    ('⁴', '4'),
    ('⁵', '5'),
    ('⁶', '6'),
    ('⁷', '7'),
    ('⁸', '8'),
    ('⁹', '9'),
    ('⁻', '-'),
    ('⁄', '/'),
];

fn raised(text: &str) -> String {
    text.chars().map(|c| RAISED.iter().find(|(_, plain)| *plain == c).map_or(c, |(r, _)| *r)).collect()
}

/// What a character of a size is.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Figure {
    Feet,
    Inches,
    Other,
}

/// What each character of `line` is: an inch's when it is a raised one, a foot's when it is a digit of the number just before
/// one.
fn figures(line: &[char]) -> Vec<Figure> {
    let mut out = vec![Figure::Other; line.len()];
    for i in (0..line.len()).rev() {
        out[i] = if RAISED.iter().any(|(r, _)| *r == line[i]) {
            Figure::Inches
        } else if line[i].is_ascii_digit() && out.get(i + 1).is_some_and(|next| *next != Figure::Other) {
            Figure::Feet
        } else {
            Figure::Other
        };
    }
    out
}

/// Where a letter's ink starts and ends along its line, from its left end, mm; none for one that draws nothing.
fn ink(c: &Placed, l: &Layout) -> Option<(f64, f64)> {
    let half = f64::from(c.shape.stroke) / 2.0;
    let filled = c.shape.fill.iter().flatten().map(|p| (f64::from(p.0), 0.0));
    let lined = c.shape.strokes.iter().flatten().map(|p| (f64::from(p.0), half));
    let (lo, hi) = filled.chain(lined).fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), (x, h)| (lo.min(x - h), hi.max(x + h)));
    let k = l.size * c.scale * l.width_factor;
    (lo <= hi).then_some((lo * k, hi * k))
}

/// `text` laid out in type `t` with its sizes lettered as sizes: every raised character small and up, the number before one
/// taller, and the gaps between them this module's. The rest is as [`crate::text::layout`] lays it out.
pub(crate) fn layout(t: &TextType, text: &str) -> Layout {
    let plain: String = text.chars().map(|c| RAISED.iter().find(|(r, _)| *r == c).map_or(c, |(_, plain)| *plain)).collect();
    let mut l = crate::text::layout(t, &plain, &crate::text::styles(t, &plain, false, &[]));
    let mut taller = 0.0;
    let lines: Vec<Vec<char>> = text.split('\n').map(|s| s.chars().collect()).collect();
    let mut bytes = 0;
    for (n, chars) in lines.iter().enumerate() {
        let of = figures(chars);
        let Some(mut line) = l.lines.get(n).cloned() else { break };
        if of.contains(&Figure::Feet) {
            taller += (1.0 / INCH_HEIGHT - 1.0) * l.size;
            line.top += taller - (1.0 / INCH_HEIGHT - 1.0) * l.size;
        } else {
            line.top += taller;
        }
        line.baseline += taller;
        let feet = l.size / INCH_HEIGHT;
        let (mut x, mut before): (f64, Option<(Figure, f64, f64)>) = (0.0, None);
        for ((c, figure), ch) in line.chars.iter_mut().zip(&of).zip(chars) {
            // Its place in the text as it was given, whose raised digits take more bytes than plain ones.
            c.text_range = bytes..bytes + ch.len_utf8();
            bytes += ch.len_utf8();
            (c.scale, c.rise) = match figure {
                Figure::Feet => (1.0 / INCH_HEIGHT, 0.0),
                Figure::Inches => (1.0, INCH_RAISE / INCH_HEIGHT),
                Figure::Other => (1.0, 0.0),
            };
            c.advance *= c.scale;
            let own = ink(c, &l);
            // `x` is where it stands by the letters' own widths; a size's figures stand by their ink.
            if let (Some((was, end, high)), Some((start, _))) = (before, own) {
                let gap = x + start - end;
                match (was, *figure) {
                    (Figure::Feet, Figure::Inches) => x += FEET_TO_INCHES * feet - gap,
                    (Figure::Inches, Figure::Feet) => x += INCHES_TO_FEET * feet - gap,
                    (Figure::Feet, Figure::Feet) | (Figure::Inches, Figure::Inches) => x += DIGIT_GAP * high - gap,
                    _ => {}
                }
            }
            c.x = x;
            before = own.map(|(_, hi)| (*figure, x + hi, l.size * c.scale));
            x += c.advance + l.letter_spacing;
        }
        bytes += 1;
        line.width = line.chars.last().map_or(0.0, |c| c.x + c.advance);
        if let Some(slot) = l.lines.get_mut(n) {
            *slot = line;
        }
    }
    l.width = l.lines.iter().map(|l| l.width).fold(0.0, f64::max);
    l.height = l.lines.last().map_or(l.size, |line| line.baseline + 0.3 * l.size);
    l
}

/// The boxes an opaque label of layout `l` stands on: one round each line's ink, [`BACKGROUND_OFFSET`] out, two lines' meeting
/// halfway between them. Left, top, right, bottom, mm; a line that draws nothing has none.
pub(crate) fn backgrounds(l: &Layout) -> Vec<[f64; 4]> {
    let slant = f64::from(crate::text::SLANT);
    let mut out: Vec<(usize, [f64; 4])> = Vec::new();
    for (n, line) in l.lines.iter().enumerate() {
        let mut b = [f64::INFINITY, f64::INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY];
        for c in &line.chars {
            let half = f64::from(c.shape.stroke) / 2.0;
            let k = l.size * c.scale;
            for (p, h) in c.shape.fill.iter().flatten().map(|p| (p, 0.0)).chain(c.shape.strokes.iter().flatten().map(|p| (p, half))) {
                let (gx, gy) = (f64::from(p.0), f64::from(p.1));
                let x = c.x + (gx * l.width_factor + if c.slant { slant * gy } else { 0.0 }) * k;
                let y = line.baseline - c.rise * l.size - gy * k;
                b = [b[0].min(x - h * k), b[1].min(y - h * k), b[2].max(x + h * k), b[3].max(y + h * k)];
            }
        }
        if b[0] <= b[2] {
            out.push((n, [b[0] - BACKGROUND_OFFSET, b[1] - BACKGROUND_OFFSET, b[2] + BACKGROUND_OFFSET, b[3] + BACKGROUND_OFFSET]));
        }
    }
    for i in 1..out.len() {
        if out[i].0 == out[i - 1].0 + 1 && (out[i].1[1] - out[i - 1].1[3]).abs() < LINE_PITCH * l.size {
            let middle = (out[i].1[1] + out[i - 1].1[3]) / 2.0;
            (out[i - 1].1[3], out[i].1[1]) = (middle, middle);
        }
    }
    out.into_iter().map(|(_, b)| b).collect()
}
