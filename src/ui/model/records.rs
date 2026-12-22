//! **The records pane between frames** (bl-2cf7): open or not, and the acts
//! that open and close it.
//!
//! # It holds no state of its own
//!
//! Every row on it is the server's answer, filed on [`Model`] whether or not
//! the pane is open, and the fork's two words are a bare field
//! (`super::spine`). Since bl-4124 it is the activity tab of the
//! conversation's pane (`super::pane`), so *open* is that pane's word and
//! this file keeps the question the standing set asks: is the pane open ON a
//! conversation.
//!
//! # The reads stand on the pane, and are retired with their subject
//!
//! The subject is the SELECTED CONVERSATION where tuning's is the aimed
//! workspace: the reads stand while the pane is open on one and only then
//! (`crate::state::Standing::records`), so what it paints is always the
//! server's fact and never this end's prediction. When the subject moves
//! ([`Model::select`], [`Model::aim_at`]) the ANSWERS go and the pane stays
//! open, because a pane left painting the last conversation's records under
//! a new selection's name is the one thing it may not do.

use super::{Model, PaneTab};

/// **What the records pane has been answered** — its seven reads, held
/// together.
///
/// One struct rather than seven fields on [`Model`], for `super::listing`'s
/// reason one layer over: they are one pane's questions about one subject, and
/// they are retired together the moment that subject moves
/// ([`Model::retire_records`]). Seven options spread across the model would be
/// seven places to remember, and forgetting one paints a conversation's
/// records under another conversation's name.
///
/// Every one is `None` until an answer lands, which is the reading
/// [`Model::roles`]'s option carries: nobody has been answered is not the same
/// claim as a conversation whose loop did nothing.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Records {
    /// The steps its loop has taken (§4.18).
    pub steps: Option<crate::reply::steps::Steps>,
    /// What its worktree holds (§4.18).
    pub files: Option<crate::reply::files::Files>,
    /// Its spine — every operable commit, and the cards off them (§4.29).
    pub rail: Option<crate::reply::rail::Rail>,
    /// The config commit governing it (§4.29).
    pub governing: Option<crate::reply::governing::Governing>,
    /// Its own row, whole — the pane's header (§4.32).
    pub agent: Option<crate::reply::agent::Agent>,
    /// Its undelivered mail (§4.32).
    pub mail: Option<Vec<crate::reply::inbox::Row>>,
    /// **One step's records**, and the one of the seven that is POSTED rather
    /// than standing: it is asked about a row, by the control on that row.
    /// Which step it is about is the answer's own `seq`, so nothing here is a
    /// second name for it (`super::deep`).
    pub drilled: Option<crate::reply::step::Step>,
}

impl Model {
    /// **The selected conversation's own row — where the read answered THAT
    /// conversation** (bl-3b46). The read is filed for whatever it answered,
    /// and nothing retires it when the selection is cleared for a start or an
    /// answer lands after a switch; so every reader asks here, and the
    /// question is derived from the selection rather than kept in step with
    /// it. A spend, an offer or a descent read for one conversation is never
    /// painted against another's name, or against none.
    pub fn agent(&self) -> Option<&crate::reply::agent::Agent> {
        self.records
            .agent
            .as_ref()
            .filter(|row| self.conversation.as_deref() == Some(row.agent.as_str()))
    }

    /// **Open the conversation's pane on its activity**, or do nothing
    /// where no conversation is selected: `/records` and a row's menu name a
    /// subject, and a pane opened on none would answer neither.
    pub fn begin_records(&mut self) {
        if self.conversation.is_some() {
            self.show_pane(PaneTab::Activity);
        }
    }

    /// **Whether the pane is open on a conversation** — beside the column
    /// or floating (`super::rail`). The standing reads' whole gate.
    pub fn recording(&self) -> bool {
        self.pane.open && self.conversation.is_some()
    }

    /// **Collapse it.** The answers stay, for the reason the roles do: the
    /// next open on the same conversation is about the same records, and the
    /// standing read replaces them anyway.
    pub fn close_records(&mut self) {
        self.pane.open = false;
    }

    /// **The records go with the conversation they answer** — called by the
    /// two acts that move the subject, so no row outlives what it is about.
    /// The pane itself stays as the operator left it (`super::pane`).
    pub(super) fn retire_records(&mut self) {
        // **The file goes with them**: a path is a path in ONE conversation's
        // worktree, and a box left over a new selection would save there.
        self.close_file();
        // **One assignment, because the answers are one value** ([`Records`]):
        // a pane whose reads are retired field by field is a pane with a read
        // somebody will forget.
        self.records = Records::default();
        // **The draft goes with them** (`super::spine`), which the answers do
        // not need to say: a goal typed for one conversation is a sentence
        // about that one, and a box left standing over a new selection would
        // fire it at whatever is selected next.
        self.forking = crate::ui::Forking::default();
        // **And so does the arming** (`crate::ui::records::cascade`), for a
        // sharper form of the same reason: a name typed to admit ONE
        // conversation's subtree, left standing over the next selection, is an
        // arming for a conversation nobody armed. It cannot fire at one — the
        // control compares the box against the row it is painted beside — but
        // a box that still reads the old name is a control that looks armed.
        self.cascade = String::new();
    }

    /// **Stop the selected conversation and everything under it**, or do
    /// nothing where nothing is aimed at, nothing is selected, or the box does
    /// not hold the name.
    ///
    /// The three gates are one reading rather than three arms of a control, on
    /// `super::spine::Model::post_fork`'s own terms: every state they exclude
    /// is one the pane cannot paint this control in, so they make the states
    /// unreachable rather than merely unlikely.
    ///
    /// **The arming is not spent** (DESIGN §4.20): the refusal is the common
    /// answer here, and clearing the box would charge a retype for the
    /// server's *no*.
    pub fn post_cascade(&mut self) {
        let (Some(aim), Some(agent)) = (self.aim.clone(), self.conversation.clone()) else {
            return;
        };
        let armed = self
            .agent()
            .is_some_and(|row| crate::ui::records::cascade::armed(row, &self.cascade));
        if !armed {
            return;
        }
        self.outbox.push(super::Posted::act(crate::verbs::stop(
            aim.address,
            agent,
            // **The boundary field, at its one site in this window.** litany
            // bl-3114 made every litany stop take its children, so yog retires
            // this field at its next PROTOCOL bump (yog bl-6efc) — and what
            // the bump deletes here is this line.
            true,
        )));
    }
}

#[cfg(test)]
mod tests;
