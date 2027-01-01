//! **The structural doors**: the words this binary answers itself, which are
//! not gestures and cannot be rows of the gesture table.
//!
//! [`super`] is emphatic that its table is data — every row a word and its
//! parameters, *"all of them named strings"* — and that `start` and `ask`
//! cannot be rows of it precisely because their arguments are not: a nested
//! object is not a word an operator types. That reasoning holds and this
//! module does not widen it. **The class is *a word whose grammar the gesture
//! table cannot express*** (bl-28a4), which is what `ops` joins it on: its one
//! parameter is a NUMBER, so it is no more a row than a nested object is —
//! and it has an optional shape besides, which a list of field names cannot
//! spell either. What it fixes is that the help surface did not
//! know it (bl-6bda, bl-81dd): the usage listed eleven words, `lernie help
//! <verb>` answered a page for seven, and the other four were refused with
//! *"no verb named `ask`"* — a sentence that is false in the only sense the
//! operator means it, byte for byte identical to what a typo earns, on the one
//! surface whose whole job is to answer with no server up.
//!
//! **A door is a word, a usage line and prose, with no envelope behind it.** It
//! builds nothing and routes nothing, so it costs no second implementation of a
//! gesture — which is the whole objection the gesture table's own doc raises
//! against admitting these four.
//!
//! **Its arguments are STORED, where a gesture's are computed**, and the
//! difference is the point rather than an inconsistency. A gesture's parameters
//! are envelope fields, so its usage line is derived from the thing that must
//! not drift from it. A door fills no envelope, so its arguments exist only to
//! be printed — the printed line IS the fact, including the one shape a list of
//! field names cannot spell, `help`'s optional `[<verb>]`.

/// One word this binary answers itself.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Door {
    /// The word typed.
    pub word: &'static str,
    /// The arguments exactly as the usage line prints them; empty for none.
    pub takes: &'static str,
    /// How many arguments it accepts, fewest and most. `help` is the only door
    /// where the two differ, and it is why this is a pair rather than a count.
    pub arity: (usize, usize),
    /// One line: what the word is for.
    pub summary: &'static str,
    /// The page, and the paragraph the usage prints under the word. **One
    /// home**: the usage used to carry this prose by hand beside a table that
    /// could not reach it.
    pub detail: &'static str,
}

impl Door {
    /// The line an operator types.
    pub fn usage(&self) -> String {
        if self.takes.is_empty() {
            format!("lernie {}", self.word)
        } else {
            format!("lernie {} {}", self.word, self.takes)
        }
    }

    /// **The arity refusal**, in the same words the gesture table's is — so a
    /// real word typed with the wrong number of arguments is told what it takes
    /// rather than that it is not an argument this binary recognises.
    pub fn refused(&self, got: usize) -> String {
        let (least, most) = self.arity;
        // **The whole range, not just its top.** `help` was the only door
        // with a range when this was written and *at most one* was true of
        // it; `start`'s optional work target (bl-4371) made a second, where
        // that wording would say nothing about the two it also requires.
        let takes = if least == most {
            format!("{least}")
        } else {
            format!("{least} to {most}")
        };
        format!(
            "`lernie {}` takes {takes} argument(s) and got {got} — usage: {}",
            self.word,
            self.usage()
        )
    }
}

/// The door that word names, if it is one.
pub fn find(word: &str) -> Option<Door> {
    TABLE.iter().find(|door| door.word == word).copied()
}

/// Every door, in the order the usage prints them.
pub fn table() -> Vec<Door> {
    TABLE.to_vec()
}

