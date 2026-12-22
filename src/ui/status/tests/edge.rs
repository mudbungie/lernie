//! **The divider stands on the left pane's right edge** (bl-0baf): the
//! workspace left of it, cut to the pane's width, the chat's controls right
//! of it — and as the edge moves the controls fold, no door changing its id
//! under the keyboard that is on it.

use super::doors::click_rule;
use crate::paint_probe::frame::{Window, press};
use crate::test_support::window::{dropped, selecting};
use crate::ui::{Model, Selector};

/// Every run two settled frames put on a window `w` wide.
fn glass(model: &mut Model, w: f32) -> Vec<crate::paint_probe::Seen> {
    let window = Window::sized(w, 800.0);
    window.frame(Vec::new(), |ctx| crate::ui::render(ctx, model));
    crate::test_support::window::seen(&window, |ctx| crate::ui::render(ctx, model))
}

/// The lowest run whose words start with `words`: the status bar's.
pub(super) fn on_the_bar(seen: &[crate::paint_probe::Seen], words: &str) -> egui::Rect {
    seen.iter()
        .filter(|run| run.text.starts_with(words))
        .map(|run| run.laid)
        .max_by(|a, b| a.min.y.total_cmp(&b.min.y))
        .unwrap_or_else(|| panic!("{words:?} is on the bar: {seen:?}"))
}

/// **Shut or pinned open, at the desk and at the phone, the workspace ends
/// left of the pane's edge and the chat's first control begins right of
/// it** — the same distance right of it every time, which is the divider's.
#[test]
fn the_workspace_is_left_of_the_pane_s_edge_and_the_chat_right_of_it() {
    let mut gaps = Vec::new();
    for (w, pinned) in [
        (1400.0, false),
        (1400.0, true),
        (400.0, false),
        (400.0, true),
    ] {
        let mut model = selecting();
        model.roster[0].workspaces[0].workspace = "a-workspace-with-a-long-name".to_owned();
        model.aim = model.aim.map(|aim| crate::ui::Aim {
            address: "a-workspace-with-a-long-name".to_owned(),
            ..aim
        });
        model.bar.pinned = pinned;
        let seen = glass(&mut model, w);
        let (shut, open) = crate::ui::bar::drag::shown(&model.settings, w, 0.0);
        let edge = if pinned { open } else { shut };
        let workspace = on_the_bar(&seen, "a");
        assert!(
            workspace.max.x <= edge,
            "{w} {pinned}: {workspace:?} past {edge}"
        );
        let cut = seen
            .iter()
            .any(|run| run.text == dropped("a-workspace-with-a-long-name"));
        assert_eq!(
            cut,
            pinned && w > 1000.0,
            "{w} {pinned}: whole only where it fits"
        );
        let chat = on_the_bar(&seen, "server");
        assert!(chat.min.x > edge, "{w} {pinned}: {chat:?} left of {edge}");
        gaps.push(chat.min.x - edge);
    }
    assert!(
        gaps.windows(2).all(|pair| (pair[0] - pair[1]).abs() < 0.5),
        "the chat begins one gap right of the edge, wherever the edge is: {gaps:?}"
    );
}

/// **At the phone the trailing controls fold into `more`**, whose list says
/// every one of the five whole; a pick there opens that control's own list,
/// standing over `more`.
#[test]
fn more_lists_the_five_and_opens_the_one_picked() {
    let window = Window::sized(400.0, 800.0);
    let mut model = selecting();
    click_rule(&window, &mut model, &dropped(Selector::More.name()));
    assert_eq!(
        model.dropup.as_ref().map(|open| open.selector),
        Some(Selector::More)
    );
    let mut body = |ctx: &egui::Context| crate::ui::render(ctx, &mut model);
    let seen = crate::test_support::window::seen(&window, &mut body);
    for row in [
        "server",
        "housevendor",
        "house-model-1",
        "effort medium",
        "options",
    ] {
        assert!(seen.iter().any(|run| run.text == row), "{row}: {seen:?}");
    }
    crate::test_support::window::click(&window, "effort medium", &mut body);
    assert_eq!(
        model.dropup.as_ref().map(|open| open.selector),
        Some(Selector::Effort)
    );
    let mut body = |ctx: &egui::Context| crate::ui::render(ctx, &mut model);
    let seen = crate::test_support::window::seen(&window, &mut body);
    let more = on_the_bar(&seen, "more");
    let row = on_the_bar(&seen, "• medium");
    assert!(row.max.y <= more.min.y, "the list stands over the bar");
    assert!(
        row.max.x > more.min.x - 40.0,
        "and over `more`: {row:?} vs {more:?}"
    );
}

