//! **The board**: every live ball in its column, what each has cost, and the
//! loops running them (bl-d2af; yog's `docs/REMOTE.md` §9.7, VISION §5 V4).
//!
//! # The twelfth covering pane, and the one that says what the fleet is FOR
//!
//! The window painted workspaces, conversations and a transcript, and nothing
//! about the task store those conversations are working — so an operator could
//! watch work happen and could not see the ball it was happening on. Four ops
//! answer that and this pane is all four: `board` folds the store into
//! columns, `balls` is the whole box's binding table under it, and
//! `workspace-balls` and `marks` are the aimed workspace's own half
//! (`crate::ui::board::workspace`).
//!
//! # Two widths, one pane, and the wire is what decided that
//!
//! `balls` and `board` name no workspace, so they fan and their sections are
//! the union across channels — the decision queue's shape
//! (`crate::ui::queue`). `workspace-balls` and `marks` name one, so they are
//! the tuning pane's. Splitting them into two panes would put *the board* and
//! *this workspace's balls* on two screens, which is one question; keeping them
//! here costs one section that says what it is about.
//!
//! # Its five acts are the block's, and one of them is on a row here
//!
//! `create`, `update`, `release` and `close` hang in the authoring block the
//! aimed workspace's section opens (`crate::ui::board::acts`); `assign` hangs on a
//! board row, because a ready ball IS a row of this section and the workspace it
//! would be claimed for is the aim (bl-f7ae, DESIGN §4.35).
//!
//! # The loop's own facts are here because there is nowhere else
//!
//! There is no `fleet` read on this wire and no reply kind for one. What an
//! armed loop is doing — how full, how often it looks, when it last acted —
//! rides on the `board` answer, so the readable half of the fleet is this
//! pane's whether or not the fleet's CONTROLS ever land here (bl-a43a).
//!
//! # What is painted is words, computed beside the paint
//!
//! Every line comes off a pure function of the row, so the suite reads the
//! sentence rather than the layout — `crate::ui::records`' own rule. Every
//! token rides verbatim (`crate::reply` rung 3): a column, a state or a badge
//! this build has never seen paints as itself, and the money is upstream's own
//! rendering rather than a sum computed here.

use crate::reply::board::BoardRow;
use crate::ui::{Model, theme};

pub use rows::{binding, cost, gated, headline, held, placed, running, worked};

/// The pane's five acts: the authoring block, and the words on its controls.
pub mod acts;
/// The words a row wears, each a pure function of it.
mod rows;
/// The aimed workspace's half of the pane.
pub mod workspace;

/// **The word typed after the slash** that opens it (`crate::ui::slash`).
pub const WORD: &str = "board";
/// The pane's own heading.
pub const HEADING: &str = WORD;
/// What it says before any channel has answered.
pub const NOT_ANSWERED: &str = "waiting for the server's answer";
/// What it says once they have and nothing is on it. A fact about the box, and
/// the one empty state here that is not a wait.
pub const NOTHING: &str = "no balls yet — file one below";
/// The heading over the whole box's binding table.
pub const BINDINGS: &str = "which workspace holds which ball";
/// The head over a server's balls.
pub const BALLS: &str = "every ball";

