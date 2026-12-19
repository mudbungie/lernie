//! **The table**: every row this seat offers right now, read off what is
//! aimed at and selected (`super`).

use super::{DELETE, PLAN, REFRESH, Row};
use crate::reply::agent::Offer;
use crate::ui::Model;

/// What a row says when the verb's own table says nothing about it.
const NO_SUMMARY: &str = "";

/// The summary a wire verb's own table row carries, so the menu says what
/// `lernie help` says and there is one text to keep true.
fn said(word: &str) -> &'static str {
    crate::verbs::find(word).map_or(NO_SUMMARY, |verb| verb.summary)
}

/// The aimed workspace's own row, where the roster holds one.
fn aimed(model: &Model) -> Option<&crate::reply::roster::WsRow> {
    let aim = model.aim.as_ref()?;
    model
        .roster
        .iter()
        .find(|chunk| chunk.channel.name == aim.channel)?
        .workspaces
        .iter()
        .find(|workspace| workspace.workspace == aim.address)
}

/// Whether the server offers `act` on the selected conversation — and every
/// act where it has not answered about it yet.
fn offered(model: &Model, act: Offer) -> bool {
    model.agent().is_none_or(|row| row.offers.contains(&act))
}

/// **What `word` does, whatever is aimed or selected** (bl-751f): its row's
/// summary read off the whole table — every row any seat could be offered —
/// so the pane a word opens says under its name what the menu says beside
/// it (`crate::ui::overlay::about`).
pub fn summary(word: &str) -> Option<&'static str> {
    let mut all = Vec::new();
    conversation_rows(&|_| true, &mut all);
    workspace_rows(false, &mut all);
    window_rows(&mut all);
    all.into_iter()
        .find(|row| row.word == word)
        .map(|row| row.summary)
}

/// **Every row this seat offers right now**, in the order they are read: the
/// selected conversation's, the aimed workspace's, then the window's own.
pub fn rows(model: &Model) -> Vec<Row> {
    let mut out = Vec::new();
    let addressable = model.conversation.is_some() && model.pending().is_none();
    if addressable {
        conversation_rows(&|act| offered(model, act), &mut out);
    } else if model.aim.is_some() {
        out.push(Row::new(PLAN, "the next start is a plan", &[]));
    }
    about(&mut out, 0, CONVERSATION);
    let from = out.len();
    if let Some(workspace) = aimed(model) {
        workspace_rows(workspace.pinned.is_some(), &mut out);
    }
    about(&mut out, from, WORKSPACE);
    let from = out.len();
    window_rows(&mut out);
    about(&mut out, from, WINDOW);
    out
}

/// **What a row acts on** (bl-751f) — the three subjects the table is read
/// in, said at the right end of the first row of each
/// (`crate::ui::slash::menu`) so twenty-eight rows read as three short lists.
pub const CONVERSATION: &str = "this conversation";
pub const WORKSPACE: &str = "this workspace";
pub const WINDOW: &str = "everywhere";

/// Say what the rows from `from` on act on.
fn about(out: &mut [Row], from: usize, of: &'static str) {
    for row in out.iter_mut().skip(from) {
        row.of = of;
    }
}

/// The verbs on the selected conversation: its ledger, the acts on its turn
/// the server offers, and the acts on it as an object.
fn conversation_rows(offered: &dyn Fn(Offer) -> bool, out: &mut Vec<Row>) {
    use crate::verbs;
    out.push(Row::new(
        crate::ui::records::WORD,
        "this conversation's steps, files and history",
        &[
            verbs::STEPS.word,
            verbs::FILES.word,
            verbs::RAIL.word,
            verbs::GOVERNING.word,
            verbs::AGENT.word,
            verbs::INBOX.word,
        ],
    ));
    if offered(Offer::Stop) {
        out.push(Row::new(
            verbs::INTERRUPT.word,
            said(verbs::INTERRUPT.word),
            &[verbs::INTERRUPT.word],
        ));
        out.push(Row::new(
            verbs::STOP.word,
            said(verbs::STOP.word),
            &[verbs::STOP.word],
        ));
    }
    if offered(Offer::Nudge) {
        out.push(Row::new(
            verbs::NUDGE.word,
            said(verbs::NUDGE.word),
            &[verbs::NUDGE.word],
        ));
    }
    out.push(Row::new(
        verbs::REVOKE.word,
        verbs::REVOKE.summary,
        &[verbs::REVOKE.word],
    ));
    out.push(Row::new(
        verbs::RESTORE.word,
        verbs::RESTORE.summary,
        &[verbs::RESTORE.word],
    ));
    out.push(Row::new(
        verbs::RETARGET.word,
        verbs::RETARGET.summary,
        &[verbs::RETARGET.word],
    ));
    out.push(Row::new(
        verbs::FLAG.word,
        verbs::FLAG.summary,
        &[verbs::FLAG.word],
    ));
    out.push(Row::new(
        DELETE,
        verbs::DELETE_AGENT.summary,
        &[verbs::DELETE_AGENT.word],
    ));
}