/// **A door keeps the keyboard while the pane's edge moves under it**: Tab
/// to `more` at the phone, pin the bar open — a control beside it folds
/// away — and `more` still holds the keyboard, and Enter still opens it.
#[test]
fn a_door_keeps_the_keyboard_as_the_controls_fold() {
    let window = Window::sized(400.0, 800.0);
    let mut model = selecting();
    let frame = |model: &mut Model, events: Vec<egui::Event>| {
        window.frame(events, |ctx| crate::ui::render(ctx, model))
    };
    frame(&mut model, Vec::new());
    window.focus(egui::Id::new(crate::ui::keys::BOX_ID));
    let mut held = None;
    for _ in 0..12 {
        frame(&mut model, vec![press(egui::Key::Tab)]);
        frame(&mut model, vec![press(egui::Key::Enter)]);
        if model
            .dropup
            .as_ref()
            .is_some_and(|open| open.selector == Selector::More)
        {
            held = window.focused();
            break;
        }
        model.dropup = None;
        model.uncover();
    }
    let held = held.expect("a Tab reaches `more`");
    model.dropup = None;
    let before = crate::paint_probe::seen_of(&frame(&mut model, Vec::new()));
    assert!(before.iter().any(|run| run.text.starts_with("housev")));
    model.bar.pinned = true;
    frame(&mut model, Vec::new());
    let seen = crate::paint_probe::seen_of(&frame(&mut model, Vec::new()));
    assert!(
        !seen.iter().any(|run| run.text.starts_with("housev")),
        "a control beside it folded away: {seen:?}"
    );
    assert_eq!(window.focused(), Some(held), "the keyboard is where it was");
    frame(&mut model, vec![press(egui::Key::Enter)]);
    assert_eq!(
        model.dropup.as_ref().map(|open| open.selector),
        Some(Selector::More),
        "and on the same door"
    );
}

/// **A server that will not dial says so whole at every width**: beside the
/// controls where they stay whole with it, and on its own lines above the
/// line where they would not — the line under it keeping its controls.
#[test]
fn the_dial_sentence_stands_above_a_line_too_short_for_it() {
    for w in [1400.0, 400.0] {
        let mut model = selecting();
        model.roster[0].held = crate::ui::Held::Unheld("nothing provisioned".to_owned());
        let seen = glass(&mut model, w);
        let ink = crate::ui::theme::accent(crate::ui::theme::State::Error);
        let said: Vec<_> = seen.iter().filter(|run| run.ink == ink).collect();
        let read: String = said.iter().map(|run| run.text.as_str()).collect();
        assert!(read.contains("provisioned"), "at {w}: {read}");
        let line = on_the_bar(&seen, "home");
        let above = said.iter().all(|run| run.laid.max.y <= line.min.y + 1.0);
        assert_eq!(above, w < 1000.0, "at {w}: {said:?} vs {line:?}");
    }
}

/// **While a list stands the pane's edge holds still**: shut, a pointer
/// walking the list over the bar's span does not slide it open; open, it
/// stays open past its linger though the pointer has left — and once the
/// list is put down the pointer is heard again.
#[test]
fn the_edge_holds_still_while_a_list_stands() {
    let ctx = egui::Context::default();
    let frame = |model: &mut Model, time: f64, at: egui::Pos2| {
        let mut input = crate::paint_probe::frame::screen_sized(1400.0, 900.0);
        input.time = Some(time);
        input.events = vec![egui::Event::PointerMoved(at)];
        drop(ctx.run(input, |ctx| crate::ui::render(ctx, model)));
    };
    let (inside, outside) = (egui::pos2(20.0, 400.0), egui::pos2(900.0, 400.0));
    let mut model = selecting();
    frame(&mut model, 1.0, outside);
    model.drop_up(Selector::Workspace);
    frame(&mut model, 2.0, inside);
    assert_eq!(
        model.bar.left_at, None,
        "shut, it stays shut under the list"
    );
    model.close_dropup();
    frame(&mut model, 3.0, inside);
    assert_eq!(model.bar.left_at, Some(3.0), "the pointer is heard again");
    model.drop_up(Selector::Workspace);
    frame(&mut model, 60.0, outside);
    assert_eq!(
        model.bar.left_at,
        Some(60.0),
        "open, it stays open under the list"
    );
    model.close_dropup();
    frame(&mut model, 120.0, outside);
    assert_eq!(
        model.bar.left_at, None,
        "and lingers out once the list is down"
    );
}
