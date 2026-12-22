//! **The status bar's line as it is painted** (bl-0baf): a sentence above
//! it, a selector, the chat's controls as the plan lays them, and the right
//! end.

use super::{Door, Plan, Run, SEP, dropup, paint, seat};
use crate::ui::{Model, theme};

/// One sentence whole on its own lines, above the line.
pub(super) fn wrapped(ui: &mut egui::Ui, said: &str, ink: egui::Color32) {
    let words = egui::RichText::new(said).small().color(ink);
    ui.add(egui::Label::new(words).wrap());
}

/// What parts one run from the next.
pub(super) fn part(ui: &mut egui::Ui) {
    ui.label(egui::RichText::new(SEP).small().color(theme::INK_FAINT));
}

/// **Paint one selector and note where it stood**, answering its door where
/// it was clicked.
pub(super) fn selector(ui: &mut egui::Ui, model: &Model, run: &Run, words: &str) -> Option<Door> {
    let (clicked, rect) = paint(ui, run, words);
    if let Some(Door::Drop(selector)) = run.door {
        dropup::anchor(ui, model, selector, rect);
    }
    clicked.then_some(run.door).flatten()
}

/// **How many controls the line has room to name**: the chat's five.
const SLOTS: usize = 5;

/// **The chat's controls as `plan` lays them**: the kept ones saying the
/// plan's words, then `more` where the rest fold — which also stands as the
/// anchor of every list it folds.
///
/// **Every control keeps its slot whether or not it stands** (bl-0baf): a
/// door's id is its place in the laying order, and the controls fold as the
/// pane's edge moves — so a slot left empty still spends its ids, and
/// neither `more` nor the right end's doors change theirs under a pointer
/// or a keyboard that is on them.
pub(super) fn controls(
    ui: &mut egui::Ui,
    model: &Model,
    plan: &Plan,
    whole: &[Run],
    more: &Run,
) -> Option<Door> {
    let mut fired = None;
    for at in 0..SLOTS {
        let Some((run, words)) = whole.get(at).zip(plan.words.get(at)) else {
            ui.skip_ahead_auto_ids(2);
            continue;
        };
        if at > 0 {
            part(ui);
        } else {
            ui.skip_ahead_auto_ids(1);
        }
        fired = selector(ui, model, run, words).or(fired);
    }
    if plan.folded {
        if !plan.words.is_empty() {
            part(ui);
        }
        ui.skip_ahead_auto_ids(usize::from(plan.words.is_empty()));
        let (clicked, rect) = paint(ui, more, &more.text);
        for run in std::iter::once(more).chain(whole.iter().skip(plan.words.len())) {
            if let Some(Door::Drop(selector)) = run.door {
                dropup::anchor(ui, model, selector, rect);
            }
        }
        fired = clicked.then_some(more.door).flatten().or(fired);
    } else {
        ui.skip_ahead_auto_ids(2);
    }
    fired
}

/// **The right end, laid right to left**: the seat's facts at the edge, then
/// the chat's, the last of them first.
pub(super) fn right(
    ui: &mut egui::Ui,
    model: &Model,
    facts: &[Run],
    dial: Option<&str>,
) -> (bool, Option<Door>) {
    let mut fired = None;
    let asked = seat::render(ui, model, dial);
    for (at, fact) in facts.iter().enumerate().rev() {
        fired = paint(ui, fact, &fact.text)
            .0
            .then_some(fact.door)
            .flatten()
            .or(fired);
        if at > 0 {
            part(ui);
        }
    }
    (asked, fired)
}
