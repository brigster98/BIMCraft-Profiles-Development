//! Tag types: what the tags of each say of what they name (its parameters, with words round them), the text type they are
//! lettered in, the shape round them and what is behind them. A type is for one category. A tag that names no type draws as
//! tags did before there were any: one field, a door's in a box, a window's in a hexagon.
//!
//! A tag of a type holds no place of its own until it is moved by hand: [`Model::tag_head`] says where it stands, from what
//! it names and its type, each time it is asked. So a type's change, or a thicker wall, changes no tag.
//!
//! A kind is what a type is for: a category, or of components those of one family category (`component/plumbing`). Each kind
//! may have a default (`Model::tag_defaults`), which a new tag of it takes; a component's falls back to `component`'s.

use bimcraft_i18n::msg;
use serde::{Deserialize, Serialize};

use crate::engine::Session;
use crate::family::{Category, LabelPart, MAX_LABEL_PARTS};
use crate::geom::P2;
use crate::ids::Id;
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
    /// The kind it is for: one of [`CATEGORIES`], or `component/` and a family category.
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
    /// A new type for `kind`: what a tag of it without a type draws.
    pub fn new(kind: &str) -> TagType {
        let category = category_of(kind);
        TagType {
            of: kind.to_string(),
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
        if !is_kind(&self.of) {
            return Err(format!(
                "{who}: there are no tags of `{}`; `of` is one of {}, or component/furniture and the like",
                self.of,
                CATEGORIES.join(", ")
            ));
        }
        if self.parts.is_empty() || self.parts.len() > MAX_LABEL_PARTS {
            return Err(format!("{who}: `parts` is 1 to {MAX_LABEL_PARTS} parameters, not {}", self.parts.len()));
        }
        let fields = crate::schedule::fields(m, category_of(&self.of));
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

/// The category of kind `kind`: what is before its slash.
pub fn category_of(kind: &str) -> &str {
    kind.split_once('/').map_or(kind, |(c, _)| c)
}

/// The kind of components of families of `category`; none for families that aren't components.
fn component_kind(category: Category) -> Option<String> {
    if !(Category::PLACED.contains(&category) || category == Category::Casework) {
        return None;
    }
    let name = serde_json::to_value(category).ok()?;
    Some(format!("component/{}", name.as_str()?))
}

/// Every kind a tag type may be for.
pub fn kinds() -> Vec<String> {
    let of = |c: &str| {
        let own = [Category::Casework].into_iter().chain(Category::PLACED).filter_map(component_kind);
        std::iter::once(c.to_string()).chain(own.filter(|_| c == "component")).collect::<Vec<_>>()
    };
    CATEGORIES.iter().flat_map(|c| of(c)).collect()
}

fn is_kind(kind: &str) -> bool {
    CATEGORIES.contains(&kind) || (kind.starts_with("component/") && kinds().iter().any(|k| k == kind))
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

    /// What kinds `host` is, the narrowest first: a component's family category's, then its category.
    pub fn tag_kinds(&self, host: impl crate::ids::Key) -> Vec<String> {
        let Some(e) = self.elements.get(host) else { return Vec::new() };
        let own = matches!(e, Element::Component(_)).then(|| self.family_of(e).and_then(|f| component_kind(f.category))).flatten();
        own.into_iter().chain([e.category().to_string()]).collect()
    }

    /// The type a new tag of `host` takes: its kind's default, else its category's; none, a tag of no type.
    pub fn default_tag_type(&self, host: impl crate::ids::Key) -> Option<&String> {
        if self.tag_defaults.is_empty() {
            return None;
        }
        self.tag_kinds(host).iter().find_map(|k| self.tag_defaults.get(k))
    }

    /// Whether each default is a type of the project's for its kind, or its kind's category.
    pub(crate) fn check_tag_defaults(&self) -> Result<(), String> {
        for (kind, name) in &self.tag_defaults {
            let t = self.tag_types.get(name).ok_or_else(|| format!("the default tag type for {kind}, `{name}`, isn't in the project"))?;
            if !is_kind(kind) || (t.of != *kind && t.of != category_of(kind)) {
                return Err(format!("tag type `{name}` is for {}, so it can't be the default for {kind}", t.of));
            }
        }
        Ok(())
    }

    /// The tags of type `name`.
    pub fn tags_of_type<'a>(&'a self, name: &'a str) -> impl Iterator<Item = Id> + 'a {
        self.elements.iter().filter(move |(_, e)| matches!(e, Element::Tag(t) if t.type_name.as_deref() == Some(name))).map(|(id, _)| *id)
    }

    /// The names of the tag types a tag of what is of `kind` may take: the kind's, and its category's.
    pub fn tag_types_for<'a>(&'a self, kind: &'a str) -> impl Iterator<Item = &'a String> + 'a {
        self.tag_types.iter().filter(move |(_, t)| t.of == kind || t.of == category_of(kind)).map(|(n, _)| n)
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
        // A label is this tag's alone: given one, it leaves its type.
        if t.label.is_some() && t.label != before.label && t.type_name == before.type_name {
            t.type_name = None;
        }
        if t.type_name.is_none() && t.offset.is_none() {
            t.offset = Some(self.tag_offset(t.host));
        }
    }
}

/// The starter types, each drawing what a tag of no type draws: their names, in English, and kinds.
const STARTERS: [(&str, &str); 10] = [
    (msg!("Door Tag"), "door"),
    (msg!("Window Tag"), "window"),
    (msg!("Room Tag"), "room"),
    (msg!("Wall Tag"), "wall"),
    (msg!("Floor Tag"), "floor"),
    (msg!("Ceiling Tag"), "ceiling"),
    (msg!("Roof Tag"), "roof"),
    (msg!("Component Tag"), "component"),
    (msg!("Structural Column Tag"), "structuralcolumn"),
    (msg!("Beam Tag"), "beam"),
];

/// Give `m` the starter types it has none of the names of, each the default of a kind that has none; their names.
pub(crate) fn load_starters(m: &mut Model) -> Vec<String> {
    let mut made = Vec::new();
    for (name, kind) in STARTERS {
        let name = m.language.word(name).to_string();
        if !m.tag_types.contains_key(&name) && m.tag_types.len() < MAX_TYPES {
            m.tag_types.insert(name.clone(), TagType::new(kind));
            made.push(name.clone());
        }
        if m.tag_types.get(&name).is_some_and(|t| t.of == kind) {
            m.tag_defaults.entry(kind.to_string()).or_insert(name);
        }
    }
    made
}

/// How many elements of each category have no tag in plan `plan` (its reflected ceiling plan, `ceiling`) of what it shows.
pub fn untagged(m: &Model, plan: Id, ceiling: bool) -> Vec<(&'static str, usize)> {
    let Some(level) = m.plan_level(plan).map(|l| m.guid(l)) else { return Vec::new() };
    let mut open = Vec::new();
    for c in CATEGORIES {
        let n = untagged_in(m, plan, level, ceiling, &|_, e| e.category() == c).len();
        if n > 0 {
            open.push((c, n));
        }
    }
    open
}

/// The elements `of` takes on `level` that have no tag in `plan`, which shows them: what it hides isn't tagged, as its tag would
/// hang there on nothing.
pub(crate) fn untagged_in(m: &Model, plan: impl crate::ids::Key, level: Guid, ceiling: bool, of: &dyn Fn(Id, &Element) -> bool) -> Vec<Id> {
    let tagged: std::collections::BTreeSet<Guid> = m
        .elements
        .values()
        .filter_map(|e| match e {
            Element::Tag(t) if m.annotation_in(e, plan, ceiling) => Some(t.host),
            _ => None,
        })
        .collect();
    let look = crate::graphics::Look::of(m, level);
    m.elements
        .iter()
        .filter(|(id, e)| of(**id, e) && !tagged.contains(&m.guid(**id)) && m.level_of(e) == Some(level) && look.shows(**id))
        .map(|(id, _)| *id)
        .collect()
}

/// Put each tag whose type isn't for what its host has become (a component swapped for one of another family category, a
/// family given another category) on that kind's default, or on no type. What it did, said; none when nothing of the sort.
pub(crate) fn keep(s: &mut Session, before: &Model) -> Option<String> {
    let m = &s.model;
    if m.tag_types.is_empty() {
        return None;
    }
    let lost = |t: &Tag| {
        let of = &m.tag_types.get(t.type_name.as_ref()?)?.of;
        (category_of(of) != of && !m.tag_kinds(t.host).contains(of)).then(|| m.default_tag_type(t.host).cloned())
    };
    let tag = |id: Id| match m.elements.get(id) {
        // One the command itself put on a type is as it asked, and refused if that is wrong.
        Some(Element::Tag(t)) if matches!(before.elements.get(id), Some(Element::Tag(b)) if b.type_name == t.type_name) => {
            lost(t).map(|to| (id, to))
        }
        _ => None,
    };
    // What the command changed, and the tags of it; every tag when a family changed its category.
    let recast = !m.families.same_allocation(&before.families)
        && m.families.iter().any(|(n, f)| before.families.get(n).is_some_and(|b| b.category != f.category));
    let moved: std::collections::BTreeMap<Id, Option<String>> = match m.changed_since(before) {
        crate::ids::Changed::Ids(ids) if !recast => ids
            .iter()
            .filter(|id| matches!(m.elements.get(**id), Some(Element::Component(_) | Element::Tag(_))))
            .flat_map(|id| {
                let on = m.elements.guid(*id).into_iter().flat_map(|g| m.lookup().referrers(&g).collect::<Vec<_>>());
                std::iter::once(*id).chain(on).filter_map(tag).collect::<Vec<_>>()
            })
            .collect(),
        _ => m.elements.keys().filter_map(|id| tag(*id)).collect(),
    };
    if moved.is_empty() {
        return None;
    }
    let ids: Vec<String> = moved.keys().map(ToString::to_string).collect();
    let m = s.model_mut();
    for (id, to) in moved {
        let Some(Element::Tag(t)) = m.elements.get(id) else { continue };
        let place = m.tag_place(t);
        if let Some(Element::Tag(t)) = m.elements.get_mut(id) {
            if to.is_none() {
                t.offset = Some(place);
            }
            t.type_name = to;
        }
    }
    Some(format!("what tags {} name is of another kind now, so each has that kind's default type", ids.join(", ")))
}
