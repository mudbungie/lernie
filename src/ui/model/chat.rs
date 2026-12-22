//! **One chat's own settings, and the one place that knows their wire**
//! (bl-0baf; bl-acc7): the machine, the provider, the model, the effort and
//! the options the selected conversation runs on, which the status bar says
//! right of its divider (`crate::ui::status`).
//!
//! They are **per chat, never per workspace**. The server takes a provider,
//! a model, an effort and a priority per workspace per role and nothing per
//! conversation (`crate::verbs::tuning`), so today this seam is a read and a
//! refusal:
//!
//! - [`Model::chat_settings`] says what the selected chat runs on. No reply
//!   states that per conversation yet, so it is the workspace's worker role
//!   — what every chat on the workspace runs on today — and, where the
//!   roles read has not answered, the model the conversation's own records
//!   name ([`Model::answered_by`]).
//! - [`Model::set_chat`] is where a pick lands. It writes nothing and says
//!   [`NEEDS`]: posting the workspace's role write here would rebind every
//!   chat on the workspace from a control that says it is this chat's.
//!
//! **What makes the five controls live** is the whole of this file: read the
//! conversation's own settings in `chat_settings`, raise `choosable` where
//! the server takes the write, and post that write from `set_chat`. Nothing
//! on the glass names an op.

use super::{Model, Notice, Selector, machine};
use crate::reply::providers::Place;

/// **Why a pick sets nothing**, said under every list of the five and by a
/// pick itself.
pub const NEEDS: &str = "every chat here runs on this workspace's worker role today — \
                         choosing per chat needs the next server release";
/// What the five say where no conversation is selected.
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

    /// **What the selected chat runs on**, or `None` with no chat selected.
    pub fn chat_settings(&self) -> Option<ChatSettings> {
        self.conversation.as_ref()?;
        let worker = self.worker();
        let row = self.worker_row();
        Some(ChatSettings {
            machine: worker.map(|w| machine::word(Place::machine(w.on.as_ref()).as_deref()).into()),
            provider: worker.map(|w| Place::shown(w.on.as_ref(), &w.provider)),
            model: worker
                .map(|w| w.model.clone())
                .or_else(|| self.answered_by()),
            effort: worker
                .filter(|_| row.is_none_or(|row| row.effort))
                .map(|w| crate::verbs::tuning::word(w.effort.as_ref())),
            fast: worker
                .filter(|_| row.is_none_or(|row| row.priority))
                .map(|w| w.priority),
            choosable: false,
        })
    }

    /// **Set one of the selected chat's settings.** The server takes none
    /// per conversation yet, so nothing is posted and the notice says why.
    pub fn set_chat(&mut self, setting: &ChatSetting) {
        self.notice = Some(Notice::Said(format!(
            "{} was not set: {NEEDS}",
            setting.said()
        )));
    }
}

#[cfg(test)]
mod tests;
