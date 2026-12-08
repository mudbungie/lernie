//! **The capability boundary's two acts** — what an operator does about a
//! conversation's tool calls (yog's `docs/REMOTE.md` §5, §9.11; bl-bce2).
//!
//! A fifth rows file, on the seam [`super::rows`]'s own doc keeps drawing.
//! [`super::conversation`] is what an operator does TO a conversation,
//! [`super::records`] is what they look under one for, [`super::spine`] is
//! what its history is anchored to — and this is what they do about the
//! **boundary** it runs behind: take away and give back the standing
//! permission to make tool calls at all.
//!
//! **No call waits for an operator** (REMOTE §3.2, major 20). The control has
//! two verdicts, pass and refuse, and a refusal is said to the model in band —
//! so there is no parked invocation to answer and no third act here. A model
//! that needs a decision asks in prose, and the reply is an ordinary message.
//!
//! [`REVOKE`] and [`RESTORE`] write standing policy and launch nothing.
//! **Neither can be refused, and that is why both are always offered.** A
//! floor is a row appended to the server's trail and the reply is re-derived
//! from that trail afterwards, so `restore` on a conversation that was never
//! floored is not an error and `restore` under a still-floored ancestor leaves
//! the floor standing and SAYS so. There is no rank to read and nothing to
//! guess (`crate::ui::composer::acts`).

use serde_json::Value;

use super::Verb;

/// **The floor, raised.**
pub const REVOKE: Verb = Verb {
    word: "revoke",
    params: &["workspace", "agent"],
    flags: &[],
    summary: "refuse everything but a read on this conversation, and its descendants",
    detail: "Stops letting the conversation act: from its next tool call, \
             everything but a read is refused in band, and the model is told \
             to ask you in prose rather than rephrase the call. It keeps its \
             branch and keeps reading, so nothing is lost and nothing is \
             killed. It covers the conversation and everything below it, \
             including children it has not spawned yet. Nothing waits for an \
             approval: there is no call to release, and `restore` is the way \
             to let it act again.",
};

/// **The floor, lowered.**
pub const RESTORE: Verb = Verb {
    word: "restore",
    params: &["workspace", "agent"],
    flags: &[],
    summary: "let this conversation act again",
    detail: "Lifts a floor `revoke` put on the conversation: its calls are \
             adjudicated by the ordinary policy again, from its next one. It \
             drives nothing — prompt or nudge the conversation to have it \
             carry on. If an ancestor is still revoked the conversation stays \
             floored under it, and the reply says so rather than claiming a \
             restore it did not make.",
};

/// The floor, raised.
pub fn revoke(workspace: String, agent: String) -> Value {
    REVOKE.built(vec![workspace, agent], &[])
}

/// The floor, lowered.
pub fn restore(workspace: String, agent: String) -> Value {
    RESTORE.built(vec![workspace, agent], &[])
}

#[cfg(test)]
mod tests;
