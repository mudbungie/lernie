//! **One chat's own settings, and the one place that knows their wire**
//! (bl-0baf; bl-acc7; bl-4a73): the machine, the provider, the model, the
//! effort and the options one conversation runs on, which the status bar
//! says right of its divider (`crate::ui::status`).
//!
//! They are **per chat, never per workspace**, and the wire says so (yog's
//! `docs/REMOTE.md` §9.29, edition 34): a conversation runs its role's entry
//! in the workspace's config until it is given a binding of its own, and the
//! binding is one whole value — provider, model, effort and priority.
//!
//! - [`Model::chat_settings`] says what the chat in hand runs on: the
//!   selected conversation's binding off its `governing` read, which says
//!   whether it is the chat's own or its role's; and with none selected, what
//!   the chat being composed will start on — the worker role's, or what was
//!   picked for it ([`Model::chosen`]).
//! - [`Model::set_chat`] posts ONE `binding` carrying the four values in
//!   force with the picked one replaced, and [`Model::unset_chat`] posts
//!   `clear-binding`. A chat not started yet has no name to address, so its
//!   pick is held and sent the moment the start's receipt names it
//!   (`super::start`) — the server's first step may already have begun on
//!   the role's entry by then, which REMOTE §9.29 states and no seat can
//!   close.
//!
//! **The machine is the provider's** (REMOTE §5.7): a provider row is named
//! `<row>@<client>` where it is on a registered machine, so picking a machine
//! browses to one of its rows and the binding carries the whole name.
//!
//! **Against a server below edition 34 the lists stand down** and say
//! [`OLDER`] (`Model::spells`). Nothing on the glass names an op.

use super::{Model, Notice, Posted, Selector, WORKER, machine};
use crate::reply::providers::{Place, ProviderRow};
use crate::reply::roles::RoleRow;

/// **Whose the values are**, said in weak ink under every list of the five:
/// the chat's own, or the workspace's until one is picked.
pub const OWN: &str = "this chat's own";
pub const DEFAULT: &str = "the workspace's default — a pick sets this chat only";
/// **Why a pick sets nothing** against a server that takes none per chat.
pub const OLDER: &str = "this server sets these for a whole workspace only — \
                         choosing for one chat needs a newer server";
/// **The two writes the bar's five spend**: each one's receipt is the
/// segment it was picked on, which the selection's next read repaints.
pub(super) const WRITES: [&str; 2] = [crate::verbs::BINDING, crate::verbs::CLEAR_BINDING.word];
/// The row that takes a chat's own values away.
pub const UNSET: &str = "use the workspace's setting";
/// What the five say where no workspace is aimed.
pub const NO_CHAT: &str = "no chat selected";
/// The effort's word before its level.
pub const EFFORT: &str = "effort";
/// The option the priority lane is, as the glass says it.
pub const FAST: &str = "fast";

/// **What the selected chat runs on**, each as the glass says it and `None`
/// where nothing has said.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ChatSettings {
    pub machine: Option<String>,
    pub provider: Option<String>,
    pub model: Option<String>,
    /// The level's word, where the provider takes an effort.
    pub effort: Option<String>,
    /// Whether its calls ride the priority lane, where the provider has one.
    pub fast: Option<bool>,
    /// Whether the server takes a pick for this chat alone.
    pub choosable: bool,
    /// Whether the values are this chat's own, and not its workspace's.
    pub own: bool,
}

/// **One pick for one chat.**
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ChatSetting {
    Model { provider: String, model: String },
    Effort(Option<String>),
    Fast(bool),
}

impl ChatSetting {
    /// What was asked for, in the glass's words.
    fn said(&self) -> String {
        match self {
            Self::Model { model, .. } => model.clone(),
            Self::Effort(level) => {
                format!("{EFFORT} {}", crate::verbs::tuning::word(level.as_ref()))
            }
            Self::Fast(on) => format!("{FAST} {}", super::lane(*on)),
        }
    }
}

impl ChatSettings {
    /// **The five, in the bar's order**, each where it stands: the effort
    /// and the options only where the provider takes them.
    pub fn selectors(&self) -> Vec<Selector> {
        let mut out = vec![Selector::Machine, Selector::Provider, Selector::Model];
        if self.effort.is_some() {
            out.push(Selector::Effort);
        }
        if self.fast.is_some() {
            out.push(Selector::Priority);
        }
        out
    }

    /// **A selector's value as its label**, or `None` where nothing has said
    /// — and for the options with none on.
    pub fn said(&self, selector: Selector) -> Option<String> {
        match selector {
            Selector::Machine => self.machine.clone(),
            Selector::Provider => self.provider.clone(),
            Selector::Model => self.model.clone(),
            Selector::Effort => self
                .effort
                .as_ref()
                .map(|level| format!("{EFFORT} {level}")),
            Selector::Priority => self.fast.filter(|on| *on).map(|_| FAST.to_owned()),
            Selector::Workspace | Selector::More => None,
        }
    }

