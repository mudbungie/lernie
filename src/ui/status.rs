//! **The status bar**: the window's bottom edge across its whole width,
//! under the bar as well as the column (DESIGN §4.48 items 1 and 4, as
//! bl-0baf amends them; `docs/STYLE.md` §5).
//!
//! Left to right: **the workspace** — the one place on the glass a workspace
//! is chosen, founded or opened for its settings — then **a divider standing
//! exactly on the left pane's right edge**, moving with it as the pane
//! slides or is dragged, then **the selected chat's own** machine, provider,
//! model, effort and options, each a dropup whose label is its value
//! ([`selectors`], [`dropup`]). Left of the divider is what the whole pane
//! is about; right of it, the one chat. At the right end stand the chat's
//! **facts** in weak ink ([`diagnostics`]) — the state slot first, where the
//! notice stands while there is one — its name as the switcher's door
//! (bl-4e55), and the seat's own ([`seat`]): the dial sentence, the waiting
//! count as the queue's door, the version.
//!
//! **A notice too long for the line is never cut** (bl-7e3e; bl-3d0f ruled
//! why: the half a cut sentence loses is the remedy) **and never costs a
//! fact**: where it does not fit beside every run and the right end, it
//! stands whole on its own lines directly above the line, wrapped, in its
//! ink, until Esc; and the slot says what it says with no notice. The dial
//! sentence keeps the same rule: inline at the right end where the controls
//! stay whole beside it, else whole on its own lines above.
//!
//! **What runs out of width degrades, and nothing overflows** ([`fit`]): the
//! facts drop from the right; then the controls' labels shorten; then the
//! trailing controls fold into one `more` dropup that says every one of
//! them whole. The workspace's name is cut to the pane's width, so the
//! divider keeps the edge down to a collapsed bar.

use crate::ui::slash::Row;
use crate::ui::{Model, Selector, theme};

/// The conversation's facts after the selectors.
pub mod diagnostics;
/// A selector's list, floating over its segment.
pub mod dropup;
/// What fits the line: the widths, the cut and the drop.
mod fit;
/// The line's three parts as they are painted.
mod line;
/// The seat's facts at the right end.
pub mod seat;
/// The workspace's selector and the chat's five.
pub mod selectors;
/// The seat-wide waiting count, as the queue's door.
pub mod waiting;

pub use diagnostics::{READY, state};
pub use fit::{CAP, Plan, elide, fits, plan, width};
pub use selectors::NO_CHAT;

/// What parts one fact from the next.
pub const SEP: &str = theme::glyph::SEP;
/// The name where no conversation is selected: what the switcher lists.
pub const SERVERS: &str = "servers";

/// **What a run opens**: a completion-menu row fired by its word, or a
/// selector's dropup.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Door {
    Row(Row),
    Drop(Selector),
}

/// One run of the rule: its words, its ink, what it opens, and the small
/// mark beside it — a selector's affordance, or its reload and its check.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Run {
    pub text: String,
    pub ink: egui::Color32,
    pub door: Option<Door>,
    pub mark: Option<(&'static str, egui::Color32)>,
}

/// A run that opens nothing.
pub fn run(text: impl Into<String>, ink: egui::Color32) -> Run {
    Run {
        text: text.into(),
        ink,
        door: None,
        mark: None,
    }
}

/// **The menu row `word` names, where this seat offers it right now** — the
/// one answer to whether a run is a door, so a run opens nothing the menu
/// would not.
pub fn door(model: &Model, word: &str) -> Option<Row> {
    crate::ui::slash::rows(model)
        .into_iter()
        .find(|row| row.word == word)
}

/// The selected conversation's own row, where the list holds one.
pub fn selected(model: &Model) -> Option<crate::reply::convs::ConvRow> {
    let id = model.conversation.as_ref()?;
    model.rows().into_iter().find(|row| row.root_id == *id)
}

/// **The last of the facts**: the conversation, or the window where none is
/// selected — the workspace is said once, at the line's other end — and the
/// door to the switcher, wherever it stands.
pub fn name(model: &Model) -> Run {
    let text = selected(model).map_or_else(|| SERVERS.to_owned(), |row| row.display);
    Run {
        door: door(model, crate::ui::switcher::WORD).map(Door::Row),
        ..run(text, theme::INK)
    }
}

/// **The facts at the right, in order**: the chat's diagnostics, then its
/// name cut to `room`.
pub fn facts(ui: &egui::Ui, model: &Model, room: f32) -> Vec<Run> {
    let mut out = diagnostics::diagnostics(model);
    let name = name(model);
    out.push(Run {
        text: elide(ui, &name.text, room),
        ..name
    });
    out
}

