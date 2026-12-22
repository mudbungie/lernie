//! **The window** — the seat's whole reason to exist (yog's `docs/REMOTE.md`
//! §7, §8.2, §9.7; DESIGN §4.11).
//!
//! # The frame renders a snapshot and does nothing else
//!
//! Every function below takes what it is given and paints it. Nothing here
//! dials, reads a file, blocks or waits: a frame that could do any of those is
//! a frame that can freeze, and a frozen window is the one failure a seat has
//! no excuse for. What fills the [`Model`] is [`crate::offframe`], and the
//! frame's whole side of it is one `settle` at the top of an update.
//!
//! The one thing a frame *produces* is [`Model::outbox`]: the gestures a click
//! or a keystroke composed, drained by whoever can send them. A frame that
//! posted its own gesture would be a frame that waits.
//!
//! # It fires through the verb table, not beside it
//!
//! A composed gesture is built by [`crate::verbs`] — the same rows
//! `lernie message` spends. So the window and the command line are two
//! serializations of one surface rather than two spellings of a gesture, which
//! is REMOTE §3's rule read one more time.
//!
//! # Every assertion about this module goes through the paint probe
//!
//! `crate::paint_probe` is the one walk and
//! `rules/no-hand-rolled-paint-walk.yml` is why. A galley reports the string
//! that went IN, so a label the toolkit elided to `…` reads back whole and
//! every assertion against it is blind to truncation. That rule arrived here
//! with this window, as a rule and not as a memory.

/// The `act:<op>` token a control carries so interface drift is catchable.
pub mod act;
/// The bar: the aimed workspace's conversations down the left edge (§4.44).
pub mod bar;
/// The ball pane: the board, the bindings, and what the aimed workspace holds.
pub mod board;
/// The chat pane: one conversation, entry by entry.
pub mod chat;
/// The place a trail is cut in — the second destructive act's own pane.
pub mod clear;
/// The clients pane: which machines may execute for a workspace, and what they offer.
pub mod clients;
/// The commands pane: every op each server has a word for, and what each does.
pub mod commands;
/// The composer: what an operator types, and the gesture it becomes.
pub mod composer;
/// The config pane: the files a workspace's policy is written in, and their settings.
pub mod config;
/// The connections page: every channel this box holds, in full, and removing an entry.
pub mod connections;
/// A conversation's row under its workspace, and the words a row is made of.
pub mod convs;
/// The live dock: what runs under the aimed workspace, folded above the rule (§4.42).
pub mod dock;
/// The doctor pane: whether this box is wired, one row per check.
pub mod doctor;
/// The find pane: text found across everything these servers can see.
pub mod find;
/// The fleet pane: running a workspace's balls, watching them, and what they did.
pub mod fleet;
/// The keyboard: every act this window affords, without a pointer.
pub mod keys;
/// The login pane: what a workspace can sign in to, and the act that signs it in.
pub mod login;
/// What the window holds between frames, and how a reply becomes part of it.
pub mod model;
/// The offers page: mint an offer for a new device, approve or decline the pending.
pub mod offers;
/// The overlay: the one frame every pane floats in (§4.42).
pub mod overlay;
/// The conversation's pane: its files and its activity, beside the column.
pub mod pane;
/// The prices pane: each server's price table, its ceiling, and the two acts.
pub mod prices;
/// The decision queue: everything waiting on the operator, anywhere.
pub mod queue;
/// The rails: the branch and the conversation's pane, beside the column (§4.48 item 8).
pub mod rail;
/// The activity tab: what a conversation is, did and waits on.
pub mod records;
/// The settings page that registers this box with a server.
pub mod register;
/// The window's one list: the servers, their workspaces, and the aimed workspace's
/// conversations.
pub mod roster;
/// The settings pane: the knob table painted (§4.46 item 4).
pub mod settings;
/// The layout, and the notice that stands where content would have been.
pub mod shell;
/// The slash verbs: the typed way into every pane and act (§4.42).
pub mod slash;
/// The status rule: where you are and what it costs (§4.42).
pub mod status;
/// The switcher: the roster as an overlay (§4.42).
pub mod switcher;
/// The tab strip: the aimed workspace's open conversations, over the transcript.
pub mod tabs;
/// The ink a row is painted in.
pub mod theme;
/// The trail pane: every action that crossed a server's boundary.
pub mod trail;
/// The tuning pane: what a workspace's roles are set to, and what sets them.
pub mod tuning;
/// The unmaking pane: the seat's one destructive act, and the idiom it sets.
pub mod unmake;

pub use model::{
    Aim, Armed, Asking, Authoring, Bindings, Body, Channel, Choice, Chunk, Claim, Columns,
    Configuring, Diagnosis, Dropup, Edit, FileAt, Fill, Fleet, Forking, Grade, Group, Held, Hits,
    Listing, Login, Lookup, Model, Notice, Page, Pages, Pane, PaneTab, Pick, Posted, PriceTable,
    Pricing, Proposing, Rail, Records, Registering, Reload, Seeking, Selector, Sent, Servers,
    Stand, Tab, Trail, Trailing, Tuning, Unmaking, WORKER,
};
pub(crate) use model::{lane, machine};
pub use shell::render;
