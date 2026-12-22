//! The Size Tag: the annotation family a door's or a window's tag can be drawn by to show its size, 3'-0" x 5'-0" as 3⁰5⁰, with
//! a second line for its Comments. A family like any other, made of a label's parts, so the Family Editor changes it.

use serde_json::json;

use super::Family;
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
