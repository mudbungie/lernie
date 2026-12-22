//! The pane between frames: the handle's act, the tab a door opens it on,
//! the one file it reads, and the answer filed only for that file.

use crate::reply::files::{Files, Preview};
use crate::reply::{Read, Reply};
use crate::test_support::window::panes::pane::{browsing, governed, reading};
use crate::test_support::window::{own, seated};
use crate::ui::{Body, FileAt, Model, PaneTab, Tuning};
use crate::verbs::Where;

/// A `files` answer carrying `preview`.
fn answered(preview: Option<Preview>) -> Read {
    Read::Answer(Reply::Files(Files {
        listing: None,
        preview,
        working_dir: None,
    }))
}

/// **The handle opens it where it was and collapses it**, and a selection
/// does not: the pane is the operator's layout, its answers the subject's.
#[test]
fn the_handle_opens_and_collapses_and_a_selection_keeps_it() {
    let mut model = seated();
    assert!(!model.recording() && !model.pane_floats());
    model.toggle_pane();
    assert!(model.recording() && model.pane.tab == PaneTab::Files);
    assert!(model.pane_floats(), "no room was read, so it floats");
    model.toggle_pane();
    assert!(!model.pane.open);
    let mut model = reading();
    model.select("20260830T051200Z-zzzz");
    assert!(model.pane.open, "the pane stays where it was put");
    assert_eq!(model.pane.file, None, "its file went with the subject");
    assert_eq!(model.pane.body, None);
}

/// **Opening it puts nothing else down**: floating it waits under whatever
/// covers, and Esc reaches it once that is gone; beside the column Esc
/// leaves it alone.
#[test]
fn opening_it_puts_nothing_down_and_esc_reaches_it_only_floating() {
    let mut model = Model {
        tuning: Some(Tuning::Rows),
        ..seated()
    };
    model.show_pane(PaneTab::Activity);
    assert!(model.tuning.is_some() && model.pane_floats());
    assert_eq!(model.pane.tab, PaneTab::Activity);
    model.escape();
    assert!(model.tuning.is_none() && model.pane.open, "the cover first");
    model.escape();
    assert!(!model.pane.open, "then the floating pane");
    let mut beside = Model {
        tuning: Some(Tuning::Rows),
        ..seated()
    };
    beside.housed(1);
    beside.toggle_pane();
    assert!(beside.tuning.is_some() && beside.recording());
    assert!(!beside.pane_floats());
    beside.uncover();
    assert!(beside.recording(), "a pane beside the column is no cover");
}

/// **The file read stands on the files tab of an open pane**, on the file
/// it is pointed at, and the way back takes the file and its box together.
#[test]
fn the_file_read_stands_on_the_file_the_files_tab_is_pointed_at() {
    let mut model = browsing();
    assert_eq!(model.reading(), None, "no file, no read");
    let file = FileAt::Worktree("goal.md".to_owned());
    model.open_file(file.clone());
    assert_eq!(model.reading(), Some(file.clone()));
    assert_eq!(crate::state::Standing::of(&model).file, Some(file));
    model.pane.tab = PaneTab::Activity;
    assert_eq!(model.reading(), None, "the other tab reads no file");
    model.pane.tab = PaneTab::Files;
    model.pane.open = false;
    assert_eq!(model.reading(), None, "a collapsed pane reads nothing");
    model.close_file();
    assert_eq!(
        (model.pane.file.clone(), model.pane.draft.clone()),
        (None, None)
    );
}

/// **An answer is filed for the file it was asked about and no other**: a
/// preview or its absence, a config file's text — and a refusal is the bar's.
#[test]
fn an_answer_is_filed_only_for_the_file_the_pane_is_on() {
    let channel = own().channel;
    let goal = FileAt::Worktree("goal.md".to_owned());
    let mut model = browsing();
    model.open_file(goal.clone());
    let stale = FileAt::Worktree("soul.md".to_owned());
    model.filed(
        &channel,
        &stale,
        answered(Some(Preview::Text("no".to_owned()))),
    );
    assert_eq!(model.pane.body, None, "another file's answer is dropped");
    model.filed(
        &channel,
        &goal,
        answered(Some(Preview::Text("yes".to_owned()))),
    );
    assert_eq!(
        model.pane.body,
        Some(Body::Preview(Some(Preview::Text("yes".to_owned()))))
    );
    model.filed(&channel, &goal, answered(None));
    assert_eq!(model.pane.body, Some(Body::Preview(None)));
    let config = FileAt::Config(governed());
    model.open_file(config.clone());
    let held = crate::reply::config::Config {
        text: "steps: []\n".to_owned(),
        settings: Vec::new(),
    };
    model.filed(&channel, &config, Read::Answer(Reply::Config(held)));
    assert_eq!(
        model.pane.body,
        Some(Body::Config("steps: []\n".to_owned()))
    );
    assert_eq!(
        model.config, None,
        "the config page's answer is not this one"
    );
    model.filed(
        &channel,
        &config,
        Read::Refusal("no such lineage".to_owned()),
    );
    assert!(model.notice.is_some(), "a refusal is the bar's");
}

/// The words on the glass: each tab's, and what a file is called.
#[test]
fn the_tabs_and_the_files_are_called_what_they_are() {
    assert_eq!(PaneTab::ALL.map(PaneTab::word), ["files", "activity"]);
    assert_eq!(FileAt::Worktree("src/a.rs".to_owned()).label(), "src/a.rs");
    assert_eq!(FileAt::Config(Where::Cadence).label(), "cadence");
}
