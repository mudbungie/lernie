//! **The balls page**: every live ball and where it stands, what each has
//! cost, the agents running on them, and the aimed workspace's own (bl-d2af;
//! yog's `docs/REMOTE.md` §9.7, VISION §5 V4). *Settings › Workspace › balls*
//! (DESIGN §4.48 item 10); the module keeps the wire's name for it.
//!
//! # Two widths, one page, and the wire is what decided that
//!
//! `balls` and `board` name no workspace, so they fan and their sections are
//! the union across channels. `workspace-balls`, `marks` and `work-diff`
//! name one, so they are the tuning page's shape
//! (`crate::ui::board::workspace`). Splitting them would put *every ball*
//! and *this workspace's balls* on two screens, which is one question.
//!
//! # Its acts are on the rows they act on
//!
//! `create`, `update`, `release` and `close` hang in the authoring block the
//! aimed workspace's section opens (`crate::ui::board::acts`); `assign` hangs
//! on a ready ball's row (bl-f7ae, DESIGN §4.35); and what a finished change
//! earns — deliver it, discard it, try the ball several ways — hangs on the
//! row of the ball it changed (`crate::ui::fleet::candidates`, §4.36).
//!
//! # Whether agents are running is here because there is nowhere else
//!
//! There is no read for it on this wire. What a running set of agents is
//! doing — how full, how often it looks, when it last acted — rides on the
//! `board` answer, in the server's own line.
//!
//! Every line comes off a pure function of the row, so the suite reads the
//! sentence rather than the layout. Every token rides verbatim
//! (`crate::reply` rung 3): a column, a state or a badge this build has never
//! seen paints as itself, and the money is upstream's own rendering.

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
pub const WORD: &str = "balls";
/// What the page is about: the tree row's help, the menu's sentence, and
/// what the settings' search reads.
pub const ABOUT: &str =
    "every ball and this workspace's own: file one, act on one, deliver or discard a change";
/// **The rows the settings' search finds on this page.**
pub const ROWS: [(&str, &str); 2] = [(workspace::NEW, acts::FILE_HELP), (BINDINGS, ABOUT)];
/// What it says before any channel has answered.
pub const NOT_ANSWERED: &str = "waiting for the server's answer";
/// What it says once they have and nothing is on it. A fact about the box, and
/// the one empty state here that is not a wait.
pub const NOTHING: &str = "no balls yet — file one below";
/// The heading over the whole box's binding table.
pub const BINDINGS: &str = "which workspace holds which ball";
/// The head over a server's balls.
pub const BALLS: &str = "every ball";

/// Paint the page and take the clicks on it. Answers whether there was one
/// to paint.
pub fn render(ui: &mut egui::Ui, model: &mut Model) -> bool {
    if !model.boarding() {
        return false;
    }
    if let Some(aim) = model.aim.clone() {
        ui.colored_label(theme::INK_WEAK, model.place(&aim));
    }
    let columns = model.columns.clone();
    let bindings = model.bindings.clone();
    // **The claim a click composed, spent after the walk** — the sections are
    // walked with the model borrowed, and an act pushed from inside the loop
    // would be one composed while the page is mid-paint.
    let mut fired: Option<(crate::ui::Channel, serde_json::Value)> = None;
    // **Each emptiness is its own sentence and none of them speaks for
    // another** — the union's two here, and the aimed workspace's in its own
    // section.
    if columns.is_empty() && bindings.is_empty() {
        crate::ui::theme::paint::empty(ui, NOT_ANSWERED);
    } else if empty(&columns, &bindings) {
        crate::ui::theme::paint::empty(ui, NOTHING);
    }
    let many = model.roster.len() > 1;
    // **The workspace's own balls lead**: the page is opened from a
    // workspace's gear, and what it holds is what the gear was pressed for.
    workspace::render(ui, model);
    acts::render(ui, model);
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
