//! **The block a ball's text is authored in**, and the four acts that hang off
//! it (bl-f7ae; DESIGN §4.35).
//!
//! Split from [`super::workspace`] at the design-time budget on the seam the pane
//! draws: that section is what the aimed workspace HOLDS, and this is what an
//! operator would do to one of them. It is one block with two subjects — a
//! ball that does not exist yet and a ball this workspace holds — because authoring
//! a ball's words is one act, which is the fold upstream's own
//! `actions/verbs/balls/edit` already made.
//!
//! # The way out comes first, and it says what it keeps
//!
//! §4.20's rule, and it is the rule here for the reason it is there: the
//! control an operator reaches for by reflex must be the one that changes
//! nothing. Escape reaches it too, on `Model::escape`'s ladder, where the
//! block sits inside the pane rather than instead of it.
//!
//! # `close` is armed and the other three are not
//!
//! §4.20 divides on one test — *undone by doing the other thing* — and three
//! of the four pass it. `create` is undone by a close or a release of the ball
//! it filed; `update` is undone by writing the old words back, and a `note` is
//! an append that claims nothing; `release` is undone by `assign`, which is on
//! the board one section up. `close` is the one with no verb that reverses it:
//! it folds `main` into the worktree, squashes the work onto the branch and
//! removes the worktree.
//!
//! So it takes §4.20's ENABLEMENT: the control is dark until the box holds the
//! ball's own id, and **the refusal is spelled beside it**, because a greyed
//! control says a thing is not live and nothing about what would make it live.
//! It does not take §4.20's other half — a covering pane of its own — and that
//! is an argument rather than an omission. That pane exists because
//! `delete-workspace`'s subject is a row in a routine surface an operator moves
//! through quickly, *"and a mis-aimed click there must not be able to land on
//! this"*. This block is already two deliberate gestures deep — a covering
//! pane, then a control on one row of it — and the arming is a third; a click
//! cannot arrive here by accident, and the id typed back is what says which
//! ball the operator meant.
//!
//! **The arming names its own subject**, which is why nothing records which
//! ball is armed: the box holds an id, and the control it enables is the one
//! on the ball with that id. And it is never spent on firing (§4.20): a
//! refusal is the common case — the server declines while the gate fails — and
//! clearing the box would charge a retype for the server's *no*.

use crate::ui::{Authoring, Model, keys, theme};

/// The control that opens the block on a ball that does not exist yet.
pub const FILE: &str = "file a ball…";
/// The head over the form, and what each of its rows is for.
pub const FORM: &str = "the ball you are writing";
pub const PROJECT_HELP: &str = "the project the ball is filed in";
pub const TITLE_HELP: &str = "one line that says what the ball is";
pub const BODY_HELP: &str = "what it asks for, in full";
pub const NOTE_HELP: &str = "appended to the ball's journal; the title and body stay";
pub const ARM_HELP: &str =
    "typed in full, it confirms the delivery — a delivered ball cannot be reopened";
/// How wide a box on a row stands.
const BOX: f32 = 320.0;
/// The control that opens it on a ball this workspace holds.
pub const ACT: &str = "act on it…";
/// The control that claims a ready ball for the aimed workspace — on a board row
/// rather than in the block, because the row is its subject.
pub const CLAIM: &str = "claim it for this workspace";
/// What the claim does.
pub const CLAIM_HELP: &str = "binds this ball to the workspace, so its agents work it";
/// The way out, which changes nothing. It is not the pane's own `done`,
/// because two controls reading the same word on one screen are one control to
/// everything that aims at a word — the operator, the accessibility tree and
/// the harness alike.
pub const DONE: &str = "close this form";
/// What `done` does.
pub const DONE_HELP: &str = "closes this form; nothing typed in it is sent";
/// What the two doors on the board do.
pub const FILE_HELP: &str = "opens a block to file a new ball on this workspace's project";
pub const ACT_HELP: &str = "opens a block to amend, release, deliver or claim this ball";
/// What the block says it is about, with no ball.
pub const NEW: &str = "a new ball";
/// The control that files it.
pub const FILE_IT: &str = "file it";
/// The control that amends it.
pub const AMEND: &str = "amend it";
/// The control that lets it go.
pub const RELEASE: &str = "unclaim it";
/// The control that delivers it.
pub const DELIVER: &str = "deliver it";
/// What each act does.
pub const FILE_IT_HELP: &str = "files the ball on the project above with this title and body";
pub const AMEND_HELP: &str =
    "rewrites the ball's title or body, or appends the note to its journal";
pub const RELEASE_HELP: &str = "unbinds the ball from this workspace; the ball stays filed";
pub const DELIVER_HELP: &str =
    "closes the ball as delivered; its id above confirms it, and it cannot be reopened";
