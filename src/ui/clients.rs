//! **The clients pane**: which machines may execute for this workspace, and what
//! each of them says it can do (yog's `docs/REMOTE.md` §5, §5.1; PROTOCOL 2).
//!
//! # Two lifetimes on one row, and the pane says both
//!
//! Presence is an **observation** — true at the instant the server answered,
//! and recorded nowhere on either end — while the advertised set is a
//! **statement** the machine last made and which stands whether or not it is
//! connected. So a row reads *not connected* beside a full set as the ordinary
//! thing rather than as a contradiction: a tool host holds its connection only
//! while it is waiting for work, which means a busy machine and an absent one
//! look the same from here. The sentence says that outright, because the
//! alternative is an operator reading *absent* as *broken* once a day.
//!
//! # The consent is said on every tool, present or absent
//!
//! `subject_cwd` is the fact yog's worktree lane routes on (REMOTE §5.1): the
//! advertising box consenting to run this tool at a directory the invocation
//! names. It is stated for **both** answers rather than only for the consenting
//! ones, because a line that appears only when true makes its absence
//! ambiguous — an operator cannot tell a tool that refuses a subject from one
//! this build forgot to ask about — and the whole complaint that landed this
//! pane was being unable to tell those two machines apart.
//!
//! # There is no control on it, and that is the surface being honest
//!
//! Everything else on this family is a MACHINE's op (`crate::verbs::clients`
//! states which and why): `advertise` is a host's statement about itself, and
//! `invocations` *drains* the queue addressed to whichever certificate asked —
//! so a seat that offered either would be pretending to be a tool host with
//! somebody else's work in its hands. What an operator does with what they read
//! here happens on the conversation that is calling the tool, not on the
//! machine that would run it.

use crate::reply::clients::ClientRow;
use crate::ui::{Model, theme};

/// **The word typed after the slash** that opens it (`crate::ui::slash`).
pub const WORD: &str = "clients";
/// What it says for a workspace nobody has been answered about yet.
pub const NOT_ANSWERED: &str = "waiting for the server's answer";
/// What it says for a workspace that answered and holds no registration at all — a
/// fact about the workspace, and the one empty state here that is not a wait.
pub const NONE_REGISTERED: &str = "no machine is registered in this workspace yet — \
                                   /offers lets one join";
/// What a row says of a machine that has presented no set.
pub const OFFERS_NOTHING: &str = "offers no tools";
/// What a tool says when its box consents to a caller-named directory.
pub const SUBJECT: &str = "runs in the folder the conversation names";
/// And when it does not — stated rather than left out, so an absence is never
/// mistaken for a fact nobody asked about.
pub const NO_SUBJECT: &str = "runs in that machine's own folder";

/// Paint the page's rows. Answers whether there was a page to paint — the
/// overlay scrolls it (`crate::ui::settings`).
pub fn render(ui: &mut egui::Ui, model: &mut Model) -> bool {
    if !model.showing(crate::ui::Listing::Clients) {
        return false;
    }
    // **A page of the settings overlay** (§4.48 item 7): the breadcrumb is
    // the overlay's, and the workspace it is open on heads the rows.
    if let Some(aim) = model.aim.clone() {
        ui.colored_label(theme::INK_WEAK, model.place(&aim));
    }
    match model.machines.clone() {
        None => drop(theme::paint::empty(ui, NOT_ANSWERED)),
        Some(rows) if rows.is_empty() => drop(theme::paint::empty(ui, NONE_REGISTERED)),
        Some(rows) => {
            for row in &rows {
                client(ui, row);
            }
        }
    }
    true
}

/// **One machine**: its line as a head, then a row per tool it offers — the
/// tool's name over what it does and where it runs.
fn client(ui: &mut egui::Ui, row: &ClientRow) {
    theme::paint::section(ui, &row.line());
    if row.tools.is_empty() {
        theme::paint::empty(ui, OFFERS_NOTHING);
        return;
    }
    for offered in &row.tools {
        let place = if offered.subject_cwd {
            SUBJECT
        } else {
            NO_SUBJECT
        };
        theme::paint::item(
            ui,
            &offered.name,
            &format!("{}\n{place}", offered.description),
            &mut |_| {},
        );
    }
}

#[cfg(test)]
mod tests;
