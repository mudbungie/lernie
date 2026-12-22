//! **A dropup between frames** (DESIGN §4.42, item 11): which selector on
//! the rule is open, where its cursor stands, and whether the read it posted
//! has been answered.
//!
//! A selector opens on what this seat already holds — the roster's workspaces,
//! the providers read and the machines its names are on, one provider's models, the provider row's levels —
//! and posts the read that refreshes that list in the same gesture. The list
//! is the server's answer and lives where every answer lives; what is held
//! here is only the question of whether the refresh has come back, because
//! that is what the mark on the segment says.
//!
//! **A pick is the switcher's own aim for a workspace, or one chat's own
//! setting** — the second through the one seam that knows its wire
//! (`super::chat`; bl-0baf), never the workspace's role write.

use super::{Aim, Model, Posted};
use crate::reply::Reply;
use crate::reply::roles::RoleRow;

/// The role a start runs on, and the one the rule's selectors set.
pub const WORKER: &str = "worker";

/// **One selector on the rule**, left to right.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Selector {
    Workspace,
    /// Where the provider runs: the server, or a machine registered in the
    /// workspace ([`machine`]).
    Machine,
    Provider,
    Model,
    Effort,
    /// The chat's per-call options — the priority lane, which the glass
    /// calls `fast`.
    Priority,
    /// Every one of the chat's five in one list, where the line is too
    /// short to stand them side by side.
    More,
}

/// **Whether the refresh a dropup posted has been answered.**
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Reload {
    /// Posted, and nothing has come back.
    Asked,
    /// The answer landed; the list is the server's latest.
    Landed,
}

/// **An open dropup.**
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Dropup {
    pub selector: Selector,
    /// The provider row a model list is for — the worker's, or the one just
    /// picked on the provider list, because a provider alone is half an
    /// assignment and the write takes the pair.
    pub provider: Option<String>,
    /// The machine a provider list is browsing — the worker's, or the one
    /// just picked on the machine list; `None` is the server ([`machine`]).
    pub machine: Option<String>,
    pub cursor: usize,
    /// `None` where nothing could be asked (a model list with no provider).
    pub reload: Option<Reload>,
    /// A model list opened by picking a provider: it sets the chat the
    /// moment that provider's listing is in hand (`pick`).
    pub settling: bool,
}

/// **What picking a row does.**
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Pick {
    Workspace(Aim),
    /// `+ new workspace` on the named channel (bl-673e; DESIGN §4.44).
    Found(String),
    /// `manage servers`: the door to *Settings › Servers › connections*
    /// (DESIGN §4.52 item 2).
    Manage,
    /// A machine, which opens its providers: `None` is the server.
    Machine(Option<String>),
    /// A provider, by the table's own name — qualified where it is a
    /// machine's.
    Provider(String),
    Model(String),
    Effort(Option<String>),
    Priority(bool),
    /// Back to the workspace's values, on a chat that has its own.
    Unset,
    /// One of the chat's five, off the list that folds them
    /// ([`Selector::More`]): it opens that selector's own list.
    Open(Selector),
}

/// **One row of a dropup**: its words, whether it is what is in force, and
/// what picking it does.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Choice {
    pub text: String,
    pub current: bool,
    pub pick: Pick,
}

impl Selector {
    /// **What the selector is called** where it has no value to say.
    pub(crate) const fn name(self) -> &'static str {
        match self {
            Self::Workspace => "workspace",
            Self::Machine => "machine",
            Self::Provider => "provider",
            Self::Model => "model",
            Self::Effort => "effort",
            Self::Priority => "options",
            Self::More => "more",
        }
    }

    /// Whether it is one chat's own — every one but the workspace's.
    pub const fn of_chat(self) -> bool {
        !matches!(self, Self::Workspace)
    }

    /// **The op of the read this selector posts.**
    fn op(self) -> &'static str {
        match self {
            Self::Workspace => crate::verbs::WORKSPACES.word,
            Self::Model => crate::verbs::MODELS.word,
            _ => crate::verbs::PROVIDERS.word,
        }
    }

    /// Whether `reply` is the answer to the read this selector posts.
    fn answered_by(self, reply: &Reply) -> bool {
        match self {
            Self::Workspace => matches!(reply, Reply::Workspaces(_)),
            Self::Model => matches!(reply, Reply::Models(_)),
            _ => matches!(reply, Reply::Providers(_)),
        }
    }
}

impl Model {
    /// **The worker role's row**, where the roles read has answered one.
    pub fn worker(&self) -> Option<&RoleRow> {
        self.roles.as_ref()?.iter().find(|row| row.role == WORKER)
    }

