//! **The decision queue**: everything waiting on the operator, across every
//! workspace this box can reach (bl-f0ef; yog's `docs/REMOTE.md` §6, §9.11).
//!
//! # The fourth covering pane, and the first that is about no focus
//!
//! `crate::ui::tuning` is about the aimed workspace and `crate::ui::records` about
//! the selected conversation, so both open on a subject and close when it
//! moves. This one has no subject to move: `attention` names no workspace, so
//! the read fans over every channel and the pane is the union. That is why its
//! control hangs off the **roster** — the one pane that is already the union
//! across channels — and why it is offered with nothing aimed at and nothing
//! selected, which is the seat most likely to be asking the question.
//!
//! # The flag is why this exists
//!
//! A flag is a second party asking the operator to look at one conversation, in
//! their own words (REMOTE §9.11). Until this pane the seat carried the field
//! and painted it nowhere, so the one place the ask could go was the one place
//! it went to die. It leads the row's detail for that reason, above the failure:
//! it is the only line on a row that somebody
//! *wrote* rather than something the server observed.
//!
//! # One control answers a row and one leaves the pane for it
//!
//! [`SEEN`] crosses the boundary and carries its `act:` token; [`GO`] aims and
//! selects, which is a view and out of the parity contract (PARITY §2). Both
//! stand down on a row this seat cannot address, and the row says why in the
//! roster's own words — `crate::ui::model::queue::Model::workspace` is the one
//! place that resolution is asked, so this pane holds no opinion about how a
//! workspace is addressed. **`seen` is the queue's one act**: no call parks
//! for an operator (yog's `docs/REMOTE.md` §3.2, major 20), so a row has
//! nothing to answer — a model that needs a decision asks in prose and the
//! reply is typed in the conversation `go to it` opens.
//!
//! # What is painted is words, computed beside the paint
//!
//! Every line comes off a pure function of the row, so the suite reads the
//! sentence rather than the layout — `crate::ui::records`' own rule. The
//! signals ride verbatim (`crate::reply` rung 3): a word this build has never
//! seen paints as itself. The state is the switcher's glyph (bl-6e59), which
//! on this pane is always the asking `?`.

use crate::reply::queue::QueueRow;
use crate::ui::{Channel, Model, theme};

/// **The word typed after the slash** that opens it (`crate::ui::slash`).
pub const WORD: &str = "attention";
/// The pane's own heading.
pub const HEADING: &str = WORD;
/// What it says before any channel has answered.
pub const NOT_ANSWERED: &str = "waiting for the server's answer";
/// What it says once they have, and nothing is. A fact about the world, and
/// the one empty state here that is not a wait.
pub const NOTHING: &str = "nothing is waiting on you — a conversation that asks will appear here";
/// The word on the control that answers a row's place in the queue.
pub const SEEN: &str = "mark seen";
/// What `seen` does.
pub const SEEN_HELP: &str = "marks it seen, which takes it off this list without opening it";
/// What a queue row is: a fact, not a door.
pub const ROW_HELP: &str = "the conversation that is asking; its acts stand at the right";
/// The word on the control that leaves the pane for the conversation.
pub const GO: &str = "open it";
/// What `go to it` does.
pub const GO_HELP: &str = "opens this conversation and closes this list";

/// Paint the pane and take the clicks on it. Answers whether there was one to
/// paint, so the shell knows whether the conversation still stands.
pub fn render(ui: &mut egui::Ui, model: &mut Model) -> bool {
    if !model.showing(crate::ui::Listing::Queue) {
        return false;
    }
    // **The heading, then one line carrying the way out** (`docs/STYLE.md` §5,
    // *a covering pane*). This pane is the one that has no subject — the union
    // over every channel is what it is about — so the line under the heading
    // carries the close alone, at the end where the other panes' is.
    crate::ui::overlay::name(ui, HEADING);
    ui.add_space(theme::space::S);
    if model.waiting.is_empty() {
        theme::paint::empty(ui, NOT_ANSWERED);
        return true;
    }
    // **One section a SERVER, each row once** (bl-52d2): two channels that
    // dial one address each answer its whole queue, and painted a section a
    // channel the same conversation stood twice (`Model::sections`).
    let sections = model.sections();
    let many = model.roster.len() > 1;
    if sections.iter().all(|section| section.rows.is_empty()) {
        theme::paint::empty(ui, NOTHING);
        return true;
    }
    // One scroll for every section, and the heading above it fixed — the shape
    // every pane here keeps, for the reason the tuning pane states: a pane cut
    // off mid-row says nothing about having been cut.
    egui::ScrollArea::vertical()
        .id_salt(HEADING)
        .auto_shrink(false)
        .show(ui, |ui| {
            for section in &sections {
                // **A section that answered nothing is silent, not a sentence.**
                // The union is the subject here; a server holding nothing
                // waiting is a fact the roster already carries per workspace, and a
                // header over a blank for every quiet channel would bury the
                // rows this pane exists for.
                if section.rows.is_empty() {
                    continue;
                }
                if many {
                    theme::paint::section(ui, &section.header);
                }
                for (channel, row) in &section.rows {
                    waiting_row(ui, model, channel, row);
                }
            }
        });
    true
}

