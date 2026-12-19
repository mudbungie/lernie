//! **The one adapter into egui**: the tokens installed as a `Style` (bl-73d2).
//!
//! Nothing here decides a colour; every byte is [`super`]'s. What this file
//! decides is which egui slot each token fills, and that is stated once so a
//! pane never reaches for a `Visuals` field of its own. The shape it installs
//! is `docs/STYLE.md` §2 and §5 read as egui: the ground is the panel fill,
//! the ladder is the widget fills at rest / under the pointer / pressed, the
//! hairline is the one stroke a boundary may be, and the brand is the ring on
//! the field that holds the caret — the one stroke left on the glass.

use egui::{Color32, FontFamily, FontId, Rounding, Stroke, TextStyle};

use crate::settings::{SWIPE, Settings, Toggle};

use super::{
    BRAND, GROUND, HAIRLINE, INK, RADIUS, RAISED, SURFACE, State, accent, space, tint, type_scale,
};

/// **Install the language on this context**, once per frame — the same call
/// the native boot and every offscreen frame make, so what a test paints is
/// what the operator sees — and **what the toolkit holds of the settings**
/// (DESIGN §4.46 items 1, 2 and 4): the wheel step, the delay before a
/// control tells, and the scale. Installed every frame, so the pane's
/// change is the next frame's, and from the one table, so the number has
/// one home.
pub fn install(ctx: &egui::Context, settings: &Settings) {
    let mut style = egui::Style {
        text_styles: text_styles(),
        ..egui::Style::default()
    };
    // **A control tells after the pointer has rested `help_delay`** — and
    // never, while the `help` knob is off: an infinite delay is the one
    // spelling of *off* the toolkit reads without a second gate at every
    // painter.
    let interaction = &mut style.interaction;
    if settings.on(Toggle::Help) {
        interaction.tooltip_delay = settings.help_delay;
    } else {
        interaction.tooltip_delay = f32::INFINITY;
        interaction.tooltip_grace_time = 0.0;
    }
    // **The wheel step is the seat's, not egui's consensus** (item 1), and
    // **the scale chords are the seat's** (item 3): egui's own keyboard
    // zoom keeps a factor in its memory for the run, which would fight a
    // setting installed every frame, so it is off and the knob is the one
    // factor.
    ctx.options_mut(|options| {
        options.line_scroll_speed = settings.wheel;
        options.zoom_with_keyboard = false;
    });
    if (ctx.zoom_factor() - settings.scale).abs() > f32::EPSILON {
        ctx.set_zoom_factor(settings.scale);
    }
    // **The gaps are the scale's** (STYLE §4): the default item gap is `S`
    // across and — a desktop delta — `XXS` down, because columns of
    // single-line rows at the phone's gap is a window one third empty and a
    // covering pane at it overruns the narrowest shape the layout promises.
    // A control is padded `S` across and `XXS` down for the same reason, and
    // stands no taller than its word asks; `theme::ROW` is a list row's
    // height, spent by the row helper and not by every control.
    let spacing = &mut style.spacing;
    spacing.item_spacing = egui::vec2(space::S, space::XXS);
    spacing.button_padding = egui::vec2(space::S, space::XXS);
    spacing.interact_size = egui::vec2(space::XL + space::L, space::L);
    spacing.indent = space::L;
    spacing.window_margin = egui::Margin::same(space::M);
    spacing.menu_margin = egui::Margin::same(space::S);
    style.visuals = visuals();
    ctx.set_style(style);
}

/// **The knob governs the swipe as well as the notch** (DESIGN §4.46 item 1;
/// bl-4519): the seat's `raw_input_hook` hands every frame's input here before
/// the toolkit reads it, and each wheel event in points — a touchpad's — is
/// multiplied by `wheel / SWIPE`. A notch stays the toolkit's own path
/// (`line_scroll_speed`, installed above) and a page is the screen's height
/// already; neither is touched, so nothing is scaled twice.
pub fn wheel(raw: &mut egui::RawInput, settings: &Settings) {
    let factor = settings.wheel / SWIPE;
    for event in &mut raw.events {
        if let egui::Event::MouseWheel {
            unit: egui::MouseWheelUnit::Point,
            delta,
            ..
        } = event
        {
            *delta *= factor;
        }
    }
}

