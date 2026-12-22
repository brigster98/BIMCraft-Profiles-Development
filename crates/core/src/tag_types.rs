//! Tag types: what the tags of each say of what they name (its parameters, with words round them), the text type they are
//! lettered in, the shape round them and what is behind them. A type is for one category. A tag that names no type draws as
//! tags did before there were any: one field, a door's in a box, a window's in a hexagon.
//!
//! A tag of a type holds no place of its own until it is moved by hand: [`Model::tag_head`] says where it stands, from what
//! it names and its type, each time it is asked. So a type's change, or a thicker wall, changes no tag.

use std::collections::BTreeMap;

use bimcraft_i18n::msg;
use serde::{Deserialize, Serialize};

use crate::family::{LabelPart, MAX_LABEL_PARTS};
use crate::geom::P2;
use crate::model::{Element, Guid, MAX_TEXT, Model, Tag};
use crate::rooms::Rooms;

/// The most tag types a project holds.
pub const MAX_TYPES: usize = 1000;

/// The categories whose elements can be tagged: what has a place in a plan and fields to read.
pub const CATEGORIES: [&str; 25] = [
    "door",
    "window",
    "room",
    "wall",
    "column",
    "structuralcolumn",
    "footing",
    "component",
    "floor",
    "ceiling",
    "roof",
    "stair",
    "ramp",
    "toposolid",
    "propertyline",
    "beam",
    "stripfooting",
    "pipe",
    "duct",
    "conduit",
    "cabletray",
    "wire",
    "downconductor",
    "groundconductor",
    "curb",
];

/// The shape round a tag's words.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum TagShape {
    #[default]
    None,
    Box,
    Hexagon,
    Circle,
}

impl TagShape {
    pub const ALL: [TagShape; 4] = [TagShape::None, TagShape::Box, TagShape::Hexagon, TagShape::Circle];

    pub fn name(self) -> &'static str {
        match self {
            TagShape::None => msg!("None"),
            TagShape::Box => msg!("Box"),
            TagShape::Hexagon => msg!("Hexagon"),
            TagShape::Circle => msg!("Circle"),
        }
    }

    /// The shape a new type for `category` starts with, as its tags without a type are drawn.
    pub fn usual(category: &str) -> TagShape {
        match category {
            "door" => TagShape::Box,
            "window" => TagShape::Hexagon,
            _ => TagShape::None,
        }
    }

    /// Its outline round a text `w` by `h` from its middle to its sides (y down, any unit); none for no shape. `out` is how far
    /// a hexagon's points reach past its sides.
    pub fn outline(self, w: f32, h: f32, out: f32) -> Option<Vec<(f32, f32)>> {
        match self {
            TagShape::None => None,
            TagShape::Box => Some(vec![(-w, -h), (w, -h), (w, h), (-w, h)]),
            TagShape::Hexagon => Some(vec![(-w - out, 0.0), (-w, -h), (w, -h), (w + out, 0.0), (w, h), (-w, h)]),
            TagShape::Circle => {
                let r = w.hypot(h);
                Some((0..48).map(|i| (i as f32 * std::f32::consts::TAU / 48.0).sin_cos()).map(|(s, c)| (r * c, r * s)).collect())
            }
        }
    }
}

/// What is behind a tag's words.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum TagBackground {
    /// Paper, hiding what it lies over.
    #[default]
    Solid,
    Clear,
}

/// A tag type.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TagType {
    /// The category it is for, one of [`CATEGORIES`].
    pub of: String,
    /// What it says, in order.
    pub parts: Vec<LabelPart>,
    /// The project's text type it is lettered in; none, the drawing's own lettering, as a tag without a type.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub text_type: Option<String>,
    #[serde(default)]
    pub shape: TagShape,
    #[serde(default)]
    pub background: TagBackground,
}

impl TagType {
    /// A new type for `category`: what a tag of it without a type draws.
    pub fn new(category: &str) -> TagType {
        TagType {
            of: category.to_string(),
            parts: vec![part(Tag::usual(category))],
            text_type: None,
            shape: TagShape::usual(category),
            background: TagBackground::Solid,
        }
    }