/// **What a door does**, one sentence (DESIGN §4.46 item 2): a menu row's
/// is its own summary, a selector's is the selector's.
fn help(door: Door) -> String {
    match door {
        Door::Row(row) => row.summary.to_owned(),
        // **The model's selector cites Ctrl+O** (§4.46 item 3), the one
        // selector a chord opens.
        Door::Drop(selector) => crate::ui::keys::cited(
            selectors::help(selector),
            match selector {
                crate::ui::Selector::Model => &[crate::ui::keys::Act::Model],
                _ => &[],
            },
        ),
    }
}

/// **Paint one run**, answering whether it was clicked and where it stood.
pub(crate) fn paint(ui: &mut egui::Ui, run: &Run, words: &str) -> (bool, egui::Rect) {
    let Some(door) = run.door else {
        let seat = ui.label(egui::RichText::new(words).small().color(run.ink));
        return (false, seat.rect);
    };
    // **The mark is in the door** (DESIGN §4.44 item 5): one seat, one stop
    // in the Tab order, the mark tinting and opening with the words.
    let seat = match run.mark {
        Some(mark) => theme::paint::link_marked(ui, words, run.ink, mark, &help(door)),
        None => theme::paint::link(ui, words, run.ink, &help(door)),
    };
    crate::ui::act::tag(&seat, selectors::ops(door));
    (seat.clicked(), seat.rect)
}

/// Paint the status bar, its divider on `edge` — the left pane's right edge
/// this frame — and open what a click on one of its doors opens.
pub fn render(ui: &mut egui::Ui, model: &mut Model, edge: f32) {
    let gap = ui.spacing().item_spacing.x;
    let pane = ui.max_rect();
    // **The workspace fits the pane** (bl-0baf): its name is cut to what the
    // pane's width leaves beside the mark, so the divider stands on the edge
    // — and only where the pane is narrower than the mark itself does the
    // divider stand off it, after the mark.
    let workspace = selectors::workspace(model);
    let mark = width(ui, &format!(" {}", theme::glyph::DROP));
    let aimed = elide(ui, &workspace.text, edge - gap - pane.left() - mark);
    let divider = edge.max(pane.left() + width(ui, &aimed) + mark + gap);
    let room = pane.right() - divider - gap;
    let (whole, short) = (selectors::chat(model, false), selectors::chat(model, true));
    let more = selectors::more(model);
    let reserve = seat::width(ui, model) + gap;
    let dial = seat::dial(model);
    let beside = dial
        .as_ref()
        .map(|said| width(ui, said) + gap)
        .filter(|wide| fits(ui, &whole, reserve + wide, room));
    let mut above = Vec::new();
    if let (Some(said), None) = (&dial, beside) {
        above.push((said.clone(), theme::accent(theme::State::Error)));
    }
    let reserve = reserve + beside.unwrap_or(0.0);
    let mut facts = facts(ui, model, room / 4.0);
    let lay =
        |ui: &egui::Ui, facts: &[Run]| plan(ui, (&whole, &short, &more), facts, reserve, room);
    let noticed = model.notice.as_ref().map(|_| state(model));
    if let Some(said) = noticed
        && lay(ui, &facts).facts < facts.len()
    {
        above.push((said.text.clone(), said.ink));
        if let Some(slot) = facts.iter_mut().find(|run| **run == said) {
            *slot = diagnostics::calm(model);
        }
    }
    let plan = lay(ui, &facts);
    facts.truncate(plan.facts);
    let (mut fired, mut asked) = (None, false);
    // **The line is laid first and the sentences over it after** — bottom
    // up — so no door's id moves when a sentence comes to stand above
    // (bl-0baf): a door that changed its id would lose the pointer and the
    // keyboard to a notice arriving, or to the pane sliding open under it.
    let mut top = pane.bottom();
    ui.with_layout(egui::Layout::bottom_up(egui::Align::Min), |ui| {
        let row = ui.horizontal(|ui| {
            fired = line::selector(ui, model, &workspace, &aimed);
            ui.add_space((divider + gap - ui.cursor().left()).max(0.0));
            fired = line::controls(ui, model, &plan, &whole, &more).or(fired);
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let dial = beside.and(dial.as_deref());
                let (waiting, door) = line::right(ui, model, &facts, dial);
                asked = waiting;
                fired = door.or(fired);
            });
        });
        top = row.response.rect.top();
        for (said, ink) in above.iter().rev() {
            line::wrapped(ui, said, *ink);
        }
    });
    // **The divider continues the pane's own edge** down the line: the
    // panel's hairline, from the line's top to the window's bottom.
    let stroke = ui.visuals().widgets.noninteractive.bg_stroke;
    ui.painter()
        .vline(divider, top..=ui.clip_rect().bottom(), stroke);
    if asked {
        crate::ui::slash::fire(model, crate::ui::queue::WORD, "");
    }
    match fired {
        Some(Door::Row(row)) => {
            crate::ui::slash::fire(model, row.word, "");
        }
        Some(Door::Drop(selector)) => dropup::toggle(ui, model, selector),
        None => {}
    }
}

#[cfg(test)]
mod tests;
