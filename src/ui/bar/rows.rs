//! **The bar's chats** (DESIGN §4.48 item 9): one row per conversation of
//! the aimed workspace, in the listing's order, **laid in fixed columns that
//! line up down the whole list** (`theme::paint::Chat`):
//!
//! `⏵` · agent name · `!` · balls · agents running · short title
//!
//! - **The triangle** stands on a chat that has sub-agents
//!   (`ConvRow::members`) and shows them under it, indented, as rows of the
//!   same shape, each its own click (`Model::toggle_subtree` — the fold the
//!   keyboard's walk reads too).
//! - **The name** is `ConvRow::name`, what the agent answers to, and the
//!   **title** is `ConvRow::display` where the server has a title over the
//!   name (`convs::named`); a row whose display IS its name has no title.
//! - **`!` is the one mark for a chat that wants a person** — asking,
//!   flagged, an unread rest, a failed call, on it or under it
//!   (`Model::tally`). Which of them, the chat says when it is opened; the
//!   row's help says it in a sentence meanwhile.
//! - **The two counts** are the balls its conversations were started on and
//!   the agents under it holding a driver now, each blank at zero.
//!
//! **A slot with nothing to say keeps its width.** Collapsed, a row is the
//! `!` and as much of the name as the dragged width holds (§4.45 item 2).
//!
//! **A trashcan stands at the open row's right end while the pointer is
//! over it** (§4.44 item 1; bl-e837); its click asks before deleting — the
//! confirmation on the box (`super::confirm`) — and with Ctrl held it
//! deletes at once, both through `Model::post_delete`.
//!
//! **Open, the list is laid in two parts and parted by age** (§4.48 item
//! 5): the chats kept at the top under `PINNED` — Shift+click on a row keeps
//! it or lets it go, as the row's menu does — and the heading stands only
//! while something is kept; then the rest, a small heading over a hairline
//! wherever a root's age crosses onto another stretch of the calendar
//! (`convs::epoch`). **A chat is kept, filtered and parted whole**: its
//! shown sub-agents go where it goes. The collapsed bar is the list whole.

use crate::reply::convs::ConvRow;
use crate::ui::{Model, convs, theme};

/// What an aimed workspace with no conversation says, open. **It names the next
/// act**, the `+ new` at the bar's head.
pub const EMPTY: &str = "no conversations here yet — + new begins one";
/// What the bar says, open, with nothing aimed.
pub const NOTHING_AIMED: &str = "pick a workspace below";
/// The kept group's heading, the baseline's word.
pub const KEPT: &str = "PINNED";
/// What the listing says when the filter leaves nothing.
pub const NOTHING_MATCHES: &str = "nothing matches";
/// What Shift on a row's click does, said after its own sentence.
pub const SHIFT_KEEPS: &str = "; Shift+click keeps it at the top of this bar";
/// What the triangle is called, and what it does.
pub const FOLD: &str = "sub-agents";
pub const FOLD_HELP: &str = "shows or hides the agents this one started";

/// What a frame's rows were asked to do.
#[derive(Default)]
struct Asked {
    picked: Option<String>,
    kept: Option<String>,
    folded: Option<String>,
    trashed: Option<(String, bool)>,
}

/// **Paint the rows**, scrolled where they outrun the bar, and do what was
/// clicked — `Model::select`, the one door, the keeping, or the fold.
pub(super) fn render(ui: &mut egui::Ui, model: &mut Model, open: bool) {
    let rows = model.rows();
    if rows.is_empty() {
        if open {
            let said = match &model.aim {
                None => NOTHING_AIMED,
                Some(aim) if model.answered.as_ref() == Some(aim) => EMPTY,
                Some(_) => convs::NOT_ANSWERED,
            };
            theme::paint::empty(ui, said);
        }
        return;
    }
    let kept = model.kept();
    let sift = model.bar.sift.clone();
    let mut chats: Vec<Vec<&ConvRow>> = Vec::new();
    for row in &rows {
        match chats.last_mut() {
            Some(chat) if row.depth > 0 => chat.push(row),
            _ => chats.push(vec![row]),
        }
    }
    let (top, rest): (Vec<_>, Vec<_>) = chats
        .into_iter()
        .filter(|chat| !open || chat.iter().any(|row| super::verbs::sifted(row, &sift)))
        .partition(|chat| {
            open && chat
                .first()
                .is_some_and(|root| kept.contains(&root.root_id))
        });
    let names: Vec<(f32, String)> = top
        .iter()
        .chain(&rest)
        .flatten()
        .map(|row| (stood_in(row), convs::named(row).0))
        .collect();
    let column = open.then(|| theme::paint::name_column(ui, &names, ui.available_width()));
    let now = convs::epoch::now();
    let mut asked = Asked::default();
    egui::ScrollArea::vertical()
        .id_salt("bar")
        .auto_shrink(false)
        .show(ui, |ui| {
            if !top.is_empty() {
                heading(ui, KEPT, theme::BRAND);
                for row in top.iter().flatten() {
                    listed(ui, model, row, column, &mut asked);
                }
                ui.add_space(theme::space::S);
            }
            if top.is_empty() && rest.is_empty() {
                theme::paint::empty(ui, NOTHING_MATCHES);
            }
            let mut last = None;
            for chat in &rest {
                let epoch = chat
                    .first()
                    .filter(|_| open)
                    .map(|root| convs::epoch::epoch(now, root.age_secs));
                if epoch.is_some() && last != epoch {
                    parting(ui, epoch.as_deref().unwrap_or_default());
                    last = epoch;
                }
                for row in chat {
                    listed(ui, model, row, column, &mut asked);
                }
            }
        });
    if let Some(id) = asked.picked {
        model.select(&id);
    }
    if let Some(id) = asked.kept {
        model.toggle_kept(&id);
    }
    if let Some(id) = asked.folded {
        model.toggle_subtree(&id);
    }
    if let Some((id, at_once)) = asked.trashed {
        if at_once {
            model.post_delete(&id);
        } else {
            model.begin_deleting(&id);
        }
    }
}

