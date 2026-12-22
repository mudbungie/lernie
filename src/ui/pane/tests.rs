//! The pane on the glass: its handle in the column's head, its two tabs,
//! its fold, and the chord.

use super::{HANDLE, handle_words, render};
use crate::paint_probe::frame::Window;
use crate::test_support::window::panes::pane::browsing;
use crate::test_support::window::{click, painted, pane, recorded, seated};
use crate::ui::{Model, PaneTab, theme};

/// **The handle stands while a conversation is selected, says which way it
/// goes, and is the pane's one way in from the glass.**
#[test]
fn the_handle_opens_the_pane_on_its_files_and_says_which_way_it_goes() {
    let mut adrift = Model {
        conversation: None,
        ..seated()
    };
    assert!(
        !painted(&mut adrift).contains(HANDLE),
        "no subject, no handle"
    );
    let mut model = seated();
    let shut = handle_words(false);
    assert_eq!(shut, format!("{} {HANDLE}", theme::glyph::SHUT));
    assert!(painted(&mut model).contains(&shut));
    let window = Window::new();
    click(&window, &shut, |ctx| crate::ui::render(ctx, &mut model));
    assert!(model.pane.open && model.pane.tab == PaneTab::Files);
    let text = painted(&mut model);
    assert!(text.contains(&handle_words(true)), "{text}");
    assert!(text.contains(crate::ui::pane::files::WORKTREE), "{text}");
    click(&window, &handle_words(true), |ctx| {
        crate::ui::render(ctx, &mut model);
    });
    assert!(!model.pane.open, "the same door collapses it");
}

/// **A tab's door shows that tab, and the fold at the head's end collapses
/// the pane.**
#[test]
fn a_tab_shows_its_body_and_the_fold_collapses_the_pane() {
    let mut model = browsing();
    let window = Window::new();
    click(&window, PaneTab::Activity.word(), |ctx| {
        crate::ui::render(ctx, &mut model);
    });
    assert_eq!(model.pane.tab, PaneTab::Activity);
    let text = painted(&mut model);
    assert!(text.contains(crate::ui::records::STEPS_HEAD), "{text}");
    assert!(!text.contains(crate::ui::pane::files::WORKTREE), "{text}");
    click(&window, theme::glyph::OPEN, |ctx| {
        crate::ui::render(ctx, &mut model);
    });
    assert!(!model.pane.open);
}

/// A pane that is not open on a conversation paints nothing and says so.
#[test]
fn a_collapsed_pane_paints_nothing_and_reports_it() {
    let mut model = seated();
    let mut stood = true;
    let text = pane(|ui| stood = render(ui, &mut model));
    assert!(!stood && !text.contains(PaneTab::Files.word()), "{text}");
}

/// **Ctrl+. is the handle** (`crate::ui::keys`): one act, two doors.
#[test]
fn the_chord_is_the_handle() {
    let mut model = recorded();
    let window = Window::new();
    window.frame(
        vec![egui::Event::Key {
            key: egui::Key::Period,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: egui::Modifiers::COMMAND,
        }],
        |ctx| crate::ui::render(ctx, &mut model),
    );
    assert!(!model.pane.open);
    assert_eq!(
        crate::ui::keys::chord_for(crate::ui::keys::Act::Pane),
        "Ctrl+."
    );
}
