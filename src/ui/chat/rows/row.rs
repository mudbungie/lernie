//! **One row of the chat pane** — the shape [`super`] projects every entry
//! into, split out of it at the design-time budget (bl-1d79). The projection
//! stays in [`super`]; this is only what a row is made of and the few ways
//! one is born.

use super::{FAILED, Kind, RETURNED, pair, role};
use crate::ui::chat::Fold;
use crate::ui::theme::{Bubble, Speaker};

/// **Which state a row's turn is in** (§4.45 item 5), read off the turn's
/// shape by [`role`] and never stored anywhere else.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Turn {
    /// Its final model prose stands: the counted line is for this turn.
    #[default]
    Answered,
    /// At rest with no final model prose after its working — it died, was
    /// stopped, or the operator spoke again first (bl-8b6a).
    Unanswered,
    /// The last turn, still running (bl-2101).
    Running,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Row {
    /// **The transcript entry this row was projected from**, by its name —
    /// the key a notch's seat names (`reply/rail` `row`), so a procedure
    /// run's marker (§4.47) finds the row it stands above. Empty on a row no
    /// entry made: the operator's own just-sent words.
    pub entry: String,
    pub who: String,
    pub said: String,
    /// **Whose voice this is, told by weight and never by hue** (STYLE §5,
    /// `theme::speaker`): the ink of the rule beside the block and of the
    /// header over it. It is decided HERE, where the entry is read, because
    /// the paint knows a row and only this knows what kind of entry made one.
    pub weight: Speaker,
    /// **Whether this row is a failure.** The one thing a transcript says that
    /// is a STATE rather than a speaker — so it is the one row whose rule is
    /// an accent (`State::Error`) instead of a weight, and colour still means
    /// state.
    pub failed: bool,
    /// What this row hides while it is folded, or `None` where it hides
    /// nothing — see [`fold`].
    pub fold: Option<Fold>,
    /// Said, or a step of the trail — see [`Kind`].
    pub kind: Kind,
    /// **The tool-use id that meets a call with its result** ([`pair`]) —
    /// carried for the pairing and never painted: an id is the wire's
    /// bookkeeping, not anything the operator reads.
    pub call: Option<String>,
    /// **Whether the server has yet to acknowledge it** ([`sent`]): the one
    /// row whose words wear the pending ink rather than the body's.
    pub pending: bool,
    /// **The fill this row stands on** (§4.45 item 7), decided here and not
    /// by the painter — see [`role`].
    pub bubble: Bubble,
    /// **Which state this row's turn is in** — running, at rest with its
    /// answer, or at rest without one (§4.45 item 5; bl-8b6a): what a
    /// working's fold and a step's stage read. Decided by [`role`].
    pub turn: Turn,
    /// **The exit code a call's result states**, where it states one — read
    /// off the result's own first line on the committed route (litany's
    /// envelope opens every result `Exit code: N`) and off the lane's own
    /// field on the live one, never inferred from the failure flag. The
    /// card's badge (DESIGN §4.48 item 2); `None` paints no badge.
    pub exit: Option<i32>,
    /// **A call's whole input**, as its opened card shows it above the
    /// output (bl-8b6a; [`pair::whole`]) — the head on the call line is
    /// elided, and this is everything it cut. Empty on every other row.
    pub input: String,
    /// **The call's other fields** (bl-81d0), one `key: value` line each,
    /// which the card shows under [`Self::input`] in the weak ink. Empty
    /// where the input is one key, and on every other row.
    pub fields: String,
}

impl Row {
    /// **A row that hides nothing and did not fail** — everything a person, a
    /// model or this seat itself put on the glass. One constructor rather than
    /// a `fold: None` at eight sites, because a row that hides something is
    /// the exception and naming the exception is what keeps it visible.
    pub(in crate::ui::chat) fn plain(who: String, said: String, weight: Speaker) -> Self {
        Self {
            entry: String::new(),
            who,
            said,
            weight,
            failed: false,
            fold: None,
            kind: Kind::Said,
            call: None,
            pending: false,
            bubble: role::born(weight, Kind::Said),
            turn: Turn::default(),
            exit: None,
            input: String::new(),
            fields: String::new(),
        }
    }

    /// The same row as a step of the trail.
    /// Stamp the entry the row came from.
    pub(in crate::ui::chat) fn from(mut self, entry: &str) -> Self {
        entry.clone_into(&mut self.entry);
        self
    }

    pub(in crate::ui::chat) fn as_(mut self, kind: Kind) -> Self {
        self.kind = kind;
        self.bubble = role::born(self.weight, kind);
        self
    }

    /// **A call, as the trail names it**: `name(<head of its input>)`, the
    /// id kept for the pairing and off the glass.
    pub(in crate::ui::chat) fn call(name: &str, input: &str, id: &str) -> Self {
        let (words, fields) = pair::whole(input);
        Self {
            call: Some(id.to_owned()),
            input: words,
            fields,
            ..Self::plain(pair::head(name, input), String::new(), Speaker::Model).as_(Kind::Call)
        }
    }

    /// **A result**, by the one word for how it ended, and the exit code it
    /// states where it states one.
    pub(in crate::ui::chat) fn result(
        id: &str,
        said: String,
        failed: bool,
        fold: Option<Fold>,
        exit: Option<i32>,
    ) -> Self {
        Self {
            entry: String::new(),
            who: if failed { FAILED } else { RETURNED }.to_owned(),
            said,
            // A tool answers for the model, not as it: a peer's weight.
            weight: Speaker::Peer,
            failed,
            fold,
            kind: Kind::Result,
            call: Some(id.to_owned()),
            pending: false,
            bubble: Bubble::Trail,
            turn: Turn::default(),
            exit,
            input: String::new(),
            fields: String::new(),
        }
    }
}
