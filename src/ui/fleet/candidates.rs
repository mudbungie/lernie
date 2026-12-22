//! **What the agents changed, and the three acts a row of it earns** (§4.36;
//! yog's VISION §4.10) — the n-candidate path, on the listing that already
//! names every value it needs.
//!
//! **Painted on the balls page, on the row of the ball each change belongs
//! to** (`crate::ui::board::workspace`; DESIGN §4.48 item 10): a change is a
//! fact about one ball, and an act on it found on another page was an act
//! the operator had to go looking for.
//!
//! # The row says which act it earns, and there is no fourth state
//!
//! A work-diff row carries a `handle` or it does not, and upstream's encoder
//! is the one that decides: a row with one is a **candidate** — an attempt on
//! `attempt/<handle>` waiting to be accepted or released — and a row without
//! is the ball's **own claim**, whose delivery obligation is the thing a fan
//! spreads. So the three controls are not a mode the page holds; they are
//! what the row IS.
//!
//! # Two boxes and a count, because three acts carry a word nothing derives
//!
//! A goal, because n conversations nobody said anything to is n drivers
//! launched for nothing. A summary, because it becomes the delivery subject
//! verbatim and balls tags it with the handle — the only acceptance mark there
//! is. And a count, a stepper that **never goes below two**
//! (`crate::ui::model::Trying`). Each control stands down until its own word
//! is there (§4.20's enablement rule).
//!
//! # Rejection has no control because it has no op
//!
//! A loser is one that was never delivered. `retire` releases a worktree and
//! is not a rejection — it changes no delivery target, ever — so nothing here
//! is armed (DESIGN §4.20).

use serde_json::Value;

use crate::reply::diff::Diff;
use crate::ui::model::{Spread, Trying};
use crate::ui::{Model, theme};

/// The word on the control that spreads a ball's obligation.
pub const SPREAD: &str = "try it";
/// What follows the count on that control.
pub const TIMES: &str = "ways";
/// The word on the control that accepts one candidate.
pub const ACCEPT: &str = "deliver this one";
/// The word on the control that releases a candidate's worktree.
pub const RELEASE: &str = "discard it";
/// What the goal box asks for.
pub const GOAL_HINT: &str = "what each attempt should do";
/// What the summary box asks for.
pub const SUMMARY_HINT: &str = "commit subject";
/// The three rows over the balls.
pub const COUNT: &str = "attempts per ball";
pub const COUNT_HELP: &str = "how many agents try one ball at once, never fewer than two";
pub const GOAL: &str = "goal";
pub const GOAL_HELP: &str = "what every attempt is told to do; trying a ball several ways needs it";
pub const SUMMARY: &str = "delivery subject";
pub const SUMMARY_HELP: &str = "the commit subject the attempt you deliver lands under";
/// The word on the control that asks for fewer candidates. It carries the
/// step where the cap's does not, because the two steppers stand on one pane
/// and a bare glyph twice is one control an operator cannot tell from another.
pub const FEWER: &str = "−1";
/// The word on the control that asks for more.
pub const MORE: &str = "+1";
/// What each control does.
pub const FEWER_HELP: &str = "one attempt fewer, never below two";
pub const MORE_HELP: &str = "one attempt more";
pub const SPREAD_HELP: &str =
    "starts that many attempts on this ball at once, each on the goal above";
pub const ACCEPT_HELP: &str =
    "delivers this attempt's work under the subject above; the rest are discarded";
pub const RELEASE_HELP: &str = "discards this attempt's worktree";
/// How wide the two boxes are.
const WIDTH: f32 = 260.0;
/// **The rows the settings' search finds**, on the balls page.
pub const ROWS: [(&str, &str); 3] = [
    (COUNT, COUNT_HELP),
    (GOAL, GOAL_HELP),
    (SUMMARY, SUMMARY_HELP),
];

/// **What a click on a change composed**: an act on a candidate, or a
/// spread of the ball's own claim with the goal each attempt is told.
#[derive(Debug, Clone, PartialEq)]
pub enum Fired {
    Act(Value),
    Spread(Spread, String),
}

/// One box on a row.
fn boxed(ui: &mut egui::Ui, text: &mut String, id: &str, hint: &str) {
    ui.add(
        egui::TextEdit::singleline(text)
            .id(egui::Id::new(id))
            .desired_width(WIDTH)
            .hint_text(hint),
    );
}

