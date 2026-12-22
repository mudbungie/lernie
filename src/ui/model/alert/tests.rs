//! What wants a person: the count across servers, the way to the first, and
//! what `seen`'s receipt calls the conversation it answered.

use crate::reply::queue::Acknowledged;
use crate::reply::{Read, Reply};
use crate::test_support::window::{conv, own, seated, workspace};
use crate::ui::{Aim, Held, Model, Notice};

/// `seated`, with a second conversation that asks and a second workspace
/// that says one of its own does.
fn asking() -> Model {
    let mut model = seated();
    model.convs.push(crate::reply::convs::ConvRow {
        attention: 1,
        ..conv("c-2", "review it")
    });
    model.roster[0].workspaces[0].attention = 1;
    model.roster[0]
        .workspaces
        .push(crate::reply::roster::WsRow {
            attention: 3,
            ..workspace("far")
        });
    model
}

/// **The count is the roster's own rollup, over servers that dial**: a
/// channel that will not dial counts nothing.
#[test]
fn the_count_sums_what_every_dialling_server_says_is_asking() {
    let mut model = asking();
    assert_eq!(model.alerts(), 4);
    model.roster[0].held = Held::Unheld("no".to_owned());
    assert_eq!(model.alerts(), 0, "a dead server counts nothing");
    assert_eq!(Model::default().alerts(), 0);
}

/// **The first marked chat of the aimed workspace is selected; where the one
/// shown is the only one, the next workspace holding one is aimed at; and
/// with nothing asking, nothing moves.**
#[test]
fn the_way_to_the_first_goes_by_row_then_by_workspace() {
    let mut model = asking();
    model.next_alert();
    assert_eq!(model.conversation.as_deref(), Some("c-2"));
    assert_eq!(
        model.aim.as_ref().map(|aim| aim.address.as_str()),
        Some("home")
    );
    model.next_alert();
    assert_eq!(
        model.aim,
        Some(Aim {
            channel: own().channel.name,
            address: "far".to_owned(),
        }),
        "the shown chat is the only one marked here"
    );
    let mut quiet = seated();
    quiet.next_alert();
    assert_eq!((quiet.conversation, quiet.aim), {
        let was = seated();
        (was.conversation, was.aim)
    });
}

/// **A sub-agent's ask marks the chat it hangs under**, and that chat is
/// what the way to the first selects.
#[test]
fn a_member_s_failure_leads_to_its_root() {
    let mut model = seated();
    model.conversation = None;
    model.convs.push(crate::reply::convs::ConvRow {
        depth: 1,
        failure: Some("Unauthorized".to_owned()),
        ..conv("c-1-a", "a helper")
    });
    model.next_alert();
    assert_eq!(model.conversation.as_deref(), Some("20260830T051200Z-a1b2"));
}

/// **`seen`'s receipt names the conversation as its row does** where the
/// aimed workspace lists it, by id where it does not — and the queue it
/// carries, like a bare `attention` answer, is filed nowhere.
#[test]
fn a_seen_receipt_names_the_row_and_files_no_queue() {
    let acked = |workspace: &str| Acknowledged {
        workspace: workspace.to_owned(),
        agent: "20260830T051200Z-a1b2".to_owned(),
        rows: Vec::new(),
    };
    let mut model = seated();
    let channel = own().channel;
    model.absorb(&channel, Read::Answer(Reply::Acknowledged(acked("home"))));
    assert_eq!(
        model.notice,
        Some(Notice::seen(&acked("home"), "port the paint probe"))
    );
    model.absorb(&channel, Read::Answer(Reply::Acknowledged(acked("far"))));
    assert_eq!(
        model.notice,
        Some(Notice::seen(&acked("far"), "far/20260830T051200Z-a1b2"))
    );
    // A conversation the queue still holds is said to be still asking.
    let row = crate::reply::queue::row(&serde_json::json!({
        "workspace": "home", "agent": "20260830T051200Z-a1b2", "display": "x",
        "state": "live", "uncertain": false, "preview": "", "age_secs": 0,
        "pending": 0, "signals": [], "failure": null, "flag": null}))
    .expect("a queue row");
    let still = Acknowledged {
        rows: vec![row],
        ..acked("home")
    };
    model.absorb(&channel, Read::Answer(Reply::Acknowledged(still)));
    assert!(
        matches!(&model.notice, Some(Notice::Said(said)) if said.contains("still asking")),
        "{:?}",
        model.notice
    );
    let before = model.notice.clone();
    model.absorb(&channel, Read::Answer(Reply::Attention(Vec::new())));
    assert_eq!(model.notice, before, "the whole queue has no surface here");
}
