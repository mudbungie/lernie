//! Every token, and the four properties `docs/STYLE.md` says are asserted:
//! the ladder climbs, ink is legible on every rung, no accent is louder than
//! soft neon, and an unknown word is unstyled.

use super::{
    BRAND, Bubble, GROUND, HAIRLINE, INK, INK_FAINT, INK_WEAK, NOTICE, QR_INK, QR_PAPER, RAISED,
    STATES, SURFACE, Speaker, State, accent, bubble, hover, speaker, state_ink, state_of, tint,
    tone_ink, visuals,
};
use crate::reply::convs::{AgentState, Tone};
use egui::Color32;

/// WCAG relative luminance off gamma bytes.
fn luminance(c: Color32) -> f64 {
    let channel = |b: u8| {
        let s = f64::from(b) / 255.0;
        if s <= 0.039_28 {
            s / 12.92
        } else {
            ((s + 0.055) / 1.055).powf(2.4)
        }
    };
    0.2126 * channel(c.r()) + 0.7152 * channel(c.g()) + 0.0722 * channel(c.b())
}

/// WCAG contrast ratio, the brighter over the darker.
fn contrast(a: Color32, b: Color32) -> f64 {
    let (x, y) = (luminance(a), luminance(b));
    (x.max(y) + 0.05) / (x.min(y) + 0.05)
}

/// HSV saturation off gamma bytes.
fn saturation(c: Color32) -> f64 {
    let (r, g, b) = (f64::from(c.r()), f64::from(c.g()), f64::from(c.b()));
    let max = r.max(g).max(b);
    if max == 0.0 {
        0.0
    } else {
        (max - r.min(g).min(b)) / max
    }
}

/// **The ladder climbs and the ink descends**: each elevation is brighter
/// than the one under it, and each ink is dimmer than the one above it.
#[test]
fn elevation_climbs_and_ink_descends() {
    let ladder = [GROUND, SURFACE, RAISED, HAIRLINE];
    for pair in ladder.windows(2) {
        assert!(luminance(pair[1]) > luminance(pair[0]), "{pair:?} climbs");
    }
    let inks = [INK, INK_WEAK, INK_FAINT];
    for pair in inks.windows(2) {
        assert!(luminance(pair[1]) < luminance(pair[0]), "{pair:?} descends");
    }
}

/// **Ink is legible on every surface**: primary at 7:1 or better, secondary at
/// 4.5:1, on every rung a word can stand on.
#[test]
fn ink_reads_on_every_surface() {
    for surface in [GROUND, SURFACE, RAISED] {
        assert!(contrast(INK, surface) >= 7.0, "INK on {surface:?}");
        assert!(
            contrast(INK_WEAK, surface) >= 4.5,
            "INK_WEAK on {surface:?}"
        );
    }
}

/// **Soft neon is a bound**: no accent is more than two-thirds saturated, and
/// every one reads on every surface at 4.5:1 or better.
#[test]
fn accents_are_soft_and_legible() {
    for state in STATES {
        let ink = accent(state);
        assert!(saturation(ink) <= 2.0 / 3.0, "{state:?} is soft");
        for surface in [GROUND, SURFACE, RAISED] {
            assert!(contrast(ink, surface) >= 4.5, "{state:?} on {surface:?}");
        }
    }
}

/// **An ink may lean violet but never read as a hue**: under half the
/// saturation of the least saturated accent.
#[test]
fn ink_is_not_a_hue() {
    // Rest wears an ink by design, so it is not one of the hues measured.
    let least = STATES
        .iter()
        .filter(|state| **state != State::Rest)
        .map(|state| saturation(accent(*state)))
        .fold(f64::MAX, f64::min);
    for ink in [INK, INK_WEAK, INK_FAINT] {
        assert!(saturation(ink) < least / 2.0, "{ink:?} is an ink");
    }
    assert!(saturation(QR_INK).abs() < f64::EPSILON, "black has no hue");
}