/// One row: the headline, why it is asking, and what can be done about it.
fn waiting_row(ui: &mut egui::Ui, model: &mut Model, channel: &Channel, row: &QueueRow) {
    let (mark, ink) = mark(row);
    let reachable = model.workspace(channel, &row.workspace).is_some();
    let (mut seen, mut go) = (false, false);
    theme::paint::laid(
        ui,
        &mut |ui| {
            theme::paint::Row {
                mark: (mark.clone(), ink),
                words: headline(row),
                ink: theme::INK,
                state: Some(theme::accent(theme::State::Attention)),
                chosen: false,
                indent: 0.0,
                aside: None,
                beneath: Vec::new(),
                tail: None,
                door: None,
                help: ROW_HELP.to_owned(),
            }
            .paint(ui);
            for (said, ink) in [
                (flagged(row), theme::accent(theme::State::Annotation)),
                (row.failure.clone(), theme::accent(theme::State::Error)),
                (signalled(row), theme::INK_WEAK),
                (Some(row.preview.clone()), theme::INK_WEAK),
                (
                    (!reachable).then(|| crate::ui::roster::NO_NAME_HERE.to_owned()),
                    theme::accent(theme::State::Annotation),
                ),
            ] {
                theme::paint::detail(ui, &said.unwrap_or_default(), ink);
            }
        },
        &mut |ui| {
            if reachable {
                go |= theme::paint::button(ui, GO, true, GO_HELP).clicked();
                let mark = theme::paint::button(ui, SEEN, true, SEEN_HELP);
                crate::ui::act::tag(&mark, &[crate::verbs::SEEN.word]);
                seen |= mark.clicked();
            }
        },
    );
    if seen {
        model.post_seen(channel, row);
    }
    if go {
        model.go_to(channel, row);
    }
}

/// **The one line a row always gets** after its glyph: what it is called,
/// where it is, and how long it has waited.
///
/// The workspace is on it because this pane is the one place in the window
/// where two rows may be on two different workspaces, so a label alone would not
/// say which conversation an operator is looking at.
pub fn headline(row: &QueueRow) -> String {
    let mut said = vec![format!(
        "{}  on {}  {}",
        row.display,
        row.workspace,
        crate::ui::convs::age(row.age_secs)
    )];
    if row.pending > 0 {
        said.push(format!("{} more waiting under it", row.pending));
    }
    said.join("  ")
}

/// **The row's glyph and its ink** — the switcher's own
/// (`crate::ui::convs::glyph`), asking because the row is on this pane.
pub fn mark(row: &QueueRow) -> (String, egui::Color32) {
    crate::ui::convs::glyph(&row.state, row.uncertain, true)
}

/// **The raised flag, in the raiser's own words** — the line this pane was
/// built for, or none where nobody raised one.
pub fn flagged(row: &QueueRow) -> Option<String> {
    let flag = row.flag.as_ref()?;
    Some(format!("flagged {} — {}", flag.at, flag.reason))
}

/// Why it is asking: the server's own sentence (`says`, bl-5507), the raw
/// signal words only where it wrote none, or none where it named nothing —
/// [`QueueRow::why`] makes the choice.
pub fn signalled(row: &QueueRow) -> Option<String> {
    row.why("  ")
}

#[cfg(test)]
mod tests;