    /// **The worker's provider row in the answered table** (bl-6ef6) — the
    /// one lookup behind the rule's effort and priority segments and the
    /// start's hint, so the two never read the role against the table
    /// differently. `None` where either read has not answered, or where the
    /// table has and holds no such row; `Model::providers` says which.
    pub fn worker_row(&self) -> Option<&crate::reply::providers::ProviderRow> {
        let worker = self.worker()?;
        self.providers
            .as_ref()?
            .iter()
            .find(|row| row.name == worker.provider)
    }

    /// **Open `selector`'s dropup**, or close it where it is the one open —
    /// the toggle a click on its segment is.
    ///
    /// **Opening one puts down whatever stands** (bl-27dd), as the switcher's
    /// chord does (`Model::switch`, bl-339d): `/model` and Ctrl+O reach it
    /// from under a pane, and a dropup opened under a cover was closed by the
    /// cover the same frame — the chord did nothing.
    ///
    /// **One of the chat's five opens only on a workspace**: with none aimed
    /// there is no chat for the list to be about, and the notice says so.
    pub fn drop_up(&mut self, selector: Selector) {
        if self.dropup.as_ref().is_some_and(|d| d.selector == selector) {
            self.dropup = None;
            return;
        }
        if selector.of_chat() && self.aim.is_none() {
            self.notice = Some(super::Notice::Said(super::chat::NO_CHAT.to_owned()));
            return;
        }
        self.uncover();
        self.open(selector);
    }

    /// Open `selector`'s list on what the chat's row says is in force.
    fn open(&mut self, selector: Selector) {
        let provider = self.chat_row().map(|(row, _)| row.provider);
        let on = provider.as_deref().and_then(|name| self.machine_of(name));
        self.open_on(selector, provider, on);
    }

    /// Open a dropup on `provider`'s rows or `machine`'s, its cursor on what
    /// is in force, and post the read that refreshes it.
    fn open_on(&mut self, selector: Selector, provider: Option<String>, machine: Option<String>) {
        let mut open = Dropup {
            selector,
            provider,
            machine,
            cursor: 0,
            reload: None,
            settling: false,
        };
        let asked = self.ask_for(&open);
        open.reload = asked.then_some(Reload::Asked);
        self.dropup = Some(open);
        let current = self.choices().iter().position(|choice| choice.current);
        if let Some(open) = &mut self.dropup {
            open.cursor = current.unwrap_or(0);
        }
    }

    /// **Post the read that refreshes `open`'s list**, answering whether one
    /// could be asked.
    fn ask_for(&mut self, open: &Dropup) -> bool {
        let address = self.aim.as_ref().map(|aim| aim.address.clone());
        let read = match (open.selector, address) {
            (Selector::Workspace, _) => crate::verbs::workspaces(),
            (Selector::Model, Some(address)) => match &open.provider {
                Some(provider) => crate::verbs::models(address, provider.clone()),
                None => return false,
            },
            (_, Some(address)) => crate::verbs::providers(address),
            (_, None) => return false,
        };
        self.outbox.push(Posted::read(read));
        true
    }

    /// **Close the dropup**, picking nothing.
    pub fn close_dropup(&mut self) {
        self.dropup = None;
    }

    /// **Move the open dropup's cursor** by `step`, held to its rows.
    pub fn walk_dropup(&mut self, step: isize) {
        let last = self.choices().len().saturating_sub(1);
        if let Some(open) = &mut self.dropup {
            open.cursor = open.cursor.saturating_add_signed(step).min(last);
        }
    }

    /// **A refusal of the read the open dropup posted puts its reload
    /// down**: nothing is coming, so the mark goes back to rest and the
    /// notice says why — a reload that never ends would say the opposite.
    pub(super) fn refused(&mut self, op: &str, read: &crate::reply::Read) {
        use crate::reply::Read;
        if let Some(open) = &mut self.dropup
            && open.selector.op() == op
            && matches!(read, Read::Refusal(_) | Read::Unreadable(_))
        {
            open.reload = None;
        }
    }

    /// **Take one answer's news for the open dropup**: the read it posted
    /// has come back, and a model listing is filed under the row it asked.
    pub(super) fn landing(&mut self, reply: &Reply) {
        let Some(open) = &mut self.dropup else {
            return;
        };
        if !open.selector.answered_by(reply) {
            return;
        }
        open.reload = Some(Reload::Landed);
        if let (Reply::Models(_), Some(provider)) = (reply, open.provider.clone()) {
            self.offering(&provider, crate::reply::Read::Answer(reply.clone()));
            self.settle();
        }
    }
}

pub mod choices;
pub(crate) mod machine;
/// What picking a row does, and the gear beside a workspace's.
mod pick;

#[cfg(test)]
mod tests;
