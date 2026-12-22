//! **The activity tab of the conversation's pane**: what the selected
//! conversation is, what its loop did, what governs it and what it has not
//! read yet (bl-2cf7, bl-4124; yog's `docs/REMOTE.md` §8.5; DESIGN §4.53).
//!
//! # Every row is the server's answer
//!
//! It opens on its subject — the SELECTED CONVERSATION — its reads stand
//! while the pane is open on one (`crate::state::Standing::records`), and
//! everything on it is what the server answered: this tab holds no state at
//! all beyond the two drafts an act is composed from.
//!
//! # It is laid in the item (bl-4124)
//!
//! It was a covering pane of wrapped same-weight lines, dense because it had
//! to fit a window it covered. It is a tab of a pane that scrolls beside the
//! column now, so each fact is an item (`docs/STYLE.md` §5): the sentence
//! that names it in ink, the rest under it in weak ink or a state's, the act
//! on it at the right end — beneath the words at this width, where an item
//! stacks. What the worktree holds left for the files tab
//! (`crate::ui::pane::files`), which is where a file is opened.
//!
//! # Every empty state is a sentence, and the sentences differ
//!
//! A conversation nobody has been answered about is not one whose loop did
//! nothing ([`NOT_ANSWERED_STEPS`] vs [`NO_STEPS`]) — the same doctrine the
//! conversation list wrote down first.
//!
//! # What is painted is words, computed beside the paint
//!
//! Every line a half paints comes off a pure function of the row, so the suite
//! reads the sentence rather than the layout — the same reason
//! `RoleRow::runs_on` is a method. The class tokens ride verbatim
//! (`crate::reply` rung 3): a `framing` or a `wound` this build has no word
//! for paints as itself. The halves are modules of their own (bl-d1ae), and
//! their sentences travel with the paint that says them; they are re-exported
//! here, because a sentence's home on the crate's surface is the pane it is
//! read on.

/// The cascade: the stop that takes the subtree with it.
pub mod cascade;
/// One step's records, under the row that addresses them.
pub mod drill;
/// The two sentences a walked file and a bounded preview are said in.
mod files;
/// The conversation's own row, as the pane's header.
pub mod header;
/// The undelivered mail waiting in its inbox.
pub mod mail;
/// The spine half: what the history is anchored to, and the fork off it.
pub mod spine;
/// The steps half: what the loop did, and the sentences a step carries.
mod steps;
/// The workflow mark on the governing half, and the two acts on it.
pub mod workflow;

use crate::ui::Model;

pub use files::previewed;
pub use steps::{auth, headline, orphaned, provenance, wounded};

/// **The word typed after the slash** that opens it (`crate::ui::slash`).
pub const WORD: &str = "records";
/// The steps half's own heading.
pub const STEPS_HEAD: &str = "steps";
/// What the steps half says before the first answer.
pub const NOT_ANSWERED_STEPS: &str = "waiting to hear what this conversation has done";
/// What it says for a loop that answered, and has taken no step. A fact about
/// the conversation, and the one empty state here that is not a wait.
pub const NO_STEPS: &str = "it has taken no step yet";
/// What the files half says before the first answer.
pub const NOT_ANSWERED_FILES: &str = "waiting to hear what its worktree holds";
/// The worktree's absence — a different claim from an empty listing, and the
/// wire keeps them two on purpose.
pub const NO_WORKTREE: &str = "no worktree stands for this conversation";
/// The listing of nothing, which is the other claim.
pub const EMPTY_WORKTREE: &str = "the worktree holds nothing";
/// Said under a listing the server cut short of the worktree.
pub const TRUNCATED: &str = "…and more — the listing was cut short";

/// Paint the tab's body and take the clicks on it. Answers whether there
/// was one to paint: none where the pane is not open on a conversation.
pub fn render(ui: &mut egui::Ui, model: &mut Model) -> bool {
    if !model.recording() {
        return false;
    }
    // **Each half opens with its own section** (`theme::paint::section`), so
    // the word and the hairline that divide two halves are one thing on the
    // glass and one call in the code. The scroll is the pane's.
    let steps = model.records.steps.clone();
    header::render(ui, model);
    steps::half(ui, model, steps.as_ref());
    spine::render(ui, model);
    mail::render(ui, model);
    true
}

#[cfg(test)]
mod tests;
