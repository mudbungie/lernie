//! **The conversation's pane on its files** (bl-4124): the list answered,
//! one worktree file read, and one config file under an edit.

use super::records::recorded;
use crate::reply::files::{FileRow, Preview};
use crate::ui::{Body, FileAt, Model, PaneTab};
use crate::verbs::Where;

/// One walked file.
fn file(path: &str, size: u64) -> FileRow {
    FileRow {
        path: path.to_owned(),
        size,
        dir: false,
    }
}

/// **The pane open on its files tab, answered**: a worktree with files at
/// its top and under a directory, the governing commit following a lineage,
/// and a second lineage beside it.
pub(crate) fn browsing() -> Model {
    let mut model = recorded();
    model.pane.tab = PaneTab::Files;
    if let Some(listing) = model
        .records
        .files
        .as_mut()
        .and_then(|files| files.listing.as_mut())
    {
        listing.rows.insert(0, file("goal.md", 340));
        listing.rows.push(file("src/sub/deep.rs", 2048));
        listing.rows.push(file("soul.md", 96));
    }
    model
}

/// The config file [`editing`] is pointed at.
pub(crate) fn governed() -> Where {
    Where::Branch {
        workspace: "home".to_owned(),
        lineage: "default".to_owned(),
        path: "workflow.yaml".to_owned(),
    }
}

/// **A worktree file open and answered**: read-only text.
pub(crate) fn reading() -> Model {
    let mut model = browsing();
    model.pane.file = Some(FileAt::Worktree("goal.md".to_owned()));
    model.pane.body = Some(Body::Preview(Some(Preview::Text(
        "# goal\n\nport the paint probe to the new frame\n".to_owned(),
    ))));
    model
}

/// **A config file open, answered and edited**: `save` and `revert` live.
pub(crate) fn editing() -> Model {
    let mut model = browsing();
    let answered = "steps:\n  - worker\n  - review\n";
    model.pane.file = Some(FileAt::Config(governed()));
    model.pane.body = Some(Body::Config(answered.to_owned()));
    model.pane.draft = Some(crate::ui::model::Draft {
        seed: answered.to_owned(),
        text: "steps:\n  - worker\n".to_owned(),
    });
    model
}
