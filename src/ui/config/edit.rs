//! **The editor**: the box a config file's new bytes are typed into, and the
//! two controls the box enables (bl-4855; DESIGN §4.30).
//!
//! Split from [`super`] at the design-time budget on a real seam: [`super`] is
//! *which file*, [`super::settings`] is *what the server reads in it*, and this
//! is *what this operator would put in it instead*.
//!
//! # The box IS the arming
//!
//! DESIGN §4.20's idiom is for an act whose subject ceases to exist, and it
//! answers with a PLACE — a covering pane holding nothing else. A config write
//! is not that act: its subject is a file that still exists afterwards, and
//! reaching the control means having authored the file's whole text, which no
//! mis-aimed click does. So it takes §4.20's other half, the ENABLEMENT: the
//! control is dark until the box differs from what the server last answered,
//! and **the refusal is spelled beside it**, because a greyed control says a
//! thing is not live and nothing about what would make it live.
//!
//! # Nothing records that a write is in flight, and that is the enablement
//! # working rather than a gap
//!
//! The control asks *is there anything to write*, which is a fact about the
//! world — the box against the server's own latest answer — and stays true and
//! correct while a write crosses. A flag saying *asked* would be this seat
//! holding a second opinion about a question the standing read answers every
//! beat, and the worst it prevents is writing the same bytes twice, which is
//! the same file.
//!
//! # What `revert` is for, and why it is one control and not two
//!
//! The box becomes the file. That is the way out of an edit and it is also the
//! way to take another writer's bytes over your own draft — one act, because
//! it is one act. It is what makes the write ordinary in §4.20's own test:
//! undone by doing the other thing, with the other thing on the glass beside
//! it.

//!
//! # One editor, two homes (bl-4124)
//!
//! The config page lays it under the typed settings, and the conversation's
//! pane lays it for a config file picked off its files tab
//! (`crate::ui::pane`). So it is a painter over a box and the server's
//! answer, and holds nothing of either home: the box is handed in, the text
//! to save is handed back, and each home posts the write its own way.

use crate::ui::model::Draft;
use crate::ui::theme;

/// The control that writes the box to the file.
pub const WRITE: &str = "save";
/// The control that puts the server's answer back in the box.
pub const REVERT: &str = "revert";
/// What the two do.
pub const WRITE_HELP: &str = "writes the box's text over this file on the server";
pub const REVERT_HELP: &str = "puts the file's own text back in the box";
/// The refusal spelled beside the dark controls.
pub const NOTHING_TO_WRITE: &str = "the box holds what the file holds";
/// What it says when the file is neither what the box holds nor what the box
/// and the server last agreed on — which leaves one reading, another writer.
pub const MOVED: &str = "this file has changed on the server since the box last \
                         agreed with it — reverting takes the server's bytes";

/// **Paint the two controls over `slot`'s box**, and answer the text to save
/// on the frame `save` is clicked. The box is seeded from `answered` the
/// first time and settled against it every frame after
/// (`crate::ui::model::Draft::settle`).
///
/// **The controls are their own call, laid before the box**: the box is as
/// long as the file, and a `save` under four hundred lines is a control
/// nobody reaches — so a home that scrolls the box lays these outside the
/// scroll (`crate::ui::pane`).
pub fn controls(ui: &mut egui::Ui, slot: &mut Option<Draft>, answered: &str) -> Option<String> {
    let draft = slot.get_or_insert_with(|| Draft::of(answered));
    draft.settle(answered);
    if draft.moved(answered) {
        ui.colored_label(theme::NOTICE, MOVED);
    }
    let unwritten = draft.unwritten(answered);
    let mut saved = None;
    ui.horizontal_wrapped(|ui| {
        let write = theme::paint::button(ui, WRITE, unwritten, WRITE_HELP);
        crate::ui::act::tag(&write, &[crate::verbs::CONFIG]);
        if write.clicked() {
            saved = Some(draft.text.clone());
        }
        if theme::paint::button(ui, REVERT, unwritten, REVERT_HELP).clicked() {
            *draft = Draft::of(answered);
        }
        if !unwritten {
            ui.colored_label(theme::INK_WEAK, NOTHING_TO_WRITE);
        }
    });
    saved
}

/// **Paint the box itself**, once [`controls`] has seeded it. It wears `id`,
/// which is what the keyboard's gate compares against (`crate::ui::keys`).
pub fn boxed(ui: &mut egui::Ui, slot: &mut Option<Draft>, id: &'static str) {
    if let Some(draft) = slot {
        ui.add(
            egui::TextEdit::multiline(&mut draft.text)
                .id(egui::Id::new(id))
                .desired_width(f32::INFINITY)
                .code_editor(),
        );
    }
}

#[cfg(test)]
mod tests;
