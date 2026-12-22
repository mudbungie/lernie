//! **The conversation's pane** (DESIGN §4.53; bl-4124): one collapsing pane
//! at the window's right that belongs to the selected conversation — its
//! files, and its activity.
//!
//! # One pane, two tabs, one handle
//!
//! The handle stands in the column's head ([`handle`]) while a conversation
//! is selected: a door that says which way it goes, `+ context` shut and
//! `− context` open, with its chord cited. The pane's own head ([`head`])
//! carries the two tabs and the same fold at its end. Open is remembered
//! between runs as the bar's pin is (`crate::place`).
//!
//! - **files** — every file the server lists for the conversation, and one
//!   file's text in the list's place ([`files`], [`text`]).
//! - **activity** — what the conversation is, did and waits on, with every
//!   act on it (`crate::ui::records`).
//!
//! # The head stays and the body scrolls
//!
//! Beside the column the pane is a panel the window's height
//! (`crate::ui::rail`), so its head — and an opened file's own head, with
//! `save` and `revert` — is laid outside the scroll: a control that scrolled
//! away with four hundred lines of text is a control nobody reaches.
//! Floating, in a window with no room for it, the overlay's one scroll
//! carries the whole pane as it carries every pane (`crate::ui::overlay`).

/// The files tab's list: the worktree, the config that governs, the rest.
pub mod files;
/// One file's text in the list's place: read-only, or the editor.
pub mod text;

use crate::ui::{Model, PaneTab, keys, theme};

/// The word on the handle.
pub const HANDLE: &str = "context";
/// What the handle does, each way.
pub const SHOW_HELP: &str = "shows this conversation's files and activity beside it";
pub const HIDE_HELP: &str = "folds this conversation's files and activity away";
/// What a tab's door does.
pub const TAB_HELP: &str = "shows this tab of the conversation's pane";

/// The handle's words: the fold glyph the dock wears, and the word.
pub fn handle_words(open: bool) -> String {
    let glyph = if open {
        theme::glyph::OPEN
    } else {
        theme::glyph::SHUT
    };
    format!("{glyph} {HANDLE}")
}

/// What the handle says it does, with the chord that does the same.
fn handle_help(open: bool) -> String {
    let help = if open { HIDE_HELP } else { SHOW_HELP };
    keys::cited(help, &[keys::Act::Pane])
}

/// **The handle, in the column's head** (`crate::ui::tabs`): there while a
/// conversation is selected, because the pane is about one.
pub fn handle(ui: &mut egui::Ui, model: &mut Model) {
    if model.conversation.is_none() {
        return;
    }
    let open = model.pane.open;
    let door = theme::paint::tab(ui, &handle_words(open), theme::INK_WEAK, &handle_help(open));
    if door.clicked() {
        model.toggle_pane();
    }
}

/// Paint the pane and take the clicks on it. Answers whether there was one
/// to paint: none where it is not open on a conversation.
pub fn render(ui: &mut egui::Ui, model: &mut Model) -> bool {
    if !model.recording() {
        return false;
    }
    head(ui, model);
    match (model.pane.tab, model.pane.file.clone()) {
        (PaneTab::Files, Some(file)) => {
            text::head(ui, model, &file);
            scrolled(ui, model, &mut |ui, model| text::body(ui, model, &file));
        }
        (PaneTab::Files, None) => scrolled(ui, model, &mut files::render),
        (PaneTab::Activity, _) => scrolled(ui, model, &mut |ui, model| {
            crate::ui::records::render(ui, model);
        }),
    }
    true
}

/// **The pane's head**: the fold at the right end, laid first so it keeps
/// its corner, and the two tabs in the room left of it — the selected one in
/// ink over the brand's hairline, as the column's own tabs are.
fn head(ui: &mut egui::Ui, model: &mut Model) {
    ui.with_layout(egui::Layout::right_to_left(egui::Align::Min), |ui| {
        let fold = theme::paint::tab(ui, theme::glyph::OPEN, theme::INK_WEAK, &handle_help(true));
        if fold.clicked() {
            model.toggle_pane();
        }
        ui.allocate_ui_with_layout(
            egui::vec2(ui.available_width(), theme::ROW),
            egui::Layout::left_to_right(egui::Align::Center),
            |ui| {
                for tab in PaneTab::ALL {
                    let selected = model.pane.tab == tab;
                    let ink = if selected {
                        theme::INK
                    } else {
                        theme::INK_WEAK
                    };
                    let door = theme::paint::tab(ui, tab.word(), ink, TAB_HELP);
                    if selected {
                        let y = door.rect.max.y + theme::space::XXS;
                        let line = egui::Rect::from_x_y_ranges(door.rect.x_range(), y..=y + 1.0);
                        ui.painter().rect_filled(line, 0.0, theme::BRAND);
                    }
                    if door.clicked() {
                        model.pane.tab = tab;
                    }
                    ui.add_space(theme::space::M);
                }
            },
        );
    });
    ui.add_space(theme::space::XS);
    theme::paint::hairline(ui);
}

/// **The body, scrolled where the pane is a panel of its own** and laid
/// plainly where the overlay's scroll already carries it.
fn scrolled(ui: &mut egui::Ui, model: &mut Model, body: &mut dyn FnMut(&mut egui::Ui, &mut Model)) {
    if !model.pane.beside {
        body(ui, model);
        return;
    }
    egui::ScrollArea::vertical()
        .id_salt("the conversation's pane")
        .auto_shrink(false)
        .show(ui, |ui| body(ui, model));
}

#[cfg(test)]
mod tests;
