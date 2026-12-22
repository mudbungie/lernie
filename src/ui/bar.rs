//! **The bar** (DESIGN §4.44 item 1, §4.45 items 1–2; `docs/STYLE.md` §2):
//! the left panel listing the aimed workspace's conversations — a glyph
//! column until the pointer is over it, the rows in full while it is and for
//! [`LINGER`] after it leaves, or always while pinned. Each of its two widths
//! is the operator's where they dragged its right edge ([`drag`]) and the
//! policy's default where they did not.
//!
//! It is a second painter of one listing and not a second listing: its rows
//! are [`Model::rows`], the switcher's under the aimed workspace, spelled by
//! `crate::ui::convs` ([`rows`]). Top to bottom (§4.48 item 9): the head —
//! the preferences' gear always, the pin while it is open — then `new`, then
//! the filter ([`verbs`]), then the chats in fixed columns, the kept ones
//! first and the rest parted by age ([`rows`]). The workspace is the status
//! bar's (`crate::ui::status`; bl-0baf), whose divider stands on this bar's
//! right edge ([`stands`]).
//! A row under the pointer offers its trashcan, and the confirmation that
//! click opens stands on the box ([`confirm`]; bl-e837).
//!
//! **Where the pointer is, is read; when it was last over the bar, is held**
//! ([`Bar::left_at`]) — the one fact the linger needs that no frame can read
//! back, timed on egui's input clock so a test steers it.

use crate::ui::{Model, theme};

/// The deletion's confirmation, standing on the box.
pub mod confirm;
/// The right edge, dragged: the two widths as set, clamped and written.
pub mod drag;
/// The conversations, one row each: the kept group, then the rest by age.
mod rows;
/// `new` as the row under the head, and the filter under it.
pub mod verbs;

pub use rows::{EMPTY, NOTHING_AIMED};

/// **The linger, the ease, the collapsed width and the desk are the knob
/// table's defaults** (DESIGN §4.46 item 4; `crate::settings`): how long the
/// bar stays open after the pointer leaves (§4.45 item 1), how long its edge
/// takes to travel (§4.44 item 1: fast, and not zero), the collapsed width a
/// seat that dragged nothing gets (§4.45 item 2 — the state glyph and a few
/// characters of a name, and **dragged wider it shows more of each name**,
/// bl-773e), and the desk size's width (`crate::snapshot::SIZES`), whose
/// quarter is the expanded width's default. What the operator set is read
/// off `Model::settings` on every frame.
pub use crate::settings::{BAR_OPEN, BAR_SHUT as SHUT, DESK, EASE, LINGER};
/// The pin's two words: it stops the auto-hiding, and it takes the stop back.
pub const PIN: &str = "pin";
pub const UNPIN: &str = "unpin";
/// What the pin does, each way.
pub const PIN_HELP: &str = "keeps the bar open whatever the pointer does";
pub const UNPIN_HELP: &str = "lets the bar shut again once the pointer leaves it";
/// What the gear does.
pub const GEAR_HELP: &str =
    "opens the preferences: this seat's own, its servers' and the workspace's";
/// What `+ new` does.
pub const NEW_HELP: &str =
    "begins a conversation on this workspace; the box takes its first message";
/// The `+ new` row's glyph, which is the whole of it collapsed.
pub const PLUS: &str = "+";

/// **The bar between frames**: the pin the operator chose (`Place::pinned`),
/// when the pointer was last over it, the drag in hand, the conversations
/// kept at its top (`Place::kept`) and the filter typed. The widths it
/// stands at are the settings' (`crate::settings::Settings::bar_shut`,
/// `bar_open`), which a drag writes.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Bar {
    /// Pinned open, whatever the pointer does.
    pub pinned: bool,
    /// **The conversations kept at the bar's top** (DESIGN §4.48 item 5), by
    /// workspace and root id: a per-seat arrangement of one listing, §4.39's
    /// class of fact — not §4.25's pin, which is the wire's.
    pub kept: Vec<crate::ui::Tab>,
    /// **What the filter holds**: the listing narrowed on the seat, by the
    /// rows' own words — not `/find`, which asks the server.
    pub sift: String,
    /// **The input-clock instant the pointer was last over the bar**, or
    /// `None` once the linger after it has lapsed.
    pub left_at: Option<f64>,
    /// **The drag of the edge in hand**, from its first frame to its last.
    pub drag: Option<drag::Drag>,
}

impl Bar {
    /// **Whether the bar stands open at `now`**, the linger being `linger`
    /// seconds.
    pub fn open(&self, now: f64, linger: f64) -> bool {
        self.pinned || self.left_at.is_some_and(|at| now - at < linger)
    }

    /// **The pointer's news at `now`**: over the bar or not. Answers how long
    /// until the linger lapses, where one is running, so the frame can ask
    /// for a repaint at that moment.
    pub fn heard(&mut self, now: f64, over: bool, linger: f64) -> Option<f64> {
        if over {
            self.left_at = Some(now);
            return None;
        }
        let at = self.left_at?;
        let left = linger - (now - at);
        if left <= 0.0 {
            self.left_at = None;
            return None;
        }
        (!self.pinned).then_some(left)
    }
}

