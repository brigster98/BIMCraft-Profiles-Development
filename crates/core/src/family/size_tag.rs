//! The Size Tag: the annotation family a door's or a window's tag can be drawn by to show its size, 3'-0" x 5'-0" as 3⁰5⁰, with
//! a second line for its Comments. A family like any other, made of a label's parts, so the Family Editor changes it.

use std::borrow::Cow;

use serde_json::json;

use super::Family;
use crate::headings::HeadingFamily;
use crate::model::Model;
use crate::size_text::LabelBackground;
use crate::units::Units;

/// The family's name in a project.
pub const NAME: &str = "Size Tag";
/// What lies behind a new one's lettering.
pub const BACKGROUND: LabelBackground = LabelBackground::Opaque;
/// Its lettering's height, mm on paper: the inches' and the second line's, as every tag's.
const HEIGHT: f64 = 2.0;

/// A new Size Tag for a project in `units`: feet and inches run together, or millimetres as 900 x 2100. It reads Nominal Width
/// and Nominal Height where what it tags has them, else its Width and Height, and the Comments under them where there are any,
/// VENT before them where its Vent is ticked: a window that opens.
pub fn starter(units: Units) -> Result<Family, String> {
    let (width, height, parts) = if units.imperial() {
        let part = |parameter: &str| json!({"parameter": parameter, "format": "feet_inches"});
        (914.4, 1524.0, [part("Nominal Width"), part("Nominal Height")])
    } else {
        let part = |parameter: &str, suffix: &str| json!({"parameter": parameter, "suffix": suffix});
        (900.0, 2100.0, [part("Nominal Width", " x "), part("Nominal Height", "")])
    };
    let [first, mut second] = parts;
    second["break"] = json!(true);
    let mut f: Family = serde_json::from_value(json!({
        "category": "annotation",
        "parameters": [
            {"name": "Nominal Width", "kind": "length", "instance": true, "value": width},
            {"name": "Nominal Height", "kind": "length", "instance": true, "value": height},
            {"name": "Vent", "kind": "yesno", "instance": true, "value": false},
            {"name": "Comments", "kind": "text", "instance": true, "value": ""},
        ],
        "types": {"Standard": {}},
        "symbols": [{"text": {
            "at": [0.0, 0.0], "height": HEIGHT, "value": "", "align": "center", "valign": "middle", "background": BACKGROUND,
            "parts": [first, second, {"parameter": "Vent", "prefix": "VENT ", "format": "if_yes"}, {"parameter": "Comments"}],
        }}],
    }))
    .map_err(|e| e.to_string())?;
    f.settle_labels();
    f.check(&|_| true)?;
    Ok(f)
}

/// The families a tag of project `m` may be drawn by, each with what a front end calls it ([`called`]): the Size Tag first,
/// whether the project has it yet or not, then every annotation family drawn at a size on paper that has a label to fill in. One
/// of several types is offered type by type.
pub fn offered(m: &Model) -> Vec<(String, HeadingFamily)> {
    let of = |family: &str, type_name: Option<&String>| HeadingFamily {
        family: family.to_string(),
        type_name: type_name.cloned(),
        offset: [0.0, 0.0],
        params: Default::default(),
        bindings: Default::default(),
    };
    let mut out = Vec::new();
    if !m.families.contains_key(NAME) {
        out.push(of(NAME, None));
    }
    let fits = |f: &Family| f.is_annotation() && f.paper_scale() && !f.shown_by_labels().is_empty();
    let (own, rest): (Vec<_>, Vec<_>) = m.families.iter().filter(|(_, f)| fits(f)).partition(|(n, _)| n.as_str() == NAME);
    for (name, f) in own.into_iter().chain(rest) {
        if f.types.len() > 1 {
            out.extend(f.types.keys().map(|t| of(name, Some(t))));
        } else {
            out.push(of(name, None));
        }
    }
    out.into_iter().map(|hf| (called(m, &hf), hf)).collect()
}

/// What a front end calls the family `hf` a tag is drawn by: its name, with its type's where it has several.
pub fn called(m: &Model, hf: &HeadingFamily) -> String {
    match m.families.get(&hf.family) {
        Some(f) if f.types.len() > 1 => format!("{} : {}", hf.family, hf.type_name(f)),
        _ => hf.family.clone(),
    }
}

/// `m` with the family a tag names in it: `m` itself, or before the first Size Tag, a copy that has one, for a front end to
/// show the tag a click would place.
pub fn with_family<'m>(m: &'m Model, family: &str) -> Cow<'m, Model> {
    if family != NAME || m.families.contains_key(NAME) {
        return Cow::Borrowed(m);
    }
    match starter(m.units) {
        Ok(f) => {
            let mut copy = m.clone();
            copy.families.insert(NAME.to_string(), f);
            Cow::Owned(copy)
        }
        Err(_) => Cow::Borrowed(m),
    }
}
