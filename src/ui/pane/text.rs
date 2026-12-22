//! **One file's text, in the list's place** (bl-4124; DESIGN §4.53): a back
//! row, the file's name, and then either the editor or the plain text.
//!
//! # Whether it can be saved is which read serves it
//!
//! The seat holds no file and executes nothing; it can only ask. The wire
//! answers a file's text through two ops (`crate::ui::model::pane`):
//!
//! - **a config file** — `config`, which carrying `text` is the write. The
//!   text is a box, with `save` and `revert` live only while it differs from
//!   what the server last answered (`crate::ui::config::edit`, the one
//!   editor this seat has).
//! - **a worktree file** — `files` with `path`, a preview bounded at the
//!   server's own cap, and no op takes its bytes back. The text is plain,
//!   and [`READ_ONLY`] says so once, in weak ink.
//!
//! The text wraps at the pane's width: the pane is two to four hundred
//! points wide and a sideways scroll at that width hides more than it shows.

use crate::ui::config::edit;
use crate::ui::{Body, FileAt, Model, keys, theme};

/// The back row's door.
pub const BACK: &str = "back to the list";
/// What it does.
pub const BACK_HELP: &str = "puts the list of files back in place of this file's text";
/// What it says before the file has answered.
pub const NOT_READ: &str = "waiting to hear what this file holds";
/// The one sentence a file the wire takes no write for owes.
pub const READ_ONLY: &str = "read only: the server sends the start of a worktree file and takes \
                             no save for one";
/// Said of a path the server's listing no longer carries.
pub const GONE: &str = "the server sent no text: its listing does not hold this path as a file now";
/// Said of a config file that answered empty.
pub const NO_BYTES: &str = "this file has no bytes yet";

/// **The file's own head**, laid outside the scroll: the way back, its
/// name, and — for a file the wire takes a write for — `save` and `revert`.
pub fn head(ui: &mut egui::Ui, model: &mut Model, file: &FileAt) {
    if theme::paint::tab(ui, BACK, theme::INK_WEAK, BACK_HELP).clicked() {
        model.close_file();
        return;
    }
    theme::paint::title(ui, &file.label());
    match (file, model.pane.body.clone()) {
        (FileAt::Config(at), Some(Body::Config(text))) => {
            if let Some(saved) = edit::controls(ui, &mut model.pane.draft, &text) {
                model.write_config(at, saved);
            }
        }
        (FileAt::Worktree(_), Some(_)) => {
            theme::paint::detail(ui, READ_ONLY, theme::INK_WEAK);
        }
        _ => {}
    }
    ui.add_space(theme::space::XS);
    theme::paint::hairline(ui);
}

/// **The text itself**, inside the scroll: the box, the plain monospace
/// text, or the sentence for what is not there.
pub fn body(ui: &mut egui::Ui, model: &mut Model, file: &FileAt) {
    match (file, model.pane.body.clone()) {
        (FileAt::Config(_), Some(Body::Config(text))) => {
            if text.is_empty() {
                theme::paint::empty(ui, NO_BYTES);
            }
            edit::boxed(ui, &mut model.pane.draft, keys::FILE_ID);
        }
        (FileAt::Worktree(_), Some(Body::Preview(Some(preview)))) => {
            let text = crate::ui::records::previewed(&preview);
            ui.add(egui::Label::new(egui::RichText::new(text).monospace()).wrap());
        }
        (FileAt::Worktree(_), Some(Body::Preview(None))) => {
            theme::paint::empty(ui, GONE);
        }
        _ => {
            theme::paint::empty(ui, NOT_READ);
        }
    }
}

#[cfg(test)]
mod tests;
