//! **The chat row** (`docs/STYLE.md` §5, *a bar row*; DESIGN §4.48 item 9):
//! one conversation on one line, laid in **fixed columns that line up down
//! the whole list** — the triangle that shows its sub-agents, the agent's
//! name, the mark that it wants a person, how many balls stand under it, how
//! many agents are running under it, and its short title.
//!
//! **A slot with nothing to say keeps its width**, which is the whole of
//! what makes these columns: a row with no sub-agents still spends the
//! triangle's width, a quiet one the mark's, one with no ball the count's.
//! The name's column is the list's and not the row's ([`name_column`]), and
//! a sub-agent's indent is spent INSIDE it, so every column after the name
//! stands at one x whatever a row hangs under.
//!
//! **Two numbers side by side are never two bare numbers**: each count is
//! led by its own glyph and wears its own ink — `⏺` and the balls in weak
//! ink, `▶` and the agents in the working accent.
//!
//! Collapsed (no [`Chat::column`]) the row is the mark's slot and as much of
//! the name as the width holds: enough to say a list is there and which of
//! it wants a person.

use egui::{Color32, Pos2, Rect, Response, Sense};

use super::super::{
    BRAND, INK, INK_FAINT, INK_WEAK, RADIUS, RAISED, ROW, RULE, State, accent, glyph, space,
};
use super::row::elided;

/// The triangle's slot, in points.
const FOLD: f32 = 16.0;
/// The widest a count's slot is laid for: its glyph and two digits.
const COUNT: &str = "00";
/// How much of the row the name's column may take.
const NAME_SHARE: f32 = 0.45;

/// **One conversation in the bar's columns.**
pub struct Chat {
    /// Whether its sub-agents are shown — `None` for a chat that has none,
    /// whose triangle's slot stands empty.
    pub fold: Option<bool>,
    /// The agent's name, in `INK` (the brand when chosen).
    pub name: String,
    /// It wants a person: [`glyph::ALERT`] in the attention accent.
    pub alert: bool,
    /// The balls under it; blank at zero.
    pub balls: usize,
    /// The agents running under it; blank at zero.
    pub agents: usize,
    /// Its short title, in weak ink, cut at the width that is left.
    pub title: String,
    /// The accent of the rule at its left edge, where it has a state.
    pub state: Option<Color32>,
    pub chosen: bool,
    /// How far a sub-agent stands in, spent inside the name's column.
    pub indent: f32,
    /// **The name column's width** ([`name_column`]), or `None` collapsed.
    pub column: Option<f32>,
    /// A door at the right end while the pointer is over the row: its glyph
    /// and its sentence (`super::Row::door`'s own).
    pub door: Option<(&'static str, &'static str)>,
    /// What the triangle is called in the tree, and what it does.
    pub fold_told: (&'static str, &'static str),
    /// What a click on the row does.
    pub help: String,
}

/// **The seats a chat row laid**: the row's own, the triangle's where the
/// chat has sub-agents, and the door's while the pointer is over the row.
pub struct Seats {
    pub row: Response,
    pub fold: Option<Response>,
    pub door: Option<Response>,
}

/// **The width the name's column takes** for rows indented and named as
/// `names` says, in a row `room` wide: the widest of them, and never more
/// than [`NAME_SHARE`] of the row — a long name is cut so the title is not.
pub fn name_column(ui: &egui::Ui, names: &[(f32, String)], room: f32) -> f32 {
    let font = egui::TextStyle::Body.resolve(ui.style());
    names
        .iter()
        .map(|(indent, name)| {
            indent
                + ui.fonts(|fonts| {
                    fonts
                        .layout_no_wrap(name.clone(), font.clone(), Color32::PLACEHOLDER)
                        .size()
                        .x
                })
        })
        .fold(0.0, f32::max)
        .min(room * NAME_SHARE)
}

/// How wide `words` stand at `style`.
fn wide(ui: &egui::Ui, words: &str, style: &egui::TextStyle) -> f32 {
    elided(ui, words, 0, (INK, INK), style, f32::INFINITY)
        .size()
        .x
}

