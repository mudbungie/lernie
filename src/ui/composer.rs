//! **The composer**: what an operator types, and the gesture it becomes.
//!
//! It **composes and does not send**. The gesture lands in
//! [`Model::outbox`](crate::ui::Model::outbox) and whoever can reach a socket
//! drains it, because a frame that posted its own act is a frame that waits on
//! one — and a window that waits is the one failure a seat has no excuse for.
//!
//! The envelope is built by [`crate::verbs`], the same rows `lernie message`
//! spends, through a door whose arity is its signature. So a click and a typed
//! command build one object and there is no second spelling of a gesture to
//! drift.
//!
//! **One box with two subjects, decided by what is selected.** A workspace with a
//! conversation on it is spoken to; a workspace with none is where one is *begun*
//! ([`start`]) — which used to be a refusal, and was the start's own case
//! wearing a sentence. A second box beside this one would be the same box
//! twice, each with its own Enter.
//!
//! **With no workspace aimed the box still stands** (bl-2cb0), because it is also
//! where every slash verb is typed (`crate::ui::slash`) and the window's own
//! verbs — the queue, help, the doctor — need no aim: a seat that has aimed
//! at nothing is the one most likely to ask what is waiting on it. Prose
//! typed there goes nowhere and the hint says nothing is aimed ([`NOWHERE`]):
//! Enter on it deposits nothing and leaves the draft standing.
//!
//! **The one case with no box at all** is a conversation this window started
//! and the server cannot resolve yet: there is a selection, and nothing this
//! seat composed against it would be answered
//! (`crate::ui::model::claim`).

use crate::ui::{Model, theme};

/// The line that founds a workspace and begins its first conversation.
pub mod found;
/// The box's trailing end: the model and effort pills and the send door.
pub mod pills;
/// The half that begins a conversation rather than continuing one.
pub mod start;

/// **What the field says with no workspace aimed at** — neither a deposit nor a
/// start has anywhere to go, so the hint says so and then names what the field
/// still does ([`UNAIMED`]), dropped from the right as [`hint`] drops.
pub const NOWHERE: &str = "nothing is aimed";
/// The ways in that need no aim: the verbs, and the key that aims.
pub const UNAIMED: [&str; 2] = [
    "/ for a verb",
    "Ctrl+X for a conversation or a new workspace",
];
/// **What the field says while it is empty** — the key that sends, then the
/// ways in ([`hint`]), then the key that breaks a line, because a field three
/// lines tall is one an operator expects Enter to break a line in, and a
/// composer whose one binding has to be guessed is one they leave the
/// keyboard for (bl-f251).
pub const HINT: &str = "say it — Enter sends";
/// **What the field says first while the conversation asks** (bl-8b6a): that
/// it asks, and where the reason is said — the queue pane. The answer is the
/// words typed here: no call parks for a verdict (bl-72a4).
pub const ASKING: &str = "it is asking — /attention says why";
/// The last of the hint's parts, and the first a narrow line drops.
pub const BREAKS: &str = "Shift+Enter breaks a line";
/// What the box does, aimed and not.
pub const BOX_HELP: &str =
    "the message to send, or a slash word; Enter sends, Shift+Enter breaks a line";
pub const UNAIMED_HELP: &str =
    "takes a slash word; nothing is aimed, so a message has nowhere to go";
/// What the send door does in the deposit (DESIGN §4.46 item 2).
pub const SEND_HELP: &str = "sends what the box holds to this conversation, as Enter does";

