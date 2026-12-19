//! **The trail**: every action that crossed a server's boundary, newest last
//! (bl-4c48; yog's `docs/REMOTE.md` §9.17).
//!
//! # The ninth covering pane, and the fourth about no focus
//!
//! `ops` names no workspace, so the read fans over every channel and the pane
//! is the union — the decision queue's shape (`crate::ui::queue`), which is
//! also why its control hangs off the roster rather than off a row. What it
//! adds to the window is the answer to *what has this box been doing*, which
//! until now was a question the seat carried the wire for and painted nowhere.
//!
//! # It reads the server's words and classifies nothing
//!
//! REMOTE §9.17 put the classification on the wire precisely so a seat would
//! not re-derive it: the sentinel table, the `128 + n` signal reading, the
//! retirement key, the ack scan and the origin grouping are five derivations
//! with one home apiece, *"whose failure mode is a seat quietly disagreeing
//! rather than failing to build"*. So this pane paints `exit_label`, `failed`
//! and `standing` and never looks at the exit integer — which rides in the
//! detail because it is the next thing an operator asks for, not because
//! anything here reads it.
//!
//! # An alarm is a row that is standing, and it is said in the server's word
//!
//! `clean` is silence (`crate::reply::ops::CLEAN`), because a badge on every
//! ordinary run would bury the rows this pane exists for. Every other standing
//! paints as its own word, in the notice ink where the row failed and weakly
//! where it did not — so *handed off, no exit to observe* does not read as an
//! alarm, and a word this build has never seen still paints as itself
//! (`crate::reply` rung 3).
//!
//! # What is painted is words, computed beside the paint
//!
//! Every line comes off a pure function of the row, so the suite reads the
//! sentence rather than the layout — `crate::ui::records`' own rule.

use crate::reply::ops::{CLEAN, OpRow};
use crate::ui::{Model, theme};

/// **The word typed after the slash** that opens it (`crate::ui::slash`).
pub const WORD: &str = "trail";
/// The word on the control that appends the operator's watermark.
pub const ACK: &str = "acknowledge all";
/// The two rows over the trail.
pub const ALARMS: &str = "alarms";
pub const HISTORY: &str = "history";
/// What the acknowledge does.
pub const ACK_HELP: &str = "marks every failed command seen; the history keeps them";
/// What `cut every trail…` does.
pub const OPEN_HELP: &str = "deletes this history on every server; it asks before it does";
/// The pane's own heading.
pub const HEADING: &str = WORD;
/// What it says before any channel has answered.
pub const NOT_ANSWERED: &str = "waiting for the server's answer";
/// What it says once they have and nothing has. A fact about the servers, and
/// the one empty state here that is not a wait.
pub const NOTHING: &str =
    "nothing has been done here yet — every act, from any window or box, lands here";

/// **Whether every channel that answered answered nothing** — the one reading
/// of these rows this pane makes, and it is about the trail rather than about
/// an alarm: what is standing is the server's classification and stays there
/// (REMOTE §9.17).
fn crossed_any(model: &Model) -> bool {
    model.trails.iter().all(|section| section.rows.is_empty())
}

