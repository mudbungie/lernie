//! **The bar's own worlds, and the status bar's** (DESIGN §4.44, §4.54):
//! every other world photographs the bar shut, so the open bar — the divider
//! standing on its edge — the workspace's list and the list the chat's
//! controls fold into are screens the walk visits only here.

use super::World;
use crate::test_support::window::seated;

/// **The bar pinned open** over a seated window: the gear and the pin at
/// its head, `+ new`, the filter, and the chats in their columns — the
/// seated one, quiet; one with a title, a ball, and its sub-agents shown,
/// one running and one failed; and one asking. The status bar's divider stands on its edge.
pub(super) fn opened() -> World {
    use crate::test_support::window::conv;
    let mut model = seated();
    model.bar.pinned = true;
    let mut chat = conv("20260830T051300Z-c3d4", "talking about sports");
    chat.name = Some("TidyHeron".to_owned());
    chat.members = 3;
    chat.ball = Some("bl-0001".to_owned());
    model.opened.insert(chat.root_id.clone());
    let mut running = conv("20260830T051400Z-e5f6", "score the fixtures");
    running.name = Some("BriskOtter".to_owned());
    running.depth = 1;
    running.driven = true;
    running.ball = Some("bl-0002".to_owned());
    let mut failed = conv("20260830T051500Z-a7b8", "CalmWren");
    failed.depth = 1;
    failed.failure = Some("no credential".to_owned());
    let mut asking = conv("20260830T051600Z-c9d0", "QuietMoth");
    asking.attention = 1;
    model.convs.extend([chat, running, failed, asking]);
    World { name: "bar", model }
}

/// **The workspace's list standing upward from the status bar**, the one
/// screen `+ new workspace` is on outside the switcher — and the gear beside
/// each workspace.
pub(super) fn footed() -> World {
    let mut model = seated();
    model.drop_up(crate::ui::Selector::Workspace);
    World {
        name: "workspaces",
        model,
    }
}

/// **The list the chat's five fold into** (§4.54 item 6), every one said
/// whole — the screen a phone-width window reaches them by.
pub(super) fn folded() -> World {
    let mut model = crate::test_support::window::selecting();
    model.drop_up(crate::ui::Selector::More);
    World {
        name: "more",
        model,
    }
}

/// **A chat running on its own values, its model list open** (§4.54 item
/// 4): the five in body ink, the row that gives them back last, and the
/// sentence saying whose they are.
pub(super) fn bound() -> World {
    let mut model = crate::test_support::window::selecting();
    model.records.governing = Some(crate::ui::model::chat::tests::governed(
        "house-model-2",
        true,
    ));
    model.drop_up(crate::ui::Selector::Model);
    World {
        name: "chat's own",
        model,
    }
}

/// **The same list against a server too old to set one chat's own** (§4.54
/// item 4): its rows in weak ink over the sentence that says so.
pub(super) fn older() -> World {
    let mut model = crate::test_support::window::selecting();
    model.servers.editions.clear();
    model.drop_up(crate::ui::Selector::Effort);
    World {
        name: "older server",
        model,
    }
}