/// **The three words the acts carry, a row each** — laid once, over the
/// balls they are spent on.
pub fn words(ui: &mut egui::Ui, trying: &mut Trying) {
    use theme::paint::{button, item};
    item(ui, COUNT, COUNT_HELP, &mut |ui| {
        if button(ui, MORE, true, MORE_HELP).clicked() {
            trying.more = trying.more.saturating_add(1);
        }
        ui.label(trying.ways().to_string());
        if button(ui, FEWER, true, FEWER_HELP).clicked() {
            trying.more = trying.more.saturating_sub(1);
        }
    });
    item(ui, GOAL, GOAL_HELP, &mut |ui| {
        boxed(
            ui,
            &mut trying.goal,
            crate::ui::keys::FAN_GOAL_ID,
            GOAL_HINT,
        );
    });
    item(ui, SUMMARY, SUMMARY_HELP, &mut |ui| {
        boxed(
            ui,
            &mut trying.summary,
            crate::ui::keys::SUMMARY_ID,
            SUMMARY_HINT,
        );
    });
}

/// **What one change says under its ball**: its own line, then a line per
/// file.
pub fn said(row: &Diff) -> String {
    let mut said = vec![super::changed(row)];
    said.extend(row.files.iter().map(super::churn));
    said.join("\n")
}

/// **One change as a row of its own** — a candidate under its ball, or a
/// change to a ball this workspace's listing does not hold — with the acts
/// it earns at the right end.
pub fn change(ui: &mut egui::Ui, trying: &Trying, row: &Diff, fired: &mut Option<Fired>) {
    let files: Vec<String> = row.files.iter().map(super::churn).collect();
    theme::paint::laid(
        ui,
        &mut |ui| {
            theme::paint::title(ui, &super::changed(row));
            theme::paint::detail(ui, &files.join("\n"), theme::INK_WEAK);
        },
        &mut |ui| acts(ui, trying, row, fired),
    );
}

/// **The acts one change earns**, laid where the caller's controls are: a
/// candidate's two, both addressed by the row's own obligation and handle —
/// never by a box, because a typed handle is a chance to name one that is
/// not on the glass — or the claim's one.
pub fn acts(ui: &mut egui::Ui, trying: &Trying, row: &Diff, fired: &mut Option<Fired>) {
    let Some(handle) = &row.handle else {
        let goal = trying.goal.trim();
        let over = theme::paint::button(
            ui,
            &format!("{SPREAD} {} {TIMES}", trying.ways()),
            !goal.is_empty(),
            SPREAD_HELP,
        );
        crate::ui::act::tag(&over, &[crate::verbs::PREPARE, crate::verbs::FAN]);
        if over.clicked() {
            let spread = Spread {
                ball: row.ball_id.clone(),
                project: row.project.clone(),
                n: trying.ways(),
            };
            *fired = Some(Fired::Spread(spread, goal.to_owned()));
        }
        return;
    };
    let drop = theme::paint::button(ui, RELEASE, true, RELEASE_HELP);
    crate::ui::act::tag(&drop, &[crate::verbs::RETIRE]);
    if drop.clicked() {
        *fired = Some(Fired::Act(crate::verbs::retire(
            row.ball_id.clone(),
            row.project.clone(),
            handle.clone(),
        )));
    }
    let summary = trying.summary.trim();
    let take = theme::paint::button(ui, ACCEPT, !summary.is_empty(), ACCEPT_HELP);
    crate::ui::act::tag(&take, &[crate::verbs::DELIVER]);
    if take.clicked() {
        *fired = Some(Fired::Act(crate::verbs::deliver(
            row.ball_id.clone(),
            row.project.clone(),
            handle.clone(),
            summary.to_owned(),
        )));
    }
}

/// **Spend what a click composed**, against `workspace`: an act addressed
/// down the aim's channel, or a spread staged as a start.
pub fn spend(model: &mut Model, workspace: &str, fired: Fired) {
    match fired {
        Fired::Act(envelope) => model.post_candidate(envelope),
        Fired::Spread(over, goal) => model.stage_spread(workspace, over, &goal),
    }
}

#[cfg(test)]
mod tests;