impl Chat {
    /// **Paint the row**, answering its seats. The triangle and the door are
    /// laid after the row, so the hit test hands each its own click.
    pub fn paint(&self, ui: &mut egui::Ui) -> Seats {
        let said = [self.name.as_str(), self.title.as_str()]
            .into_iter()
            .filter(|part| !part.is_empty())
            .collect::<Vec<_>>()
            .join(" ");
        let (rect, seat) =
            ui.allocate_exact_size(egui::vec2(ui.available_width(), ROW), Sense::click());
        seat.widget_info(|| {
            egui::WidgetInfo::selected(
                egui::WidgetType::SelectableLabel,
                ui.is_enabled(),
                self.chosen,
                &said,
            )
        });
        let fill = if self.chosen {
            RAISED
        } else if seat.contains_pointer() {
            super::super::hover()
        } else {
            Color32::TRANSPARENT
        };
        ui.painter().rect_filled(rect, RADIUS, fill);
        if let Some(accent) = self.chosen.then_some(BRAND).or(self.state) {
            super::rule_at(ui, rect.left_top(), rect.height(), accent);
        }
        if seat.has_focus() {
            ui.painter()
                .rect_stroke(rect, RADIUS, egui::Stroke::new(1.0, BRAND));
        }
        let left = rect.min.x + RULE + space::S;
        let mut right = rect.max.x - space::S;
        let door = self
            .door
            .filter(|_| seat.contains_pointer())
            .map(|(glyph, help)| {
                let strip = Rect::from_min_max(Pos2::new(left, rect.min.y), rect.max);
                let mut child = ui.new_child(
                    egui::UiBuilder::new()
                        .id_salt(seat.id)
                        .max_rect(strip.shrink2(egui::vec2(space::S, 0.0)))
                        .layout(egui::Layout::right_to_left(egui::Align::Center)),
                );
                let door = super::tab(&mut child, glyph, INK_FAINT, help);
                right = door.rect.min.x - space::S;
                door
            });
        let fold = self.laid(ui, &seat, rect, left, right);
        let on_child = [&fold, &door].into_iter().flatten().any(Response::hovered);
        let row = if on_child {
            crate::ui::act::bridge(&seat);
            seat
        } else {
            super::told(seat, &self.help)
        };
        Seats { row, fold, door }
    }

    /// **Lay the columns** between `left` and `right`, answering the
    /// triangle's seat where the chat has one.
    fn laid(
        &self,
        ui: &egui::Ui,
        seat: &Response,
        rect: Rect,
        left: f32,
        right: f32,
    ) -> Option<Response> {
        let (body, small) = (egui::TextStyle::Body, egui::TextStyle::Small);
        let ink = if self.chosen { BRAND } else { INK };
        let middle = rect.center().y;
        // **A column past the row's end is not painted**, and one that
        // straddles it is cut there: a narrow bar loses its last columns
        // rather than laying them over its edge.
        let say = |words: &str, ink: Color32, style: &egui::TextStyle, from: f32, to: f32| {
            let room = to.min(right) - from;
            if room <= 0.0 {
                return;
            }
            let galley = elided(ui, words, 0, (ink, ink), style, room);
            let at = Pos2::new(from, middle - galley.size().y / 2.0);
            ui.painter().galley(at, galley, ink);
        };
        let mark = wide(ui, glyph::ALERT, &body) + space::S;
        let asking = accent(State::Attention);
        let Some(column) = self.column else {
            if self.alert {
                say(glyph::ALERT, asking, &body, left, left + mark);
            }
            say(&self.name, ink, &body, left + mark, right);
            return None;
        };
        let fold = self.fold.map(|shown| {
            let slot = Rect::from_min_max(
                Pos2::new(left + self.indent, rect.min.y),
                Pos2::new(left + self.indent + FOLD, rect.max.y),
            );
            let fold = ui.interact(slot, seat.id.with("fold"), Sense::click());
            let (name, help) = self.fold_told;
            fold.widget_info(|| {
                egui::WidgetInfo::labeled(egui::WidgetType::Button, ui.is_enabled(), name)
            });
            let lit = if fold.hovered() { INK } else { INK_WEAK };
            let word = if shown {
                glyph::UNFOLDED
            } else {
                glyph::FOLDED
            };
            say(word, lit, &small, slot.min.x, slot.max.x);
            super::told(fold.on_hover_cursor(egui::CursorIcon::PointingHand), help)
        });
        let named = left + FOLD + column;
        say(&self.name, ink, &body, left + self.indent + FOLD, named);
        let mut at = named + space::S;
        if self.alert {
            say(glyph::ALERT, asking, &body, at, at + mark);
        }
        at += mark;
        let working = accent(State::Working);
        for (lead, count, ink) in [
            (glyph::BALLS, self.balls, INK_WEAK),
            (glyph::AGENTS, self.agents, working),
        ] {
            let slot = wide(ui, &format!("{lead}{COUNT}"), &body) + space::S;
            if count > 0 {
                say(&format!("{lead}{count}"), ink, &body, at, at + slot);
            }
            at += slot;
        }
        say(&self.title, INK_WEAK, &body, at, right);
        fold
    }
}
