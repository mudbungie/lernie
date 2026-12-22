//! **The agents page**: running agents on a project's ready balls, the
//! checker that reads what they do, and what each delivery attempt came to
//! (bl-a43a; yog's `docs/REMOTE.md` §9.7). *Settings › Workspace › agents*
//! (DESIGN §4.48 item 10); the module keeps the wire's name for it.
//!
//! # Every op carries a workspace
//!
//! So this is the tuning page's shape: it opens on the aimed workspace, its
//! read stands while it is open, and it is retired when the aim moves.
//!
//! # Two families of op, and the glass names neither by its wire word
//!
//! **`fleet` and `disband` start and stop the AGENTS; `arm` and `disarm`
//! start and stop the CHECKER.** Two settings, two carriers — and one shared
//! reply kind between them, so no reader can tell which family an answer
//! belongs to by looking at it. Everything here reads the **op** back
//! instead: the poster stamps a routed receipt with the op it answers
//! (`crate::state::Said::Receipt`), the model files it under that name
//! (`crate::ui::model::fleet`), and this page says which of the two it was
//! in plain words (`rows::receipt`).
//!
//! # Neither stopping act is armed, and that is an argument rather than a gap
//!
//! DESIGN §4.20's arming is for the **unmaking** — an act whose product is
//! that its subject is gone. Neither of these is that: stopping the agents
//! lets what is mid-ball finish, stopping the checker keeps every verdict
//! given, and each is undone by its start.
//!
//! # Three boxes, because three acts carry a word nothing here can derive
//!
//! A cap, a project and a model. Each control stands down until its own box
//! has something in it — §4.20's enablement rule, where the parameter is
//! missing rather than the subject.
//!
//! # What a finished change earns is on the ball's own row
//!
//! *Deliver this one*, *discard it* and *try it N ways* act on one ball, so
//! they stand on that ball's row of the balls page (`candidates`, painted by
//! `crate::ui::board::workspace`), not here.

use crate::ui::{Model, theme};

pub use candidates::{ACCEPT, GOAL_HINT, RELEASE, SPREAD, SUMMARY_HINT};

pub use rows::{attempt, changed, churn, receipt};

/// The three acts one ball's attempts earn, painted on the ball's own row.
pub mod candidates;
/// The words a row wears, each a pure function of it.
mod rows;

/// **The word typed after the slash** that opens it (`crate::ui::slash`),
/// and the page's name in the settings tree.
pub const WORD: &str = "agents";
/// What the page is about: the tree row's help, the menu's sentence, and
/// what the settings' search reads.
pub const ABOUT: &str =
    "run agents on a project's ready balls, how many at once, and the checker that reads them";
/// The section the agents' rows stand under, and the checker's.
pub const LOOP: &str = "running agents";
pub const WATCHER: &str = "the checker";
/// The project's row.
pub const PROJECT: &str = "project";
pub const PROJECT_HELP: &str = "whose ready balls the agents work on";
/// What the project box asks for.
pub const PROJECT_HINT: &str = "project name";
/// The cap's row.
pub const CAP: &str = "agents at once";
pub const CAP_HELP: &str = "how many agents run at the same time, never fewer than one";
/// The agents' row, and its two acts.
pub const RUNNING: &str = "run agents";
pub const RUNNING_HELP: &str =
    "starts that many agents on the project's ready balls; stopping lets what is mid-ball finish";
pub const RUN: &str = "start agents";
pub const DISBAND: &str = "stop agents";
/// The model's row.
pub const MODEL: &str = "checker model";
pub const MODEL_HELP: &str = "a cheap model that reads what the agents do";
/// What the model box asks for.
pub const MODEL_HINT: &str = "model id";
/// The checker's row, and its two acts.
pub const WATCHING: &str = "check the agents";
pub const WATCHING_HELP: &str =
    "has that model read what the agents do and deliver what passes; verdicts already given stay";
pub const WATCH: &str = "start checking";
pub const DISARM: &str = "stop checking";
/// The inboxes' row, and its act.
pub const INBOXES: &str = "agent inboxes";
pub const SCAN: &str = "read them now";
/// The word on the control that lowers the cap.
pub const FEWER: &str = "−";
/// What the two cap controls do.
pub const FEWER_HELP: &str = "one fewer agent at once, never below one";
pub const MORE_HELP: &str = "one more agent at once";
/// What the five acts do.
pub const RUN_HELP: &str = "runs this many agents at once on the project's ready balls";
pub const DISBAND_HELP: &str = "stops starting agents; what is mid-ball finishes";
pub const WATCH_HELP: &str = "has this model read what the agents do and deliver what passes";
pub const DISARM_HELP: &str = "stops the checker";
pub const SCAN_HELP: &str = "reads every agent's inbox now rather than on the next beat";
/// The word on the control that raises it.
pub const MORE: &str = "+";
/// How wide a box on a row stands.
const BOX: f32 = 220.0;
/// The heading over the attempts.
pub const ATTEMPTS: &str = "delivery attempts";
/// What it says about a workspace nobody has been answered about yet.
pub const NOT_ANSWERED: &str = "waiting for the server's answer";
/// What it says about a workspace that answered and has none — the controls
/// that start agents stand ABOVE the section (bl-0740).
pub const NOTHING: &str = "nothing delivered yet — start agents above";
/// **The rows the settings' search finds on this page**: each label and the
/// sentence under it.
pub const ROWS: [(&str, &str); 6] = [
    (PROJECT, PROJECT_HELP),
    (CAP, CAP_HELP),
    (RUNNING, RUNNING_HELP),
    (MODEL, MODEL_HELP),
    (WATCHING, WATCHING_HELP),
    (INBOXES, SCAN_HELP),
];

