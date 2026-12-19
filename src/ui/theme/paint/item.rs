//! **The item** (`docs/STYLE.md` §5; bl-fba7): the one shape every pane's
//! body is laid in — what a thing is called in ink, what it is in weak ink
//! under that, whatever acts on it at the right end, and a hairline beneath.
//!
//! It is the settings pane's row, lifted here when the other panes took it:
//! a body of same-weight lines gives the eye nothing to find, and a row with
//! a name, a sentence and a control in three fixed places can be scanned down
//! any one of them. A pane that lays its own row has its own opinion about
//! where the control goes.

use egui::{Color32, Response, Sense, Stroke, vec2};

use super::super::{HAIRLINE, INK, INK_WEAK, space};

/// **The width under which an item stacks**: under it the control stands
/// beneath the words rather than beside them, and nothing is laid past the
/// box (DESIGN §4.32).
pub const STACK: f32 = 400.0;

/// **One item**: `label` over `help` at the left, `control` at the right end
/// — laid right to left, so the first control added is the rightmost.
/// Answers the item's seat, for a search hit to scroll to.
pub fn item(
    ui: &mut egui::Ui,
    label: &str,
    help: &str,
    control: &mut dyn FnMut(&mut egui::Ui),
) -> Response {
    laid(
        ui,
        &mut |ui| {
            title(ui, label);
            detail(ui, help, INK_WEAK);
        },
        control,
    )
}

/// **An item whose words are its caller's**: a record with a line per fact,
/// some of them in a state's ink.
pub fn laid(
    ui: &mut egui::Ui,
    words: &mut dyn FnMut(&mut egui::Ui),
    control: &mut dyn FnMut(&mut egui::Ui),
) -> Response {
    let seat = if ui.available_width() >= STACK {
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Min), |ui| {
            control(ui);
            ui.add_space(space::S);
            ui.vertical(|ui| words(ui));
        })
    } else {
        // **Stacked, the controls keep their order and their edge**: the
        // same right-to-left run, wrapped, under the words.
        ui.vertical(|ui| {
            words(ui);
            let run = egui::Layout::right_to_left(egui::Align::Min).with_main_wrap(true);
            ui.with_layout(run, |ui| control(ui));
        })
    };
    ui.add_space(space::S);
    hairline(ui);
    ui.add_space(space::S);
    seat.response
}

/// What an item is called: one line in ink.
pub fn title(ui: &mut egui::Ui, word: &str) -> Response {
    ui.label(egui::RichText::new(word).color(INK))
}

/// What an item is: `words` wrapped at the width they have, in `ink`. Empty
/// words lay nothing, so a fact nobody recorded costs no line.
pub fn detail(ui: &mut egui::Ui, words: &str, ink: Color32) {
    if !words.is_empty() {
        ui.add(egui::Label::new(egui::RichText::new(words).color(ink)).wrap());
    }
}

/// One hairline across the width there is.
pub fn hairline(ui: &mut egui::Ui) {
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 1.0), Sense::hover());
    ui.painter().hline(
        rect.min.x..=rect.max.x,
        rect.center().y,
        Stroke::new(1.0, HAIRLINE),
    );
}
