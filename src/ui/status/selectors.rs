//! **The bar's selectors** (bl-0baf, amending DESIGN §4.42 item 11, §4.44
//! and §4.48 item 4): the workspace, left of the divider, and right of it
//! the selected chat's own five — machine, provider, model, effort and
//! options — each a dropup whose label is its value.
//!
//! The workspace is the window's; the five are **one chat's**, and what they
//! say is `crate::ui::model::chat`'s to answer — the one seam that knows
//! what the server states per conversation and what it takes. Nothing here
//! reads a role or names a write. **Values that are the workspace's default
//! stand in weak ink, and a chat's own in body ink.** With no chat selected
//! they are what the chat being composed will start on; with no workspace
//! aimed the line says [`NO_CHAT`].

use super::{Door, Run, run};
use crate::ui::model::chat::ChatSettings;
use crate::ui::{Model, Reload, Selector, theme};

pub use crate::ui::model::chat::NO_CHAT;
/// The workspace's words with nothing aimed — `⏶` stands beside them.
pub const NO_WORKSPACE: &str = Selector::Workspace.name();

/// **The ops a door's click spends** — a menu row's, or the read a
/// selector's dropup posts.
pub(crate) fn ops(door: Door) -> &'static [&'static str] {
    use crate::verbs;
    match door {
        Door::Row(row) => row.ops,
        Door::Drop(Selector::Workspace) => &[verbs::WORKSPACES.word],
        Door::Drop(Selector::Model) => &[verbs::MODELS.word],
        Door::Drop(_) => &[verbs::PROVIDERS.word],
    }
}

/// **What each selector is** (DESIGN §4.46 item 2).
pub(crate) fn help(selector: Selector) -> &'static str {
    match selector {
        Selector::Workspace => {
            "lists every workspace: picks the one the window is aimed at, founds a new one, \
             or opens one's settings by its gear"
        }
        Selector::Machine => {
            "the machine this chat's provider runs on: picking one lists the providers on it"
        }
        Selector::Provider => "the provider this chat runs on, for this chat alone",
        Selector::Model => "the model this chat runs on, for this chat alone",
        Selector::Effort => "how hard this chat's model thinks, for this chat alone",
        Selector::Priority => "this chat's per-call options: fast is the provider's priority lane",
        Selector::More => "every one of this chat's settings, where the line is too short for them",
    }
}

/// **The mark beside a selector**: its affordance at rest, and while its
/// dropup is open the reload in the annotation accent until the read
/// answers, then the check in the attention accent.
fn mark(model: &Model, selector: Selector) -> (&'static str, egui::Color32) {
    match model
        .dropup
        .as_ref()
        .filter(|open| open.selector == selector)
    {
        Some(open) if open.reload == Some(Reload::Asked) => (
            theme::glyph::RELOAD,
            theme::accent(theme::State::Annotation),
        ),
        Some(open) if open.reload == Some(Reload::Landed) => {
            (theme::glyph::DONE, theme::accent(theme::State::Attention))
        }
        _ => (theme::glyph::DROP, theme::INK_FAINT),
    }
}

/// One selector's run: its words in `ink`, or a placeholder in weak ink.
fn selector(
    model: &Model,
    selector: Selector,
    said: Option<String>,
    empty: &str,
    ink: egui::Color32,
) -> Run {
    let (text, ink) = said.map_or((empty.to_owned(), theme::INK_WEAK), |said| (said, ink));
    Run {
        door: Some(Door::Drop(selector)),
        mark: Some(mark(model, selector)),
        ..run(text, ink)
    }
}

/// **The workspace's run** — the aimed workspace's name, or [`NO_WORKSPACE`].
pub(crate) fn workspace(model: &Model) -> Run {
    let workspace = model.aim.as_ref().map(|aim| aim.address.clone());
    selector(
        model,
        Selector::Workspace,
        workspace,
        NO_WORKSPACE,
        theme::INK,
    )
}

/// **The chat's five, in order**, each saying its value — at `short` the
/// shorter spelling a short line gets — or its name in weak ink where
/// nothing has said, in body ink where they are the chat's own and weak ink
/// where they are the workspace's; and with no workspace aimed, the one run
/// that says so.
pub fn chat(model: &Model, short: bool) -> Vec<Run> {
    let Some(chat) = model.chat_settings() else {
        return vec![run(NO_CHAT, theme::INK_WEAK)];
    };
    let said = if short {
        ChatSettings::short
    } else {
        ChatSettings::said
    };
    let ink = if chat.own {
        theme::INK
    } else {
        theme::INK_WEAK
    };
    chat.selectors()
        .into_iter()
        .map(|at| selector(model, at, said(&chat, at), at.name(), ink))
        .collect()
}

/// **The run the five fold into** where the line cannot stand them side by
/// side: its list says every one of them whole.
pub fn more(model: &Model) -> Run {
    selector(
        model,
        Selector::More,
        None,
        Selector::More.name(),
        theme::INK,
    )
}
