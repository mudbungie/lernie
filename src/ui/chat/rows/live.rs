//! **The turn in flight**, as rows — the live fold the follow lane delivers at
//! write cadence, where [`super`] is the committed transcript at ask cadence.
//!
//! Split from [`super`] at the design-time budget on the seam the pane itself
//! has: a turn reaches this glass by two routes, and this is the one that has
//! not settled yet. What it can say is bounded by what the lane carries — the
//! two halves of the prose, and the tool window's transitions — and the one
//! rule both routes share ([`half`]) lives here because this is the route that
//! states it.

use super::super::LIVE;
use super::{Kind, Row, Turn};
use crate::reply::stream::window::Window;
use crate::reply::stream::{Delta, Stream};
use crate::reply::transcript::{EntryKind, Transcript};
use crate::ui::theme::Speaker;

/// The live fold's rows: the two halves of the turn, then the tool window
/// under them.
///
/// **The window is painted in the shape the committed transcript already uses**
/// (REMOTE §5.5, PROTOCOL 15) — a row as the call is dispatched and a row when
/// its capture lands — so a turn reads the same while it is happening and
/// afterwards. What the live half cannot say is what the capture CONTAINED:
/// the lane carries an exit code and `Query::Transcript` carries the text, so a
/// seat that invented a body here would be painting the reassuring answer.
pub(super) fn streaming(stream: &Stream) -> Vec<Row> {
    let mut rows = live_rows(
        stream.thinking.as_deref().unwrap_or_default(),
        stream.text.as_deref().unwrap_or_default(),
    );
    rows.extend(stream.tools.iter().flat_map(call));
    rows
}

/// One call's rows: what was dispatched, and — once its capture has landed —
/// how it ended.
///
/// **The exit code's presence is the status** and there is no third reading, so
/// a call still in flight simply has no second row. The name is
/// `<client>_<tool>` where the call was routed (REMOTE §5.1), which is what
/// makes this pane answer *what is being run on my machines* rather than only
/// *what is being run*. A call whose opening half never reached this fold is
/// named by its id, which is what the frame carried.
fn call(window: &Window) -> Vec<Row> {
    let named = window
        .tool
        .clone()
        .unwrap_or_else(|| window.tool_use.clone());
    // **The park is a row of its own, and it comes first** (REMOTE §5.5,
    // PROTOCOL 18): it is the transition that happened before the dispatch,
    // and on a lane with a floor it is the only one that ever happens. Its
    // body is the control's own reason, verbatim — a seat that re-worded it
    // would be answering a question the control already answered.
    //
    // **It is the model's own weight and not a failure**, on this module's
    // rule that one call reads the same on both routes: a park is the boundary
    // waiting on the operator, which is neither an error nor a peer speaking.
    let parked = window.held.as_ref().map(|reason| {
        Row::plain(
            format!("{LIVE} {HELD} {named}"),
            reason.clone(),
            Speaker::Model,
        )
        .as_(Kind::Call)
    });
    // **A parked call was not dispatched, so it gets no dispatch row.** litany
    // lands no `input.json` for one — the park stops it before the executor is
    // entered — so a row here would claim a thing that did not happen. It
    // returns the moment the operator answers, because the opening entry then
    // arrives under this same id and fills the input in.
    let dispatched = window.input.is_some() || window.held.is_none();
    let opened = dispatched.then(|| {
        Row::call(
            &format!("{LIVE} {named}"),
            window.input.as_deref().unwrap_or_default(),
            &window.tool_use,
        )
    });
    // **One call reads the same on both routes**, which is this module's own
    // rule one noun over ([`half`]): the landing is the committed
    // `ToolResult`'s own row, a peer's weight in the error accent when it
    // failed, and it meets its call on one row the same way (`super::pair`).
    let landed = window
        .exit_code
        .map(|code| Row::result(&window.tool_use, String::new(), code != 0, None, Some(code)));
    parked.into_iter().chain(opened).chain(landed).collect()
}

/// The word a parked call is said in — the agent row's own (`render::workspaces`),
/// so the park reads the same whichever read carried it.
const HELD: &str = "held";

/// **The one rule for a half of a turn, and its one home.** Reasoning and
/// answer are each a row of its own and each omitted when it is empty: a model
/// that has only thought so far, or one that answered without reasoning. An
/// empty half is simply no row — never a blank one, which would claim something
/// was said.
///
/// It is stated once because a turn reaches this pane by two routes — the live
/// fold at write cadence, the committed entry at ask cadence — and a second
/// copy of the filter is a rule one of the two will stop obeying. It did: the
/// committed path painted a `(thinking)` header over nothing for every empty
/// thinking block the server emitted, which reads as *the model thought
/// something and this seat lost it* (bl-beb7).
pub(super) fn half(speaker: &str, mark: &str, said: &str) -> Option<Row> {
    (!said.is_empty()).then(|| {
        Row::plain(
            if mark.is_empty() {
                speaker.to_owned()
            } else {
                format!("{speaker} ({mark})")
            },
            said.to_owned(),
            Speaker::Model,
        )
    })
}

/// The two halves of a turn in flight, by [`half`]'s rule.
pub(super) fn live_rows(thinking: &str, text: &str) -> Vec<Row> {
    [
        ("thinking", thinking, Kind::Thinking),
        ("", text, Kind::Said),
    ]
    .into_iter()
    .filter_map(|(mark, said, kind)| half(LIVE, mark, said).map(|row| row.as_(kind)))
    .collect()
}

/// What the line says while the model is waited on and nothing is open.
pub const WAITING: &str = "waiting on the model";
/// What it says while the response is open and has said nothing yet.
pub const OPEN: &str = "the model is responding — nothing said yet";
/// What it says while the response is open on reasoning that sends no words.
pub const THINKING: &str = "the model is thinking — no words of it have arrived";

/// **What the running turn is doing where none of its rows says** (DESIGN
/// §4.45 item 5; bl-8b6a): a row for the transcript's foot, or none.
///
/// None where the turn is at rest ([`super::running`]) or where a row of it
/// is in flight — a call unanswered or parked, or a thought or prose
/// streaming — since that row already says it. Otherwise the shape says
/// which: an open response whose halves are empty is the model responding,
/// or thinking where the stream's last delta was reasoning; anything else —
/// a result the model has yet to answer — is the model being waited on. It
/// invents no thinking text: the row says the fact and nothing under it
/// (bl-beb7).
pub fn doing(transcript: &Transcript, live: Option<&Stream>, rows: &[Row]) -> Option<Row> {
    let flying = rows
        .iter()
        .any(|row| row.turn == Turn::Running && row.kind == Kind::Call);
    if flying || !super::running(transcript) {
        return None;
    }
    let words = match transcript.entries.last().map(|entry| &entry.kind) {
        Some(EntryKind::Streaming { thinking, text }) => {
            let (thinking, text, delta) =
                live.map_or((thinking.as_str(), text.as_str(), None), |fold| {
                    (
                        fold.thinking.as_deref().unwrap_or_default(),
                        fold.text.as_deref().unwrap_or_default(),
                        fold.last_delta.as_ref(),
                    )
                });
            if !thinking.is_empty() || !text.is_empty() {
                return None;
            }
            if matches!(delta, Some(Delta::Thinking)) {
                THINKING
            } else {
                OPEN
            }
        }
        _ => WAITING,
    };
    Some(Row::plain(
        format!("{LIVE} {words}"),
        String::new(),
        Speaker::Model,
    ))
}

#[cfg(test)]
mod tests;
