//! **The line degrades and never overflows** (bl-0baf): the plan in a room
//! of every width, and the whole window at the matrix's three.

use super::super::diagnostics::diagnostics;
use super::super::{CAP, elide, plan, width};
use crate::test_support::window::{dropped, selecting};
use crate::ui::{Model, theme};

/// **The line degrades and never overflows**: in plenty of room every
/// control stands whole beside every fact; with less the facts drop from the
/// right; then the labels shorten, each cut to the cap; then the trailing
/// controls fold into `more`, down to `more` alone — and a narrower room
/// never shows more than a wider one.
#[test]
fn the_controls_degrade_as_the_room_runs_out() {
    let mut model = selecting();
    if let Some(worker) = model.roles.iter_mut().flatten().next() {
        worker.model = "house-model-with-a-long-identifier".to_owned();
    }
    let window = crate::paint_probe::frame::Window::new();
    let whole = super::super::selectors::chat(&model, false);
    let short = super::super::selectors::chat(&model, true);
    let more = super::super::selectors::more(&model);
    let facts = diagnostics(&model);
    let mut seen = Vec::new();
    window.frame(Vec::new(), |ctx| {
        egui::CentralPanel::default().show(ctx, |ui| {
            for room in (0..150).map(|n| f32::from(u16::try_from(n * 10).unwrap_or(0))) {
                seen.push(plan(ui, (&whole, &short, &more), &facts, 40.0, room));
            }
            let cut = elide(ui, "a long workspace name", 40.0);
            assert!(cut.ends_with(theme::glyph::ELIDED) && width(ui, &cut) <= 40.0);
            assert_eq!(elide(ui, "wide", 10_000.0), "wide");
            for laid in &seen {
                let capped = laid.words.iter().all(|said| width(ui, said) <= CAP);
                assert!(capped || !laid.folded && laid.words.len() == whole.len());
            }
        });
    });
    let first = seen.first().expect("a plan");
    assert!(first.folded && first.words.is_empty(), "{first:?}");
    let last = seen.last().expect("a plan");
    let said: Vec<String> = whole.iter().map(|run| run.text.clone()).collect();
    assert_eq!(
        (last.words.clone(), last.folded, last.facts),
        (said, false, facts.len())
    );
    let rank = |laid: &super::super::Plan| (!laid.folded, laid.words.len(), laid.facts);
    assert!(seen.windows(2).all(|pair| rank(&pair[0]) <= rank(&pair[1])));
    assert!(
        seen.iter()
            .any(|laid| !laid.folded && laid.words.get(3).is_some_and(|w| w == "medium")),
        "the labels shorten before anything folds"
    );
    assert!(seen.iter().any(|laid| laid.folded && laid.words.len() == 2));
    assert!(
        seen.iter()
            .all(|laid| laid.facts == 0 || laid.words == last.words)
    );
}

/// **The line at the matrix's three widths**: at the desk every control
/// stands whole beside every fact; narrower the facts go and the labels
/// shorten; at the phone the trailing controls fold into `more` — and at no
/// width does a run stand past the window's edge.
#[test]
fn the_line_at_the_three_widths() {
    let mut model = selecting();
    let mut own = crate::test_support::window::panes::records::own_row();
    own.context = Some(crate::reply::agent::Fullness {
        model: "m".to_owned(),
        prompt_tokens: 1,
        window: 2,
        percent: 50,
    });
    model.records.agent = Some(own);
    let on = |width: f32, model: &Model| -> Vec<String> {
        let window = crate::paint_probe::frame::Window::sized(width, 800.0);
        let mut model = model.clone();
        let mut body = |ctx: &egui::Context| crate::ui::render(ctx, &mut model);
        window.frame(Vec::new(), &mut body);
        let seen = crate::test_support::window::seen(&window, &mut body);
        for run in &seen {
            assert!(run.laid.max.x <= width + 0.5, "{:?} at {width}", run.text);
        }
        seen.into_iter().map(|run| run.text).collect()
    };
    let more = dropped(crate::ui::Selector::More.name());
    let desk = on(1400.0, &model);
    for word in [
        &dropped("server"),
        &dropped("housevendor"),
        &dropped("house-model-1"),
        &dropped("effort medium"),
        &dropped("options"),
        "context 50%",
    ] {
        assert!(
            desk.contains(&word.to_owned()),
            "{word:?} at the desk: {desk:?}"
        );
    }
    assert!(!desk.contains(&more), "{desk:?}");
    let narrow = on(560.0, &model);
    assert!(!narrow.contains(&"context 50%".to_owned()), "{narrow:?}");
    assert!(narrow.contains(&dropped("server")), "{narrow:?}");
    let phone = on(400.0, &model);
    assert!(phone.contains(&more), "{phone:?}");
    assert!(!phone.contains(&dropped("options")), "{phone:?}");
}