/// Paint the pane and take the clicks on it. Answers whether there was one to
/// paint, so the shell knows whether the conversation still stands.
pub fn render(ui: &mut egui::Ui, model: &mut Model) -> bool {
    if !model.boarding() {
        return false;
    }
    crate::ui::overlay::name(ui, HEADING);
    let columns = model.columns.clone();
    let bindings = model.bindings.clone();
    // **The claim a click composed, spent after the walk** — the sections are
    // walked with the model borrowed, and an act pushed from inside the loop
    // would be one composed while the pane is mid-paint.
    let mut fired: Option<(crate::ui::Channel, serde_json::Value)> = None;
    // One scroll for every section, and the heading above it fixed — the shape
    // every pane here keeps, for the reason the tuning pane states: a pane cut
    // off mid-row says nothing about having been cut.
    egui::ScrollArea::vertical()
        .id_salt(HEADING)
        .auto_shrink(false)
        .show(ui, |ui| {
            // **Each emptiness is its own sentence and none of them speaks for
            // another** — the union's two here, and the aimed workspace's four in
            // its own section. A pane that answered one sentence for both
            // widths would say *nothing is on any board* about a box whose
            // channels have not answered and a workspace it never asked.
            if columns.is_empty() && bindings.is_empty() {
                crate::ui::theme::paint::empty(ui, NOT_ANSWERED);
            } else if empty(&columns, &bindings) {
                crate::ui::theme::paint::empty(ui, NOTHING);
            }
            let many = model.roster.len() > 1;
            for section in &columns {
                if section.board.rows.is_empty() && section.board.fleet.is_empty() {
                    continue;
                }
                theme::paint::section(ui, &head(BALLS, &section.channel, many));
                for loop_ in &section.board.fleet {
                    theme::paint::laid(
                        ui,
                        &mut |ui| theme::paint::detail(ui, &running(loop_), theme::NOTICE),
                        &mut |_| {},
                    );
                }
                for row in &section.board.rows {
                    if let Some(gesture) = live(ui, model, &section.channel, row) {
                        fired = Some((section.channel.clone(), gesture));
                    }
                }
            }
            workspace::render(ui, model);
            acts::render(ui, model);
            for section in &bindings {
                if section.rows.is_empty() {
                    continue;
                }
                theme::paint::section(ui, &head(BINDINGS, &section.channel, many));
                for row in &section.rows {
                    theme::paint::laid(
                        ui,
                        &mut |ui| drop(theme::paint::title(ui, &binding(row))),
                        &mut |_| {},
                    );
                }
            }
        });
    if let Some((down, gesture)) = fired {
        model.post_ball(&down, gesture);
    }
    true
}

/// **Whether every channel that answered answered nothing** — the one state
/// that is a fact about the box rather than a wait. The aimed workspace is not in
/// it: that section keeps its own four sentences, and folding them together
/// would let one workspace's emptiness speak for every channel.
fn empty(columns: &[crate::ui::Columns], bindings: &[crate::ui::Bindings]) -> bool {
    columns
        .iter()
        .all(|section| section.board.rows.is_empty() && section.board.fleet.is_empty())
        && bindings.iter().all(|section| section.rows.is_empty())
}

/// **A section's head**: what it lists, and the server it came from only
/// where this seat reaches more than one (bl-fba7).
fn head(word: &str, channel: &crate::ui::Channel, many: bool) -> String {
    if many {
        format!("{word} — {}", crate::ui::roster::header(channel))
    } else {
        word.to_owned()
    }
}

/// **One ball on a server's board**: its headline, every fact the row carries
/// under it in weak ink, and the claim at the right end where this workspace
/// may take it.
fn live(
    ui: &mut egui::Ui,
    model: &Model,
    down: &crate::ui::Channel,
    row: &BoardRow,
) -> Option<serde_json::Value> {
    let mut said = vec![placed(row)];
    said.extend([held(row), gated(row), worked(row)].into_iter().flatten());
    for (figure, over) in [
        (row.spend.as_ref(), "spent"),
        (row.rollup.as_ref(), "with what is under it"),
    ] {
        if let Some(figure) = figure {
            said.push(format!("{over}: {}", cost(figure)));
        }
    }
    let gesture = model.claiming(down, row);
    let mut clicked = false;
    theme::paint::laid(
        ui,
        &mut |ui| {
            theme::paint::title(ui, &headline(row));
            theme::paint::detail(ui, &said.join("\n"), theme::INK_WEAK);
        },
        &mut |ui| {
            if gesture.is_some() {
                let claim = theme::paint::button(ui, acts::CLAIM, true, acts::CLAIM_HELP);
                crate::ui::act::tag(&claim, &[crate::verbs::ASSIGN.word]);
                clicked |= claim.clicked();
            }
        },
    );
    gesture.filter(|_| clicked)
}

#[cfg(test)]
mod tests;
