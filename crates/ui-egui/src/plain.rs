//! What a refused command says, in the window's words. The core's messages are for whoever runs commands and name the
//! parameters to give; a person at the window has tools and boxes instead. [`said`] leaves out the command's name, puts the
//! messages met most as the step to take here ([`WORDS`]), and writes sizes in the project's units.

use bimcraft_core::units::Units;
use bimcraft_i18n::msg;

use crate::lang::tf;

/// A message of the core's, `{}` where it names something, and what the window says for it; the numbers are which of the names,
/// in the order the window's words take them. A test looks for each one's words in the core's sources, so a message reworded there is noticed here.
const WORDS: &[(&str, &str, &[usize])] = &[
    (
        "its type `{}` has no structure layer to frame: give the type a layer of function structure (`type` {}) or `unframe` it",
        msg!("Its type {} has no structure to frame: in Edit Type, set a layer's Function to Structure and tick Framed on it"),
        &[0],
    ),
    (
        "only a flat floor is framed, and this one slopes {}°: make it flat (`modify` {slope: 0}) or `unframe` it; sloped members come with roofs",
        msg!("Only a flat floor is framed, and this one slopes {}°: take off its slope arrow"),
        &[0],
    ),
    (
        "only a flat floor is framed, and this one's shape is edited (points or split lines on its top): reset its shape or `unframe` it",
        msg!("Only a flat floor is framed, and this one's shape was edited: use Reset Shape on it"),
        &[],
    ),
    (
        "only a straight wall is framed, and this one turns {}°: straighten it or `unframe` it",
        msg!("Only a straight wall is framed, and this one is curved"),
        &[],
    ),
    (
        "only a roof by footprint is framed, and this one is by extrusion: draw it by its footprint (`roof` {}) or `unframe` it",
        msg!("Only a roof drawn with Roof by Footprint is framed, and this one is an extrusion"),
        &[],
    ),
    (
        "only a roof by footprint is framed, and this one's shape is edited (points or split lines on its top): reset its shape or `unframe` it",
        msg!("Only a roof with its own slopes is framed, and this one's shape was edited: use Reset Shape on it"),
        &[],
    ),
    (
        "no walls enclose an area on {}; give `boundary`",
        msg!("No walls on {} close around an area: draw them, close the gap between them, or draw the outline yourself"),
        &[0],
    ),
    (
        "no walls on {} close around [{}, {}]; give `boundary`",
        msg!("No walls on {} close around that point: draw them, close the gap between them, or draw the outline yourself"),
        &[0],
    ),
    (
        "{} has no level below to roof over; give `boundary`",
        msg!(
            "{} is the lowest level, so there are no walls below it to roof over: open the plan of the level above, or draw the outline yourself"
        ),
        &[0],
    ),
    (
        "a door or window in a curtain wall's panel needs a family with `Width` and `Height`; give `family` and `type`",
        msg!("A curtain wall takes a door or a window whose family has a Width and a Height: pick one of those in Properties"),
        &[],
    ),
    (
        "there are no sheets to print; make one with `sheet` and `place` views on it",
        msg!("There are no sheets to print: make one with New Sheet and place views on it"),
        &[],
    ),
    (
        "there are no walls or floors to look at; draw some, or give `start` and `end`",
        msg!("There are no walls or floors to look at yet: draw some first"),
        &[],
    ),
    (
        "a shaped floor takes its falls from its points, not a slope arrow too: `modify` its `slope` to 0, or `reset_shape`",
        msg!("A floor takes its falls from its points or from a slope arrow, not both: take off the slope arrow, or use Reset Shape"),
        &[],
    ),
    (
        "material `{}` isn't in the library; add it with `material`",
        msg!("There is no material {} in the project: add it in Materials"),
        &[0],
    ),
    (
        "the view and its title, {} mm at 1 : {}, reach past the {} mm paper: give `at`, a smaller `scale` or a larger sheet",
        msg!("Part of the view or its title is off the sheet: move it in, give it a smaller scale, or use a larger sheet"),
        &[],
    ),
    (
        "the viewport frame and its title are {} mm at 1 : {}, and the title block's drawing area {} mm: choose a smaller view scale or give `at`",
        msg!("The view and its title don't fit the title block's drawing area: give the view a smaller scale, or use a larger sheet"),
        &[],
    ),
    ("isn't a simple outline: {}; redraw it with `edit_boundary`", msg!("isn't a simple outline: {}. Redraw it with Edit Boundary"), &[0]),
];

