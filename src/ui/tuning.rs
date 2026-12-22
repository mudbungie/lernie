//! **The tuning pane**: what this workspace's roles are set to, and the three
//! controls that set them (yog's `docs/PARITY.md` §7; PROTOCOL 6 and 7).
//!
//! # The settings surface this seat did not have
//!
//! `crate::snapshot::reach` was written against a ball asking for *the settings
//! panel*, and recorded that this seat had none — the window was a notice bar,
//! two lists, a conversation and a composer, with no preferences surface
//! anywhere. This is it, and it is deliberately not *preferences*: nothing here
//! is a fact about this box. Every row is a fact about the **workspace**, held in
//! that workspace's config on the server, and every control is one gesture
//! across the §8.5 boundary. A seat that kept a copy would be a second
//! authority for a file it does not own.
//!
//! # It opens on the read, so it opens showing what is in force
//!
//! The control that opens it fires `roles` — yog's own row for that read says
//! why: *"read back from the same place they write it, so a control can open
//! showing what is in force instead of blank."* The read is **standing** while
//! the pane is open (`crate::state::Standing`), so a write that lands is
//! reflected by the next answer rather than by this end predicting one. That
//! is what makes every control here a statement of the server's fact: nothing
//! on this pane is ever this seat's own guess about a file it wrote to.
//!
//! Until the first answer the pane says so, in the [`crate::ui::convs`]
//! doctrine's own words: a workspace nobody has been answered about is not a workspace
//! with no roles. The two sentences are [`NOT_ANSWERED`] and [`NO_ROLES`], and
//! the second is a fact about the workspace — a fresh one really does declare
//! none.
//!
//! # Four controls per row, and the fourth is a draft
//!
//! Effort is four seats, one per level, and the fourth of those is the
//! **absence** rather than a fifth word: `off` removes the line, and the wire
//! spells that `null` (`crate::verbs::tuning`). Priority is one seat that
//! toggles, because upstream says it is *"a checkbox, not a choice of lanes"*.
//! The assignment is neither — it is two words the operator types — so it
//! opens an editor **under its own row**, seeded from what is in force, and
//! that editor is the one piece of state this pane holds
//! (`crate::ui::model::tuning`).

use crate::reply::roles::RoleRow;
use crate::ui::{Model, theme};

/// **The word typed after the slash** that opens it (`crate::ui::slash`).
pub const WORD: &str = "roles";
/// **The word that opens the selected chat's model list** (bl-4e55; the
/// baseline's Ctrl+O): since bl-d74b the status bar's dropup rather than
/// this pane (`crate::ui::status::dropup`), and the chord fires it.
pub const MODEL: &str = "model";
/// What it says for a workspace nobody has been answered about yet.
pub const NOT_ANSWERED: &str = "waiting for the server's answer";
/// What it says for a workspace that answered, and declares no role. A fact about
/// the workspace, and the one empty state here that is not a wait.
pub const NO_ROLES: &str = "this workspace's settings name no role — /config adds one";
/// The word on the seat that asks for the priority lane.
pub const PRIORITY: &str = "priority";
/// The word that opens the assignment editor on a row.
pub const ASSIGN: &str = "change model…";
/// The word that spends a draft assignment.
pub const SET: &str = "save";
/// The row the editor stands on.
pub const EDITING: &str = "provider and model";
/// The word that puts one down without spending it.
pub const CANCEL: &str = "cancel";
/// What each control does.
pub const EFFORT_HELP: &str =
    "sets how hard this role's model thinks; off leaves it to the provider";
pub const PRIORITY_HELP: &str = "puts this role's calls on the provider's priority lane";
pub const ASSIGN_HELP: &str = "opens an editor for the provider and model this role runs on";
pub const SET_HELP: &str = "writes the provider and model above into this workspace's settings";
pub const CANCEL_HELP: &str = "closes the editor and changes nothing";
/// What the two boxes ask for.
pub const PROVIDER_HINT: &str = "provider";
/// The second of them.
pub const MODEL_HINT: &str = "model id";
/// **What the page's rows are**: a default, since a chat may carry its own
/// (`crate::ui::model::chat`).
pub const DEFAULTS: &str = "the default a chat starts on, by role — \
                            one chat's own is set on the status bar";

