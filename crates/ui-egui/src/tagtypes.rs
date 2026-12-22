//! Type Properties of a tag type: what its tags say of what they name (parameters, with words round them), its text type, its
//! shape and its background. Edit Type opens it for a tag; for a tag of no type it starts one that draws the same.

use bimcraft_core::family::{LabelPart, MAX_LABEL_PARTS};
use bimcraft_core::model::{Element, Id, Model};
use bimcraft_core::rooms::Rooms;
use bimcraft_core::tag_types::{TagBackground, TagShape, TagType, part};
use egui::{Align, Checkbox, ComboBox, Context, Id as UiId, Layout, Role, TextEdit, Ui, WidgetInfo, vec2};
use serde_json::{Value, json};

use crate::BimApp;
use crate::lang::{self, t, tf};
use crate::popup::Modal;
use crate::typeprops::{self, Head, Naming};

/// One tag type's values, and the tags it opened for, which OK puts on the type shown.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct TagTypeDialog {
    name: String,
    t: TagType,
    elements: Vec<Id>,
    naming: Naming,
    error: Option<String>,
}

impl TagTypeDialog {
    /// Type `name`, or, when it is none of the project's, a new one for what `elements` tag.
    pub(crate) fn new(m: &Model, name: &str, elements: Vec<Id>) -> Option<TagTypeDialog> {
        let (name, t) = match m.tag_types.get(name) {
            Some(t) => (name.to_string(), t.clone()),
            None => {
                let of = tagged_category(m, &elements)?;
                (fresh_name(m, of), TagType::new(of))
            }
        };
        Some(TagTypeDialog { name, t, elements, naming: Naming::None, error: None })
    }

    fn params(&self, name: &str) -> Value {
        let mut p = serde_json::to_value(&self.t).unwrap_or_else(|_| json!({}));
        p["name"] = json!(name);
        // Left out when there is none: sent, or taking it away would change nothing.
        p["text_type"] = json!(self.t.text_type);
        p
    }
}

/// The category of what tags `ids` name, while they name one.
pub(crate) fn tagged_category(m: &Model, ids: &[Id]) -> Option<&'static str> {
    let mut all = ids.iter().filter_map(|id| match m.elements.get(*id) {
        Some(Element::Tag(t)) => m.elements.get(t.host).map(Element::category),
        _ => None,
    });
    let first = all.next()?;
    all.all(|c| c == first).then_some(first)
}

/// A name no tag type has, for a new one that names a `category`: `Door Tag`, `Door Tag 2`…
fn fresh_name(m: &Model, category: &str) -> String {
    let base = tf("{} Tag", &[&lang::category(category, false)]);
    std::iter::once(base.clone()).chain((2..).map(|n| format!("{base} {n}"))).find(|n| !m.tag_types.contains_key(n)).unwrap_or(base)
}

/// The parts of `parts`, each its parameter (one of `fields`), its words and whether the next starts a line.
fn parts_rows(ui: &mut Ui, parts: &mut Vec<LabelPart>, fields: &[String]) {
    let (mut gone, mut up) = (None, None);
    let count = parts.len();
    for (k, p) in parts.iter_mut().enumerate() {
        let n = (k + 1).to_string();
        ui.horizontal(|ui| {
            let words = |ui: &mut Ui, what: &str, typed: &mut String| {
                let r = ui.add_sized(
                    vec2(72.0, 22.0),
                    TextEdit::singleline(typed).hint_text(t(what)).id_salt(("tag-type-part", what.to_string(), k)),
                );
                r.widget_info(|| WidgetInfo::labeled(Role::TextInput, true, format!("{} {n}", t(what))));
            };
            words(ui, "Prefix", &mut p.prefix);
            let c = ComboBox::from_id_salt(("tag-type-parameter", k)).selected_text(p.parameter.as_str()).width(150.0).show_ui(ui, |ui| {
                for f in fields {
                    ui.selectable_value(&mut p.parameter, f.clone(), f);
                }
            });
            c.response.widget_info(|| WidgetInfo::labeled(Role::ComboBox, true, format!("{} {n}", t("Parameter"))));
            words(ui, "Suffix", &mut p.suffix);
            let r = ui.add(Checkbox::new(&mut p.line_break, t("Break")));
            r.widget_info(|| WidgetInfo::selected(Role::CheckBox, true, p.line_break, format!("{} {n}", t("Break"))));
            r.on_hover_text(t("The next parameter starts a new line."));
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let r = ui.add_enabled(count > 1, egui::Button::new("×").min_size(vec2(24.0, 22.0)));
                r.widget_info(|| WidgetInfo::labeled(Role::Button, count > 1, format!("{} {n}", t("Remove Parameter"))));
                if r.on_hover_text(t("Remove Parameter")).clicked() {
                    gone = Some(k);
                }
                let r = ui.add_enabled(k > 0, egui::Button::new("↑").min_size(vec2(24.0, 22.0)));
                r.widget_info(|| WidgetInfo::labeled(Role::Button, k > 0, format!("{} {n}", t("Move Up"))));
                if r.on_hover_text(t("Move Up")).clicked() {
                    up = Some(k);
                }
            });
        });
    }
    if let Some(k) = gone {
        parts.remove(k);
    }
    if let Some(k) = up {
        parts.swap(k, k - 1);
    }
    if ui.add_enabled(parts.len() < MAX_LABEL_PARTS, egui::Button::new(t("Add Parameter"))).clicked() {
        let next = fields.iter().find(|f| !parts.iter().any(|p| p.parameter == **f)).or(fields.first());
        parts.extend(next.map(|f| part(f)));
    }
}