/// **Six states, six accents, no seventh** — and no two share a hue, so a
/// colour on the glass names exactly one state. Rest wears the weak ink on
/// purpose: nothing happening is not a colour.
#[test]
fn six_states_six_accents() {
    let accents: Vec<Color32> = STATES.iter().map(|state| accent(*state)).collect();
    for (i, a) in accents.iter().enumerate() {
        for b in accents.iter().skip(i + 1) {
            assert_ne!(a, b, "two states share an accent");
        }
    }
    assert_eq!(accent(State::Rest), INK_WEAK);
    assert_eq!(NOTICE, accent(State::Annotation));
}

/// **A tint is the accent with its alpha lowered** — a wash, never a fill.
#[test]
fn a_tint_is_a_wash_of_its_accent() {
    for state in STATES {
        let wash = tint(state);
        assert!(wash.a() < 64, "{state:?}'s tint is a wash: {wash:?}");
        assert!(wash.a() > 0, "{state:?}'s tint is visible");
    }
}

/// **The wire's states read onto the six**, and a word this build does not
/// know is unstyled — never restyled as a state it is not (rung 3).
#[test]
fn the_wire_s_states_read_onto_the_six_and_an_unknown_word_paints_plain() {
    assert_eq!(state_of(&AgentState::Live), Some(State::Inference));
    assert_eq!(state_of(&AgentState::InFlight), Some(State::Working));
    assert_eq!(state_of(&AgentState::Stopped), Some(State::Error));
    assert_eq!(state_of(&AgentState::Quiescent), Some(State::Rest));
    assert_eq!(state_of(&AgentState::Unknown("parked".to_owned())), None);
    assert_eq!(state_ink(&AgentState::Unknown("parked".to_owned())), INK);
    assert_eq!(state_ink(&AgentState::Live), accent(State::Inference));
    assert_eq!(tone_ink(&Tone::Unknown("amber".to_owned())), INK);
    assert_eq!(tone_ink(&Tone::Plain), INK);
    assert_eq!(tone_ink(&Tone::Weak), INK_WEAK);
    assert_eq!(tone_ink(&Tone::Good), accent(State::Rest));
    assert_eq!(tone_ink(&Tone::Bad), accent(State::Error));
    assert_eq!(tone_ink(&Tone::Live), accent(State::Inference));
    assert_eq!(tone_ink(&Tone::InFlight), accent(State::Working));
}

/// **A speaker is told by weight, not hue**: only the operator wears a colour,
/// and it is the brand.
#[test]
fn a_speaker_is_told_by_weight() {
    assert_eq!(speaker(Speaker::Operator), super::BRAND);
    assert_eq!(speaker(Speaker::Model), INK);
    assert_eq!(speaker(Speaker::Peer), INK_WEAK);
    assert_eq!(speaker(Speaker::Ended), INK_FAINT);
}

/// **The symbol's pair is black on white whatever the window is**: a camera
/// reads it, not an operator, and the pair reads at the most a pair can.
#[test]
fn the_symbol_keeps_paper_and_ink() {
    assert_eq!(QR_PAPER, Color32::WHITE);
    assert_eq!(QR_INK, Color32::BLACK);
    assert!((contrast(QR_PAPER, QR_INK) - 21.0).abs() < 1e-9);
}

/// **Dark, with no light face, and no pane boxed**: the ground is the panel,
/// a control wears the hairline (bl-751f), the brand ring is on whatever
/// holds the keyboard, and a boundary between rows is a hairline.
#[test]
fn the_window_is_dark_and_unboxed() {
    let v = visuals();
    assert!(v.dark_mode);
    assert_eq!(v.panel_fill, GROUND);
    assert_eq!(v.window_stroke, egui::Stroke::NONE);
    for rung in [v.widgets.inactive, v.widgets.hovered] {
        assert_eq!(
            rung.bg_stroke,
            egui::Stroke::new(1.0, HAIRLINE),
            "a control wears the hairline"
        );
    }
    for rung in [v.widgets.inactive, v.widgets.hovered, v.widgets.active] {
        assert!(
            rung.expansion.abs() < f32::EPSILON,
            "a control tints, it does not grow"
        );
    }
    // The one stroke left: the ring on whatever holds the keyboard.
    assert_eq!(v.widgets.active.bg_stroke.color, super::BRAND);
    assert_eq!(v.widgets.noninteractive.bg_stroke.color, HAIRLINE);
    assert_eq!(v.selection.stroke.color, super::BRAND);
    assert_eq!(v.selection.bg_fill, tint(State::Working));
    assert_eq!(v.extreme_bg_color, SURFACE);
}

