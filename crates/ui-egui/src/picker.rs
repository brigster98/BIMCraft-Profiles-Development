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
    /// Type Properties that Edit Railing stood over, which waits with it.
    under: Option<Box<TypeDialog>>,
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

/// What the status line says while a dialog waits for a family being drawn.
const WAY_BACK: &str = msg!("Load into Project and Close goes back to the dialog with this family picked");

impl Slot {
    /// The category of the families it lists.
    fn category(self) -> Category {
        match self {
            Slot::Rail(_) | Slot::Fascia | Slot::Mullion | Slot::Nosing | Slot::Cove => Category::Profile,
            Slot::Upright(_) | Slot::Start(_) | Slot::End(_) => Category::Baluster,
        }
    }

    /// What a family drawn for it is called, before its number.
    fn name(self) -> &'static str {
        t(match self {
            Slot::Rail(_) => msg!("Rail Profile"),
            Slot::Upright(_) => msg!("Baluster"),
            Slot::Start(_) | Slot::End(_) => msg!("Newel"),
            Slot::Fascia => msg!("Fascia Profile"),
            Slot::Mullion => msg!("Mullion Profile"),
            Slot::Nosing => msg!("Nosing"),
            Slot::Cove => msg!("Cove"),
        })
    }
}

impl BimApp {
    /// What a dialog's picker asked for: the Family Editor opened and the dialog set aside, or a file asked for with the
    /// dialog left as it is. The dialog given back is still open.
    pub(crate) fn picker_asked(&mut self, ctx: &Context, mut dialog: Parked, ask: Ask) -> Option<Parked> {
        // One dialog waits at a time: a second would put the first, and what was typed in it, out of reach.
        if let Some(trip) = self.picker_trip.as_ref().filter(|_| ask.work != Work::Load) {
            dialog.say(match self.family_of(trip.doc) {
                Some(ed) => {
                    tf("Another dialog waits for {}, which is still open: load it into the project or close it first.", &[ed.title()])
                }
                None => t("Another dialog waits to come back: close this one first.").to_string(),
            });
            return Some(dialog);
        }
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
                    // A post's is a post: the row is the same for it and for a baluster.
                    let word = match (&dialog, ask.row) {
                        (Parked::Railing(d), Slot::Upright(i)) if d.is_post(i) => t("Post"),
                        _ => ask.row.name(),
                    };
                    let name = self.free_family_name(&format!("{word} "), 1);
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
                // Nosing 1's copy is Nosing 2, and Bullnose's Bullnose 2.
                let base = p.family.trim_end_matches(|c: char| c.is_ascii_digit()).trim_end();
                let base = if base.is_empty() { p.family.as_str() } else { base };
                let name = self.free_family_name(&format!("{base} "), 2);
                self.open_new_family(&name, &f, Some(&p.type_name))
            }
            (Work::Edit | Work::Duplicate, None) => return Some(dialog),
        };
        let under = matches!(dialog, Parked::Railing(_)).then(|| self.type_dialog.take()).flatten().map(Box::new);
        self.picker_trip = Some(Trip { doc, row: ask.row, dialog, under, drawn: None });
        self.status = Status { text: t(WAY_BACK).to_string(), error: false, folders: Vec::new() };
        None
    }

    /// Whether a dialog waits for the family drawn in document `doc`.
    pub(crate) fn picker_waits_on(&self, doc: DocId) -> bool {
        self.picker_trip.as_ref().is_some_and(|t| t.doc == doc)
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
            None => {
                let of = |c| crate::editor::category_label(c);
                let is = self.session.model.families.get(name).map(|f| of(f.category)).unwrap_or_default();
                d.say(tf(
                    "{} is of the category {}, and this list takes {}. It is loaded into the project, not picked here.",
                    &[name, &is, &of(row.category())],
                ));
            }
        }
        self.reopen(d);
        true
    }

    /// Dialog `d` open again as it is; the note that told the way back to it has done its work.
    fn reopen(&mut self, d: Parked) {
        if self.status.text == t(WAY_BACK) {
            self.status = Status::default();
        }
        match d {
            Parked::Railing(d) => self.railing_editor = Some(*d),
            Parked::Type(d) => self.type_dialog = Some(*d),
        }
    }

    /// The dialog that waits for a family, back once its document is closed, or left with the family loaded; as it was, but
    /// for the family picked in the row that asked.
    pub(crate) fn picker_return(&mut self, ctx: &Context) {
        let Some(trip) = &self.picker_trip else { return };
        let here = matches!(self.sheet, Sheet::Family(d, _) if d == trip.doc);
        if self.doc(trip.doc).is_some() && (here || trip.drawn.is_none()) {
            return;
        }
        // Another opened meanwhile: this one waits till it is closed.
        if self.railing_editor.is_some() || self.type_dialog.is_some() {
            return;
        }
        let Some(Trip { row, mut dialog, under, drawn, .. }) = self.picker_trip.take() else { return };
        if let Some(mut p) = drawn
            && let Some(f) = self.session.model.families.get(&p.family)
        {
            if !f.types.contains_key(&p.type_name) {
                p.type_name = f.types.keys().next().cloned().unwrap_or_default();
            }
            dialog.set(row, p);
        }
        // Another project's by now, or its type gone: nothing to come back to.
        let m = &self.session.model;
        let still = match &dialog {
            Parked::Railing(d) => m.types.railing.contains_key(d.name()),
            Parked::Type(d) => d.still_of(m),
        };
        self.type_dialog = under.filter(|d| d.still_of(m)).map(|d| *d);
        if still {
            self.reopen(dialog);
        }
        crate::typeprops::still_shown(ctx);
    }
}
