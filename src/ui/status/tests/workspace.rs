//! **The workspace's selector** (bl-0baf): the one place on the glass a
//! workspace is chosen — its list over the status bar's left end, a pick
//! that aims, `+ new workspace` that founds, and the gear beside each
//! workspace that opens its settings.

use super::doors::click_rule;
use super::edge::on_the_bar;
use crate::paint_probe::frame::Window;
use crate::test_support::window::{dropped, seated, selecting};
use crate::ui::Selector;

/// **A click opens the workspace's list upward from the status bar** — every
/// workspace and `+ new workspace`, above the bar — and posts the read that
/// refreshes it; a pick aims, and a second click closes.
#[test]
fn a_click_opens_the_list_above_the_bar_and_a_pick_aims() {
    let window = Window::new();
    let mut model = seated();
    model.roster[0]
        .workspaces
        .push(crate::test_support::window::workspace("annex"));
    click_rule(&window, &mut model, &dropped("home"));
    assert_eq!(
        model.dropup.as_ref().map(|o| o.selector),
        Some(Selector::Workspace)
    );
    assert_eq!(
        model.outbox.last().map(|p| p.envelope.clone()),
        Some(crate::verbs::workspaces())
    );
    let seen = crate::test_support::window::seen(&window, |ctx| crate::ui::render(ctx, &mut model));
    let door = on_the_bar(&seen, "home ");
    let found = crate::ui::roster::server::FOUND;
    for row in ["annex", found] {
        let run = on_the_bar(&seen, row);
        assert!(run.max.y <= door.min.y, "{row:?} stands above the bar");
    }
    let mut body = |ctx: &egui::Context| crate::ui::render(ctx, &mut model);
    crate::test_support::window::click(&window, "annex", &mut body);
    assert_eq!(
        model.aim.as_ref().map(|aim| aim.address.as_str()),
        Some("annex")
    );
    assert!(model.dropup.is_none(), "a pick closes it");
    click_rule(&window, &mut model, &dropped("annex"));
    assert!(model.dropup.is_some());
    let reloading = format!("annex {}", crate::ui::theme::glyph::RELOAD);
    click_rule(&window, &mut model, &reloading);
    assert!(model.dropup.is_none(), "a second click closes it");
}

/// **`+ new workspace` is on the list** under the default server (bl-673e):
/// a pick begins the founding, the box asking for `<name> <goal>`.
#[test]
fn new_workspace_on_the_list_begins_the_founding() {
    let window = Window::new();
    let mut model = seated();
    click_rule(&window, &mut model, &dropped("home"));
    let mut body = |ctx: &egui::Context| crate::ui::render(ctx, &mut model);
    let found = crate::ui::roster::server::FOUND;
    crate::test_support::window::click(&window, found, &mut body);
    assert_eq!(model.founding.as_deref(), Some(crate::seat::OWN));
    assert_eq!(model.conversation, None);
    let mut unheld = seated();
    unheld.roster[0].held = crate::ui::Held::Unheld("no".to_owned());
    unheld.drop_up(Selector::Workspace);
    assert!(
        !unheld.choices().iter().any(|choice| choice.text == found),
        "a server that will not dial founds nothing"
    );
}

/// **With nothing aimed the selector says `workspace`**, in weak ink, and is
/// still the door to the list.
#[test]
fn with_nothing_aimed_the_selector_names_itself() {
    let run = super::super::selectors::workspace(&crate::ui::Model::default());
    assert_eq!(run.text, super::super::selectors::NO_WORKSPACE);
    assert_eq!(run.ink, crate::ui::theme::INK_WEAK);
    assert_eq!(
        run.door,
        Some(super::super::Door::Drop(Selector::Workspace))
    );
}

/// **The gear beside a workspace opens that workspace's settings**: a click
/// on it aims the window there and stands the Workspace pages, and is never
/// the row's own click.
#[test]
fn a_click_on_a_workspace_s_gear_opens_its_settings() {
    let window = Window::new();
    let mut model = selecting();
    model.roster[0]
        .workspaces
        .push(crate::test_support::window::workspace("annex"));
    click_rule(&window, &mut model, &dropped("home"));
    let mut body = |ctx: &egui::Context| crate::ui::render(ctx, &mut model);
    window.frame(Vec::new(), &mut body);
    let seen = crate::paint_probe::seen_of(&window.frame(Vec::new(), &mut body));
    // The bar's head wears the preferences' gear; the list's stand under it.
    let head = seen
        .iter()
        .filter(|run| run.text == crate::ui::theme::glyph::GEAR)
        .map(|run| run.laid.max.y)
        .fold(f32::INFINITY, f32::min);
    let gears: Vec<_> = seen
        .iter()
        .filter(|run| run.text == crate::ui::theme::glyph::GEAR && run.laid.min.y > head)
        .collect();
    assert_eq!(
        gears.len(),
        2,
        "one beside each workspace, none beside a door"
    );
    let annex = on_the_bar(&seen, "annex");
    let gear = gears
        .iter()
        .find(|gear| (gear.laid.center().y - annex.center().y).abs() < 6.0)
        .expect("annex's gear stands on its row");
    crate::paint_probe::frame::click(&window, gear.shown.center(), &mut body);
    assert_eq!(model.dropup, None);
    assert_eq!(
        model.aim.as_ref().map(|aim| aim.address.as_str()),
        Some("annex")
    );
    assert_eq!(model.page(), Some(crate::ui::Page::Roles));
}
