//! The files tab's list: what it groups, what it says in each state, which
//! lines are doors and what each door points the pane at.

use super::{
    GOVERNING, HELD, SERVER, SETTINGS, TOP, WORKSPACE, WORKTREE, elsewhere, grouped, render,
};
use crate::paint_probe::frame::Window;
use crate::reply::files::{FileRow, Files, Listing};
use crate::reply::governing::Governance;
use crate::test_support::window::panes::pane::{browsing, governed};
use crate::test_support::window::{click, pane, seated};
use crate::ui::records::{
    EMPTY_WORKTREE, NO_WORKTREE, NOT_ANSWERED_FILES, TRUNCATED, spine::NOT_ANSWERED_GOVERNING,
};
use crate::ui::{FileAt, Model};
use crate::verbs::Where;

/// What the list paints for `model`.
fn listed(model: &mut Model) -> String {
    pane(|ui| render(ui, model))
}

/// The seated model with the pane open and one worktree answer.
fn answered(listing: Option<Listing>) -> Model {
    let mut model = seated();
    model.pane.open = true;
    model.records.files = Some(Files {
        listing,
        preview: None,
        working_dir: None,
    });
    model
}

/// **The walked rows group under the directory that holds them**, in path
/// order, and a walked directory holding no file is still a directory.
#[test]
fn the_rows_group_under_their_directories() {
    let row = |path: &str, dir: bool| FileRow {
        path: path.to_owned(),
        size: 1,
        dir,
    };
    let dirs = grouped(&[
        row("goal.md", false),
        row("src", true),
        row("src/a.rs", false),
        row("src/empty", true),
    ]);
    let shape: Vec<(String, usize)> = dirs
        .into_iter()
        .map(|(dir, files)| (dir, files.len()))
        .collect();
    assert_eq!(
        shape,
        vec![
            (String::new(), 1),
            ("src".to_owned(), 1),
            ("src/empty".to_owned(), 0)
        ]
    );
}

/// **The answered list paints all three sections whole**: the worktree by
/// directory with each file's size, where the work lands, the cut listing,
/// the governing commit's sentence and its paths, the other lineage, and
/// the workspace's and the server's own.
#[test]
fn the_answered_list_paints_every_file_the_reads_answer() {
    let mut model = browsing();
    let text = listed(&mut model);
    for word in [
        WORKTREE,
        TOP,
        "goal.md",
        "340 B",
        "src/",
        "a.rs",
        "src/sub/",
        "deep.rs",
        &elsewhere("/home/u/elsewhere"),
        TRUNCATED,
        GOVERNING,
        "policy follows config/default, now at bbbbbbbb",
        "workflow.yaml",
        "strict  @abcdef1  2 file(s)",
        "providers.yaml",
        SETTINGS,
        WORKSPACE,
        "brazen",
        SERVER,
        "litany models",
        "cadence",
    ] {
        assert!(text.contains(word), "{word:?}:\n{text}");
    }
    assert!(
        !text.contains("default  @abcdef1"),
        "the followed lineage is the governing item, not a second one:\n{text}"
    );
}

/// **Every empty state is its own sentence**: nobody answered, no worktree
/// stands, the worktree holds nothing, and nobody answered which config
/// governs.
#[test]
fn every_empty_state_is_its_own_sentence() {
    let mut unanswered = seated();
    unanswered.pane.open = true;
    let text = listed(&mut unanswered);
    assert!(text.contains(NOT_ANSWERED_FILES), "{text}");
    assert!(text.contains(NOT_ANSWERED_GOVERNING), "{text}");
    assert!(listed(&mut answered(None)).contains(NO_WORKTREE));
    let empty = Listing {
        rows: Vec::new(),
        truncated: false,
    };
    assert!(listed(&mut answered(Some(empty))).contains(EMPTY_WORKTREE));
    let mut aimless = Model {
        aim: None,
        ..browsing()
    };
    let text = listed(&mut aimless);
    assert!(
        !text.contains(WORKSPACE),
        "no workspace, no file of one:\n{text}"
    );
}

/// **A commit held by diverged lineages lists its paths and offers no
/// door**, and says why once: `config` reads by lineage and this commit is
/// no lineage's tip.
#[test]
fn a_held_commits_paths_are_listed_and_are_not_doors() {
    let mut model = browsing();
    model.lineages = None;
    if let Some(config) = model.records.governing.as_mut() {
        config.governance = Governance::Held { diverged: 2 };
    }
    let text = listed(&mut model);
    assert!(
        text.contains(HELD) && text.contains("workflow.yaml"),
        "{text}"
    );
    let window = Window::new();
    click(&window, "workflow.yaml", |ctx| {
        crate::ui::render(ctx, &mut model);
    });
    assert_eq!(model.pane.file, None, "a word is not a door");
}

/// **Each door points the pane at its file by the read that serves it**: a
/// worktree file by its whole path, a lineage's file by lineage and path,
/// the workspace's own and the server's by their destination.
#[test]
fn each_door_points_the_pane_at_its_file() {
    let cases = [
        ("deep.rs", FileAt::Worktree("src/sub/deep.rs".to_owned())),
        ("workflow.yaml", FileAt::Config(governed())),
        (
            "brazen",
            FileAt::Config(Where::Brazen {
                workspace: "home".to_owned(),
            }),
        ),
        ("cadence", FileAt::Config(Where::Cadence)),
    ];
    for (label, file) in cases {
        let mut model = browsing();
        // One lineage, so one door reads `workflow.yaml`.
        model.lineages = None;
        let window = Window::new();
        click(&window, label, |ctx| crate::ui::render(ctx, &mut model));
        assert_eq!(model.pane.file, Some(file), "{label:?}");
        assert_eq!(model.pane.body, None, "a new file has not answered");
    }
    let mut model = browsing();
    if let Some(config) = model.records.governing.as_mut() {
        config.files.clear();
    }
    let window = Window::new();
    click(&window, "providers.yaml", |ctx| {
        crate::ui::render(ctx, &mut model);
    });
    assert_eq!(
        model.pane.file,
        Some(FileAt::Config(Where::Branch {
            workspace: "home".to_owned(),
            lineage: "strict".to_owned(),
            path: "providers.yaml".to_owned(),
        })),
        "the other lineage's door names the other lineage"
    );
}
