//! **The conversation's pane between frames** (DESIGN §4.53; bl-4124):
//! whether it is open, which of its two tabs is up, and the one file its
//! files tab is pointed at.
//!
//! # Open is the operator's, and the subject is the selection's
//!
//! The pane belongs to the selected conversation and is not closed by one:
//! [`Pane::open`] is a layout the operator chose, as the bar's pin is, so it
//! outlives a selection and the run (`crate::place`). What a selection
//! retires is what the pane was ANSWERED — the records and the file
//! (`super::records::Model::retire_records`) — so the pane stays where it
//! was put and never paints one conversation's file under another's name.
//!
//! # A file is addressed by the read that serves it
//!
//! The wire serves a seat a file's text through two ops and no third
//! ([`FileAt`]): `files` with a `path` answers a bounded preview of one
//! worktree file and takes no write; `config` answers one config file whole
//! and, carrying `text`, writes it. So which op a file is read through is
//! also whether it can be saved, and the pane asks that of the address
//! rather than keeping a flag beside it.
//!
//! # The answer is stamped, because neither reply says what it is about
//!
//! `files` answers a listing and a preview and `config` answers bytes; no
//! key of either names the path asked. The asker stamps what it asked
//! (`crate::state::Said::File`) and [`Model::filed`] drops an answer for a
//! file the pane has since left — a box seeded from the wrong file's text
//! would offer to save it over the right one.

use super::Model;
use super::config::Draft;
use crate::reply::files::Preview;
use crate::reply::{Read, Reply};
use crate::verbs::Where;

/// **The pane's two tabs**, the files first: it is what the pane opens on.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum PaneTab {
    /// Every file the server lists for the conversation, and one's text.
    #[default]
    Files,
    /// What the conversation is, did and is waiting on, and the acts on it.
    Activity,
}

impl PaneTab {
    /// The two, in the order their doors are laid.
    pub const ALL: [Self; 2] = [Self::Files, Self::Activity];

    /// The word on the tab's door.
    pub(crate) const fn word(self) -> &'static str {
        match self {
            Self::Files => "files",
            Self::Activity => "activity",
        }
    }
}

/// **One file the pane can be pointed at**, by the read that serves it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FileAt {
    /// A file in the conversation's worktree, by its path there: read
    /// bounded through `files`, and never written — the wire has no op that
    /// takes a worktree file's bytes.
    Worktree(String),
    /// A config file: read whole and written whole through `config`.
    Config(Where),
}

impl FileAt {
    /// What the pane calls it at the head of its text.
    pub fn label(&self) -> String {
        match self {
            Self::Worktree(path) => path.clone(),
            Self::Config(at) => at.label(),
        }
    }
}

/// **What the server answered for the file**.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Body {
    /// A worktree file's bounded preview — or none, where the listing the
    /// server walked no longer carries the path.
    Preview(Option<Preview>),
    /// A config file's whole text.
    Config(String),
}

/// The pane, between frames.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Pane {
    /// **Whether it is open** — remembered between runs (`crate::place`).
    pub open: bool,
    /// **Whether the window has room for it beside the column**, written at
    /// the top of each frame (`super::rail::Model::housed`). Without room an
    /// open pane floats over the conversation, as every other pane does.
    pub beside: bool,
    /// Which tab is up.
    pub tab: PaneTab,
    /// The file whose text is shown in place of the list, if any.
    pub file: Option<FileAt>,
    /// What the server answered for it, or `None` until it has.
    pub body: Option<Body>,
    /// The editor's box, for a file the wire takes a write for.
    pub draft: Option<Draft>,
}

impl Model {
    /// **Open the pane, or collapse it**: the handle's one act, and the
    /// chord's.
    pub fn toggle_pane(&mut self) {
        if self.pane.open {
            self.pane.open = false;
        } else {
            self.show_pane(self.pane.tab);
        }
    }

    /// **Open the pane on `tab`** — where `/records` and a row's menu lead.
    /// Nothing else is put down for it: floating, it is painted under any
    /// other cover (`crate::ui::overlay`) and is on the glass when that one
    /// goes.
    pub fn show_pane(&mut self, tab: PaneTab) {
        self.pane.open = true;
        self.pane.tab = tab;
    }

    /// **Point the files tab at one file**, dropping what the last answered.
    pub fn open_file(&mut self, at: FileAt) {
        self.pane.file = Some(at);
        self.pane.body = None;
        self.pane.draft = None;
    }

    /// **Back to the list**: the file, its answer and its box go together.
    pub fn close_file(&mut self) {
        self.pane.file = None;
        self.pane.body = None;
        self.pane.draft = None;
    }

    /// **The file the pane's standing read is on**: the one it is pointed
    /// at, while it is open on a conversation with the files tab up.
    pub fn reading(&self) -> Option<FileAt> {
        self.pane
            .file
            .clone()
            .filter(|_| self.recording() && self.pane.tab == PaneTab::Files)
    }

    /// **Take the answer to a file read**, knowing which file was asked. One
    /// for a file the pane has left is dropped; a refusal or an unreadable
    /// frame is the bar's, as any read's is.
    pub fn filed(&mut self, channel: &super::Channel, file: &FileAt, read: Read) {
        if self.pane.file.as_ref() != Some(file) {
            return;
        }
        match read {
            Read::Answer(Reply::Files(answer)) => {
                self.pane.body = Some(Body::Preview(answer.preview));
            }
            Read::Answer(Reply::Config(held)) => self.pane.body = Some(Body::Config(held.text)),
            other => self.absorb(channel, other),
        }
    }

    /// **Whether the pane floats over the conversation**: open on one, in a
    /// window with no room for it beside the column.
    pub fn pane_floats(&self) -> bool {
        self.recording() && !self.pane.beside
    }
}

#[cfg(test)]
mod tests;
