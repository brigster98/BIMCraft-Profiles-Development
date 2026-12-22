//! The row that picks a family wherever a dialog wants one: the list, and under it New, Edit, Duplicate and Load. The first
//! three open the Family Editor and set the dialog aside, whole; once the family is loaded and its document left, or closed,
//! the dialog comes back with the family picked, nothing in it applied meanwhile. Load reads a family file with the dialog open.

use super::*;
use crate::editor::tabs::DocId;
use crate::lang::{t, tf};
use crate::properties::TypeDialog;
use crate::railingtype::RailingEditor;
use bimcraft_core::family::{Category, Family};
use bimcraft_core::model::RailProfile;

/// What a picker's buttons ask for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Work {
    New,
    Edit,
    Duplicate,
    Load,
}

/// The dialogs with a picker, set aside while a family is drawn for one.
pub(crate) enum Parked {
    Railing(Box<RailingEditor>),
    Type(Box<TypeDialog>),
}

/// A row of a dialog a family is picked in, as that dialog tells its own rows apart.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Slot {
    /// Rail `0`'s profile.
    Rail(usize),
    /// What shapes post or baluster `0`, and its ones at the railing's start and end.
    Upright(usize),
    Start(usize),
    End(usize),
    /// In Type Properties: a fascia's or a mullion's profile, a stair's nosing and its cove.
    Fascia,
    Mullion,
    Nosing,
    Cove,
}

/// What a dialog asks of the picker of one of its rows.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Ask {
    pub(crate) row: Slot,
    pub(crate) work: Work,
    /// The family the row has, which Edit and Duplicate open.
    pub(crate) now: Option<RailProfile>,
    /// What New starts from: the shape and the size the row has.
    pub(crate) start: Result<Family, String>,
}

/// A family being drawn for a row of a dialog that waits for it.
pub(crate) struct Trip {
    doc: DocId,
    row: Slot,
    dialog: Parked,
    /// The family once the project has it from its document, and the type shown there.
    drawn: Option<RailProfile>,
}

/// The buttons under a picker's list; Edit and Duplicate wait for a family to be picked. `shared` types besides the one in
/// hand use that family, which Edit's tip says.
pub(crate) fn buttons(ui: &mut Ui, picked: bool, shared: usize) -> Option<Work> {
    let mut work = None;
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 4.0;
        let mut button = |ui: &mut Ui, label: &str, on: bool, about: String, w: Work| {
            if ui.add_enabled(on, egui::Button::new(t(label)).small()).on_hover_text(about).clicked() {
                work = Some(w);
            }
        };
        button(ui, msg!("New"), true, t("Draw a new one in the Family Editor, starting from this shape and size").into(), Work::New);
        let edit = match shared {
            0 => t("Open it in the Family Editor").to_string(),
            n => tf("Open it in the Family Editor. Other types that use it, and change with it: {}", &[&n.to_string()]),
        };
        button(ui, msg!("Edit"), picked, edit, Work::Edit);
        button(ui, msg!("Duplicate"), picked, t("Open a copy of it in the Family Editor, under a name of its own").into(), Work::Duplicate);
        button(ui, msg!("Load…"), true, t("Load a family from a file").into(), Work::Load);
    });
    work
}

impl Parked {
    /// The family picked in `row`.
    fn set(&mut self, row: Slot, p: RailProfile) {
        match self {
            Parked::Railing(d) => d.set_family(row, p),
            Parked::Type(d) => d.set_family(row, &p),
        }
    }

    /// `text` said at its foot, as a refusal is.
    fn say(&mut self, text: String) {
        match self {
            Parked::Railing(d) => d.say(text),
            Parked::Type(d) => d.error = Some(text),
        }
    }
}

impl Slot {
    /// The category of the families it lists.
    fn category(self) -> Category {
        match self {
            Slot::Rail(_) | Slot::Fascia | Slot::Mullion | Slot::Nosing | Slot::Cove => Category::Profile,
            Slot::Upright(_) | Slot::Start(_) | Slot::End(_) => Category::Baluster,
        }
    }
}