/// Paint the page and take the clicks on it. Answers whether there was one
/// to paint.
pub fn render(ui: &mut egui::Ui, model: &mut Model) -> bool {
    let Some((at, said)) = model
        .fleet
        .as_ref()
        .map(|held| (held.at.clone(), held.said.clone()))
    else {
        return false;
    };
    ui.colored_label(theme::INK_WEAK, model.place(&at));
    if let Some(said) = &said {
        ui.colored_label(theme::NOTICE, receipt(said));
    }
    // **The boxes are bound to the page's own words**, not to a copy
    // compared afterwards: a draft is what the page holds, so an edit is a
    // write to it and there is no second value to disagree.
    if let Some(envelope) = acts(ui, model, &at.address) {
        model.post_fleet(envelope);
    }
    listings(ui, model);
    true
}

/// One box on a row, as wide as a row's control stands.
fn boxed(ui: &mut egui::Ui, text: &mut String, hint: &str) {
    ui.add(
        egui::TextEdit::singleline(text)
            .desired_width(BOX)
            .hint_text(hint),
    );
}

/// The five acts as six rows under two heads — what the agents need and their
/// two acts, then the checker's the same, then the inboxes — each row's
/// control at its right end, laid right to left. Answers the gesture a click
/// composed, if one did, because the pane's own words are borrowed for the
/// length of the paint.
fn acts(ui: &mut egui::Ui, model: &mut Model, workspace: &str) -> Option<serde_json::Value> {
    use theme::paint::{button, item, section};
    let mut fired: Option<serde_json::Value> = None;
    let fleet = model.fleet.as_mut()?;
    section(ui, LOOP);
    item(ui, PROJECT, PROJECT_HELP, &mut |ui| {
        boxed(ui, &mut fleet.project, PROJECT_HINT);
    });
    item(ui, CAP, CAP_HELP, &mut |ui| {
        if button(ui, MORE, true, MORE_HELP).clicked() {
            fleet.cap = fleet.cap.saturating_add(1);
        }
        ui.label(fleet.cap.to_string());
        if button(ui, FEWER, true, FEWER_HELP).clicked() {
            // **Never below one.** A cap of zero is a loop that spawns nothing
            // and still reaps, which upstream refuses to spell as a cap at all
            // — `disband` is that — so it is not a value this box can send.
            fleet.cap = fleet.cap.saturating_sub(1).max(1);
        }
    });
    item(ui, RUNNING, RUNNING_HELP, &mut |ui| {
        let stop = button(ui, DISBAND, true, DISBAND_HELP);
        crate::ui::act::tag(&stop, &[crate::verbs::DISBAND.word]);
        if stop.clicked() {
            fired = Some(crate::verbs::disband(workspace.to_owned()));
        }
        let run = button(ui, RUN, !fleet.project.trim().is_empty(), RUN_HELP);
        crate::ui::act::tag(&run, &[crate::verbs::FLEET]);
        if run.clicked() {
            fired = Some(crate::verbs::fleet(
                workspace.to_owned(),
                fleet.project.trim().to_owned(),
                fleet.cap,
            ));
        }
    });
    section(ui, WATCHER);
    item(ui, MODEL, MODEL_HELP, &mut |ui| {
        boxed(ui, &mut fleet.model, MODEL_HINT);
    });
    item(ui, WATCHING, WATCHING_HELP, &mut |ui| {
        let drop = button(ui, DISARM, true, DISARM_HELP);
        crate::ui::act::tag(&drop, &[crate::verbs::DISARM.word]);
        if drop.clicked() {
            fired = Some(crate::verbs::disarm(workspace.to_owned()));
        }
        let watch = button(ui, WATCH, !fleet.model.trim().is_empty(), WATCH_HELP);
        crate::ui::act::tag(&watch, &[crate::verbs::ARM.word]);
        if watch.clicked() {
            fired = Some(crate::verbs::arm(
                workspace.to_owned(),
                fleet.model.trim().to_owned(),
            ));
        }
    });
    item(ui, INBOXES, SCAN_HELP, &mut |ui| {
        let flush = button(ui, SCAN, true, SCAN_HELP);
        crate::ui::act::tag(&flush, &[crate::verbs::SCAN.word]);
        if flush.clicked() {
            fired = Some(crate::verbs::scan(workspace.to_owned()));
        }
    });
    fired
}

/// The standing read under its own head, with its own emptiness.
fn listings(ui: &mut egui::Ui, model: &Model) {
    use theme::paint::{detail, empty, laid, section, title};
    section(ui, ATTEMPTS);
    match model.attempts.as_deref() {
        None => drop(empty(ui, NOT_ANSWERED)),
        Some([]) => drop(empty(ui, NOTHING)),
        Some(rows) => {
            for row in rows {
                let mut said = attempt(row).into_iter();
                let head = said.next().unwrap_or_default();
                let rest = said.collect::<Vec<_>>().join("\n");
                laid(
                    ui,
                    &mut |ui| {
                        title(ui, &head);
                        detail(ui, &rest, theme::INK_WEAK);
                    },
                    &mut |_| {},
                );
            }
        }
    }
}

#[cfg(test)]
mod tests;
