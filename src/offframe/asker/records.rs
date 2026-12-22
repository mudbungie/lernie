//! **The records pane's reads** (§4.29, bl-2cf7): what the selected
//! conversation's loop did, what its worktree holds, which config governs it
//! and what sits in its inbox — asked only while somebody is looking. Split
//! from [`super::workspace`] at the design-time budget (bl-1d79), when the
//! spine left this fan for the selection's own (§4.47 item 3).

use std::path::Path;

use super::selection::about;
use super::{aimed, asked, read};
use crate::state::Link;
use crate::ui::{Channel, FileAt};

/// **The records pane's standing reads**, asked only while it is open. The
/// config commit governing the conversation is not among them since bl-4a73:
/// it carries what the conversation runs on, which the status bar says on
/// every selection, so it stands with the transcript
/// ([`super::selection::selected`]) and this pane reads the same field.
///
/// A body of its own rather than six more calls inside [`ask`]: that function
/// is *the questions that name one workspace*, and this is one pane's — the
/// pane with more reads under it than any other, and the one three balls grew.
/// The pair bl-2cf7 landed is what the loop did and what its worktree holds;
/// bl-b52c's spine is the two whose answer the `fork` control's one argument
/// comes off, because a control offered on a notch this seat has not been
/// answered about would be a control with nothing to carry; and bl-3257's two
/// were the conversation's own row and its undelivered mail, of which the row
/// went back out to the conversation's own standing set at bl-7b03 — this pane
/// still reads it, off the same field, but the header over the TRANSCRIPT
/// needs it whether or not this pane is open. The sixth is the workspace's lineage
/// listing (bl-ed20), the config pane's read asked here too, because the names
/// it answers are the only arguments the workflow mark's control can carry
/// (`crate::ui::records::workflow`) — the spine's reason, one read over. It
/// lands on the one `Model::lineages` either pane fills.
///
/// **The pane's seventh read is not here and never will be**: `step` is
/// addressed at one row of the ledger rather than at the pane, so the control
/// on that row posts it (`crate::ui::model::deep`).
pub(super) fn records(
    link: &Link,
    root: &Path,
    channel: &Channel,
    workspace: &str,
    conversation: &str,
) {
    for ask in [
        crate::verbs::steps(workspace.to_owned(), conversation.to_owned()),
        crate::verbs::files(workspace.to_owned(), conversation.to_owned()),
        crate::verbs::inbox(workspace.to_owned(), conversation.to_owned()),
    ] {
        about(link, root, channel, conversation, &ask);
    }
    aimed(
        link,
        root,
        channel,
        &crate::verbs::lineages(workspace.to_owned()),
    );
}

/// **The one file the conversation's pane is pointed at** (bl-4124), asked
/// through the read that serves it and stamped with what was asked
/// (`crate::state::Said::File`): neither reply names the path it answers.
///
/// A worktree file is `files` carrying `path`, routed by its workspace as
/// every read of the conversation is. A config file is `config`, routed by
/// the workspace its destination names — or, for the three destinations that
/// name the SERVER, asked down the channel the window is aimed at, as the
/// config pane's own read is (DESIGN §4.30).
pub(super) fn file(
    link: &Link,
    root: &Path,
    channel: &Channel,
    workspace: &str,
    conversation: &str,
    file: &FileAt,
) {
    let answered = match file {
        FileAt::Worktree(path) => asked(
            root,
            &crate::verbs::preview(workspace.to_owned(), conversation.to_owned(), path.clone()),
        ),
        FileAt::Config(at) if at.addresses_a_workspace() => asked(root, &crate::verbs::config(at)),
        FileAt::Config(at) => crate::seat::dial(root, &channel.name)
            .map_err(crate::channel::Reach::Unsent)
            .and_then(|open| open.ask(&crate::verbs::config(at))),
    };
    match answered {
        Ok(stream) => {
            for frame in stream {
                link.filed(channel, conversation, file, crate::reply::read(&frame));
            }
        }
        Err(reach) => read(link, Err(reach), channel),
    }
}
