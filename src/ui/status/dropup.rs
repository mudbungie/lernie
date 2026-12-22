//! **A selector's dropup** (DESIGN §4.42, item 11; §4.48 item 4; bl-0baf):
//! the list a click on a status-bar selector opens, standing over it and
//! opening upward.
//!
//! It is the overlay's frame over a span of the window rather than across it
//! (`crate::ui::overlay::float_at`), **laid on a foreground layer whose foot
//! is the status bar's top edge** (§4.45 item 3), so a list floats over the
//! box and the pane's rows — and only while it stands. It is a child region
//! and not an `egui::Area`, for the overlay's own reason: a fresh area
//! paints nothing on its first frame. It lists what [`Model::choices`] holds
//! at once, ↑↓ walk it, Enter or a click picks, Esc or a click anywhere else
//! closes it — and it stands down with the rule under an overlay and under
//! the completion menu.
//!
//! **Beside each workspace stands a gear** ([`GEAR_HELP`]): the door to that
//! workspace's settings, a seat of its own so its click is never the row's.
//!
//! **Under every list of the chat's five stands one sentence in weak ink**
//! (`crate::ui::model::chat`): whose the values are — the chat's own, or the
//! workspace's default a pick would replace for this chat alone — and under
//! it the door to where the workspace's defaults are set ([`ROLES`]). On a
//! chat with its own, the list's last row gives them up. **Against a server
//! that takes no pick for one chat the list stands down**: its rows in weak
//! ink, and the sentence says why.

use crate::ui::{Choice, Model, Pick, Selector, theme};

/// Where the open selector's segment stood this frame — a view fact, held
/// where view facts are.
const ANCHOR: &str = "the open selector's segment";
/// The pass on which a segment was clicked, so that click is not also the
/// click elsewhere that closes the list it opened.
const TOGGLED: &str = "the pass a selector was clicked on";
/// The list's layer, named once.
const LAYER: &str = "a selector's dropup over the box";
/// The box's own name.
pub const NAME: &str = "a selector's dropup";
/// The keys, said once over the rows.
pub const HINT: &str = "arrows walk · Enter picks · Esc closes";
/// What a dropup's row does.
pub const PICK_HELP: &str = "sets the selector to this and closes the list";
/// What marks the row in force.
const CURRENT: &str = theme::glyph::CALL;
/// What the gear beside a workspace does.
pub const GEAR_HELP: &str =
    "aims the window at this workspace and opens its settings: roles, providers, config, clients";
pub use crate::ui::model::chat::{DEFAULT, OLDER, OWN, UNSET};
/// What the list says under the hint while it has no row.
pub const NOTHING: &str = "nothing heard yet";
/// The door under every list of the chat's five, and what it does.
pub const ROLES: &str = "workspace roles…";
pub const ROLES_HELP: &str = "opens the page where this workspace's defaults are set: \
                              what a chat starts on, by role, until it is given its own";

/// **Record where `selector`'s segment stood**, where its list is open.
pub fn anchor(ui: &egui::Ui, model: &Model, selector: Selector, rect: egui::Rect) {
    if model
        .dropup
        .as_ref()
        .is_some_and(|open| open.selector == selector)
    {
        ui.data_mut(|d| d.insert_temp(egui::Id::new(ANCHOR), rect));
    }
}

/// **A click on a segment**: open its list or close it, and say so to this
/// pass's click-elsewhere.
pub fn toggle(ui: &egui::Ui, model: &mut Model, selector: Selector) {
    model.drop_up(selector);
    let pass = ui.ctx().cumulative_pass_nr();
    ui.data_mut(|d| d.insert_temp(egui::Id::new(TOGGLED), pass));
}