/// **The hint at the width the field has**: `lead`, then each of `parts` while
/// the line still holds one line (bl-4e55) — dropped from the right as the
/// rule drops its segments, because a hint that wrapped would be a field two
/// lines tall before anything was typed, and one cut mid-word says a way in
/// halfway. `reserve` is what the box's trailing end takes
/// ([`pills::Trail::width`]).
pub fn hint(ui: &egui::Ui, lead: &str, parts: &[&str], reserve: f32) -> String {
    let font = egui::TextStyle::Body.resolve(ui.style());
    let wide = |text: &str| {
        ui.fonts(|fonts| {
            fonts
                .layout_no_wrap(text.to_owned(), font.clone(), theme::INK)
                .size()
                .x
        })
    };
    let room = ui.available_width()
        - 2.0 * (theme::space::S + ui.spacing().item_spacing.x)
        - wide(theme::glyph::PROMPT)
        - reserve;
    let mut said = lead.to_owned();
    for part in parts {
        let more = format!("{said}{}{part}", crate::ui::chat::panel::PART);
        if wide(&more) > room {
            break;
        }
        said = more;
    }
    said
}

/// The deposit's parts after [`HINT`]: the ways in, then [`BREAKS`].
fn parts() -> Vec<&'static str> {
    let mut out = crate::ui::chat::panel::WAYS.to_vec();
    out.push(BREAKS);
    out
}

/// The deposit that cuts first: the driver is killed and the content deposited
/// as one gesture. It spends the same box `send` does, because *what to say
/// instead* is the same question as *what to say* — a second box for it would
/// be the same box twice, which is the rule [`start`] states one level down.
pub const INTERRUPT: &str = "interrupt";
/// The other act a conversation affords from here: start a driver on one that
/// has gone quiet. It is beside the composer rather than in a menu because it
/// is the one thing an operator does to a conversation with **nothing to say**
/// — and a control for that case belongs where the case is looked at.
pub const NUDGE: &str = "nudge";

/// Paint the composer and take what it was given.
pub fn render(ui: &mut egui::Ui, model: &mut Model) {
    if model.founding.is_some() {
        found::render(ui, model);
        return;
    }
    let Some(aim) = model.aim.clone() else {
        // **The field with nothing aimed**: the slash line is the menu's
        // (`crate::ui::slash::menu`), and nothing else here fires — so the
        // field carries no `act:` tag, because it composes no op of its own.
        theme::paint::prompt(
            ui,
            egui::Id::new(crate::ui::keys::BOX_ID),
            &mut model.draft,
            &hint(ui, NOWHERE, &UNAIMED, 0.0),
            None,
            UNAIMED_HELP,
            (0.0, |_: &mut egui::Ui| {}),
        );
        return;
    };
    let Some(agent) = model.conversation.clone() else {
        start::render(ui, model, &aim);
        return;
    };
    // **A conversation this window has started is not addressable yet**, and
    // this seat knows it: the minted name resolves nowhere until its driver
    // writes the branch (`crate::ui::model::claim`). So the box and its
    // controls stand down and the start's own sentence stands in their place —
    // a gesture composed here would be one this end knew the server would
    // refuse. It is not a wedge: the claim retires on the server's next
    // listing, and one arrow key leaves it before then.
    if let Some(held) = model.start.clone().filter(|_| model.pending().is_some()) {
        ui.label(held.line());
        return;
    }
    // **The field is the pane's focal element** (bl-f251; `docs/STYLE.md`
    // §2): three lines tall, the send inside it, and the glow under both
    // while the conversation is asking — the attention tint and the hint
    // that says so and names where it is answered.
    let asking = model.asks();
    let slashed = crate::ui::slash::parsed(&model.draft).is_some();
    let wanted = model.filling().is_some();
    // While it asks, the field is where the asking is said (`docs/STYLE.md`
    // §2; [`ASKING`]).
    // **The send door stands down on a slash line**: Enter there fires the
    // menu's row, and the menu's rows are the pointer's doors for it.
    let send = pills::Send {
        live: !model.draft.trim().is_empty(),
        help: SEND_HELP,
        ops: &[crate::verbs::MESSAGE.word],
    };
    let trail = pills::Trail::new(ui, model, true, (!slashed).then_some(send));
    let reserve = trail.width(ui);
    let said = if asking {
        format!("{ASKING}, or {HINT}")
    } else {
        hint(ui, HINT, &parts(), reserve)
    };
    let mut clicks = pills::Clicks::default();
    let entry = theme::paint::prompt(
        ui,
        egui::Id::new(crate::ui::keys::BOX_ID),
        &mut model.draft,
        &said,
        asking.then(|| theme::tint(theme::State::Attention)),
        BOX_HELP,
        (reserve, |ui: &mut egui::Ui| trail.paint(ui, &mut clicks)),
    );
    let pressed = pills::spend(ui, model, clicks);
    // **The field is the control** (§4.42): Enter fires it and the tag rides
    // the field; the send door is the pointer's spelling of the same Enter
    // (§4.48 item 4), wearing the same tag and firing the same deposit.
    crate::ui::act::tag(&entry, &[crate::verbs::MESSAGE.word]);
    // **Enter sends and Shift+Enter breaks a line**, and the hint says so.
    // The field consumes only the shifted key (`theme::paint::composer`), so
    // a bare Enter reaches [`entered`] while the box holds the caret.
    //
    // **Enter is the deposit's and no other verb's.** A key that could fire
    // the cut would be a key an operator reaches by muscle memory to say
    // something and kills a running driver with; the two verbs differ by
    // exactly that, and the one with the destructive half is the one that has
    // to be pointed at (`crate::ui::model::acts` on why a binding never fires
    // what a click cannot — this is the other direction, which is allowed).
    // **A row menu's *flag…* or *delete…* lands the caret here** with the verb
    // already typed (`crate::ui::model::fill`), so the box it was sent to is
    // the one box there is.
    if wanted {
        entry.request_focus();
    }
    // **A slash line is the menu's, not the deposit's** (`crate::ui::slash`):
    // Enter on `/stop` fires the verb, and a deposit that read the same key
    // would send the verb's spelling to the model as a message.
    if slashed {
        return;
    }
    if entered(ui, &entry) || pressed {
        fire(model, crate::verbs::message, &aim.address, &agent);
    }
}

