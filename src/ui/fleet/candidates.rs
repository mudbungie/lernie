//! **What the agents changed, and the three acts a row of it earns** (§4.36;
//! yog's VISION §4.10) — the n-candidate path, on the listing that already
//! names every value it needs.
//!
//! Split from [`super`] at the design-time budget on a seam the pane already
//! had: [`super`] is *the workspace's own loop and watch*, and this is *one
//! obligation's attempts*.
//!
//! # The row says which act it earns, and there is no fourth state
//!
//! A work-diff row carries a `handle` or it does not, and upstream's encoder
//! is the one that decides: a row with one is a **candidate** — an attempt on
//! `attempt/<handle>` waiting to be accepted or released — and a row without
//! is the ball's **own claim**, whose delivery obligation is the thing a fan
//! spreads. So the three controls are not a mode the pane holds; they are what
//! the row IS. Nothing here re-derives that, and a state upstream grows paints
//! as itself with whichever half of the pair its `handle` puts it in.
//!
//! # Two boxes and a count, because three acts carry a word nothing derives
//!
//! A goal, because n conversations nobody said anything to is n drivers
//! launched for nothing. A summary, because it becomes the delivery subject
//! verbatim and balls tags it with the handle — the only acceptance mark there
//! is. And a count, which is a stepper rather than a box for the cap's reason
//! one section up. Each control stands down until its own word is there
//! (§4.20's enablement rule), and **the count never goes below two**: upstream
//! reads 1 and 0 as *materialize nothing and hand back the ordinary claim
//! binding*, which is this pane's other control already.
//!
//! # Rejection has no control because it has no op
//!
//! A loser is one that was never delivered. `retire` releases a worktree and
//! is not a rejection — it changes no delivery target, ever — so nothing here
//! is armed: DESIGN §4.20 is for an act whose product is that its subject is
//! gone, and a retired candidate's source ref stays addressable unless this
//! project's own declared retention says otherwise. Which it did is the
//! server's answer and the bar paints it (`crate::ui::model::Notice::retired`)
//! rather than this end predicting a policy it has not read.

use serde_json::Value;

use crate::reply::diff::Diff;
use crate::ui::model::Spread;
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
/// The three rows over the listing.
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
/// The fewest attempts a spread can ask for. One and zero materialize nothing
/// upstream, so they are not values this box can send.
const LEAST: u64 = 2;

/// One box on a row.
fn boxed(ui: &mut egui::Ui, text: &mut String, id: &str, hint: &str) {
    ui.add(
        egui::TextEdit::singleline(text)
            .id(egui::Id::new(id))
            .desired_width(WIDTH)
            .hint_text(hint),
    );
}

/// Paint the listing and take the clicks on it: the three words the acts
/// carry, a row each, then one row per ball with its acts at the right end.
pub(super) fn render(ui: &mut egui::Ui, model: &mut Model, rows: &[Diff]) {
    use theme::paint::{button, detail, item, laid, title};
    let mut act: Option<Value> = None;
    let mut spread: Option<(Spread, String)> = None;
    let mut workspace = String::new();
    if let Some(fleet) = model.fleet.as_mut() {
        workspace.clone_from(&fleet.at.address);
        item(ui, COUNT, COUNT_HELP, &mut |ui| {
            if button(ui, MORE, true, MORE_HELP).clicked() {
                fleet.spread = fleet.spread.saturating_add(1);
            }
            ui.label(fleet.spread.to_string());
            if button(ui, FEWER, true, FEWER_HELP).clicked() {
                fleet.spread = fleet.spread.saturating_sub(1).max(LEAST);
            }
        });
        item(ui, GOAL, GOAL_HELP, &mut |ui| {
            boxed(ui, &mut fleet.goal, crate::ui::keys::FAN_GOAL_ID, GOAL_HINT);
        });
        item(ui, SUMMARY, SUMMARY_HELP, &mut |ui| {
            boxed(
                ui,
                &mut fleet.summary,
                crate::ui::keys::SUMMARY_ID,
                SUMMARY_HINT,
            );
        });
        for row in rows {
            let files: Vec<String> = row.files.iter().map(super::churn).collect();
            laid(
                ui,
                &mut |ui| {
                    title(ui, &super::changed(row));
                    detail(ui, &files.join("\n"), theme::INK_WEAK);
                },
                &mut |ui| match &row.handle {
                    Some(handle) => {
                        if let Some(fired) = candidate(ui, fleet, row, handle) {
                            act = Some(fired);
                        }
                    }
                    None => {
                        if let Some(fired) = claim(ui, fleet, row) {
                            spread = Some(fired);
                        }
                    }
                },
            );
        }
    }
    if let Some(envelope) = act {
        model.post_candidate(envelope);
    }
    if let Some((over, goal)) = spread {
        model.stage_spread(&workspace, over, &goal);
    }
}

/// **A candidate's two acts**, both addressed by the row's own obligation and
/// handle — never by a box, because a typed handle is a chance to name one
/// that is not on the glass.
fn candidate(
    ui: &mut egui::Ui,
    fleet: &crate::ui::model::Fleet,
    row: &Diff,
    handle: &str,
) -> Option<Value> {
    let mut fired = None;
    let drop = theme::paint::button(ui, RELEASE, true, RELEASE_HELP);
    crate::ui::act::tag(&drop, &[crate::verbs::RETIRE]);
    if drop.clicked() {
        fired = Some(crate::verbs::retire(
            row.ball_id.clone(),
            row.project.clone(),
            handle.to_owned(),
        ));
    }
    let summary = fleet.summary.trim();
    let take = theme::paint::button(ui, ACCEPT, !summary.is_empty(), ACCEPT_HELP);
    crate::ui::act::tag(&take, &[crate::verbs::DELIVER]);
    if take.clicked() {
        fired = Some(crate::verbs::deliver(
            row.ball_id.clone(),
            row.project.clone(),
            handle.to_owned(),
            summary.to_owned(),
        ));
    }
    fired
}

/// **The claim's one act**: spread its delivery obligation over n attempts.
fn claim(
    ui: &mut egui::Ui,
    fleet: &crate::ui::model::Fleet,
    row: &Diff,
) -> Option<(Spread, String)> {
    let goal = fleet.goal.trim();
    let over = theme::paint::button(
        ui,
        &format!("{SPREAD} {} {TIMES}", fleet.spread),
        !goal.is_empty(),
        SPREAD_HELP,
    );
    crate::ui::act::tag(&over, &[crate::verbs::PREPARE, crate::verbs::FAN]);
    over.clicked().then(|| {
        (
            Spread {
                ball: row.ball_id.clone(),
                project: row.project.clone(),
                n: fleet.spread,
            },
            goal.to_owned(),
        )
    })
}

#[cfg(test)]
mod tests;
