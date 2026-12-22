//! **What wants a person, counted and reached** (bl-23b2): the `!` on a
//! chat's row is the whole of what says a conversation is asking
//! (`Model::tally`), and this is the two things the window still does about
//! it from outside a row — count them across every server, and go to the
//! first.
//!
//! **There is no list of them.** The pane that listed every asking
//! conversation is retired; the count is read off the roster's own rollup
//! (`WsRow::attention`, the `workspaces` read every seat already holds), so
//! nothing here asks the server a question of its own.

use super::{Aim, Model};
use crate::ui::Channel;

impl Model {
    /// **What the operator calls the conversation `seen` answered**: the
    /// aimed workspace's row for it, and the internal id only where that is
    /// not at hand. The receipt names it by id, which no other surface
    /// paints.
    pub(super) fn seen_name(
        &self,
        channel: &Channel,
        acked: &crate::reply::queue::Acknowledged,
    ) -> String {
        let aimed = self
            .aim
            .as_ref()
            .is_some_and(|aim| aim.channel == channel.name && aim.address == acked.workspace);
        self.convs
            .iter()
            .find(|row| aimed && row.root_id == acked.agent)
            .map_or_else(
                || format!("{}/{}", acked.workspace, acked.agent),
                |row| row.display.clone(),
            )
    }

    /// **How many conversations are asking**, across every server that dials
    /// — counted a server at a time (bl-13b9): two channels dialling one
    /// address are one server, and its count taken twice is a lie in green.
    /// A channel that will not dial keeps the workspaces it last answered,
    /// and a count off them is one nobody can act on (bl-4cac).
    pub fn alerts(&self) -> u64 {
        self.asking().iter().map(|(_, asking)| asking).sum()
    }

    /// Every workspace holding a conversation that asks, with how many, in
    /// the roster's order.
    fn asking(&self) -> Vec<(Option<Aim>, u64)> {
        self.folded()
            .iter()
            .filter(|server| !matches!(server.held(), crate::ui::Held::Unheld(_)))
            .flat_map(|server| {
                server
                    .workspaces()
                    .into_iter()
                    .filter(|workspace| workspace.attention > 0)
                    .map(|workspace| (server.aim(&workspace), workspace.attention))
                    .collect::<Vec<_>>()
            })
            .collect()
    }

    /// **Go to the first chat that wants a person**: the first marked row of
    /// the aimed workspace that is not already the one shown, and where it
    /// holds none, the first other workspace that says one of its own is
    /// asking — whose rows then carry the mark. Two views and no wire of its
    /// own: the doors a click on a row and a pick of a workspace already
    /// spend.
    pub fn next_alert(&mut self) {
        let here = self
            .convs
            .iter()
            .filter(|row| row.depth == 0 && self.conversation.as_ref() != Some(&row.root_id))
            .find(|row| self.tally(row).alert)
            .map(|row| row.root_id.clone());
        if let Some(root_id) = here {
            self.select(&root_id);
            return;
        }
        let elsewhere = self
            .asking()
            .into_iter()
            .filter_map(|(aim, _)| aim)
            .find(|aim| self.aim.as_ref() != Some(aim));
        if let Some(aim) = elsewhere {
            self.aim_at(&aim.channel, &aim.address);
        }
    }
}

#[cfg(test)]
mod tests;
