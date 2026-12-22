//! **What picking a row does** (DESIGN §4.42 item 11; bl-0baf): the
//! workspace's aim, the two steps that browse toward a model, and one chat's
//! own setting — which goes through the one seam that knows its wire
//! (`crate::ui::model::chat`) and never through the workspace's role write.

use super::{Model, Pick, Selector};
use crate::ui::model::chat::ChatSetting;

impl Model {
    /// **Pick the row at `at`**: fire its door and close the dropup — or, for
    /// a machine, open its providers, and for a provider its models, since
    /// a model is a pair and nothing is set until a model is picked.
    pub fn pick(&mut self, at: usize) {
        let Some(choice) = self.choices().into_iter().nth(at) else {
            return;
        };
        let asked = self.dropup.take().and_then(|open| open.provider);
        match choice.pick {
            Pick::Workspace(aim) => {
                self.servers.opening(&aim.channel);
                self.aim_at(&aim.channel, &aim.address);
            }
            Pick::Found(channel) => self.begin_founding(&channel),
            Pick::Manage => {
                self.turn_to(crate::ui::Page::Connections);
            }
            Pick::Open(selector) => self.open(selector),
            Pick::Machine(machine) => self.open_on(Selector::Provider, asked, machine),
            Pick::Provider(name) => {
                let machine = self.machine_of(&name);
                self.open_on(Selector::Model, Some(name), machine);
            }
            Pick::Model(model) => {
                if let Some(provider) = asked {
                    self.set_chat(&ChatSetting::Model { provider, model });
                }
            }
            Pick::Effort(level) => self.set_chat(&ChatSetting::Effort(level)),
            Pick::Priority(on) => self.set_chat(&ChatSetting::Fast(on)),
        }
    }

    /// **The gear beside the workspace at `at`**: aim the window at it and
    /// open the settings on its Workspace pages — the one door to everything
    /// that is a workspace's own. A row that is not a workspace has no gear.
    pub fn settings_of(&mut self, at: usize) {
        let Some(Pick::Workspace(aim)) = self.choices().into_iter().nth(at).map(|c| c.pick) else {
            return;
        };
        self.dropup = None;
        self.servers.opening(&aim.channel);
        self.aim_at(&aim.channel, &aim.address);
        self.turn_to(crate::ui::Page::Roles);
    }

    /// **The door under a list of the chat's five**: close the list and open
    /// the page where the workspace's roles are set — what a chat runs on
    /// until the server takes a chat's own.
    pub fn roles_from_dropup(&mut self) {
        self.dropup = None;
        self.turn_to(crate::ui::Page::Roles);
    }
}

#[cfg(test)]
mod tests;