/// **The one key that fires the box**, read beside the act rather than inside
/// the field — and read once, because the box is one box in both of its modes
/// (DESIGN §4.39) and two spellings of *Enter* would be two boxes again.
///
/// `entry` must hold the caret: the same key on a control is egui's own click
/// and firing on it would spend the gesture twice.
pub(super) fn entered(ui: &egui::Ui, entry: &egui::Response) -> bool {
    entry.has_focus()
        && ui.input(|i| {
            i.events.iter().any(|event| {
                matches!(
                    event,
                    egui::Event::Key {
                        key: egui::Key::Enter,
                        pressed: true,
                        modifiers,
                        ..
                    } if !modifiers.shift
                )
            })
        })
}

/// **Compose one of the two deposits and clear the draft.**
///
/// An empty draft fires nothing: the content crosses verbatim and an empty
/// message is a turn nobody asked for — and an empty *cut* is a driver killed
/// with nothing said, which is `stop`, one row down. The draft is cleared only
/// where something was actually composed, so a mis-click never costs what was
/// typed.
///
/// **The door is the parameter**, so the two verbs share this body rather than
/// branching inside it: `message` and `interrupt` take the same three named
/// strings and differ only in the word, which is exactly what a function
/// pointer carries. What is composed is recorded as sent in the same frame
/// (`Model::deposit`; DESIGN §4.45 item 4), so the words leave the box and
/// land on the transcript in one act.
pub(super) fn fire(
    model: &mut Model,
    door: fn(String, String, String) -> serde_json::Value,
    workspace: &str,
    agent: &str,
) {
    if model.draft.trim().is_empty() {
        return;
    }
    let said = std::mem::take(&mut model.draft);
    model.deposit(door, workspace.to_owned(), agent.to_owned(), said);
}

#[cfg(test)]
mod tests;
