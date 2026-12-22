//! **What an open dropup lists**: the rows this seat already holds, read at
//! once — the roster's workspaces, the providers read parted by machine
//! (`super::machine`), one provider's models, the levels — so the list stands before the refresh it posted has answered.

use super::{Choice, Model, Pick, Selector};

/// **The priority lane's word**, on the list and on the rule alike.
pub(crate) fn lane(on: bool) -> &'static str {
    if on { "on" } else { crate::verbs::tuning::OFF }
}

impl Model {
    /// **The open dropup's rows**, or none where nothing is open — and under
    /// a chat's own values, the row that takes them away.
    pub fn choices(&self) -> Vec<Choice> {
        let Some(open) = &self.dropup else {
            return Vec::new();
        };
        let mut rows = self.listed(open);
        let sets = matches!(
            open.selector,
            Selector::Provider | Selector::Model | Selector::Effort | Selector::Priority
        );
        let chat = self.chat_settings().unwrap_or_default();
        if sets && chat.own && chat.choosable {
            rows.push(Choice {
                text: crate::ui::model::chat::UNSET.to_owned(),
                current: false,
                pick: Pick::Unset,
            });
        }
        rows
    }

    /// What `open` lists, off what the chat in hand runs on.
    fn listed(&self, open: &super::Dropup) -> Vec<Choice> {
        let bound = self.chat_row().map(|(row, _)| row);
        let worker = bound.as_ref();
        match open.selector {
            Selector::Workspace => self.workspaces(),
            Selector::Machine => self.machine_rows(),
            // **Every row of the table is a choice** (bl-67aa), on the
            // machine it is on: the list is the one machine's rows the
            // dropup is browsing (`machine`).
            Selector::Provider => self.provider_rows(open.machine.as_deref()),
            Selector::Model => {
                let provider = open.provider.clone().unwrap_or_default();
                let mut ids = self.offered_by(&provider);
                // **What is in force is listed whether or not the listing
                // has come back**, so the list says where it stands now.
                if let Some(w) = worker.filter(|w| w.provider == provider)
                    && !ids.contains(&w.model)
                {
                    ids.insert(0, w.model.clone());
                }
                ids.into_iter()
                    .map(|id| Choice {
                        current: worker.is_some_and(|w| w.provider == provider && w.model == id),
                        text: id.clone(),
                        pick: Pick::Model(id),
                    })
                    .collect()
            }
            Selector::Effort => crate::verbs::tuning::levels()
                .into_iter()
                .map(|level| Choice {
                    text: crate::verbs::tuning::word(level.as_ref()),
                    current: worker.is_some_and(|w| w.effort == level),
                    pick: Pick::Effort(level),
                })
                .collect(),
            // **The options are the per-call ones** — today the priority
            // lane alone, which the glass calls `fast`.
            Selector::Priority => [true, false]
                .into_iter()
                .map(|on| Choice {
                    text: format!("{} {}", crate::ui::model::chat::FAST, lane(on)),
                    current: worker.is_some_and(|w| w.priority == on),
                    pick: Pick::Priority(on),
                })
                .collect(),
            // **Every one of the five, said whole**, each opening its own
            // list — where the line had no room to stand them side by side.
            Selector::More => {
                let chat = self.chat_settings().unwrap_or_default();
                chat.selectors()
                    .into_iter()
                    .map(|selector| Choice {
                        text: chat
                            .said(selector)
                            .unwrap_or_else(|| selector.name().to_owned()),
                        current: false,
                        pick: Pick::Open(selector),
                    })
                    .collect()
            }
        }
    }

    /// **Every workspace this seat can address**, in the roster's order — named
    /// with its server where the seat reaches more than one — then
    /// `+ new workspace` under the default server where it is held
    /// (DESIGN §4.44: the switcher's row, beside the choice it belongs to),
    /// and last, always, `manage servers`.
    fn workspaces(&self) -> Vec<Choice> {
        let many = self.roster.len() > 1;
        let found = self
            .roster
            .iter()
            .find(|chunk| {
                chunk.channel.name == crate::seat::OWN
                    && !matches!(chunk.held, crate::ui::Held::Unheld(_))
            })
            .map(|chunk| Choice {
                text: crate::ui::roster::server::FOUND.to_owned(),
                current: false,
                pick: Pick::Found(chunk.channel.name.clone()),
            });
        self.roster
            .iter()
            .flat_map(|chunk| {
                chunk.workspaces.iter().filter_map(move |row| {
                    let address = chunk.channel.address(row)?;
                    let aim = super::Aim {
                        channel: chunk.channel.name.clone(),
                        address,
                    };
                    Some(Choice {
                        text: if many {
                            format!("{} · {}", row.workspace, chunk.channel.name)
                        } else {
                            row.workspace.clone()
                        },
                        current: self.aim.as_ref() == Some(&aim),
                        pick: Pick::Workspace(aim),
                    })
                })
            })
            .chain(found)
            // **The list's last row, always** (§4.52 item 2): this is the
            // list an operator picks a workspace from, so it is where the
            // door to what stands behind those workspaces belongs.
            .chain([Choice {
                text: crate::ui::roster::MANAGE.to_owned(),
                current: false,
                pick: Pick::Manage,
            }])
            .collect()
    }
}