/// The verbs on the aimed workspace: its rank first, then its panes, the unmaking
/// last (DESIGN §4.20).
fn workspace_rows(pinned: bool, out: &mut Vec<Row>) {
    use crate::verbs;
    if pinned {
        out.push(Row::new(
            verbs::UNPIN.word,
            verbs::UNPIN.summary,
            &[verbs::UNPIN.word],
        ));
    } else {
        out.push(Row::new(
            verbs::PIN.word,
            verbs::PIN.summary,
            &[verbs::PIN.word],
        ));
    }
    out.push(Row::new(
        crate::ui::offers::WORD,
        said(verbs::OFFERS.word),
        &[verbs::OFFERS.word],
    ));
    out.push(Row::new(
        crate::ui::tuning::WORD,
        said(verbs::ROLES.word),
        &[verbs::ROLES.word],
    ));
    out.push(Row::new(
        crate::ui::tuning::MODEL,
        "choose the model the worker runs on — Ctrl+O",
        &[verbs::MODELS.word],
    ));
    out.push(Row::new(
        crate::ui::login::WORD,
        said(verbs::CATALOG.word),
        &[verbs::CATALOG.word],
    ));
    out.push(Row::new(
        crate::ui::clients::WORD,
        said(verbs::CLIENTS.word),
        &[verbs::CLIENTS.word],
    ));
    out.push(Row::new(
        crate::ui::config::WORD,
        said(verbs::LINEAGES.word),
        &[verbs::LINEAGES.word],
    ));
    out.push(
        Row::new(
            crate::ui::fleet::WORD,
            "run this workspace's balls and watch them",
            &[verbs::SCIENCE.word, verbs::WORK_DIFF.word],
        )
        .paged(),
    );
    out.push(Row::new(
        crate::ui::unmake::WORD,
        verbs::DELETE_WORKSPACE.summary,
        &[],
    ));
}

/// The window's own verbs: the ones whose subject is every server this seat
/// reaches.
fn window_rows(out: &mut Vec<Row>) {
    use crate::verbs;
    out.push(Row::new(
        REFRESH,
        said(verbs::WORKSPACES.word),
        &[verbs::WORKSPACES.word],
    ));
    out.push(
        Row::new(
            crate::ui::queue::WORD,
            said(verbs::ATTENTION.word),
            &[verbs::ATTENTION.word],
        )
        .paged(),
    );
    out.push(Row::new(
        crate::ui::commands::WORD,
        "every word and key this window takes, then each server's own commands",
        &[verbs::HELP.word],
    ));
    out.push(Row::new(
        crate::ui::doctor::WORD,
        crate::verbs::doors::DOCTOR.summary,
        &[verbs::DOCTOR],
    ));
    out.push(Row::new(
        crate::ui::settings::WORD,
        crate::ui::settings::SUMMARY,
        &[],
    ));
    out.push(
        Row::new(
            crate::ui::trail::WORD,
            crate::verbs::doors::OPS.summary,
            &[verbs::OPS],
        )
        .paged(),
    );
    out.push(
        Row::new(
            crate::ui::board::WORD,
            "the balls every server holds, and this workspace's",
            &[
                verbs::BALLS.word,
                verbs::BOARD.word,
                verbs::WORKSPACE_BALLS.word,
                verbs::MARKS.word,
            ],
        )
        .paged(),
    );
    out.push(
        Row::new(
            crate::ui::prices::WORD,
            said(verbs::PRICES.word),
            &[verbs::PRICES.word, verbs::PROVIDERS.word],
        )
        .paged(),
    );
    out.push(Row::new(
        crate::ui::find::WORD,
        said(verbs::SEARCH.word),
        &[],
    ));
    out.push(Row::new(
        crate::ui::switcher::WORD,
        "every server, its workspaces and their conversations — Ctrl+X",
        &[],
    ));
}
