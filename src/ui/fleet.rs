//! **The fleet**: running a workspace's ready balls, watching what its agents do,
//! and reading what they changed (bl-a43a; yog's `docs/REMOTE.md` §9.7).
//!
//! # The thirteenth covering pane, and the fifth about the aimed workspace
//!
//! Seven ops, and every one of them carries a workspace — so this is the
//! tuning pane's shape and not the queue's: it opens on the aimed row, its two
//! reads stand while it is open, and it is retired when the aim moves. What it
//! adds to the window is the one thing the seat could see happening and could
//! not cause: until it landed, a workspace could be watched and never run.
//!
//! # The naming trap is the first thing to know about this pane
//!
//! **`fleet` and `disband` are the LOOP; `arm` and `disarm` are the
//! MONITOR.** Two families, two settings, two carriers — and one shared reply
//! kind between them, so no reader can tell which family an answer belongs to
//! by looking at it. Everything here reads the **op** back instead: the poster
//! stamps a routed receipt with the op it answers
//! (`crate::state::Said::Receipt`), the model files it under that name
//! (`crate::ui::model::fleet`), and this pane prints the op beside the flag.
//!
//! # Neither stopping act is armed, and that is an argument rather than a gap
//!
//! DESIGN §4.20's arming is for the **unmaking** — an act whose product is
//! that its subject is gone. Neither of these is that. `disband` *"stops
//! nothing that is running; everything already running is untouched and keeps
//! its ball"*, and `disarm` leaves *"every verdict already recorded on the
//! trail"*. Each is undone by doing the other thing — one `fleet` re-arms the
//! loop, one `arm` re-raises the watch — and an arming on an act that costs a
//! click to reverse teaches an operator to type through armings. What they get
//! instead is the order the unmaking gets: the acts that start things first,
//! the acts that stop them under.
//!
//! # Three boxes, because three acts carry a word nothing here can derive
//!
//! A cap, a project and a model. Each control stands down until its own box
//! has something in it — §4.20's enablement rule, where the parameter is
//! missing rather than the subject.

use crate::ui::{Model, theme};

pub use candidates::{ACCEPT, GOAL_HINT, RELEASE, SPREAD, SUMMARY_HINT};

pub use rows::{attempt, changed, churn, receipt};

/// The three acts one obligation's attempts earn, on the listing that already
/// names every value they need (§4.36).
mod candidates;
/// The words a row wears, each a pure function of it.
mod rows;

/// **The word typed after the slash** that opens it (`crate::ui::slash`).
pub const WORD: &str = "fleet";
/// The pane's own heading.
pub const HEADING: &str = WORD;
/// The section the loop's rows stand under, and the watcher's.
pub const LOOP: &str = "the fleet";
pub const WATCHER: &str = "the watcher";
/// The project's row.
pub const PROJECT: &str = "project";
pub const PROJECT_HELP: &str = "whose ready balls the fleet works on";
/// What the project box asks for.
pub const PROJECT_HINT: &str = "project name";
/// The cap's row.
pub const CAP: &str = "agents at once";
pub const CAP_HELP: &str = "how many agents run at the same time, never fewer than one";
/// The loop's row, and its two acts.
pub const RUNNING: &str = "run it";
pub const RUNNING_HELP: &str =
    "starts that many agents on the project's ready balls; stopping lets what is mid-ball finish";
pub const RUN: &str = "start the fleet";
pub const DISBAND: &str = "stop the fleet";
/// The model's row.
pub const MODEL: &str = "watcher model";
pub const MODEL_HELP: &str = "a cheap model that reads what the fleet does";
/// What the model box asks for.
pub const MODEL_HINT: &str = "model id";
/// The watcher's row, and its two acts.
pub const WATCHING: &str = "watch the fleet";
pub const WATCHING_HELP: &str =
    "has that model watch the fleet and deliver what passes; verdicts already given stay";
pub const WATCH: &str = "start watching";
pub const DISARM: &str = "stop watching";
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
pub const DISBAND_HELP: &str = "stops the fleet; what is mid-ball finishes";
pub const WATCH_HELP: &str = "has this model watch the fleet and deliver what passes";
pub const DISARM_HELP: &str = "stops the watcher";
pub const SCAN_HELP: &str = "reads every agent's inbox now rather than on the next beat";
/// The word on the control that raises it.
pub const MORE: &str = "+";
/// How wide a box on a row stands.
const BOX: f32 = 220.0;
/// The heading over the attempts.
pub const ATTEMPTS: &str = "delivery attempts";
/// The heading over what changed.
pub const CHANGES: &str = "changes waiting on you";
/// What it says about a workspace nobody has been answered about yet.
pub const NOT_ANSWERED: &str = "waiting for the server's answer";
/// What it says about a workspace that answered and has none — the controls that
/// run a fleet stand ABOVE the two sections (bl-0740).
pub const NOTHING: &str = "nothing delivered yet — start the fleet above";
/// What the second section says about a workspace whose agents changed nothing:
/// its own sentence, because the two sections answer two questions.
pub const UNCHANGED: &str = "no agent has changed a file yet";

/// Paint the pane and take the clicks on it. Answers whether there was one to
/// paint, so the shell knows whether the conversation still stands.
pub fn render(ui: &mut egui::Ui, model: &mut Model) -> bool {
    let Some((at, said)) = model
        .fleet
        .as_ref()
        .map(|held| (held.at.clone(), held.said.clone()))
    else {
        return false;
    };
    crate::ui::overlay::name(ui, HEADING);
    ui.colored_label(theme::INK_WEAK, model.place(&at));
    if let Some(said) = &said {
        ui.colored_label(theme::NOTICE, receipt(said));
    }
    egui::ScrollArea::vertical()
        .id_salt(HEADING)
        .auto_shrink(false)
        .show(ui, |ui| {
            // **The boxes are bound to the pane's own words**, not to a copy
            // compared afterwards: a draft is what the pane holds, so an edit
            // is a write to it and there is no second value to disagree.
            if let Some(envelope) = acts(ui, model, &at.address) {
                model.post_fleet(envelope);
            }
            listings(ui, model);
        });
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

/// The five acts as six rows under two heads — what the loop needs and its
/// two acts, then the watcher's the same, then the inboxes — each row's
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

/// The two standing reads, each under its own head with its own emptiness —
/// and the second is where the n-candidate path lives, because its rows name
/// every value those three acts take (`candidates`).
fn listings(ui: &mut egui::Ui, model: &mut Model) {
    use theme::paint::{detail, empty, laid, section, title};
    let attempts = model.attempts.clone();
    let work = model.work.clone();
    section(ui, CHANGES);
    match work.as_deref() {
        None => drop(empty(ui, NOT_ANSWERED)),
        Some([]) => drop(empty(ui, UNCHANGED)),
        Some(rows) => candidates::render(ui, model, rows),
    }
    section(ui, ATTEMPTS);
    match attempts.as_deref() {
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
