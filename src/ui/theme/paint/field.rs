//! **The fields that take text** (`docs/STYLE.md` §5): the one-line box every
//! covering pane spends, and the composer — the conversation pane's focal
//! element, with the send inside it (bl-f251).
//!
//! Split from [`super`] at the design-time budget on the seam the two shapes
//! already have: a row, a rule and a section are paint that takes no keyboard,
//! and these two are the paint that does — the ring while they hold the caret
//! is the one stroke the language leaves on the glass, and both spell it here.

use egui::{Color32, Key, KeyboardShortcut, Modifiers, Response, Stroke};

use super::super::{BRAND, HAIRLINE, RADIUS, SURFACE, space};

/// **A field that takes text**: `SURFACE` inside a hairline at rest — a pane
/// floats on `SURFACE` too, so the stroke is what says *type here* (bl-751f)
/// — and the brand ring while it holds the caret. The box wears `id`, which is what the
/// keyboard's gate compares against (`crate::ui::keys`).
pub fn field(
    ui: &mut egui::Ui,
    id: egui::Id,
    text: &mut String,
    hint: &str,
    help: &str,
) -> Response {
    let seat = frame(ui, id, space::XS)
        .show(ui, |ui| {
            ui.add(
                egui::TextEdit::singleline(text)
                    .id(id)
                    .frame(false)
                    .desired_width(f32::INFINITY)
                    .hint_text(hint),
            )
        })
        .inner;
    super::told(seat, help)
}

/// **The prompt line** (`docs/STYLE.md` §5): the glyph in the brand at the
/// left edge, the draft beside it a line per line typed, the hint in weak ink
/// while it is empty; `SURFACE` under it inside a hairline at `RADIUS` with
/// `S` of air (DESIGN §4.48 item 4), the brand ring while it holds the
/// caret, and nothing else that changes with the moment — no asking cue
/// (bl-81d0). As tall as its lines and never taller. **The field is the control**: Enter is read
/// beside it by the composer, and what stands at its trailing end — the
/// send door — is `trailing`, laid after the field in the
/// width it names, so the Tab order is the reading order.
pub fn prompt(
    ui: &mut egui::Ui,
    id: egui::Id,
    text: &mut String,
    hint: &str,
    help: &str,
    (reserve, trailing): (f32, impl FnOnce(&mut egui::Ui)),
) -> Response {
    // **A slash line keeps the caret through Tab**: the menu over the box reads
    // Tab as *complete the word* (`crate::ui::slash`), and a Tab that walked
    // the focus away would complete it into nothing.
    let lock = text.starts_with(crate::ui::slash::LEAD);
    let seat = frame(ui, id, space::S)
        .show(ui, |ui| {
            // **The trailing end shares the field's line** (bl-0baf): it is
            // the send door alone, one row wide, and the field keeps the
            // rest at every width a window has.
            ui.horizontal_top(|ui| {
                ui.label(egui::RichText::new(super::super::glyph::PROMPT).color(BRAND));
                let field = ui.add(
                    egui::TextEdit::multiline(text)
                        .id(id)
                        .frame(false)
                        .desired_rows(1)
                        .margin(MARGIN)
                        .desired_width(ui.available_width() - reserve - MARGIN.sum().x)
                        .hint_text(hint)
                        .lock_focus(lock)
                        .return_key(KeyboardShortcut::new(Modifiers::SHIFT, Key::Enter)),
                );
                trailing(ui);
                field
            })
            .inner
        })
        .inner;
    super::told(seat, help)
}

/// The air egui lays around a text edit's words, named so the width the
/// trailing end leaves can count it.
const MARGIN: egui::Margin = egui::Margin::symmetric(space::XS, space::XXS);

/// The brand, while the field `id` holds the caret.
fn ring(ui: &egui::Ui, id: egui::Id) -> Option<Color32> {
    ui.memory(|memory| memory.has_focus(id)).then_some(BRAND)
}

fn frame(ui: &egui::Ui, id: egui::Id, down: f32) -> egui::Frame {
    let ring = Stroke::new(1.0, ring(ui, id).unwrap_or(HAIRLINE));
    egui::Frame::none()
        .fill(SURFACE)
        .stroke(ring)
        .rounding(RADIUS)
        .inner_margin(egui::Margin::symmetric(space::S, down))
}