/// Put round a name in the window's words, which have no backticks to say that it is one; never shown.
const NAME: char = '\u{2}';

/// What `error` (or a reply's warning), command `id`'s, says in the window.
pub(crate) fn said(id: &str, error: String, units: Units) -> String {
    // Groups' own question reads its error by its start.
    if bimcraft_core::groups::is_conflict(&error) {
        return error;
    }
    let text = error.strip_prefix(id).and_then(|rest| rest.strip_prefix(": ")).unwrap_or(&error);
    let found = WORDS.iter().find_map(|(core, window, order)| {
        let (before, names) = read(core, text)?;
        let quoted = |i: usize| core.split("{}").nth(i).is_some_and(|p| p.ends_with('`'));
        let name = |i: &usize| names.get(*i).map(|n| if quoted(*i) { format!("{NAME}{n}{NAME}") } else { n.to_string() });
        let names: Vec<String> = order.iter().filter_map(name).collect();
        let names: Vec<&str> = names.iter().map(String::as_str).collect();
        Some(format!("{before}{}", tf(window, &names)))
    });
    outside_names(&found.unwrap_or_else(|| text.to_string()), units)
}

/// `text` with its sizes in the project's units, but for those in a name (`Brick 200 mm`).
fn outside_names(text: &str, units: Units) -> String {
    let mut out = String::new();
    let mut within = None;
    for part in text.split_inclusive(['`', NAME]) {
        let (said, mark) = match part.chars().next_back().filter(|c| matches!(*c, '`' | NAME)) {
            Some(c) => (&part[..part.len() - c.len_utf8()], Some(c)),
            None => (part, None),
        };
        out.push_str(&if within.is_some() { said.to_string() } else { sizes(said, units) });
        if let Some(c) = mark {
            if c == '`' {
                out.push(c);
            }
            within = match within {
                None => Some(c),
                Some(open) if open == c => None,
                open => open,
            };
        }
    }
    out
}

/// What stands before `pattern` in `text`, and what its `{}`s are there; none where it isn't what the text ends with. A pattern
/// that starts with a name takes the whole text.
fn read<'a>(pattern: &str, text: &'a str) -> Option<(&'a str, Vec<&'a str>)> {
    let mut parts = pattern.split("{}");
    let first = parts.next()?;
    let at = text.find(first)?;
    let (before, mut rest) = (&text[..at], &text[at + first.len()..]);
    let mut names = Vec::new();
    let parts: Vec<&str> = parts.collect();
    for (i, part) in parts.iter().enumerate() {
        let end = if i + 1 == parts.len() {
            rest.len().checked_sub(part.len()).filter(|e| rest.ends_with(part) && rest.is_char_boundary(*e))
        } else {
            rest.find(part)
        }?;
        names.push(&rest[..end]);
        rest = &rest[end + part.len()..];
    }
    rest.is_empty().then_some((before, names))
}

/// `text` with its millimetres in the project's units, where those are feet or inches: `3000 mm`, `210 × 297 mm`, `0 to 60 mm`.
fn sizes(text: &str, units: Units) -> String {
    if !units.imperial() {
        return text.to_string();
    }
    let mut out = String::new();
    let mut rest = text;
    while let Some(at) = rest.find(" mm") {
        let (before, after) = (&rest[..at], &rest[at + 3..]);
        if after.starts_with(|c: char| c.is_alphanumeric() || matches!(c, '²' | '³' | '/')) {
            out.push_str(&rest[..at + 3]);
            rest = after;
            continue;
        }
        // The numbers the unit is said once for, the last first.
        let mut said: Vec<(String, &str)> = Vec::new();
        let mut head = before;
        while let Some((left, shown)) = number(head, units) {
            head = left;
            let joint = [" × ", " to ", " and "].into_iter().find(|j| left.strip_suffix(j).is_some_and(|l| number(l, units).is_some()));
            said.push((shown, joint.unwrap_or_default()));
            match joint {
                Some(j) => head = &left[..left.len() - j.len()],
                None => break,
            }
        }
        if said.is_empty() {
            out.push_str(&rest[..at + 3]);
        } else {
            out.push_str(head);
            for (shown, joint) in said.iter().rev() {
                out.push_str(joint);
                out.push_str(shown);
            }
        }
        rest = after;
    }
    out.push_str(rest);
    out
}