    /// **Whose the values are, in a sentence** — or why none can be picked.
    pub(crate) const fn whose(&self) -> &'static str {
        match (self.choosable, self.own) {
            (false, _) => OLDER,
            (true, true) => OWN,
            (true, false) => DEFAULT,
        }
    }

    /// **The same value where the line is short**: the effort's level alone.
    pub fn short(&self, selector: Selector) -> Option<String> {
        match selector {
            Selector::Effort => self.effort.clone(),
            _ => self.said(selector),
        }
    }
}

impl Model {
    /// **The model the selected conversation's own records name**: the one
    /// its context was measured against, else the last that answered on its
    /// transcript.
    pub fn answered_by(&self) -> Option<String> {
        let measured = self
            .agent()
            .and_then(|row| row.context.as_ref())
            .map(|full| full.model.clone());
        measured.or_else(|| {
            self.transcript
                .entries
                .iter()
                .rev()
                .find_map(|entry| match &entry.kind {
                    crate::reply::transcript::EntryKind::Model { model_id, .. } => {
                        Some(model_id.clone())
                    }
                    _ => None,
                })
        })
    }

    /// **The row the chat in hand runs on, and whether it is its own**: the
    /// selected conversation's binding, or what was picked for the chat being
    /// composed — and the worker role's where neither has said.
    pub fn chat_row(&self) -> Option<(RoleRow, bool)> {
        let own = if self.conversation.is_some() {
            let config = self.records.governing.as_ref();
            config
                .and_then(|config| config.binding.as_ref())
                .map(|binding| (binding.row.clone(), binding.marked))
        } else {
            self.chosen.clone().map(|row| (row, true))
        };
        own.or_else(|| self.worker().map(|row| (row.clone(), false)))
    }

    /// The provider table's row by that name, where the table holds one.
    fn provider_row(&self, name: &str) -> Option<&ProviderRow> {
        self.providers.as_ref()?.iter().find(|row| row.name == name)
    }

    /// **What the chat in hand runs on**, or `None` with no workspace aimed.
    pub fn chat_settings(&self) -> Option<ChatSettings> {
        self.aim.as_ref()?;
        let bound = self.chat_row();
        let row = bound.as_ref().map(|(row, _)| row);
        let table = row.and_then(|row| self.provider_row(&row.provider));
        Some(ChatSettings {
            machine: row.map(|r| machine::word(Place::machine(r.on.as_ref()).as_deref()).into()),
            provider: row.map(|r| Place::shown(r.on.as_ref(), &r.provider)),
            model: row.map(|r| r.model.clone()).or_else(|| self.answered_by()),
            effort: row
                .filter(|_| table.is_none_or(|table| table.effort))
                .map(|r| crate::verbs::tuning::word(r.effort.as_ref())),
            fast: row
                .filter(|_| table.is_none_or(|table| table.priority))
                .map(|r| r.priority),
            choosable: self.spells("request/binding", "/op"),
            own: bound.is_some_and(|(_, own)| own),
        })
    }

    /// **Set one of the chat's settings**: the four values in force with this
    /// one replaced, as one binding. A provider that takes no effort or has
    /// no priority lane is given none, whatever the last one had.
    pub fn set_chat(&mut self, setting: &ChatSetting) {
        if !self.spells("request/binding", "/op") {
            let said = format!("{} was not set: {OLDER}", setting.said());
            self.notice = Some(Notice::Said(said));
            return;
        }
        let base = self.chat_row().map(|(row, _)| row);
        let row = match (setting, base) {
            (ChatSetting::Model { provider, model }, base) => {
                let table = self.provider_row(provider.as_str());
                let takes = |knob: fn(&ProviderRow) -> bool| table.is_none_or(knob);
                RoleRow {
                    role: WORKER.to_owned(),
                    provider: provider.clone(),
                    model: model.clone(),
                    priority: takes(|row| row.priority)
                        && base.as_ref().is_some_and(|b| b.priority),
                    effort: base
                        .and_then(|b| b.effort)
                        .filter(|_| takes(|row| row.effort)),
                    on: table.and_then(|row| row.on.clone()),
                }
            }
            (ChatSetting::Effort(level), Some(base)) => RoleRow {
                effort: level.clone(),
                ..base
            },
            (ChatSetting::Fast(on), Some(base)) => RoleRow {
                priority: *on,
                ..base
            },
            // An effort or a lane with nothing to ride on is no binding.
            (_, None) => return,
        };
        match (self.aim.clone(), self.conversation.clone()) {
            (Some(aim), Some(agent)) => {
                let gesture = crate::verbs::binding(aim.address, agent, &row);
                self.outbox.push(Posted::act(gesture));
            }
            _ => self.chosen = Some(row),
        }
    }

    /// **Take the chat's own values away**, so it runs the workspace's again.
    pub fn unset_chat(&mut self) {
        match (self.aim.clone(), self.conversation.clone()) {
            (Some(aim), Some(agent)) => {
                let gesture = crate::verbs::clear_binding(aim.address, agent);
                self.outbox.push(Posted::act(gesture));
            }
            _ => self.chosen = None,
        }
    }
}

#[cfg(test)]
pub(crate) mod tests;