/// How far a sub-agent's row stands in: a step a level.
fn stood_in(row: &ConvRow) -> f32 {
    convs::indent(row.depth) - convs::STEP
}

/// **A heading at the small size**, in `ink`, standing over the rows' glyphs.
fn heading(ui: &mut egui::Ui, word: &str, ink: egui::Color32) {
    inset(ui, &word.to_uppercase(), ink);
}

/// **A line inset to where a row's glyph stands**: past its state rule and
/// the air after it (`theme::paint::Row`), at the small size in `ink`,
/// wrapped at the bar's width so no line of it widens the bar.
///
/// **Painted, not laid as a widget**: a widget takes the next of the
/// panel's ids, so a heading laid above the rows would hand every row a
/// new one as the bar opens — and the row a pointer opened the bar on would
/// no longer be the row under it.
fn inset(ui: &mut egui::Ui, words: &str, ink: egui::Color32) {
    let left = theme::RULE + theme::space::M;
    let font = egui::TextStyle::Small.resolve(ui.style());
    let galley = ui.painter().layout(
        words.to_owned(),
        font,
        ink,
        (ui.available_width() - left).max(0.0),
    );
    let tall = galley.size().y;
    ui.painter()
        .galley(ui.cursor().min + egui::vec2(left, 0.0), galley, ink);
    ui.add_space(tall + ui.spacing().item_spacing.y);
}

/// **An age separator**: the stretch's words over a hairline, a line between
/// two rows and never a second ordering — painted, for [`inset`]'s reason.
fn parting(ui: &mut egui::Ui, epoch: &str) {
    ui.add_space(theme::space::XS);
    heading(ui, epoch, theme::INK_WEAK);
    let at = ui.cursor().min;
    ui.painter().hline(
        at.x..=at.x + ui.available_width(),
        at.y,
        egui::Stroke::new(1.0, theme::HAIRLINE),
    );
    ui.add_space(1.0 + ui.spacing().item_spacing.y);
}

/// **One row of the list and what its clicks asked**: a click selects it,
/// Shift held keeps a chat or lets it go (a sub-agent goes where its chat goes), the triangle shows or hides what is
/// under it, the trashcan deletes; its menu hangs off it as the roster's
/// does (§4.23).
fn listed(
    ui: &mut egui::Ui,
    model: &mut Model,
    row: &ConvRow,
    column: Option<f32>,
    asked: &mut Asked,
) {
    let seats = one(ui, model, row, column);
    if seats.row.clicked() {
        if row.depth == 0 && ui.input(|i| i.modifiers.shift) {
            asked.kept = Some(row.root_id.clone());
        } else {
            asked.picked = Some(row.root_id.clone());
        }
    }
    if seats.fold.is_some_and(|fold| fold.clicked()) {
        asked.folded = Some(row.root_id.clone());
    }
    if seats.door.is_some_and(|door| door.clicked()) {
        let at_once = ui.input(|i| i.modifiers.command);
        asked.trashed = Some((row.root_id.clone(), at_once));
    }
    if let Some(aim) = model.aim.clone() {
        convs::menu::show(&seats.row, model, &aim, row);
    }
}

/// **One row in the columns**, `column` wide at the name — or collapsed,
/// with none, the mark and the name alone. The trashcan is the open row's,
/// since a collapsed row has no room past its name.
fn one(
    ui: &mut egui::Ui,
    model: &Model,
    row: &ConvRow,
    column: Option<f32>,
) -> theme::paint::Seats {
    let open = column.is_some();
    let tally = model.tally(row);
    let (name, title) = convs::named(row);
    let seats = theme::paint::Chat {
        fold: (row.members > 1).then(|| model.subtree_open(&row.root_id)),
        name,
        alert: tally.alert,
        balls: tally.balls,
        agents: tally.agents,
        title,
        state: convs::rule(row),
        chosen: model.conversation.as_ref() == Some(&row.root_id),
        indent: stood_in(row),
        column,
        door: open.then_some((theme::glyph::TRASH, convs::TRASH_HELP)),
        fold_told: (FOLD, FOLD_HELP),
        help: told(row, tally) + if open { SHIFT_KEEPS } else { "" },
    }
    .paint(ui);
    crate::ui::act::tag(
        &seats.row,
        &[crate::verbs::TRANSCRIPT.word, crate::verbs::FOLLOW.word],
    );
    if let Some(trash) = &seats.door {
        crate::ui::act::tag(trash, &[crate::verbs::DELETE_AGENT.word]);
    }
    seats
}

/// **A row's sentence**: the two counts in words where there is one to say,
/// then `convs::help`'s — the state, the failure, the click — so every
/// column is one rest of the pointer from its meaning.
pub(super) fn told(row: &ConvRow, tally: crate::ui::model::Tally) -> String {
    let mut said: Vec<String> = [
        (tally.balls, "ball", "tracked"),
        (tally.agents, "agent", "running"),
    ]
    .into_iter()
    .filter(|(count, _, _)| *count > 0)
    .map(|(count, noun, doing)| {
        let plural = if count == 1 { "" } else { "s" };
        format!("{count} {noun}{plural} {doing} under it")
    })
    .collect();
    said.push(convs::help(row));
    said.join(" · ")
}