/// **The ops a row's pick spends**: the aim reads the workspace's
/// conversations, a machine opens its providers, a provider reads its models
/// and sets the chat on one, and a chat's own setting is its binding
/// (`crate::ui::model::chat`).
fn ops(pick: &Pick) -> &'static [&'static str] {
    use crate::verbs;
    match pick {
        Pick::Workspace(_) => &[verbs::CONVERSATIONS.word],
        Pick::Found(_) => &[verbs::PREPARE, verbs::PROMPT],
        // A machine opens its providers, which posts their read again —
        // as one of the five opened off the list that folds them does.
        Pick::Machine(_) | Pick::Open(_) => &[verbs::PROVIDERS.word],
        Pick::Provider(_) => &[verbs::MODELS.word, verbs::BINDING],
        Pick::Model(_) | Pick::Effort(_) | Pick::Priority(_) => &[verbs::BINDING],
        Pick::Unset => &[verbs::CLEAR_BINDING.word],
        // A door on this box.
        Pick::Manage => &[],
    }
}

/// **Take the dropup's keys**, before the box can: ↑↓ walk, Enter picks, Esc
/// closes — each consumed, so the prompt neither sends nor moves on them.
pub fn keys(ctx: &egui::Context, model: &mut Model) {
    if model.dropup.is_none() || model.covered() {
        return;
    }
    let took = |key| ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, key));
    let (up, down, enter, escape) = (
        took(egui::Key::ArrowUp),
        took(egui::Key::ArrowDown),
        took(egui::Key::Enter),
        took(egui::Key::Escape),
    );
    if up {
        model.walk_dropup(-1);
    }
    if down {
        model.walk_dropup(1);
    }
    if escape {
        model.close_dropup();
    }
    if enter && let Some(open) = &model.dropup {
        model.pick(open.cursor);
    }
}

/// **Paint the open list over its selector, its foot on `foot`** — the
/// status bar's top edge — on a layer above the column `ui` is. The room is
/// the window's width from the column's top down to `foot`, because the
/// status bar runs under the bar too (§4.48 item 1) and a list over the
/// workspace stands where the workspace does.
pub fn render(ui: &egui::Ui, model: &mut Model, foot: f32) {
    let (column, window) = (ui.max_rect(), ui.ctx().screen_rect());
    let room = egui::Rect::from_min_max(
        egui::pos2(window.left(), column.top()),
        egui::pos2(window.right(), foot),
    );
    let id = egui::Id::new(LAYER);
    let mut ui = egui::Ui::new(
        ui.ctx().clone(),
        id,
        egui::UiBuilder::new()
            .layer_id(egui::LayerId::new(egui::Order::Foreground, id))
            .max_rect(room),
    );
    stand(&mut ui, model);
}

/// The height `said` takes wrapped to `wide` at the rule's size.
fn tall(ui: &egui::Ui, said: &str, wide: f32) -> f32 {
    let font = egui::TextStyle::Small.resolve(ui.style());
    ui.fonts(|fonts| {
        fonts
            .layout(said.to_owned(), font, theme::INK_WEAK, wide)
            .size()
            .y
    })
}

/// **One row, and the gear beside it where it is a workspace's**, answering
/// which was clicked: the row, or its gear.
fn row(ui: &mut egui::Ui, choice: &Choice, ink: egui::Color32, chosen: bool) -> (bool, bool) {
    let text = if choice.current {
        format!("{CURRENT} {}", choice.text)
    } else {
        choice.text.clone()
    };
    let size = egui::vec2(ui.available_width(), theme::ROW);
    let layout = egui::Layout::right_to_left(egui::Align::Center);
    ui.allocate_ui_with_layout(size, layout, |ui| {
        let gear = matches!(choice.pick, Pick::Workspace(_))
            && theme::paint::tab(ui, theme::glyph::GEAR, theme::INK_WEAK, GEAR_HELP).clicked();
        let seat = theme::paint::row(ui, &text, ink, None, chosen, 0.0, PICK_HELP);
        crate::ui::act::tag(&seat, ops(&choice.pick));
        (seat.clicked(), gear)
    })
    .inner
}