/// Paint the page's rows and take the clicks on them. Answers whether there
/// was a page to paint — the overlay scrolls it (`crate::ui::settings`).
pub fn render(ui: &mut egui::Ui, model: &mut Model) -> bool {
    if model.tuning.is_none() {
        return false;
    }
    // **A page of the settings overlay** (§4.48 item 7): the breadcrumb is
    // the overlay's, and the workspace it is open on heads the rows.
    if let Some(aim) = model.aim.clone() {
        ui.colored_label(theme::INK_WEAK, model.place(&aim));
    }
    theme::paint::empty(ui, DEFAULTS);
    match model.roles.clone() {
        None => drop(theme::paint::empty(ui, NOT_ANSWERED)),
        Some(rows) if rows.is_empty() => drop(theme::paint::empty(ui, NO_ROLES)),
        // The list scrolls, and the heading and the workspace above it do not — the
        // same shape the list pane keeps, and for the same reason: a workspace
        // with a dozen roles is longer than a pane at any width this seat opens
        // at, and a pane cut off mid-row says nothing about having been cut.
        Some(rows) => {
            for row in &rows {
                role(ui, model, row);
            }
        }
    }
    true
}

/// One role: what it runs on, how it is tuned, and the controls that retune it.
fn role(ui: &mut egui::Ui, model: &mut Model, row: &RoleRow) {
    let editing = model.editing(&row.role).is_some();
    let (mut effort, mut lane, mut assign) = (None, None, false);
    theme::paint::laid(
        ui,
        &mut |ui| {
            theme::paint::title(ui, &row.role);
            theme::paint::detail(ui, &row.runs_on(), theme::INK_WEAK);
            offers::mark(ui, model, row);
            theme::paint::detail(ui, &unseated(row).unwrap_or_default(), theme::NOTICE);
        },
        &mut |ui| {
            if !editing {
                assign |= theme::paint::button(ui, ASSIGN, true, ASSIGN_HELP).clicked();
            }
            let mut on = row.priority;
            let seat = theme::paint::toggle(ui, &mut on, PRIORITY, PRIORITY_HELP);
            crate::ui::act::tag(&seat, &[crate::verbs::PRIORITY]);
            if seat.clicked() {
                lane = Some(on);
            }
            for level in crate::verbs::tuning::levels().into_iter().rev() {
                let seat = theme::paint::seat(
                    ui,
                    row.effort == level,
                    &crate::verbs::tuning::word(level.as_ref()),
                    EFFORT_HELP,
                );
                crate::ui::act::tag(&seat, &[crate::verbs::EFFORT]);
                if seat.clicked() {
                    effort = Some(level);
                }
            }
        },
    );
    if let Some(level) = effort {
        model.post_effort(&row.role, level);
    }
    if let Some(on) = lane {
        model.post_priority(&row.role, on);
    }
    if assign {
        model.edit_assignment(row);
    }
    if editing {
        assignment(ui, model, row);
    }
}

/// The sentence for an effort level no seat on this pane names, or none.
pub fn unseated(row: &RoleRow) -> Option<String> {
    let known = crate::verbs::tuning::levels().contains(&row.effort);
    let level = row.effort.clone()?;
    (!known).then(|| format!("asking for {level:?}, a level this version of lernie does not offer"))
}

/// The assignment: the control that opens the editor, or the editor itself.
fn assignment(ui: &mut egui::Ui, model: &mut Model, row: &RoleRow) {
    let (mut set, mut cancel) = (false, false);
    if let Some(edit) = model.draft_assignment() {
        let ready = edit.ready();
        theme::paint::item(ui, EDITING, SET_HELP, &mut |ui| {
            cancel |= theme::paint::button(ui, CANCEL, true, CANCEL_HELP).clicked();
            let save = theme::paint::button(ui, SET, ready, SET_HELP);
            crate::ui::act::tag(&save, &[crate::verbs::MODEL.word]);
            set |= save.clicked();
            for (text, hint) in [
                (&mut edit.model, MODEL_HINT),
                (&mut edit.provider, PROVIDER_HINT),
            ] {
                ui.add(
                    egui::TextEdit::singleline(text)
                        .desired_width(160.0)
                        .hint_text(hint),
                );
            }
        });
    }
    if let Some(edit) = model.editing(&row.role) {
        offers::pick(ui, model, &edit);
    }
    if set {
        model.post_assignment();
    }
    if cancel {
        model.cancel_assignment();
    }
}

pub mod offers;

#[cfg(test)]
mod tests;
