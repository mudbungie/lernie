//! **What a pick on the glass posts** (bl-4a73): the keys and a click each
//! pick a row, and a row wears the ops it spends.

use super::doors::click_rule;
use crate::paint_probe::frame::{Window, press};
use crate::test_support::window::{dropped, selecting};
use crate::ui::Selector;
use egui_kittest::kittest::Queryable;

/// **↑↓ walk, Enter picks** — and a pick of one chat's setting posts that
/// chat's binding, the four in force with the picked one replaced (bl-4a73).
/// The prompt neither sends nor takes the keys.
#[test]
fn the_keys_walk_and_pick() {
    let window = Window::new();
    let mut model = selecting();
    model.draft = "half a thought".to_owned();
    model.drop_up(Selector::Effort);
    window.focus(egui::Id::new(crate::ui::keys::BOX_ID));
    for key in [
        egui::Key::ArrowDown,
        egui::Key::ArrowUp,
        egui::Key::ArrowDown,
        egui::Key::Enter,
    ] {
        window.frame(vec![press(key)], |ctx| crate::ui::render(ctx, &mut model));
    }
    let posted: Vec<_> = model.outbox.iter().map(|p| p.envelope.clone()).collect();
    let mut high = crate::test_support::window::role("worker");
    high.effort = Some("high".to_owned());
    let agent = model.conversation.clone().unwrap_or_default();
    assert_eq!(
        posted,
        vec![
            crate::verbs::providers("home".to_owned()),
            crate::verbs::binding("home".to_owned(), agent, &high)
        ]
    );
    assert!(model.dropup.is_none());
    assert_eq!(model.draft, "half a thought", "the box sent nothing");
}

/// **A click on a row picks it**, and the row wears the ops it spends: a
/// provider's row the models read and the binding, a chat's own setting the
/// binding, and the row that gives a chat's own back the clear.
#[test]
fn a_click_on_a_row_picks_it() {
    let window = Window::new();
    let mut model = selecting();
    click_rule(&window, &mut model, &dropped("options"));
    let mut body = |ctx: &egui::Context| crate::ui::render(ctx, &mut model);
    crate::test_support::window::click(&window, "fast on", &mut body);
    let sent = model.outbox.last().map(|posted| posted.envelope.clone());
    let sent = sent.unwrap_or_default();
    assert_eq!(sent["op"], "binding");
    assert_eq!(sent["priority"], true);
    assert!(model.dropup.is_none());
    let harness = crate::snapshot::seat(
        {
            let mut open = selecting();
            open.drop_up(Selector::Provider);
            open
        },
        1400.0,
        900.0,
    );
    let row = harness
        .query_all_by_label("othervendor")
        .next()
        .expect("the row is on the glass");
    let token = row.author_id().unwrap_or_default().to_owned();
    assert!(token.starts_with(crate::ui::act::PREFIX), "{token}");
    assert!(token.contains(crate::verbs::MODELS.word), "{token}");
    assert!(token.contains(crate::verbs::BINDING), "{token}");
}