impl BimApp {
    /// The type the Tag tool gives a tag of `host`: the one picked in the Type Selector, when it is for what `host` is.
    pub(crate) fn tag_type_for(&self, host: Id) -> Option<String> {
        let m = &self.session.model;
        let name = self.types.get("tag")?;
        let of = m.elements.get(host)?.category();
        m.tag_types.get(name).filter(|t| t.of == of).map(|_| name.clone())
    }

    pub(crate) fn tag_type_window(&mut self, ctx: &Context) {
        let Some(mut d) = self.tag_type_dialog.take() else { return };
        let model = std::sync::Arc::clone(&self.session.model);
        let mut names: Vec<String> = model.tag_types_for(&d.t.of).cloned().collect();
        if !names.contains(&d.name) {
            names.push(d.name.clone());
        }
        let fields: Vec<String> = bimcraft_core::schedule::fields(&model, &d.t.of).into_iter().map(|(n, _)| n).collect();
        let host = d.elements.iter().find_map(|id| match model.elements.get(*id) {
            Some(Element::Tag(t)) => Some(t.host),
            _ => None,
        });
        let (mut ok, mut cancel, mut apply, mut asked) = (false, false, false, None);
        let r = Modal::new(UiId::unique("tag-type-properties"), t("Type Properties")).width(typeprops::WIDTH).show(ctx, |ui| {
            crate::popup::body(ui, |ui| {
                let family = tf("System Family: {}", &[&tf("{} Tag", &[&lang::category(&d.t.of, false)])]);
                let made = model.tag_types.contains_key(&d.name);
                asked = typeprops::head(ui, "tag-type", &family, &names, &d.name, &mut d.naming, made, made);
                let below = typeprops::foot_height(ui, d.error.is_some());
                typeprops::table(ui, "tag-type", below, |tb| {
                    tb.group("Label");
                    tb.full(|ui| parts_rows(ui, &mut d.t.parts, &fields));
                    if let Some(host) = host {
                        let says = d.t.text(&model, host, &Rooms::new(&model)).replace('\n', " / ");
                        tb.shown(t("Preview"), &says);
                    }
                    tb.group("Graphics");
                    let own = t("Drawing's lettering").to_string();
                    let texts: Vec<String> = std::iter::once(own.clone()).chain(model.text_types.keys().cloned()).collect();
                    let mut now = d.t.text_type.clone().unwrap_or_else(|| own.clone());
                    tb.pick(t("Text Type"), &mut now, &texts);
                    d.t.text_type = (now != own).then_some(now);
                    let shapes: Vec<String> = TagShape::ALL.iter().map(|s| t(s.name()).to_string()).collect();
                    let mut now = t(d.t.shape.name()).to_string();
                    tb.pick(t("Shape"), &mut now, &shapes);
                    d.t.shape = TagShape::ALL.into_iter().find(|s| t(s.name()) == now).unwrap_or(d.t.shape);
                    let mut clear = d.t.background == TagBackground::Clear;
                    tb.check(t("Transparent Background"), &mut clear);
                    d.t.background = if clear { TagBackground::Clear } else { TagBackground::Solid };
                });
                typeprops::error(ui, d.error.as_deref());
            });
            crate::popup::footer(ui, |ui| (ok, cancel, apply) = typeprops::foot(ui));
        });
        if cancel || r.should_close() {
            return;
        }
        let shown = |app: &BimApp, name: &str, d: &TagTypeDialog| TagTypeDialog::new(&app.session.model, name, d.elements.clone());
        match asked {
            Some(Head::Switch(name)) => d = shown(self, &name, &d).unwrap_or(d),
            Some(Head::Duplicate(name)) => match self.exec("tag_type", &d.params(&name)) {
                Ok(_) => d = shown(self, &name, &d).unwrap_or(d),
                Err(e) => d.error = Some(e),
            },
            Some(Head::Rename(to)) => match self.exec("tag_type", &json!({"name": d.name, "rename": to})) {
                Ok(_) => {
                    if self.types.get("tag") == Some(&d.name) {
                        self.types.insert("tag", to.clone());
                    }
                    d.name = to;
                    d.naming = Naming::None;
                    d.error = None;
                }
                Err(e) => d.error = Some(e),
            },
            None => {}
        }
        if ok || apply {
            let changed = model.tag_types.get(&d.name) != Some(&d.t);
            let mut result = if changed { self.exec("tag_type", &d.params(&d.name)).map(|_| ()) } else { Ok(()) };
            let moved: Vec<Id> = d
                .elements
                .iter()
                .copied()
                .filter(|id| {
                    matches!(self.session.model.elements.get(*id),
                        Some(Element::Tag(t)) if t.type_name.as_deref() != Some(d.name.as_str()))
                })
                .collect();
            if ok && result.is_ok() && !moved.is_empty() {
                result = self.exec("modify", &json!({"ids": moved, "type": d.name})).map(|_| ());
            }
            match result {
                Ok(()) if ok => return,
                Ok(()) => d.error = None,
                Err(e) => d.error = Some(e),
            }
        }
        self.tag_type_dialog = Some(d);
    }
}