/// **Paint the open list at the bottom of `ui` over its anchor**, and take
/// a click on a row, on a gear, or anywhere else.
pub fn stand(ui: &mut egui::Ui, model: &mut Model) {
    let Some((cursor, selector)) = model
        .dropup
        .as_ref()
        .map(|open| (open.cursor, open.selector))
    else {
        return;
    };
    if model.covered() || crate::ui::slash::parsed(&model.draft).is_some() {
        model.close_dropup();
        return;
    }
    let choices = model.choices();
    // **Under one of the chat's five stands whose the values are** — and
    // where the server takes no pick for one chat, its rows in weak ink.
    let whose = model
        .chat_settings()
        .filter(|_| selector.of_chat())
        .map(|chat| (chat.whose(), chat.choosable));
    let down = whose.is_some_and(|(_, choosable)| !choosable);
    let room = ui.max_rect();
    let air = 2.0 * theme::space::S;
    // **As wide as its longest row, capped at the pane** (bl-8d6d): each row
    // measured as the row paints it, at the body size — measured at the
    // rule's small size it came out short, and a long model id was cut with
    // `…` at a desk width with room to spare — plus the gear, and the bar a
    // list taller than the box scrolls with.
    let bar = ui.spacing().scroll.bar_width + ui.spacing().scroll.bar_inner_margin;
    let gear = theme::paint::row_width(ui, theme::glyph::GEAR);
    let wide = choices
        .iter()
        .map(|choice| {
            theme::paint::row_width(ui, &format!("{CURRENT} {}", choice.text)) + air + bar + gear
        })
        .fold(super::width(ui, HINT) + air, f32::max)
        .min(room.width() - 2.0 * theme::space::L);
    let anchor = ui.data(|d| d.get_temp::<egui::Rect>(egui::Id::new(ANCHOR)));
    let left = anchor
        .map_or(room.left(), |seat| seat.left() - theme::space::S)
        .min(room.right() - theme::space::L - wide)
        .max(room.left() + theme::space::L);
    let line = theme::ROW + ui.spacing().item_spacing.y;
    let lines = std::iter::repeat_n(line, choices.len().max(1) + 1).sum::<f32>();
    let said = whose.map_or(0.0, |(said, _)| tall(ui, said, wide - air) + line);
    let (mut picked, mut geared, mut roles) = (None, None, false);
    let span = egui::Rangef::new(left, left + wide);
    let stood = crate::ui::overlay::float_at(ui, NAME, span, lines + said + air, |ui| {
        ui.label(egui::RichText::new(HINT).small().color(theme::INK_WEAK));
        for (at, choice) in choices.iter().enumerate() {
            // **A door stays a door**: the rows that would set one chat's
            // setting stand down, the ones that open something do not.
            let door = matches!(choice.pick, Pick::Open(_) | Pick::Machine(_));
            let ink = if down && !door {
                theme::INK_WEAK
            } else {
                theme::INK
            };
            let (row, gear) = row(ui, choice, ink, at == cursor);
            picked = row.then_some(at).or(picked);
            geared = gear.then_some(at).or(geared);
        }
        if choices.is_empty() {
            theme::paint::empty(ui, NOTHING);
        }
        if let Some((said, _)) = whose {
            let words = egui::RichText::new(said).small().color(theme::INK_WEAK);
            ui.add(egui::Label::new(words).wrap());
            let door = theme::paint::link(ui, ROLES, theme::INK, ROLES_HELP);
            crate::ui::act::tag(&door, &[crate::verbs::ROLES.word]);
            roles = door.clicked();
        }
    });
    if roles {
        model.roles_from_dropup();
        return;
    }
    if let Some(at) = geared {
        model.settings_of(at);
        return;
    }
    if let Some(at) = picked {
        model.pick(at);
        return;
    }
    let toggled = ui.data(|d| d.get_temp::<u64>(egui::Id::new(TOGGLED)));
    let pass = ui.ctx().cumulative_pass_nr();
    let elsewhere = ui.input(|i| {
        i.pointer.any_click()
            && i.pointer
                .interact_pos()
                .is_some_and(|at| !stood.contains(at))
    });
    if elsewhere && toggled != Some(pass) {
        model.close_dropup();
    }
}
