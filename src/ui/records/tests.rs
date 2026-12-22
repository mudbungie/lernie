//! What the activity tab says, in every state each half can be in — and the
//! sentences computed beside the paint, read as values.

use super::{
    NO_STEPS, NOT_ANSWERED_STEPS, STEPS_HEAD, WORD, auth, headline, orphaned, previewed,
    provenance, render, wounded,
};
use crate::paint_probe::frame::Window;
use crate::reply::files::Preview;
use crate::reply::steps::Steps;
use crate::test_support::window::{pane, recorded, seated, seen, step};
use crate::ui::{Model, theme};

/// A closed pane paints nothing and says so, which is what lets the shell put
/// the conversation back where it was.
#[test]
fn a_shut_pane_paints_nothing_and_reports_it() {
    let mut model = seated();
    let mut stood = true;
    let painted = pane(|ui| stood = render(ui, &mut model));
    assert!(!stood, "a shut pane reports that it painted nothing");
    assert!(!painted.contains(STEPS_HEAD), "{painted}");
}

/// **The answered tab paints the steps whole**: each row's headline and
/// provenance, the orphan banner, the wound and the sign-in.
#[test]
fn the_answered_tab_paints_the_steps_whole() {
    let mut model = recorded();
    let painted = pane(|ui| {
        render(ui, &mut model);
    });
    for word in [
        "001  complete — 99 tokens",
        "2026-08-30T05:12Z to 2026-08-30T05:14Z  at abcdef1",
        "002  failed — 99 tokens, 2 attempts",
        "an orphaned mail tail — driver died",
        "wound: refused — no bytes",
        "a sign-in is wanted on housevendor",
    ] {
        assert!(painted.contains(word), "{word:?}:\n{painted}");
    }
}

/// **The empty states are different sentences.** A conversation nobody has
/// been answered about is not one whose loop did nothing.
#[test]
fn every_empty_state_is_its_own_sentence() {
    let mut unanswered = Model {
        pane: crate::ui::Pane {
            open: true,
            ..Default::default()
        },
        ..seated()
    };
    let mut quiet = unanswered.clone();
    quiet.records.steps = Some(Steps {
        rows: Vec::new(),
        orphan: crate::reply::steps::NONE.to_owned(),
        orphan_reason: None,
    });
    for (model, expected) in [
        (&mut unanswered, NOT_ANSWERED_STEPS),
        (&mut quiet, NO_STEPS),
    ] {
        let painted = pane(|ui| {
            render(ui, model);
        });
        assert!(
            painted.lines().any(|line| line == expected),
            "{expected:?}:\n{painted}"
        );
    }
}

/// A bounded preview is said in each of its four classes, the rung-3 word
/// included, in the sentence [`previewed`] computes.
#[test]
fn a_preview_is_said_in_each_of_its_four_classes() {
    assert_eq!(previewed(&Preview::Text("body".to_owned())), "body");
    assert_eq!(
        previewed(&Preview::Truncated {
            text: "head".to_owned(),
            size: 999
        }),
        "head\n… 999 bytes in all"
    );
    assert_eq!(previewed(&Preview::Binary { size: 4 }), "binary — 4 bytes");
    let said = previewed(&Preview::Unknown("hologram".to_owned()));
    assert!(said.contains("hologram"), "{said}");
}

/// Escape puts a floating pane down and nothing else (`crate::ui::overlay`).
#[test]
fn the_done_control_closes_the_pane() {
    let mut model = recorded();
    model.escape();
    assert!(!model.recording());
    assert!(model.records.steps.is_some(), "the answers stay");
}

/// **The sentences, as values** — the quiet arms that paint nothing, and the
/// halves a full row does not exercise.
#[test]
fn the_quiet_rows_say_nothing_and_the_half_absences_read_right() {
    let quiet = step("001");
    assert_eq!(wounded(&quiet), None, "no wound, no badge");
    assert_eq!(auth(&quiet), None, "no sign-in wanted");
    let mut wordless = step("001");
    wordless.wound = "output_limit".to_owned();
    wordless.wound_reason = None;
    assert_eq!(wounded(&wordless), Some("wound: output_limit".to_owned()));
    let mut unrouted = step("001");
    unrouted.wound = crate::reply::steps::REFUSED.to_owned();
    assert_eq!(auth(&unrouted), Some("a sign-in is wanted".to_owned()));
    let mut half = step("001");
    half.started_at = None;
    assert_eq!(
        provenance(&half),
        Some("at abcdef1".to_owned()),
        "one timestamp is no span"
    );
    half.commit = None;
    assert_eq!(provenance(&half), None, "nothing recorded, no line");
    assert_eq!(headline(&step("001")), "001  complete — 99 tokens");
    let unorphaned = Steps {
        rows: Vec::new(),
        orphan: crate::reply::steps::NONE.to_owned(),
        orphan_reason: None,
    };
    assert_eq!(orphaned(&unorphaned), None);
    let mute = Steps {
        orphan: "tool_window".to_owned(),
        ..unorphaned
    };
    assert_eq!(
        orphaned(&mute),
        Some("an orphaned tool_window tail".to_owned())
    );
}

/// **The open control leads the composer's second row**, tagged with the two
/// reads it stands up — and opening it is a model act, not a gesture.
#[test]
fn the_open_control_stands_the_pane_up_from_the_composer() {
    let mut model = seated();
    assert!(crate::ui::slash::fire(&mut model, WORD, ""));
    assert!(model.recording(), "the pane is up");
    assert!(model.outbox.is_empty(), "a look composes nothing");
}

/// **The tab's anatomy is on the glass** (`docs/STYLE.md` §5): every half
/// opens with its own word in weak ink.
///
/// It reads the runs and their ink rather than the layout, because the word
/// that divides two halves is a claim about hierarchy and hierarchy here is
/// spelled in ink: a section word in body ink would read as a fact.
#[test]
fn every_half_opens_with_its_word_in_weak_ink() {
    let mut model = recorded();
    let window = Window::new();
    let runs = seen(&window, |ctx| {
        egui::CentralPanel::default().show(ctx, |ui| {
            render(ui, &mut model);
        });
    });
    let read = |word: &str| {
        runs.iter()
            .find(|run| run.text == word)
            .unwrap_or_else(|| panic!("{word:?} is not on the glass"))
            .clone()
    };
    for word in [
        super::header::HEAD,
        super::STEPS_HEAD,
        super::spine::GOVERNING_HEAD,
        super::spine::SPINE_HEAD,
        super::mail::HEAD,
    ] {
        assert_eq!(read(word).ink, theme::INK_WEAK, "{word:?}");
    }
}