/// The number `text` ends with, in `units`, and what is before it; none where it would read as nothing.
fn number(text: &str, units: Units) -> Option<(&str, String)> {
    let start = text
        .rfind(|c: char| !(c.is_ascii_digit() || matches!(c, '.' | '-' | '+')))
        .map_or(0, |i| i + text[i..].chars().next().map_or(1, char::len_utf8));
    let mm: f64 = text[start..].parse().ok()?;
    // Under a foot, inches alone.
    let shown = if mm != 0.0 && mm.abs() < 304.8 - 0.01 { units.paper(mm) } else { units.with_unit(mm) };
    (mm == 0.0 || (shown != units.with_unit(0.0) && shown != units.paper(0.0))).then(|| (&text[..start], shown))
}

#[cfg(test)]
mod tests {
    use super::*;
    use bimcraft_core::engine::Session;
    use serde_json::{Value, json};

    /// What command `id` is refused with on `s`, as the window says it.
    fn refused(s: &mut Session, id: &str, params: Value) -> String {
        said(id, s.execute(id, &params).expect_err("refused"), s.model.units)
    }

    #[test]
    fn sizes_are_in_the_projects_units_and_nothing_else_is_touched() {
        let feet = Units::FeetInches;
        assert_eq!(sizes("too short (304.8 mm)", feet), "too short (1'-0\")");
        assert_eq!(sizes("it is 0 to 609.6 mm, not 25.4 mm", feet), "it is 0'-0\" to 2'-0\", not 1\"");
        assert_eq!(sizes("304.8 × 609.6 mm paper", feet), "1'-0\" × 2'-0\" paper");
        assert_eq!(sizes("95 mm² and 80 mm/h, under 0.01 mm", feet), "95 mm² and 80 mm/h, under 0.01 mm");
        assert_eq!(sizes("too short (304.8 mm)", Units::Metres), "too short (304.8 mm)");
    }

    #[test]
    fn a_size_in_a_name_is_left_as_the_name_has_it() {
        let feet = Units::FeetInches;
        assert_eq!(said("wall", "type `Brick 200 mm` is 609.6 mm".into(), feet), "type `Brick 200 mm` is 2'-0\"");
        let e = said("paint", "material `Oak 20 mm` isn't in the library; add it with `material`".into(), feet);
        assert_eq!(e, "There is no material Oak 20 mm in the project: add it in Materials");
    }

    #[test]
    fn a_refusal_says_the_step_to_take_at_the_window() {
        let mut s = Session::new();
        let e = refused(&mut s, "floor", json!({}));
        assert!(e.starts_with("No walls on ") && !e.contains('`'), "{e}");
        let e = refused(&mut s, "ceiling", json!({"point": [0, 0]}));
        assert!(e.contains("close around that point") && !e.contains('`'), "{e}");
        let level = s.model.levels()[0].1.name.clone();
        let e = refused(&mut s, "roof", json!({"level": level}));
        assert!(e.contains("is the lowest level") && !e.contains('`'), "{e}");
    }

    /// Each message the window rewords is one the core still has, word for word.
    #[test]
    fn every_message_reworded_is_one_of_the_cores() {
        let folder = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../core/src");
        // The sources' text as it reads: lines joined where a string goes on, `{name}` as `{}`, `{{` as `{`.
        let plain = |s: &str| {
            let mut out = String::new();
            let mut chars = s.chars().peekable();
            while let Some(c) = chars.next() {
                match c {
                    '\\' if chars.peek() == Some(&'\n') => while chars.next_if(|c| c.is_whitespace()).is_some() {},
                    '{' | '}' if chars.peek() == Some(&c) => {
                        chars.next();
                        out.push(c);
                    }
                    _ => out.push(c),
                }
            }
            out
        };
        let files = ["commands.rs", "model.rs", "framing.rs", "framing/floor.rs", "framing/roof.rs", "sheet.rs", "sketch.rs"];
        let source: String = files.iter().map(|f| plain(&std::fs::read_to_string(folder.join(f)).unwrap())).collect();
        for (core, _, _) in WORDS {
            for piece in core.split("{}").flat_map(|p| p.split(['{', '}'])).filter(|p| p.trim().len() > 3) {
                assert!(source.contains(piece), "the core no longer says `{piece}`");
            }
        }
    }
}
