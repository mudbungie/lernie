//! **A selector's dropup on the glass** (bl-d74b): the cached rows at once,
//! the reload mark until the read answers and the check after, the keys, a
//! pick's envelope, and every way it closes.

use super::doors::click_rule;
use crate::paint_probe::frame::{Window, click, press};
use crate::reply::{Read, Reply};
use crate::test_support::window::{dropped, own, selecting};
use crate::ui::{Model, Selector, theme};
use egui_kittest::kittest::Queryable;

/// Every run one idle frame put on the glass.
fn glass(window: &Window, model: &mut Model) -> Vec<crate::paint_probe::Seen> {
    crate::test_support::window::seen(window, |ctx| crate::ui::render(ctx, model))
}

/// **Whether the provider's door ends in `glyph`, and its run wears it in
/// `ink`** — the glass says the mark inside the door (DESIGN §4.44 item 5),
/// and the run the door is painted from says the mark's own ink.
fn wears(
    model: &Model,
    seen: &[crate::paint_probe::Seen],
    glyph: &str,
    ink: egui::Color32,
) -> bool {
    let run = &crate::ui::status::selectors::chat(model, false)[1];
    let door = format!("{} {glyph}", run.text);
    run.mark == Some((glyph, ink)) && seen.iter().any(|seen| seen.text == door)
}

/// **The cached rows paint before the read answers, under the reload mark in
/// the annotation accent; the answer turns it into the check in the
/// attention accent.**
#[test]
fn the_cached_list_stands_under_the_reload_until_the_answer_lands() {
    let window = Window::new();
    let mut model = selecting();
    click_rule(&window, &mut model, &dropped("housevendor"));
    assert_eq!(
        model.outbox.last().map(|p| p.envelope.clone()),
        Some(crate::verbs::providers("home".to_owned()))
    );
    let seen = glass(&window, &mut model);
    let texts: Vec<&str> = seen.iter().map(|run| run.text.as_str()).collect();
    assert!(texts.contains(&"othervendor"), "{texts:?}");
    assert!(
        texts.contains(&"• housevendor"),
        "the row in force: {texts:?}"
    );
    let annotation = theme::accent(theme::State::Annotation);
    assert!(
        wears(&model, &seen, theme::glyph::RELOAD, annotation),
        "{texts:?}"
    );
    model.absorb(&own().channel, Read::Answer(Reply::Providers(Vec::new())));
    let seen = glass(&window, &mut model);
    let attention = theme::accent(theme::State::Attention);
    assert!(wears(&model, &seen, theme::glyph::DONE, attention));
    assert!(!wears(&model, &seen, theme::glyph::RELOAD, annotation));
    // **The row in force stands though the table has no row for it**
    // (bl-67aa); only a list with no worker to stand on is empty.
    let texts: Vec<&str> = seen.iter().map(|run| run.text.as_str()).collect();
    assert!(texts.contains(&"• housevendor"), "{texts:?}");
    assert!(!texts.contains(&"othervendor"), "{texts:?}");
    // **Under every list of the five stands why a pick sets nothing, and
    // the door to where the workspace's roles are set** (bl-0baf).
    let said: String = texts.join(" ");
    assert!(said.contains("choosing"), "{texts:?}");
    assert!(texts.contains(&super::super::dropup::ROLES), "{texts:?}");
    model.roles = None;
    let seen = glass(&window, &mut model);
    assert!(
        seen.iter()
            .any(|run| run.text == super::super::dropup::NOTHING)
    );
    let mut body = |ctx: &egui::Context| crate::ui::render(ctx, &mut model);
    crate::test_support::window::click(&window, super::super::dropup::ROLES, &mut body);
    assert_eq!(model.dropup, None);
    assert_eq!(model.page(), Some(crate::ui::Page::Roles));
}

