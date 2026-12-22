//! **What the window holds between frames**, and the one door a reply comes in
//! through.
//!
//! This file is the module list and the re-export surface; the struct itself
//! is [`held`], split out at the 300-line cap on the one seam left here. The
//! two change for different reasons: a pane that learns to hold something
//! grows the struct, and a pane that learns to DO something grows the list.
//!
//! Nothing here paints and nothing here dials. It is the snapshot a frame reads
//! and the rules for changing it, so every one of them is a pure function a
//! test reads back as a value.
//!
//! **[`Model::absorb`] is the single door, and it drops nothing.** A frame that
//! arrives is either content this build paints or a [`Notice`] the shell paints
//! *where that content would have been* — which is the reply vocabulary's own
//! policy (`crate::reply`, rung 2) honoured on the screen rather than only in
//! the type: a refusal and an unreadable frame are both visible rows, and
//! neither is a silent drop.

/// The one door a reply comes in through, and the leg that brought none.
mod absorb;
/// What a control does, whichever control did it.
mod acts;
/// Which workspace the window is aimed at, and the two questions asked of a name.
mod aim;
/// The ball pane between frames: the boards, the bindings, and the workspace's own.
mod board;
/// What a channel is, and what a gesture aimed down one must be addressed as.
mod channel;
/// One chat's own settings, and the one seam that knows their wire.
pub mod chat;
/// The claim a start leaves on the selection, and the row it stands in for.
mod claim;
/// The clients pane between frames: whether it is open, and what it filed.
mod clients;
/// The config pane between frames: which file it is pointed at.
mod config;
/// The deeper records between frames: the one read the pane posts.
mod deep;
/// A conversation's deletion: the one door the trashcan and `/delete` share.
mod delete;
/// The doctor pane between frames: open or not, and each channel's checks.
mod doctor;
/// A selector's dropup on the rule: which is open and whether it reloaded.
mod dropup;
/// Which composer box a row menu's navigation asked for the cursor in.
mod fill;
/// The agents page between frames: three words, five acts and its reads.
mod fleet;
/// One server, every name it is held under: the roster folded by address.
mod fold;
/// Removing an entry: the arming, the asking, and what its return does.
mod forget;
/// A selection the server no longer knows, and what retires it.
mod gone;
/// **What the window holds between frames** — the struct itself.
mod held;
/// The conversations kept at the bar's top, per seat.
mod kept;
/// The three panes that are pure listings, and the field that says which is up.
mod listing;
/// The login pane between frames: what it asks about, and the acts it spends.
mod login;
/// What the seat last heard that was not content, and how the shell says it.
mod notice;
/// The offers page between frames: the form, the minted offer, the acts.
mod offers;
/// The settings overlay's pages, and which one stands (§4.48 item 7).
mod page;
/// The conversation's pane between frames: open, its tab, its one file.
mod pane;
/// What a frame composed, and what a lost reply would mean for it.
mod posted;
/// The prices pane between frames: each channel's table and the acts' draft.
pub(crate) mod pricing;
/// The decision queue between frames: what is asking, and the acts on a row.
mod queue;
/// One pane, two homes: the rails, and the query that decides (§4.48 item 8).
mod rail;
/// The records pane between frames: open or not, and what its two reads filed.
mod records;
/// Registering this box: the URL typed, and where the one claim stands.
mod register;
/// What this seat sent and has not yet seen come back as the server's row.
mod sent;
/// **The accordion**: which server is open, and how the rest are ordered.
mod servers;
/// The spine's own state: the draft a fork is composed from.
mod spine;
/// A start, between its two acts.
mod start;
/// What hangs under a conversation, and whether it is on the glass.
mod subtree;
/// Which conversations are open as tabs, and what opens and closes one.
mod tabs;
/// The trail pane between frames: open or not, and what each channel has done.
mod trail;
/// The tuning pane between frames, and the four acts its controls spend.
mod tuning;
/// One overlay at a time: whatever stands is put down before another opens.
mod uncover;
/// An unmaking between frames: its subject, its arming, and whether it is asked.
mod unmake;
/// The keyboard walk between frames: its reveal, what it set out from, and the
/// switcher's four acts.
mod walk;
/// The window's own two panes: the servers' verb table, and what a needle found.
mod window;

pub use aim::{Aim, Stand};
pub use board::block::Authoring;
pub use board::{Bindings, Columns};
pub use channel::{Channel, Chunk, Held, UNHELD};
pub use chat::{ChatSetting, ChatSettings};
pub use config::{Configuring, Draft, Proposing};
pub use doctor::Diagnosis;
pub(crate) use dropup::choices::lane;
pub(crate) use dropup::machine;
pub use dropup::{Choice, Dropup, Pick, Reload, Selector, WORKER};
pub use fill::Fill;
pub use fleet::{Armed, Fleet, Trying};
pub use fold::Server;
pub use forget::Forgetting;
pub use held::Model;
pub use listing::Listing;
pub use login::Login;
pub use notice::{CONFIG_DOOR, Notice};
pub use offers::{Grade, Minted, Offering};
pub use page::{Group, Page, Seeking};
pub use pane::{Body, FileAt, Pane, PaneTab};
pub use posted::Posted;
pub use pricing::{Pricing, Table as PriceTable};
pub use queue::{Asking, Section};
pub use rail::Rail;
pub use records::Records;
pub use register::{Phase as Claim, Registering};
pub use sent::Sent;
pub use servers::Servers;
pub use spine::Forking;
pub use start::{Phase, Spread, Start};
pub use subtree::Tally;
pub use tabs::Tab;
pub use trail::{Trail, Trailing};
pub use tuning::{Edit, Tuning};
pub use unmake::Unmaking;
pub use walk::Walk;
pub use window::{Hits, Lookup, Pages};

#[cfg(test)]
mod tests;
