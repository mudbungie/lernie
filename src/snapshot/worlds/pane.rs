//! **The conversation's pane on its files tab** (bl-4124; DESIGN §4.53):
//! the three screens the activity world does not photograph.

use super::World;
use crate::test_support::window::panes::pane::{browsing, editing, reading};

/// **The list**: the worktree by directory, the governing config's files
/// and the other lineage's, the workspace's and the server's own.
pub(super) fn files() -> World {
    World {
        name: "files",
        model: browsing(),
    }
}

/// **A worktree file's text**, read-only, with the sentence that says so.
pub(super) fn file() -> World {
    World {
        name: "file",
        model: reading(),
    }
}

/// **A config file under an edit**: `save` and `revert` live over the box.
pub(super) fn editor() -> World {
    World {
        name: "editor",
        model: editing(),
    }
}