/// **↑↓ walk, Enter picks** — and a pick of one chat's setting writes
/// nothing to the workspace's role (bl-0baf): no act is posted and the notice
/// says why. The prompt neither sends nor takes the keys.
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
    assert_eq!(posted, vec![crate::verbs::providers("home".to_owned())]);
    let said = model.notice.as_ref().map(crate::ui::Notice::line);
    let said = said.unwrap_or_default();
    assert!(said.starts_with("effort high was not set"), "{said}");
    assert!(said.ends_with(super::super::dropup::NEEDS), "{said}");
    assert!(model.dropup.is_none());
    assert_eq!(model.draft, "half a thought", "the box sent nothing");
}

/// **A click on a row picks it**, and the row wears the op it spends: a
/// provider's row the models read it opens on, a chat's own setting none.
#[test]
fn a_click_on_a_row_picks_it() {
    let window = Window::new();
    let mut model = selecting();
    click_rule(&window, &mut model, &dropped("options"));
    let mut body = |ctx: &egui::Context| crate::ui::render(ctx, &mut model);
    crate::test_support::window::click(&window, "fast on", &mut body);
    let said = model.notice.as_ref().map(crate::ui::Notice::line);
    assert!(said.is_some_and(|said| said.starts_with("fast on was not set")));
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
    let token = format!("{}{}", crate::ui::act::PREFIX, crate::verbs::MODELS.word);
    assert_eq!(row.author_id(), Some(token.as_str()));
}

/// **Esc closes it, a click elsewhere closes it, and an overlay or the
/// completion menu puts it down.**
#[test]
fn it_closes_on_esc_elsewhere_and_under_what_floats() {
    let window = Window::new();
    let mut model = selecting();
    model.drop_up(Selector::Workspace);
    crate::test_support::window::escape(&window, |ctx| crate::ui::render(ctx, &mut model));
    assert!(model.dropup.is_none(), "Esc");
    model.drop_up(Selector::Workspace);
    glass(&window, &mut model);
    click(&window, egui::pos2(600.0, 200.0), |ctx| {
        crate::ui::render(ctx, &mut model);
    });
    assert!(model.dropup.is_none(), "a click elsewhere");
    model.drop_up(Selector::Workspace);
    model.draft = "/".to_owned();
    glass(&window, &mut model);
    assert!(model.dropup.is_none(), "the menu");
    model.draft.clear();
    model.drop_up(Selector::Workspace);
    model.switching = true;
    glass(&window, &mut model);
    assert!(model.dropup.is_none(), "an overlay");
    model.switching = false;
    model.drop_up(Selector::Workspace);
    model.escape();
    assert!(model.dropup.is_none(), "the ladder's first rung");
}

/// **The waiting count stands at the status bar's right end and the
/// switcher's head** (DESIGN §4.48 item 4), the queue's door in both.
#[test]
fn the_waiting_count_is_the_queue_s_door() {
    let asking = || {
        let mut model = crate::test_support::window::seated();
        model.conversation = None;
        model.roster[0].workspaces[0].attention = 2;
        model
    };
    let mut model = asking();
    crate::test_support::window::click(&Window::new(), "2 waiting", |ctx| {
        crate::ui::render(ctx, &mut model);
    });
    assert!(
        model.showing(crate::ui::Listing::Queue),
        "from the status bar"
    );
    let mut model = Model {
        conversation: crate::test_support::window::seated().conversation,
        ..asking()
    };
    model.switching = true;
    crate::test_support::window::click(&Window::new(), "2 waiting", |ctx| {
        crate::ui::render(ctx, &mut model);
    });
    assert!(
        model.showing(crate::ui::Listing::Queue) && !model.switching,
        "from the switcher"
    );
    let mut down = asking();
    down.roster[0].held = crate::ui::Held::Unheld("no".to_owned());
    assert_eq!(
        super::super::waiting::waiting(&down),
        0,
        "a dead server counts nothing"
    );
}