impl BimApp {
    /// What a dialog's picker asked for: the Family Editor opened and the dialog set aside, or a file asked for with the
    /// dialog left as it is. The dialog given back is still open.
    pub(crate) fn picker_asked(&mut self, ctx: &Context, dialog: Parked, ask: Ask) -> Option<Parked> {
        let of = ask.now.as_ref().and_then(|p| Some((p, self.session.model.families.get(&p.family)?.clone())));
        let doc = match (ask.work, of) {
            (Work::Load, _) => {
                let filter = rfd::AsyncFileDialog::new().add_filter(t("BIMCraft family"), &bimcraft_core::files::FAMILIES);
                self.ask_file(ctx, filter, false, move |app, path| {
                    app.picker_load = Some(ask.row);
                    app.load_family_file(&path);
                    // Refused, unless it waits on a question: not the next file's to pick.
                    if app.family_loading.is_none() {
                        app.picker_load = None;
                    }
                });
                return Some(dialog);
            }
            (Work::New, _) => match ask.start {
                Ok(f) => {
                    let name = self.next_family_name();
                    self.open_new_family(&name, &f, None)
                }
                Err(text) => {
                    self.status = Status { text, error: true, folders: Vec::new() };
                    return Some(dialog);
                }
            },
            (Work::Edit, Some((p, _))) => {
                self.edit_family(&p.family);
                let Some(doc) = self.doc_of_family(&p.family) else { return Some(dialog) };
                doc
            }
            (Work::Duplicate, Some((p, f))) => {
                let taken = &self.session.model.families;
                let name = (2..).map(|i| format!("{} {i}", p.family)).find(|n| !taken.contains_key(n)).unwrap_or_default();
                self.open_new_family(&name, &f, Some(&p.type_name))
            }
            (Work::Edit | Work::Duplicate, None) => return Some(dialog),
        };
        self.picker_trip = Some(Trip { doc, row: ask.row, dialog, drawn: None });
        let text = t("Load into Project and Close goes back to the dialog with this family picked").to_string();
        self.status = Status { text, error: false, folders: Vec::new() };
        None
    }

    /// Document `doc` loaded its family into the project as `name`, showing type `ty`: picked, if a dialog waits for it.
    pub(crate) fn picker_drawn(&mut self, doc: DocId, name: &str, ty: Option<&str>) {
        if let Some(trip) = self.picker_trip.as_mut().filter(|t| t.doc == doc) {
            trip.drawn = Some(RailProfile { family: name.to_string(), type_name: ty.unwrap_or_default().to_string() });
        }
    }

    /// Family `name` loaded from a file: picked in the row that asked for it. Whether one did.
    pub(crate) fn picker_loaded(&mut self, name: &str) -> bool {
        let Some(row) = self.picker_load.take() else { return false };
        // Edit Railing may stand over the type's own dialog: the row is the one's on top.
        let at_type = matches!(row, Slot::Fascia | Slot::Mullion | Slot::Nosing | Slot::Cove);
        let open = if at_type {
            self.type_dialog.take().map(|d| Parked::Type(Box::new(d)))
        } else {
            self.railing_editor.take().map(|d| Parked::Railing(Box::new(d)))
        };
        let Some(mut d) = open else { return false };
        match self.session.model.families.get(name).filter(|f| f.category == row.category()) {
            Some(f) => {
                let type_name = f.types.keys().next().cloned().unwrap_or_default();
                d.set(row, RailProfile { family: name.to_string(), type_name });
            }
            None => d.say(tf("{} isn't one of these: it is loaded, and not picked here", &[name])),
        }
        self.reopen(d);
        true
    }

    /// Dialog `d` open again as it is.
    fn reopen(&mut self, d: Parked) {
        match d {
            Parked::Railing(d) => self.railing_editor = Some(*d),
            Parked::Type(d) => self.type_dialog = Some(*d),
        }
    }

    /// The dialog that waits for a family, back once its document is closed, or left with the family loaded; as it was, but
    /// for the family picked in the row that asked.
    pub(crate) fn picker_return(&mut self) {
        let Some(trip) = &self.picker_trip else { return };
        let here = matches!(self.sheet, Sheet::Family(d, _) if d == trip.doc);
        if self.doc(trip.doc).is_some() && (here || trip.drawn.is_none()) {
            return;
        }
        let Some(Trip { row, mut dialog, drawn, .. }) = self.picker_trip.take() else { return };
        if let Some(mut p) = drawn
            && let Some(f) = self.session.model.families.get(&p.family)
        {
            if !f.types.contains_key(&p.type_name) {
                p.type_name = f.types.keys().next().cloned().unwrap_or_default();
            }
            dialog.set(row, p);
        }
        // Another project's by now, its type gone, or another opened meanwhile: nothing to come back to.
        let m = &self.session.model;
        let still = match &dialog {
            Parked::Railing(d) => self.railing_editor.is_none() && m.types.railing.contains_key(d.name()),
            Parked::Type(d) => self.type_dialog.is_none() && d.still_of(m),
        };
        if still {
            self.reopen(dialog);
        }
    }
}
