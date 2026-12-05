//! **A row's choices** — the acts the queue pane offers on one waiting row,
//! split from [`super`] at the cap on the seam the pane's own doc draws: that
//! file paints the rows and this is the one list of what can be done about
//! one.
//!
//! **The choices are the queue's own acts and no others**: `seen`, and where
//! a call is parked the three verdicts — `pass` for this call, for this
//! conversation and for this workspace, which are the baseline's *once*,
//! *this session* and *always* on this wire's own words (REMOTE's scopes),
//! then `refuse` and `hold`. It was the ask box's list and the pane read it
//! from there; the box is gone (bl-8b6a) and the list moved here whole.
//!
//! **Which reaches `pass` is offered at is the held row's to say** (yog
//! bl-0da6; bl-da16). The server refuses every reach but the call for a call
//! it classified secret or destructive, so the classification and the reaches
//! it permits ride the wire on the row (`Held::scopes`), because REMOTE's
//! rule is that a seat never re-derives either from the reason's prose; a
//! row that lists none is an older server, and offers all three — the
//! refusal still lands on the rule, and the call-scoped rows always go
//! through.

use crate::reply::queue::QueueRow;
use crate::ui::{Channel, Model};

/// **One choice**: `seen`, or a verdict at a scope.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Choice {
    Seen,
    Verdict(&'static str, &'static str),
}

impl Choice {
    /// The words on the control.
    pub fn word(self) -> String {
        match self {
            Self::Seen => super::SEEN.to_owned(),
            Self::Verdict(verdict, scope) if scope == crate::verbs::capability::CALL => {
                verdict.to_owned()
            }
            Self::Verdict(verdict, scope) => super::wider(verdict, scope),
        }
    }

    /// **What the choice does to the parked call**, one sentence (DESIGN
    /// §4.46 item 2) — the scope said where it is wider than the one call.
    pub fn help(self) -> String {
        match self {
            Self::Seen => "marks the ask seen; the call stays parked".to_owned(),
            Self::Verdict(verdict, scope) => {
                let does = match verdict {
                    "pass" => "lets the call run",
                    "refuse" => "refuses the call",
                    _ => "keeps the call parked for a later answer",
                };
                if scope == crate::verbs::capability::CALL {
                    does.to_owned()
                } else {
                    format!("{does}, and every call like it in this {scope}")
                }
            }
        }
    }

    /// The op the control fires, which is its tag.
    pub(crate) fn op(self) -> &'static str {
        match self {
            Self::Seen => crate::verbs::SEEN.word,
            Self::Verdict(..) => crate::verbs::ANSWER.word,
        }
    }

    /// Whether it settles more than the one held call — the pane stands
    /// these under their own line.
    pub fn wider(self) -> bool {
        matches!(self, Self::Verdict(_, scope) if scope != crate::verbs::capability::CALL)
    }
}

/// **The choices a row offers**, in order: `seen`; where a call is parked,
/// `pass` at each reach the row lists — in `SCOPES`' order, which is the
/// wire's, and only the reaches this build can spell, so a word a newer
/// server adds is not offered rather than offered unsaid — and all three
/// where it lists none; then `refuse` and `hold` for the one call.
pub fn choices(row: &QueueRow) -> Vec<Choice> {
    let mut out = vec![Choice::Seen];
    if let Some(held) = &row.held {
        let listed =
            |scope: &&str| held.scopes.is_empty() || held.scopes.iter().any(|s| s == scope);
        out.extend(
            crate::verbs::SCOPES
                .iter()
                .copied()
                .filter(listed)
                .map(|scope| Choice::Verdict("pass", scope)),
        );
        out.push(Choice::Verdict("refuse", crate::verbs::capability::CALL));
        out.push(Choice::Verdict("hold", crate::verbs::capability::CALL));
    }
    out
}

/// **Answer with one choice**: the two doors.
pub fn answer(model: &mut Model, channel: &Channel, row: &QueueRow, choice: Choice) {
    match choice {
        Choice::Seen => model.post_seen(channel, row),
        Choice::Verdict(verdict, scope) => model.post_answer(channel, row, verdict, scope),
    }
}

#[cfg(test)]
mod tests;