/// **Four sizes and no fifth** (STYLE §4): a button's words are body size,
/// because a control is text and not a smaller kind of text.
fn text_styles() -> std::collections::BTreeMap<TextStyle, FontId> {
    [
        (
            TextStyle::Small,
            FontId::new(type_scale::SMALL, FontFamily::Proportional),
        ),
        (
            TextStyle::Body,
            FontId::new(type_scale::BODY, FontFamily::Proportional),
        ),
        (
            TextStyle::Button,
            FontId::new(type_scale::BODY, FontFamily::Proportional),
        ),
        (
            TextStyle::Heading,
            FontId::new(type_scale::HEADING, FontFamily::Proportional),
        ),
        (
            TextStyle::Monospace,
            FontId::new(type_scale::MONO, FontFamily::Monospace),
        ),
    ]
    .into()
}

/// **The window's visuals**: dark, with no light face, and every slot filled
/// from the tokens.
pub fn visuals() -> egui::Visuals {
    let mut v = egui::Visuals::dark();
    v.override_text_color = None;
    v.panel_fill = GROUND;
    v.window_fill = SURFACE;
    v.window_stroke = Stroke::NONE;
    // **A tooltip is the overlay's box** (DESIGN §4.46 item 2; STYLE §5): the
    // surface, the hairline, and no shadow — a shadow is a hue the language
    // does not have.
    v.popup_shadow = egui::epaint::Shadow::NONE;
    v.window_rounding = Rounding::same(RADIUS);
    v.menu_rounding = Rounding::same(RADIUS);
    v.faint_bg_color = SURFACE;
    v.extreme_bg_color = SURFACE;
    v.code_bg_color = RAISED;
    v.hyperlink_color = BRAND;
    v.warn_fg_color = accent(State::Annotation);
    v.error_fg_color = accent(State::Error);
    v.text_cursor.stroke = Stroke::new(2.0, BRAND);
    // **The selection is a brand tint under the words and the brand ring
    // around the field that holds the caret** — the one stroke left.
    v.selection.bg_fill = tint(State::Working);
    v.selection.stroke = Stroke::new(1.0, BRAND);
    v.widgets.noninteractive = widget(GROUND, Stroke::new(1.0, HAIRLINE), INK);
    // **A control wears a hairline** (STYLE §1 rule 2, relaxed 2026-12-06;
    // bl-751f): every pane floats on `SURFACE`, which is a control's own
    // fill, so a bare control there was a word among words — nothing said
    // it could be pressed. The stroke is what does.
    let edge = Stroke::new(1.0, HAIRLINE);
    v.widgets.inactive = widget(SURFACE, edge, INK);
    v.widgets.hovered = widget(RAISED, edge, INK);
    // **A control that holds the keyboard wears the brand ring** (bl-2d6b):
    // egui paints a focused control with its `active` visuals, so the ring on
    // whatever holds the keyboard — the one stroke the language leaves — is
    // this slot. A pressed control wears it for the instant it is pressed,
    // which is the same instant it holds the keyboard.
    v.widgets.active = widget(RAISED, Stroke::new(1.0, BRAND), INK);
    v.widgets.open = widget(RAISED, Stroke::NONE, INK);
    v.button_frame = true;
    v.striped = false;
    v
}

/// One rung of the widget ladder: a fill, the one boundary it may have, and
/// the ink its words are in. **No expansion** — a control does not grow under
/// the pointer, it tints.
fn widget(fill: Color32, boundary: Stroke, ink: Color32) -> egui::style::WidgetVisuals {
    egui::style::WidgetVisuals {
        bg_fill: fill,
        weak_bg_fill: fill,
        bg_stroke: boundary,
        rounding: Rounding::same(RADIUS),
        fg_stroke: Stroke::new(1.0, ink),
        expansion: 0.0,
    }
}
