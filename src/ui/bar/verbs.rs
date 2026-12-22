//! **`new` and the filter** (DESIGN §4.48 items 5 and 9): the two things
//! that stand between the bar's head and its chats.
//!
//! **`new` is the first row under the head**, `+` alone collapsed and `+ new`
//! with its chord at the row's right end open.
//!
//! **The filter narrows the bar's chats on this seat**, by their own words —
//! the agent's name, the title and the preview — with the menu's matcher
//! (`crate::ui::slash::narrows`). It is not `/find`, which asks every server
//! to search content and answers in its own pane, so its hint says *filter*
//! and its help says so. Esc in it clears it.
//!
//! **The pages that stood here are gone** (bl-3976): a list of slash words
//! under `new` was a second menu, and what each opened is reached from the
//! preferences at the head. The words themselves still open their panes.

use crate::ui::keys::{self, Act};
use crate::ui::{Model, slash, theme};

/// The filter's hint.
pub const FILTER: &str = "filter";
/// What the filter does, and what it is not.
pub const FILTER_HELP: &str = "narrows this list by an agent's name or a title, here in this window — /find searches the servers";
/// The `+ new` row's word, after [`super::PLUS`].
pub const NEW: &str = "new";
/// **`+ new`, the first row under the head** while a workspace is aimed and
/// the box can take the caret: `+ new` with its chord at the right end open,
/// `+` alone collapsed — one seat under one id in both, so a pointer that
/// opens the bar on it is still on it. Its tags are the start's two ops, and
/// a click begins a conversation on the aimed workspace.
pub(super) fn new(ui: &mut egui::Ui, model: &mut Model, open: bool) {
    let Some(aim) = model.aim.clone() else {
        return;
    };
    if model.covered() && !model.switching {
        return;
    }
    let help = keys::cited(super::NEW_HELP, &[Act::New]);
    let (word, chord) = if open {
        (NEW, Some((keys::chord_for(Act::New), None)))
    } else {
        ("", None)
    };
    let seat = ui
        .push_id(NEW, |ui| row(ui, super::PLUS, word, chord, help))
        .inner;
    crate::ui::act::tag(&seat, &[crate::verbs::PREPARE, crate::verbs::PROMPT]);
    if seat.clicked() {
        model.begin_at(&aim);
        model.chose();
    }
}

/// **One verb row**: its glyph in weak ink, its word, an aside where it has
/// one, its help.
fn row(
    ui: &mut egui::Ui,
    mark: &str,
    word: &str,
    aside: Option<(String, Option<theme::State>)>,
    help: String,
) -> egui::Response {
    theme::paint::Row {
        mark: (mark.to_owned(), theme::INK_WEAK),
        words: word.to_owned(),
        ink: theme::INK,
        state: None,
        chosen: false,
        indent: 0.0,
        aside,
        beneath: Vec::new(),
        tail: None,
        door: None,
        help,
    }
    .paint(ui)
}

/// **Paint the filter**: the chats' own box, under `new` and over the list.
pub(super) fn filter(ui: &mut egui::Ui, model: &mut Model) {
    ui.add_space(theme::space::XS);
    let id = egui::Id::new(keys::FILTER_ID);
    let field = theme::paint::field(ui, id, &mut model.bar.sift, FILTER, FILTER_HELP);
    if (field.has_focus() || field.lost_focus()) && ui.input(|i| i.key_pressed(egui::Key::Escape)) {
        model.bar.sift.clear();
    }
    ui.add_space(theme::space::XS);
}

/// **Whether a row answers to the filter** — every row while it is empty.
pub fn sifted(row: &crate::reply::convs::ConvRow, sift: &str) -> bool {
    sift.trim().is_empty()
        || [
            Some(row.display.as_str()),
            row.name.as_deref(),
            Some(row.preview.as_str()),
        ]
        .into_iter()
        .flatten()
        .any(|words| slash::narrows(words, sift))
}