    /// Whether type `name` is sound in `m`.
    pub fn check(&self, m: &Model, name: &str) -> Result<(), String> {
        let who = format!("tag type `{name}`");
        if name.trim().is_empty() || name.chars().count() > MAX_TEXT || name.chars().any(char::is_control) {
            return Err(format!("a tag type's name is 1 to {MAX_TEXT} characters on one line"));
        }
        if !CATEGORIES.contains(&self.of.as_str()) {
            return Err(format!("{who}: there are no tags of `{}`; `of` is one of {}", self.of, CATEGORIES.join(", ")));
        }
        if self.parts.is_empty() || self.parts.len() > MAX_LABEL_PARTS {
            return Err(format!("{who}: `parts` is 1 to {MAX_LABEL_PARTS} parameters, not {}", self.parts.len()));
        }
        let fields = crate::schedule::fields(m, &self.of);
        for p in &self.parts {
            if !fields.iter().any(|(n, _)| *n == p.parameter) {
                let there: Vec<&str> = fields.iter().map(|(n, _)| n.as_str()).collect();
                return Err(format!("{who}: {} has no field `{}`; its fields are: {}", self.of, p.parameter, there.join(", ")));
            }
            for (what, said) in [("prefix", &p.prefix), ("suffix", &p.suffix), ("sample", &p.sample)] {
                if said.chars().count() > MAX_TEXT || said.chars().any(char::is_control) {
                    return Err(format!("{who}: a part's `{what}` is up to {MAX_TEXT} characters on one line"));
                }
            }
            if !p.sample.is_empty() {
                return Err(format!("{who}: `sample` is a family's label's; a tag type shows what is there"));
            }
        }
        if let Some(t) = &self.text_type
            && !m.text_types.contains_key(t)
        {
            let there: Vec<&str> = m.text_types.keys().map(String::as_str).collect();
            return Err(format!("{who}: there's no text type `{t}` (there are: {})", there.join(", ")));
        }
        Ok(())
    }

    /// What a tag of it says of `host`: each part that has a value, its words round it, a space between two on a line; empty
    /// when none has one. A part without a value takes its words with it, and a line of such parts isn't there.
    pub fn text(&self, m: &Model, host: Guid, rooms: &Rooms) -> String {
        let mut lines = vec![String::new()];
        for p in &self.parts {
            let value = crate::schedule::field_text_with(m, host, &p.parameter, rooms).filter(|v| !v.trim().is_empty());
            if let (Some(v), Some(line)) = (value, lines.last_mut()) {
                if !line.is_empty() {
                    line.push(' ');
                }
                line.push_str(&format!("{}{v}{}", p.prefix, p.suffix));
            }
            if p.line_break && lines.last().is_some_and(|l| !l.is_empty()) {
                lines.push(String::new());
            }
        }
        if lines.last().is_some_and(String::is_empty) {
            lines.pop();
        }
        lines.join("\n")
    }

    pub(crate) fn reads(&self, parameter: &str) -> bool {
        self.parts.iter().any(|p| p.parameter == parameter)
    }
}

/// `parameter` alone, no words round it.
pub fn part(parameter: &str) -> LabelPart {
    LabelPart { parameter: parameter.to_string(), prefix: String::new(), suffix: String::new(), sample: String::new(), line_break: false }
}

impl Model {
    /// Tag `t`'s type; none for one that draws as tags without a type do.
    pub fn tag_type(&self, t: &Tag) -> Option<&TagType> {
        self.tag_types.get(t.type_name.as_ref()?)
    }

    /// How far tag `t` stands from the point it names: where it was put by hand, else where a new tag of its host goes.
    pub fn tag_place(&self, t: &Tag) -> P2 {
        t.offset.unwrap_or_else(|| self.tag_offset(t.host))
    }

    /// The point tag `t` names and where its words stand; none while what it names has no place.
    pub fn tag_head(&self, t: &Tag) -> Option<(P2, P2)> {
        let anchor = self.anchor(t.host)?;
        Some((anchor, anchor + self.tag_place(t)))
    }

    /// The tags of type `name`.
    pub fn tags_of_type<'a>(&'a self, name: &'a str) -> impl Iterator<Item = crate::ids::Id> + 'a {
        self.elements.iter().filter(move |(_, e)| matches!(e, Element::Tag(t) if t.type_name.as_deref() == Some(name))).map(|(id, _)| *id)
    }

    /// The names of the tag types for `category`.
    pub fn tag_types_for<'a>(&'a self, category: &'a str) -> impl Iterator<Item = &'a String> + 'a {
        self.tag_types.iter().filter(move |(_, t)| t.of == category).map(|(n, _)| n)
    }

    /// Tag `t` put right after a change to its type: a tag of a type says what the type does, so it has no `label`; one
    /// that stands where its type puts it holds no offset; one of no type always holds its own.
    pub(crate) fn settle_tag(&self, before: &Tag, t: &mut Tag) {
        if t.type_name.is_some() && before.type_name.is_none() {
            if t.label == before.label {
                t.label = None;
            }
            if t.offset == before.offset && t.offset == Some(self.tag_offset(t.host)) {
                t.offset = None;
            }
        }
        if t.type_name.is_none() && t.offset.is_none() {
            t.offset = Some(self.tag_offset(t.host));
        }
    }
}

/// The tag types a project starts with.
pub fn types() -> BTreeMap<String, TagType> {
    BTreeMap::new()
}
