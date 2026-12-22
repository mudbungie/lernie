//! **One workspace's row**, the band of per-workspace controls that hangs off the aimed
//! one ([`controls`]), and the conversations that stand beneath it.
//!
//! Split from [`super`] at the design-time budget on the seam that module's own
//! doc draws twice over: it is *the channels and their sections*, `acts` is
//! *the ops whose subject is every channel*, and this is *one workspace* — the
//! line it wears, whether this seat can address it at all, and what an operator
//! can do to it once it is aimed at. The first changes when a section grows a
//! sentence; this one when a workspace-level op lands a control.

use crate::reply::roster::WsRow;
use crate::ui::{Aim, Model, convs, theme};

/// **What a row this seat cannot address says instead of being hidden.**
///
/// Dropping it would hide a workspace the operator has; addressing it by the
/// entry's leaf would aim a gesture at a different workspace. So it is painted, and
/// painted as what it is.
///
/// The wording states the FACT rather than a verdict (bl-77df). It used to read
/// *"this seat holds no name for it"*, which lands beside a perfectly correct
/// provisioning and reads as an error about the row above it. What is actually
/// true is structural: an entry directory names one workspace, the channel
/// enumerates every workspace that client is registered in, and the extras have
/// no entry of their own — so no envelope this seat can write reaches them.
pub const NO_NAME_HERE: &str =
    "this machine has no connection set up for it, so nothing here can reach it";

/// **The word on the control that floats this workspace to the front of the strip**,
/// offered on an aimed row that is not pinned.
pub const PIN: &str = "pin";
/// **And the one that takes it back out**, offered where it is pinned. Two
/// words rather than one that toggles, because the two ops are assertions: the
/// control names the act it fires (`crate::verbs::workspace`).
pub const UNPIN: &str = "unpin";

/// **The row that begins a conversation on this workspace** (§4.42 item 7, §4.39's
/// `+` moved under the workspace it begins on). A glyph and a word: `+` alone at
/// the far edge of the server's row was the one control a first-time operator
/// did not find.
pub const NEW: &str = "+ new";
/// What a workspace's row does, what `+ new` does, and what a nameless workspace is.
pub const AIM_HELP: &str =
    "aims the window at this workspace: its conversations, its settings, its providers";
pub const NEW_HELP: &str =
    "begins a conversation on this workspace; the box takes its first message";
pub const NO_NAME_HELP: &str =
    "a workspace this machine has no name for, so nothing here can aim at it";

/// One workspace: selectable when this seat can address it, a plain line when it
/// cannot.
///
/// **The eight per-workspace controls hang off the aimed row and off no other**,
/// because
/// an approved offer seats the pair `(client, workspace)` and the workspace is
/// exactly what an aim is. Offering it on every row would be offering it before
/// the operator had said which workspace — and the answer to that question is
/// already on the screen, once.
pub fn render(ui: &mut egui::Ui, model: &mut Model, aim: Option<Aim>, row: &WsRow, reveal: bool) {
    let Some(aim) = aim else {
        // **It is a row, and it is faint** (`docs/STYLE.md` §5): the same
        // shape as the rows above and below it, so the list reads as one list,
        // in the ink that says *on the glass and not a target*. It carries no
        // state and takes no click, because there is no gesture to fire.
        theme::paint::row(
            ui,
            &format!("{}  — {NO_NAME_HERE}", line(row)),
            theme::INK_FAINT,
            None,
            false,
            0.0,
            NO_NAME_HELP,
        );
        return;
    };
    let aimed = model.aim.as_ref() == Some(&aim);
    // **The row's rule is its state and the aim is the brand** (§2: *the eye
    // lands on green*). Asking outranks running because asking is the one that
    // wants a person; the aimed row keeps the brand over both, which
    // `theme::paint::row` decides so that no pane holds a second opinion.
    let state = if row.attention > 0 {
        Some(theme::accent(theme::State::Attention))
    } else if row.running {
        Some(theme::accent(theme::State::Working))
    } else {
        None
    };
    let seat = theme::paint::row(ui, &line(row), theme::INK, state, aimed, 0.0, AIM_HELP);
    // **`+ new` stands last under every workspace**, under the conversations where
    // the workspace is aimed and straight under its row where it is not — read
    // after the workspace's own click, so the begin is where a frame that fired
    // both ends (`begin`).
    let offer = |ui: &mut egui::Ui, model: &mut Model| begin(ui, model, &aim, reveal);
    // **The read this gesture reaches**, not the one that painted the row
    // (yog's `docs/PARITY.md` §2: the interactable a query owes a seat is the
    // affordance that reaches the view it populates). Aiming at a workspace is what
    // makes this seat read that workspace's conversations.
    crate::ui::act::tag(&seat, &[crate::verbs::CONVERSATIONS.word]);
    if aimed && reveal {
        seat.scroll_to_me(None);
    }
    if seat.clicked() {
        model.aim_at(&aim.channel, &aim.address);
    }
    if !aimed {
        offer(ui, model);
        return;
    }
    // **All eight per-workspace controls hang off the aimed row and off no other**,
    // and all eight stand down while a pane already covers the conversation:
    // what they open would replace what is standing there, so offering them is
    // offering to lose it without saying so.
    //
    // **They are ONE compact strip under the row, indented, in the order the
    // ledger reads them** (`docs/STYLE.md` §2, DESIGN §4.20): the acts on the
    // workspace as an object, a short verb apiece, wrapping at the column's width,
    // with the destructive one last (bl-f251). A column of eight full-width
    // controls under a row would read as eight more rows.
    // **And under the strip, this workspace's conversations** (DESIGN §4.39): the
    // rows the middle column used to paint, standing where the operator's own
    // sentence put them. They hang off the AIMED workspace and off no other,
    // because the standing read set asks about one workspace (§4.12) and a seat
    // that painted rows under a workspace nobody has asked about would be painting
    // an emptiness it has no evidence for. Unlike the controls they stand
    // under a covering pane: a covering pane replaces the CONVERSATION, and
    // the list beside it goes on being the list.
    convs::under(ui, model, &aim, reveal);
    offer(ui, model);
}

