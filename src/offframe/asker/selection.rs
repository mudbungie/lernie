//! **The selected conversation's reads**, asked of the workspace it is on —
//! split from [`super::workspace`] at the design-time budget on the seam the
//! asker's own pass draws (bl-4a73): the selection is asked first and again
//! at any leg where it has moved ([`super::caught_up`]), the aimed
//! workspace's questions once, after the fan.

use std::path::Path;

use super::{asked, read};
use crate::state::{Link, Open};
use crate::ui::Channel;

/// **The selected conversation's reads**, asked of the workspace it is on — ahead
/// of everything else in a pass, and again at the next leg when the selection
/// moves mid-pass ([`super::caught_up`], bl-1f22).
pub(super) fn selected(
    link: &Link,
    root: &Path,
    standing: &crate::state::Standing,
    channel: &Channel,
    workspace: &str,
    conversation: &str,
) {
    about(
        link,
        root,
        channel,
        conversation,
        &crate::verbs::transcript(workspace.to_owned(), conversation.to_owned()),
    );
    // **The conversation's own ROW stands with its transcript** (bl-7b03), and
    // not with the records pane it used to be asked for. It carries the four
    // facts the conversation pane's header needs — what it is called, how it is
    // resting, what it has spent and which model it is on — and a header that
    // is only true while a pane two clicks away is open is a header that is
    // usually not there. The records pane reads the same answer off the same
    // field, so this is one read MOVED and never a second copy of one.
    about(
        link,
        root,
        channel,
        conversation,
        &crate::verbs::agent(workspace.to_owned(), conversation.to_owned()),
    );
    // **The records pane's reads stand on the pane exactly as the roles read
    // does** (bl-2cf7): the selected conversation is asked what its loop did
    // and what its worktree holds only while somebody is looking.
    // The spine rides every selection since bl-1d79, not the records pane
    // alone: the chat paints a procedure run as a marker on the notch's seat
    // (§4.47), so the cards must be in hand whenever the transcript is.
    about(
        link,
        root,
        channel,
        conversation,
        &crate::verbs::rail(workspace.to_owned(), conversation.to_owned()),
    );
    // **And so does the governing config** (bl-4a73; REMOTE §9.29): it says
    // which provider, model, effort and lane this conversation runs on and
    // whether they are its own, and the status bar says that on every
    // selection. One read moved out of the records pane, as the row was.
    about(
        link,
        root,
        channel,
        conversation,
        &crate::verbs::governing(workspace.to_owned(), conversation.to_owned()),
    );
    if standing.standing(&Open::Records) {
        super::records::records(link, root, channel, workspace, conversation);
        if let Some(file) = &standing.file {
            super::records::file(link, root, channel, workspace, conversation, file);
        }
    }
}

/// **One read about the selected conversation, stamped with it** (bl-19b8):
/// the frame drops what lands after the selection has moved, as it drops a
/// stale follow tail ([`crate::state::Said::About`]). The aim alone cannot
/// say it — `+ new` and a switch both keep the workspace — and a transcript names
/// no conversation, so only the leg that asked knows whose answer it is.
pub(super) fn about(
    link: &Link,
    root: &Path,
    channel: &Channel,
    conversation: &str,
    ask: &serde_json::Value,
) {
    match asked(root, ask) {
        Ok(stream) => {
            let op = ask
                .get(crate::envelope::OP)
                .and_then(serde_json::Value::as_str)
                .unwrap_or_default();
            for frame in stream {
                link.about(channel, conversation, op, crate::reply::read(&frame));
            }
        }
        Err(reach) => read(link, Err(reach), channel),
    }
}
