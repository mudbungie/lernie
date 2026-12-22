//! **One pane, two homes** (DESIGN §4.48 item 8, §4.53): the two panes that
//! stand beside the column where the window has room, the two rails they
//! stand on, and the queries that decide where each is laid.
//!
//! # The home is a query, and the pane's state does not know it
//!
//! The trail ([`super::trail`]) and the conversation's pane
//! ([`super::pane`]) each stand or not as they always did; what the window
//! decides is where a standing one is painted. The trail docks while the
//! mode is advanced and the window has room for two rails
//! ([`Model::docked`]); the conversation's pane stands beside the column in
//! either mode wherever the window has room for one ([`super::Pane::beside`])
//! — it is the conversation's own, not a mode's. `crate::ui::overlay` and
//! `crate::ui::rail` each ask before painting. Nothing here is a second
//! field saying *this pane is on a rail*.
//!
//! # The config pane left the rail (bl-4124)
//!
//! It shared the context rail with the records while both were whole panes.
//! The rail is the conversation's now, and the config pane's subject is the
//! WORKSPACE — its lineages, its staged proposals and their verdicts — so it
//! is a page of the settings overlay in both modes (`super::page`), and the
//! field it stands on holds it alone.
//!
//! # The room is a reading of the window
//!
//! A rail that squeezed the column under its floor would be a column nobody
//! can read a transcript in, so the homes are decided once per frame from
//! the window's width ([`Model::housed`]; `crate::ui::rail::rails`): how
//! many rails at their floor fit beside the bar and the column's own floor.
//! Without room a pane floats as the simple mode lays it, and nothing is
//! lost — the pane an operator asked for is on the glass either way. The
//! reading is written down the way the bar's last pointer time is
//! (`crate::ui::bar::Bar::left_at`): an input fact the model's questions
//! need, taken at the top of the frame.

use super::Model;

/// **The two rails** (DESIGN §4.48 item 8), docked at the window's right
/// while the mode is advanced: the branch rail nearer the column, the
/// context rail at the edge.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Rail {
    /// The trail: the conversation's branch, and every act that crossed a
    /// server's boundary (§4.29, §4.35; `/trail`).
    Branch,
    /// The conversation's pane: its files and its activity (§4.53;
    /// `/records`).
    Context,
}

impl Rail {
    /// The two, in the order they are laid: the context rail first, so it
    /// takes the edge and the branch stands beside the column.
    pub const ALL: [Self; 2] = [Self::Context, Self::Branch];

    /// The rail's name, on its panel and in a complaint.
    pub(crate) const fn name(self) -> &'static str {
        match self {
            Self::Branch => "the branch rail",
            Self::Context => "the context rail",
        }
    }
}

impl Model {
    /// **Whether the branch rail is the trail's home** (§4.48 item 8): the
    /// mode is advanced, and the window has room for two rails.
    pub fn docked(&self) -> bool {
        self.settings.mode == crate::settings::Mode::Advanced && self.room
    }

    /// **Whether `rail`'s pane stands**, wherever it is laid.
    pub fn standing_on(&self, rail: Rail) -> bool {
        match rail {
            Rail::Branch => self.trail.is_some(),
            Rail::Context => self.recording(),
        }
    }

    /// **Whether `rail` is laid**: its pane stands, and has its home there.
    pub fn railed(&self, rail: Rail) -> bool {
        self.standing_on(rail)
            && match rail {
                Rail::Branch => self.docked(),
                Rail::Context => self.pane.beside,
            }
    }

    /// **Whether a pane floats over the conversation** — the
    /// switcher, the tuning pane, a listing, the window's own, the login
    /// pane, the fleet pane, an unmaking, the config pane, or one of the two
    /// railed panes while it has no rail. The question the shell and every
    /// pane-opening control share, asked once so no two float on one glass:
    /// a control that opened a second would replace what is standing without
    /// saying so. A railed pane is not a cover: the column stands beside it.
    pub fn covered(&self) -> bool {
        self.switching
            || self.tuning.is_some()
            || self.listing.is_some()
            || self.lookup.is_some()
            || self.login.is_some()
            || self.fleet.is_some()
            || self.unmaking.is_some()
            || self.configuring.is_some()
            || Rail::ALL
                .into_iter()
                .any(|rail| self.standing_on(rail) && !self.railed(rail))
    }

    /// **Write down how many rails the window has room for**, taken at the
    /// top of the frame — and keep the one-overlay rule where a home just
    /// went: two panes that stood railed may not both float, so the branch
    /// rail's yields, the conversation's pane being about what is selected.
    pub fn housed(&mut self, rails: usize) {
        self.room = rails >= 2;
        self.pane.beside = rails >= 1;
        let other = self.pane_floats() || self.configuring.is_some();
        if self.trail.is_some() && !self.docked() && other {
            self.trail = None;
        }
    }
}

#[cfg(test)]
mod tests;