/// The composite that begins a conversation.
pub const START: Door = Door {
    word: "start",
    takes: "<workspace> <goal> [<dir>] [--role <name>]",
    arity: (2, 5),
    summary: "begin a conversation on that workspace, optionally aimed at a directory and a role",
    detail: "The start family's two acts (yog's REMOTE §8.1), staged and \
             fired in one process. Not a gesture but both of them: a \
             `prepare`, then a `prompt` carrying the body that answered it \
             straight back. Both reply streams print; the exit code is the \
             fire's. It is one word because the thing between the two acts is \
             a local — the staged body, held while the second is composed — \
             and a nested object is not a word an operator types, which is why \
             it is a door here rather than a row of the gesture table. \
             NAME A DIRECTORY and the start is staged on the path rung \
             instead of the bare one: the conversation's driver runs THERE, \
             and the server's own target preamble is prepended to the goal. \
             Without it the conversation is born wherever the server puts a \
             bare one, and a directory named in the goal's prose is a request \
             the tools are free to ignore. The path is on the SERVER's box and \
             this seat does not check it; a path that is not there is refused \
             over the wire, in the server's own words. \
             NAME A ROLE and the conversation is born on it (REMOTE §9.21) — \
             the soul, the provider assignment and the tool grant the \
             workspace's governing config declares under that name, which is \
             how a planning conversation is started rather than a working one. \
             It is stated on the FIRE and not on the stage, because which role \
             you want is the choice made between the two acts. Without it the \
             conversation is born on the server's default, and a role the \
             governing config does not declare is refused there, before any \
             branch or worktree exists.",
};

/// The escape hatch, which is the surface.
pub const ASK: Door = Door {
    word: "ask",
    takes: "<envelope>",
    arity: (1, 1),
    summary: "one gesture envelope, written out",
    detail: "Any op — including one this build has never heard of — as the \
             JSON object the boundary carries, with `op` the discriminant and \
             every parameter a named field. This is not a fallback: it is the \
             surface, and the typed verbs are its shorthand. Quote it as one \
             argument. It goes down the channel its `workspace` names, exactly \
             as a typed verb does, and an op the far end does not know refuses \
             in band naming it.",
};

/// What this box holds, said without dialling any of it.
pub const ENTRIES: Door = Door {
    word: "entries",
    takes: "",
    arity: (0, 0),
    summary: "describe every channel this box holds, without dialling any",
    detail: "The default server first, then one row per workspace held \
             elsewhere, each with its address or the reason it has none. It \
             opens no socket, so it answers with every server down — and a \
             half-provisioned channel says which file is missing beside the \
             ones that are fine. Material reaches these directories by \
             `lernie register`, or by the operator's hand.",
};

/// **The trail, as deep as it is asked for** — the one door that carries a
/// number, and the reason [`super::trail::DEPTH`] is a constant rather than a
/// literal at the pane.
///
/// **The depth is optional and the default is the seat's own** (bl-28a4). The
/// wire refuses an envelope without `max`, so the word cannot simply leave it
/// out; what it does instead is spell the same figure the window's pane asks
/// for, from the same constant. A word that refused without a number would be
/// making an operator answer a question the wire asked the SEAT — and the seat
/// already has an answer written down.
pub const OPS: Door = Door {
    word: "ops",
    takes: "[<max>]",
    arity: (0, 1),
    summary: "everything done on this server, from any window or box, newest last",
    detail: "The trail of what a server has DONE — one row per act, with the \
             command it ran and how it ended. It names no workspace, so its \
             subject is EVERY channel this box holds and the answer is their \
             union. The depth is how many rows to ask for and it is optional: \
             without one the word asks for the same depth the window's own \
             trail pane does, which is deliberately larger than a screen \
             because what an operator is looking for is the row before the one \
             that broke.",
};

/// **Whether this box is wired** (bl-9bbb) — the door whose one argument is
/// optional because the box it diagnoses may hold no workspace at all.
pub const DOCTOR: Door = Door {
    word: crate::verbs::DOCTOR,
    takes: "[<workspace>]",
    arity: (0, 1),
    summary: "whether this machine is wired, one row per check",
    detail: "One row per check — the wire material, the address it names, what \
             the server actually bound, the git identity it commits under — \
             each saying what it found and whether that holds, with the \
             server's own remedy under a row that does not. Bare, its subject \
             is EVERY channel this box holds, each answering for itself. \
             Naming a workspace asks that workspace's server alone and adds two \
             checks: whether a conversation there would reach a model, and who \
             is registered to reach it. It reads and never writes.",
};