/// Paint the pane and take the clicks on it. Answers whether there was one to
/// paint, so the shell knows whether the conversation still stands.
pub fn render(ui: &mut egui::Ui, model: &mut Model) -> bool {
    if !model.trailing() {
        return false;
    }
    crate::ui::overlay::name(ui, HEADING);
    // **The watermark is a control on the pane and not on a row**, because
    // that is what the op is: `ack` takes no address at all and appends one
    // line every failure-derived alarm reads past (bl-b8f7). It is offered
    // only where there is a trail to acknowledge. **The cut opens a place
    // rather than firing** (DESIGN §4.20), so it carries no `act:` token.
    let (mut ack, mut clear) = (false, false);
    let live = !crossed_any(model);
    theme::paint::item(ui, ALARMS, ACK_HELP, &mut |ui| {
        let seen = theme::paint::button(ui, ACK, live, ACK_HELP);
        crate::ui::act::tag(&seen, &[crate::verbs::ACK.word]);
        ack |= seen.clicked();
    });
    theme::paint::item(ui, HISTORY, OPEN_HELP, &mut |ui| {
        clear |= theme::paint::button(ui, crate::ui::clear::OPEN, true, OPEN_HELP).clicked();
    });
    if ack {
        model.post_ack();
    }
    if clear {
        model.begin_clearing();
    }
    let trails = model.trails.clone();
    let many = model.roster.len() > 1;
    if trails.is_empty() {
        crate::ui::theme::paint::empty(ui, NOT_ANSWERED);
        return true;
    }
    if trails.iter().all(|section| section.rows.is_empty()) {
        crate::ui::theme::paint::empty(ui, NOTHING);
        return true;
    }
    // One scroll for every section, and the heading above it fixed — the shape
    // every pane here keeps, for the reason the tuning pane states: a pane cut
    // off mid-row says nothing about having been cut.
    egui::ScrollArea::vertical()
        .id_salt(HEADING)
        .auto_shrink(false)
        .show(ui, |ui| {
            for section in &trails {
                // **A section that answered nothing is silent, not a sentence**
                // — the queue's own rule: the union is the subject, and a
                // header over a blank for every quiet server would bury the
                // rows this pane exists for.
                if section.rows.is_empty() {
                    continue;
                }
                if many {
                    theme::paint::section(ui, &crate::ui::roster::header(&section.channel));
                }
                for row in &section.rows {
                    crossed(ui, row);
                }
            }
        });
    true
}

/// One action: what ran, where its alarm stands, when and where it ran, and
/// whatever it said.
fn crossed(ui: &mut egui::Ui, row: &OpRow) {
    theme::paint::laid(
        ui,
        &mut |ui| {
            theme::paint::title(ui, &headline(row));
            let ink = if row.failed {
                theme::NOTICE
            } else {
                theme::INK_WEAK
            };
            theme::paint::detail(ui, &standing(row).unwrap_or_default(), ink);
            theme::paint::detail(ui, &provenance(row), theme::INK_WEAK);
            if let Some(said) = output(row) {
                ui.label(egui::RichText::new(said).monospace());
            }
        },
        &mut |_| {},
    );
}

/// **The one line a row always gets**: the command that ran, and how it ended
/// in the server's own words.
///
/// The label and never the integer — REMOTE §9.17's *"a client that renders
/// the trail should stop classifying `exit` and read the words"*.
pub fn headline(row: &OpRow) -> String {
    format!("{}  [{}]", row.argv, row.exit_label)
}

/// **Where the row's alarm stands**, or none for a clean run.
///
/// The word rides verbatim: this seat knows one of the five ([`CLEAN`]) and
/// knows it only in order to say nothing, so a standing that grew upstream
/// costs a badge and not a decode.
pub fn standing(row: &OpRow) -> Option<String> {
    (row.standing != CLEAN).then(|| row.standing.clone())
}

/// When it ran, WHO made it, where it ran, and what subject it belongs to —
/// the fields that make two rows with the same argv two different facts.
///
/// **The client is one of them and it is the one nothing can recover**
/// (REMOTE §9.20): presence is a point-in-time observation by design, so a row
/// that did not carry the identity when it was written can never be told from
/// the row beside it. `local` is the reserved in-world identity — the window,
/// the gestures inbox and the server's own loops — so a row yog wrote about
/// itself has a true answer rather than a blank.
pub fn provenance(row: &OpRow) -> String {
    let said = format!(
        "{}  {}  by {}  in {}",
        row.ts, row.origin, row.client, row.cwd
    );
    // **The number is said once**: a row whose label already is its exit
    // code repeats nothing here (bl-fba7).
    if row.exit_label == format!("exit {}", row.exit) {
        said
    } else {
        format!("{said}  (exit {})", row.exit)
    }
}

/// **What it said**, if it said anything — the complaint first, because a row
/// that failed is read for why.
///
/// The two are one line rather than two rows: a trail is read by scanning, and
/// a child that printed on both streams is one event.
pub fn output(row: &OpRow) -> Option<String> {
    let said: Vec<String> = [&row.stderr, &row.stdout]
        .into_iter()
        .filter(|stream| !stream.is_empty())
        .cloned()
        .collect();
    (!said.is_empty()).then(|| said.join("\n"))
}

#[cfg(test)]
mod tests;