/// **The list is as wide as its longest row** (bl-8d6d): a long model id
/// stands whole at the desk, never cut with `…` where there is room.
#[test]
fn a_long_model_id_stands_whole_at_the_desk() {
    let long = "house-model-with-a-long-identifier-2026-10-01-preview-extended-context";
    let mut model = selecting();
    model
        .offers
        .insert("housevendor".to_owned(), vec![long.to_owned()]);
    model.drop_up(Selector::Model);
    let window = Window::sized(1400.0, 900.0);
    window.frame(Vec::new(), |ctx| crate::ui::render(ctx, &mut model));
    let seen = glass(&window, &mut model);
    let row = seen
        .iter()
        .find(|run| run.text.starts_with("house-model-with"))
        .expect("the long row is on the glass");
    assert_eq!(row.text, long, "cut: {:?}", row.text);
}

/// **A list opens upward from the status bar's top edge** (DESIGN §4.48
/// item 4), at the desk and at the phone — where its door has folded into
/// `more` and the list stands over that: its rows over the box and none
/// under the bar's top. The keys' hint stands over the rows.
#[test]
fn a_list_stands_on_the_edge_it_opens_from() {
    for (w, h) in [(1400.0, 900.0), (400.0, 800.0)] {
        for (selector, rows) in [
            (Selector::Model, ["• house-model-1", "house-model-2"]),
            (Selector::Priority, ["• fast off", "fast on"]),
        ] {
            let mut model = selecting();
            model.drop_up(selector);
            let window = Window::sized(w, h);
            window.frame(Vec::new(), |ctx| crate::ui::render(ctx, &mut model));
            let seen = glass(&window, &mut model);
            let lowest = |pick: &dyn Fn(&crate::paint_probe::Seen) -> bool| {
                seen.iter()
                    .filter(|run| pick(run))
                    .map(|run| run.laid)
                    .max_by(|a, b| a.min.y.total_cmp(&b.min.y))
            };
            let at = format!("{selector:?} at {w}");
            let rule = lowest(&|run| run.text == crate::cli::version()).expect("the bar");
            let laid: Vec<_> = seen
                .iter()
                .filter(|run| rows.contains(&run.text.as_str()))
                .map(|run| run.laid)
                .collect();
            assert_eq!(laid.len(), 2, "{at}: both rows are on the glass: {seen:?}");
            let foot = laid.iter().map(|row| row.max.y).fold(0.0, f32::max);
            assert!(foot <= rule.min.y + 1.0, "{at}: the rows are above the bar");
            let door = lowest(&|run| run.text == super::super::dropup::ROLES).expect("the door");
            assert!(
                door.max.y <= rule.min.y + 1.0,
                "{at}: the door is above the bar"
            );
            assert!(door.min.y >= foot - 1.0, "{at}: the door is under the rows");
            let hint = lowest(&|run| run.text == super::super::dropup::HINT).expect("the hint");
            assert!(
                hint.max.y <= laid[0].min.y + 1.0,
                "{at}: the keys over the rows"
            );
        }
    }
}

/// **The machine's door opens the machines** (DESIGN §4.44 item 3): the
/// server first, then each client a row names — and its providers' read.
#[test]
fn the_machine_s_door_lists_the_server_and_each_client() {
    let window = Window::new();
    let mut model = selecting();
    let far = crate::test_support::window::provider_on("housevendor", "attic");
    model.providers.get_or_insert_default().push(far);
    click_rule(&window, &mut model, &dropped(crate::ui::machine::SERVER));
    assert_eq!(
        model.dropup.as_ref().map(|open| open.selector),
        Some(Selector::Machine)
    );
    let seen = glass(&window, &mut model);
    let texts: Vec<&str> = seen.iter().map(|run| run.text.as_str()).collect();
    assert!(texts.contains(&"attic"), "{texts:?}");
    assert!(texts.contains(&"• server"), "{texts:?}");
}