/// **One row of the price table, written or deleted** (REMOTE §9.23) — a door
/// because its rates are numbers that may be absent ([`super::prices`]).
pub const PRICE: Door = Door {
    word: super::prices::PRICE,
    takes: "<provider> <model> <input> <output> [<cache_read> [<cache_write>]] | off [--on <channel>]",
    arity: (3, 8),
    summary: "price one provider's model, in USD per million tokens, or unprice it",
    detail: "Writes the row the server prices that (provider, model) by — a \
             `*` model covers every model that provider serves and the table \
             does not name — and answers with the whole table as it now \
             stands. A rate left off is zero, so `0 0` is a subscription: \
             priced at nothing, which is a different fact from unpriced. \
             `off` in place of the rates deletes the row. The provider must \
             be a row the workspace's `providers` names, and the server refuses \
             one it has no row for, in its own words. The table is one \
             server's, so the row is written down ONE channel: the one \
             `--on` names (a name `lernie entries` lists), or the only one \
             this box holds — a box holding several refuses an unnamed write, \
             naming them.",
};

/// **The spend bound, set or lifted** (REMOTE §9.23) — a door for
/// [`PRICE`]'s reason: its one argument is a number or nothing.
pub const CEILING: Door = Door {
    word: super::prices::CEILING,
    takes: "<usd> | off [--on <channel>]",
    arity: (1, 3),
    summary: "bound the world's priced spend, or lift the bound",
    detail: "Sets the ceiling on the world's priced spend, and answers with \
             the price table, the bound and the spend as they now stand. At \
             or over it the server starts no new conversation and refuses \
             every running one's tool calls in band — never a kill. Moving \
             the bound back over the spend — raising it, or `off` — lets the \
             next call through; a conversation that stopped on the refusal \
             is prompted again. The bound is one server's, so it is set down \
             ONE channel, chosen as `price` chooses it.",
};

/// **This box registering itself** (yog's `docs/REMOTE.md` §15.1) — a door
/// because nothing crosses the boundary until the entry it files exists.
pub const REGISTER: Door = Door {
    word: crate::seat::register::WORD,
    takes: "<url>",
    arity: (1, 1),
    summary: "join a workspace with a one-time registration URL, using a key made on this box",
    detail: "Claims the offer an operator minted for this box. The URL is the \
             whole of what was handed over — \
             `https://<host>/yog/register/<code>`, by eye, by paste or off a \
             QR symbol — and it works once. This box makes its own ML-DSA-87 key, \
             sends only the public half over HTTPS (verified against the \
             public web's certificate roots), and files what comes back with \
             its private key as an entry under <data root>/wire/workspaces/, \
             named for the workspace; the private key never leaves this box. \
             It then prints a six-character CONFIRMATION WORD. The operator \
             approves the offer whose row shows the same word, from a seat \
             that is already connected; until then the server refuses this \
             box everything, which is said as waiting for approval. An entry \
             this box already holds under that workspace's name is never \
             overwritten: the word refuses and says so. A URL that is \
             unknown, expired or already used cannot be claimed, and a new \
             offer is the remedy.",
};

/// The word whose subject is this binary.
pub const HELP: Door = Door {
    word: "help",
    takes: "[<verb>]",
    arity: (0, 1),
    summary: "what a word takes and what it answers with",
    detail: "With no argument, the usage and every word this binary answers. \
             With one, that word's own page — a gesture verb or one of the \
             doors alike, because a page an operator is offered has to be \
             reachable for every word the list names. Its subject is this \
             binary rather than a world, so it answers with no server up and \
             no channel provisioned. `--help` and `-h` are the same word.",
};

/// Every door, in the order the usage prints them: the six that cross a
/// wire, the one that claims an offer, then the two that answer with no
/// server up.
const TABLE: &[Door] = &[
    START, ASK, OPS, DOCTOR, PRICE, CEILING, REGISTER, ENTRIES, HELP,
];

#[cfg(test)]
mod tests;