/// **Every glyph an act wears is in the body font** (bl-f251): a control
/// whose icon is a tofu box is a control with no word on it, so the table is
/// asserted against the font the window actually lays it in. **The BUNDLED
/// faces, deliberately**: the system fallback (bl-3956) is for prose an
/// operator types, may be absent on any box, and a control may not lean on it.
#[test]
fn every_act_glyph_has_a_glyph_in_the_body_font() {
    let ctx = egui::Context::default();
    let _ = ctx.run(egui::RawInput::default(), |ctx| {
        let font = egui::FontId::proportional(super::type_scale::BODY);
        for glyph in [
            super::glyph::INTERRUPT,
            super::glyph::NUDGE,
            super::glyph::STOP,
            super::glyph::PLAN,
            super::glyph::PROMPT,
            super::glyph::LEAD,
            super::glyph::SEP,
            super::glyph::MODEL,
            super::glyph::NOTE,
            super::glyph::CALL,
            super::glyph::DONE,
            super::glyph::FAILED,
            super::glyph::OPEN,
            super::glyph::SHUT,
            super::glyph::WORKING,
            super::glyph::ASKING,
            super::glyph::AT_REST,
            super::glyph::STOPPED,
            super::glyph::ELIDED,
            super::glyph::DROP,
            super::glyph::RELOAD,
            super::glyph::CLOSE,
            super::glyph::PIN,
            super::glyph::TRASH,
            super::glyph::GEAR,
            super::glyph::FOLDED,
            super::glyph::UNFOLDED,
            super::glyph::ALERT,
            super::glyph::BALLS,
            super::glyph::AGENTS,
        ] {
            assert!(
                ctx.fonts(|fonts| fonts.has_glyphs(&font, glyph)),
                "{glyph:?} has no glyph"
            );
        }
    });
    assert_eq!(super::worded(super::glyph::STOP, "stop"), "■ stop");
}

/// **The bubbles are the palette read as roles** (DESIGN §4.48 item 2): the
/// operator's the brand at half a tint inside a hairline — fainter than the
/// hover and the selection, so a wash over it still reads — and the model's
/// the ground ladder read inward: the working on the ground inside a
/// hairline, a step on `SURFACE`, a step's card on the ground again, the
/// final prose on the top rung.
#[test]
fn the_bubbles_are_the_palette_and_climb_toward_the_final_prose() {
    let (operator, stroke) = bubble(Bubble::Operator);
    assert_eq!(stroke.color, HAIRLINE);
    // The brand's own hue, at a fraction: each premultiplied byte is the
    // brand's byte at the bubble's alpha.
    let alpha = f32::from(operator.a()) / 255.0;
    for (b, w) in BRAND.to_array().into_iter().zip(operator.to_array()) {
        assert!(
            (f32::from(b) * alpha - f32::from(w)).abs() <= 1.0,
            "{BRAND:?} vs {operator:?}"
        );
    }
    assert!(operator.a() < hover().a() && hover().a() < tint(State::Working).a());
    let (trail, ring) = bubble(Bubble::Trail);
    assert_eq!((trail, ring.color), (GROUND, HAIRLINE));
    let (between, _) = bubble(Bubble::Intermediate);
    let (last, _) = bubble(Bubble::Final);
    assert_eq!((between, last), (SURFACE, RAISED));
    assert_eq!(bubble(Bubble::Step), (SURFACE, egui::Stroke::NONE));
    assert_eq!(bubble(Bubble::Card), (GROUND, egui::Stroke::NONE));
    assert!(luminance(trail) < luminance(between) && luminance(between) < luminance(last));
    assert!(contrast(INK, last) >= 7.0, "ink reads on the top rung");
}

/// The install: the type scale, and what the toolkit holds of the settings.
mod install;
