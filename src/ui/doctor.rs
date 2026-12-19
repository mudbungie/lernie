//! **Whether this box is wired**: one row per check, sectioned per channel
//! (bl-9bbb; DESIGN §4.21; yog's `docs/REMOTE.md`, *"And one read asks all of
//! it at once"*).
//!
//! # A window-level read, on the verb table's standing
//!
//! Its control hangs on the roster's strip beside `verbs…`, because bare it
//! names no workspace and its subject is every channel this box holds — so it
//! is offered on a seat that has aimed at nothing, which is the seat most
//! likely to be asking whether anything is wired at all. Aimed, the same
//! control asks the deeper question about that workspace (`crate::ui::model::
//! doctor`).
//!
//! # Every line is the server's
//!
//! The check, the fact and the remedy are painted as sent: a diagnostic with
//! its own opinion is a second authority for a settled decision. The one thing
//! this pane composes is whether a row holds, and that is a word and a colour
//! off the row's own `ok`.

use crate::reply::doctor::Check;
use crate::ui::{Model, theme};

/// **The word typed after the slash** that opens it (`crate::ui::slash`).
pub const WORD: &str = "doctor";
/// What it says before any channel has answered.
pub const NOT_ANSWERED: &str = "waiting for the server's answer";
/// What a section says for a server that answered and ran no check — a fact
/// about that server, and the one empty state here that is not a wait.
pub const NO_CHECKS: &str = "this server ran no checks";

/// Paint the page's rows. Answers whether there was a page to paint — the
/// overlay scrolls it (`crate::ui::settings`).
pub fn render(ui: &mut egui::Ui, model: &mut Model) -> bool {
    if !model.doctoring() {
        return false;
    }
    // **A page of the settings overlay** (§4.48 item 7), under the dial
    // state the seat panel says.
    if let Some(dial) = crate::ui::status::seat::dial(model) {
        ui.colored_label(theme::INK_WEAK, dial);
    }
    let diagnoses = model.diagnoses.clone();
    if diagnoses.is_empty() {
        theme::paint::empty(ui, NOT_ANSWERED);
        return true;
    }
    let many = model.roster.len() > 1;
    for section in &diagnoses {
        if many {
            theme::paint::section(ui, &crate::ui::roster::header(&section.channel));
        }
        if section.rows.is_empty() {
            theme::paint::empty(ui, NO_CHECKS);
            continue;
        }
        for row in &section.rows {
            check(ui, row);
        }
    }
    true
}

/// One check: whether it holds, what was checked and what was found, in the
/// colour of its state — then the server's remedy, verbatim and wrapped, where
/// there is one.
fn check(ui: &mut egui::Ui, row: &Check) {
    let state = if row.ok {
        theme::State::Rest
    } else {
        theme::State::Error
    };
    theme::paint::laid(
        ui,
        &mut |ui| {
            theme::paint::title(ui, &row.check);
            theme::paint::detail(ui, &row.fact, theme::INK_WEAK);
            theme::paint::detail(ui, row.remedy.as_deref().unwrap_or_default(), theme::INK);
        },
        &mut |ui| drop(ui.colored_label(theme::accent(state), row.mark())),
    );
}

#[cfg(test)]
mod tests;