/// **The expanded width's default in a window `window` wide**: [`BAR_OPEN`],
/// three tenths of the desk size's width, and never more than the ceiling.
pub fn open_width(window: f32) -> f32 {
    BAR_OPEN.min(drag::ceiling(window))
}

/// **Whether the bar stands open this frame, and how wide** (bl-0baf): the
/// one answer its own paint and the status bar's divider share
/// (`crate::ui::shell`), so the divider stands on the edge in the frame the
/// edge moves. Asked twice in a frame it answers the same: the pointer's
/// news is heard at the same instant and the ease is read off the same
/// clock.
pub fn stands(ctx: &egui::Context, model: &mut Model) -> (bool, f32) {
    let now = ctx.input(|i| i.time);
    let screen = ctx.screen_rect();
    let (shut, wide) = drag::shown(&model.settings, screen.width(), drag::floor(ctx));
    let linger = f64::from(model.settings.linger);
    // **The pointer is over the bar it last saw**: open while the clock runs
    // or the pin holds, so a pointer resting inside an
    // open bar stays inside — and shut, the edge is not the bar, so a pointer
    // reaching for it does not open what it came to drag. **While the edge is
    // in hand the bar stays in the state it was grabbed in** (§4.45 item 2):
    // the pointer is then on the edge and not over the rows.
    let reach = if model.bar.pinned || model.bar.left_at.is_some() {
        wide
    } else {
        shut - drag::HANDLE
    };
    let over = model.bar.drag.map_or_else(
        || {
            ctx.input(|i| i.pointer.hover_pos())
                .is_some_and(|at| at.x < screen.left() + reach)
        },
        |drag| drag.open,
    );
    // **While a list stands over the window the edge holds still**
    // (bl-0baf): the status bar's lists stand over the bar's own span, and
    // a pane that slid open — or shut — under the pointer walking a list
    // would move the divider, and every control right of it, under that
    // list. Open, it is heard as under the pointer; shut, as not.
    let over = if model.dropup.is_some() {
        model.bar.left_at.is_some()
    } else {
        over
    };
    if let Some(left) = model.bar.heard(now, over, linger) {
        ctx.request_repaint_after(std::time::Duration::from_secs_f64(left));
    }
    let open = model.bar.open(now, linger);
    // **The width eases; what it holds does not**: the rows say what `open`
    // says from the first frame, and only the edge travels, on egui's own
    // clock, so a test steps it like the linger. **A dragged edge does not
    // ease**: it is under the pointer, and the ease's memory is left standing
    // at the dragged width so the release has nowhere to travel from.
    let width = ctx.animate_value_with_time(
        egui::Id::new("bar width"),
        if open { wide } else { shut },
        if model.bar.drag.is_some() {
            0.0
        } else {
            model.settings.ease
        },
    );
    (open, width)
}

/// **Paint the bar** at the window's left edge, before every other panel but
/// the status bar, so it stands the window's height above it.
pub fn render(ctx: &egui::Context, model: &mut Model) {
    let (open, width) = stands(ctx, model);
    egui::SidePanel::left("bar")
        .resizable(false)
        .exact_width(width)
        .frame(
            egui::Frame::none()
                .fill(theme::GROUND)
                .inner_margin(drag::margin()),
        )
        .show(ctx, |ui| {
            head(ui, model, open);
            verbs::new(ui, model, open);
            // **In a scope of its own, which takes one of the panel's
            // ids — and shut, that one is skipped**: the rows under
            // it keep the ids they had collapsed, so the row a
            // pointer opened the bar on is still the row under it.
            if open {
                ui.scope(|ui| verbs::filter(ui, model));
            } else {
                ui.skip_ahead_auto_ids(1);
            }
            rows::render(ui, model, open);
            drag::edge(ui, &mut model.bar, &mut model.settings, open, width);
        });
}

/// **The head**: the preferences' gear, always, and the pin while the bar
/// is open (bl-3976) — a collapsed bar cannot be pinned shut, so its pin is
/// a control for a state it is not in. **Both are doors at the heading size
/// with `S` of air inside the seat** (bl-bc9d), so the head is a comfortable
/// target collapsed and open. `new` is the first row under it
/// ([`verbs::new`]).
fn head(ui: &mut egui::Ui, model: &mut Model, open: bool) {
    use crate::ui::keys::{Act, cited};
    let mut preferences = false;
    ui.horizontal(|ui| {
        let help = cited(GEAR_HELP, &[Act::Settings]);
        let gear = theme::paint::heading_link(ui, theme::glyph::GEAR, theme::INK_WEAK, &help);
        preferences = gear.clicked();
        if !open {
            return;
        }
        let (word, help) = if model.bar.pinned {
            (UNPIN, UNPIN_HELP)
        } else {
            (PIN, PIN_HELP)
        };
        let said = theme::worded(theme::glyph::PIN, word);
        let help = cited(help, &[Act::Pin]);
        if theme::paint::heading_link(ui, &said, theme::INK_WEAK, &help).clicked() {
            model.bar.pinned = !model.bar.pinned;
        }
    });
    if preferences {
        crate::ui::slash::fire(model, crate::ui::settings::WORD, "");
    }
}

#[cfg(test)]
mod tests;
