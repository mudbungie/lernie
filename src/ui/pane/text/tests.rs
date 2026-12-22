//! One file's text in the list's place: read-only where the wire takes no
//! write, the editor where it does, and the sentence for what is not there.

use super::{BACK, GONE, NO_BYTES, NOT_READ, READ_ONLY};
use crate::paint_probe::frame::Window;
use crate::test_support::window::panes::pane::{browsing, editing, governed, reading};
use crate::test_support::window::{click, painted};
use crate::ui::config::edit::{NOTHING_TO_WRITE, REVERT, WRITE};
use crate::ui::{Body, FileAt};
use crate::verbs::Where;

/// **A worktree file is plain text under the one sentence that says it
/// cannot be saved**, and offers no save.
#[test]
fn a_worktree_file_is_read_only_and_says_so_once() {
    let mut model = reading();
    let text = painted(&mut model);
    for word in [
        BACK,
        "goal.md",
        READ_ONLY,
        "port the paint probe to the new frame",
    ] {
        assert!(text.contains(word), "{word:?}:\n{text}");
    }
    assert!(
        !text.contains(REVERT),
        "no editor for a file the wire takes no write for"
    );
    assert!(
        !text.contains(crate::ui::pane::files::SETTINGS),
        "the list gave way"
    );
    assert_eq!(text.matches(READ_ONLY).count(), 1);
}

/// **A config file is the editor**: `save` composes the `config` write
/// carrying the whole box at the file's own destination, and `revert` puts
/// the server's text back.
#[test]
fn a_config_file_saves_the_box_and_reverts_to_the_server() {
    let mut model = editing();
    let window = Window::new();
    click(&window, WRITE, |ctx| crate::ui::render(ctx, &mut model));
    let posted = model.outbox.first().expect("one act");
    assert!(posted.act);
    assert_eq!(posted.envelope["op"], "config");
    assert_eq!(posted.envelope["text"], "steps:\n  - worker\n");
    assert_eq!(posted.envelope["target"], governed().target());
    click(&window, REVERT, |ctx| crate::ui::render(ctx, &mut model));
    assert_eq!(
        model.pane.draft.as_ref().map(|draft| draft.text.clone()),
        Some("steps:\n  - worker\n  - review\n".to_owned())
    );
    assert!(painted(&mut model).contains(NOTHING_TO_WRITE));
}

/// **What is not there is said**: a file that has not answered, a path the
/// listing no longer holds, a config file with no bytes yet — which is still
/// a box.
#[test]
fn what_is_not_there_is_a_sentence() {
    let mut waiting = browsing();
    waiting.open_file(FileAt::Worktree("goal.md".to_owned()));
    let text = painted(&mut waiting);
    assert!(
        text.contains(NOT_READ) && !text.contains(READ_ONLY),
        "{text}"
    );
    waiting.pane.body = Some(Body::Preview(None));
    assert!(painted(&mut waiting).contains(GONE));
    let mut empty = browsing();
    empty.open_file(FileAt::Config(Where::Cadence));
    empty.pane.body = Some(Body::Config(String::new()));
    let text = painted(&mut empty);
    assert!(text.contains(NO_BYTES) && text.contains(WRITE), "{text}");
}

/// **The back row puts the list back.**
#[test]
fn the_back_row_puts_the_list_back() {
    let mut model = reading();
    let window = Window::new();
    click(&window, BACK, |ctx| crate::ui::render(ctx, &mut model));
    assert_eq!(model.pane.file, None);
    assert!(painted(&mut model).contains(crate::ui::pane::files::SETTINGS));
}