/// What the project box asks for.
pub const PROJECT_HINT: &str = "project";
/// What the title box asks for.
pub const TITLE_HINT: &str = "title";
/// What the body box asks for.
pub const BODY_HINT: &str = "body";
/// What the journal box asks for.
pub const NOTE_HINT: &str = "note";
/// What the arming box asks for.
pub const ARM_HINT: &str = "the ball's id";
/// The label on that row.
pub const ARM: &str = "confirm delivery";
/// The refusal spelled beside a filing that cannot go.
pub const UNFILEABLE: &str = "a project and a title are what files a ball";
/// The refusal spelled beside an amendment that would change nothing.
pub const UNAMENDABLE: &str = "type a title, a body or a note to amend it";
/// **What an act with no missing parameter says**, which is nothing: `release`
/// is offered whenever there is a ball to release.
pub const NOTHING: &str = "";
/// The refusal spelled beside the one act that is armed.
pub const UNARMED: &str = "type the ball's id to deliver it — a close cannot be undone";

/// Paint the block, if one is open, and take the clicks on it.
pub fn render(ui: &mut egui::Ui, model: &mut Model) {
    let Some(down) = model.channel() else {
        return;
    };
    let Some(block) = model.authoring.as_ref() else {
        return;
    };
    let subject = subject(block);
    theme::paint::section(ui, FORM);
    let mut done = false;
    theme::paint::item(ui, &subject, "", &mut |ui| {
        done |= theme::paint::button(ui, DONE, true, DONE_HELP).clicked();
    });
    if done {
        model.close_authoring();
    }
    boxes(ui, model);
    if let Some(fired) = acts(ui, model) {
        model.post_ball(&down, fired);
    }
}

/// **What the block is about**, said before it offers anything — §4.20's rule,
/// because no control has room to name its subject and an act on the wrong
/// ball is the thing a sentence here prevents.
pub fn subject(block: &Authoring) -> String {
    block.ball.as_ref().map_or_else(
        || format!("{NEW} — {}", block.at.address),
        |ball| format!("{} in {} as {}", ball.id, ball.project, block.name),
    )
}

/// The boxes, bound to the block's own words rather than to a copy compared
/// afterwards: a draft is what the block holds, so an edit is a write to it and
/// there is no second value for the two to disagree about.
fn boxes(ui: &mut egui::Ui, model: &mut Model) {
    let Some(block) = model.authoring.as_mut() else {
        return;
    };
    let filing = block.filing();
    if filing {
        typed(
            ui,
            (PROJECT_HINT, PROJECT_HELP),
            &mut block.project,
            keys::PROJECT_ID,
        );
    }
    typed(
        ui,
        (TITLE_HINT, TITLE_HELP),
        &mut block.title,
        keys::TITLE_ID,
    );
    typed(ui, (BODY_HINT, BODY_HELP), &mut block.body, keys::BODY_ID);
    if !filing {
        typed(ui, (NOTE_HINT, NOTE_HELP), &mut block.note, keys::NOTE_ID);
        typed(ui, (ARM, ARM_HELP), &mut block.arm, keys::DELIVER_ID);
    }
}

/// One row of the form: what the box is for at the left, the box at the right.
fn typed(ui: &mut egui::Ui, (label, help): (&str, &str), text: &mut String, id: &str) {
    theme::paint::item(ui, label, help, &mut |ui| {
        ui.add(
            egui::TextEdit::singleline(text)
                .id(egui::Id::new(id))
                .desired_width(BOX)
                .hint_text(if label == ARM { ARM_HINT } else { label }),
        );
    });
}

/// The four acts, each dark until its own gesture composes — the enablement
/// and the envelope read off one fact rather than two
/// (`crate::ui::model::board::acts`). Answers the gesture a click composed, if
/// one did.
///
/// **The order is §4.20's**: what changes a thing first, what ends it under.
fn acts(ui: &mut egui::Ui, model: &Model) -> Option<serde_json::Value> {
    let block = model.authoring.as_ref()?;
    let offered = if block.filing() {
        vec![(
            FILE_IT,
            crate::verbs::CREATE,
            block.filed(),
            UNFILEABLE,
            FILE_IT_HELP,
        )]
    } else {
        vec![
            (
                AMEND,
                crate::verbs::UPDATE,
                block.amended(),
                UNAMENDABLE,
                AMEND_HELP,
            ),
            (
                RELEASE,
                crate::verbs::RELEASE.word,
                block.released(),
                NOTHING,
                RELEASE_HELP,
            ),
            (
                DELIVER,
                crate::verbs::CLOSE.word,
                block.delivered(),
                UNARMED,
                DELIVER_HELP,
            ),
        ]
    };
    let whys: Vec<&str> = offered
        .iter()
        .filter(|(_, _, gesture, why, _)| gesture.is_none() && !why.is_empty())
        .map(|(_, _, _, why, _)| *why)
        .collect();
    let mut fired = None;
    theme::paint::laid(
        ui,
        &mut |ui| theme::paint::detail(ui, &whys.join("\n"), theme::INK_WEAK),
        &mut |ui| {
            for (word, op, gesture, _, help) in offered.iter().rev() {
                let control = theme::paint::button(ui, word, gesture.is_some(), help);
                crate::ui::act::tag(&control, &[op]);
                if control.clicked() {
                    fired.clone_from(gesture);
                }
            }
        },
    );
    fired
}

#[cfg(test)]
mod tests;