/// **`+ new`**: aim the workspace, clear the selection, ask for the caret in the
/// start, and close the switcher on the way (`Model::begin_at`).
///
/// **It stands down while a pane covers the conversation** — the per-workspace
/// controls' own rule: what it does is put the caret in the composer's box,
/// and the composer stands down under every covering pane but the switcher.
fn begin(ui: &mut egui::Ui, model: &mut Model, aim: &crate::ui::Aim, reveal: bool) {
    if model.covered() && !model.switching {
        return;
    }
    let stand = crate::ui::Stand::Begin(aim.clone());
    if standing_row(ui, model, (NEW, NEW_HELP), stand, convs::STEP, reveal) {
        model.begin_at(aim);
        model.chose();
    }
}

/// **A begin's row, which the walk can stand on** (bl-f991): the brand rule
/// while the cursor stands there, a Tab that lands on it stands it there too,
/// and the answer is whether it was clicked — the door Enter fires as well
/// (`crate::ui::keys`).
pub(super) fn standing_row(
    ui: &mut egui::Ui,
    model: &mut Model,
    (text, help): (&str, &str),
    stand: crate::ui::Stand,
    indent: f32,
    reveal: bool,
) -> bool {
    let standing = model.standing.as_ref() == Some(&stand);
    let rule = standing.then_some(theme::BRAND);
    let seat = theme::paint::row(ui, text, theme::INK_WEAK, rule, false, indent, help);
    if standing && reveal {
        seat.scroll_to_me(None);
    }
    if seat.gained_focus() {
        model.standing = Some(stand);
    }
    seat.clicked()
}

/// One workspace's line: what it is called, then the state it is in, then the
/// facts that never change what the operator does next.
///
/// **The order is what survives the cut** (bl-cecd). The row is one run elided
/// at the column's width ([`theme::paint::row`]), so whatever stands last is
/// what a narrow roster loses. The rollups that carry a state — `N waiting`,
/// `running` — follow the name, where the rule at the row's left edge is
/// echoed in words; the count of conversations and the classification are the
/// weakest facts and go last, where losing them costs least. The two rollups
/// are stated only when they are non-zero — a roster of `0 waiting` on every
/// row teaches nothing and costs the one that says `3`.
///
/// **The ledger column** (REMOTE §9.23, DESIGN §4.41) is what the workspace has
/// cost, whole, where the server priced it — after the state and before the
/// weak facts, because money is what an operator scans a roster for second.
pub fn line(row: &WsRow) -> String {
    let mut said = vec![row.workspace.clone()];
    if row.attention > 0 {
        said.push(format!("{} waiting", row.attention));
    }
    if row.running {
        said.push("running".to_owned());
    }
    if let Some(cost) = &row.spend {
        said.push(cost.said());
    }
    said.push(crate::render::counted(row.agents, "conversation"));
    said.push(format!("({})", row.kind.label()));
    said.join("  ")
}

#[cfg(test)]
mod tests;
