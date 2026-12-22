//! **The off-frame threads** — the asker, the poster, the queue lane and the
//! two held lanes.
//!
//! A frame that never blocks means no read and no act happens on one. These are
//! where they happen: five loops on five sockets, each talking to the window
//! only through [`Link`](crate::state::Link) — frames that landed one way,
//! gestures to send the other, and the standing question set published by the
//! frame that last settled.
//!
//! # Five, because they wait for different things
//!
//! The **asker** goes round the standing set at human cadence: every channel's
//! roster, the aimed workspace's conversations, the selected conversation's
//! transcript. The **poster** sends what a click composed and files the receipt
//! it earns, on its own thread because an act must not wait behind a read that
//! is mid-pass. The **follow lane** holds one connection open on the focused
//! conversation and is answered as the tail moves, which is a read that
//! deliberately never finishes and must therefore never be in the serial pass.
//! The **queue lane** asks `attention`, which a server can take half a
//! minute to answer, so nothing else waits behind it (bl-5439).
//!
//! # Every pass is a function a test calls directly
//!
//! Each worker's body is `tick`, and a thread is [`pump`] around one. So the
//! suite drives a real pass against the stand-in server with no thread at all,
//! and the one end-to-end beat is about the threading rather than about what
//! the passes do.
//!
//! **A stop is seen between passes, not during one.** The follow lane is the
//! case that matters: it is parked on a socket read, so it learns of a stop
//! when the server writes, when the connection closes, or when the transport's
//! own read timeout expires. That is not a leak — closing the window ends the
//! process, and **the exit joins no lane** (bl-9cef): a join waited out the
//! server's hold, thirty seconds of a window that would not close — and
//! the alternative is a second signal path into a blocking read, which is a
//! mechanism for a case that has no consequence.

use std::path::{Path, PathBuf};
use std::thread::JoinHandle;

use serde_json::Value;

use crate::channel::Reach;
use crate::state::{Link, Said};
use crate::ui::Channel;

/// One pass of the standing reads.
pub mod asker;
/// One pass of the follow lane.
pub mod follow;
/// One pass of the outbox.
pub mod poster;
/// One pass of the queue lane.
pub mod queue;
/// One pass of the sign-in lane.
pub mod signin;

/// **A gesture addressed at a CHANNEL**, not at a workspace: it names none, so
/// there is nothing for the §8.2 mapping to resolve and the channel has to be
/// opened by the name this box knows it by.
///
/// It lives here rather than in one worker because **both** spend it: the
/// asker fans the standing roster and queue reads over every channel, and the
/// poster fans a gesture a frame composed that names no workspace (bl-40ec).
/// Two spellings of *ask this channel and file what it said* would be two
/// places a stamp could drift.
///
/// **The failure arm is the caller's and no longer this function's** (REMOTE
/// §3, bl-3969). What a leg that reached nothing MEANS is not a property of the
/// leg: a read is asked again on the next beat, and an act may not be. So this
/// hands the [`Reach`] back and the two callers each say the one thing they are
/// entitled to say. The stamp, the dial and the filing stay here, which is what
/// the shared spelling was ever for.
pub(crate) fn down(
    link: &Link,
    root: &Path,
    channel: &Channel,
    envelope: &Value,
) -> Result<(), Reach> {
    let open = crate::seat::dial(root, &channel.name).map_err(Reach::Unsent)?;
    let stream = open.ask(envelope)?;
    // **What the server just said it can spell rides ahead of its answer**
    // (REMOTE §3.2), so the frame that files the answer already knows which
    // of its controls this server takes.
    link.heard(channel, Said::Spelled(open.edition()));
    file(link, channel, &crate::envelope::op(envelope), stream);
    Ok(())
}

/// Every frame of one answer, in order. **An answer of no frames is reported as
/// nothing**, which is what it is: the server terminated the stream without
/// saying anything, and a seat that invented a sentence for it would be
/// speaking for a server that did not.
///
/// **Every frame carries the op it answers** (bl-693d), a read's as an act's:
/// a refusal wears no `kind`, and the roster read's refusal is the one that
/// belongs on its channel's section rather than in the bar.
pub(crate) fn file(link: &Link, channel: &Channel, op: &str, stream: Vec<Value>) {
    for frame in stream {
        let op = op.to_owned();
        link.heard(channel, Said::Receipt { op, frame });
    }
}

/// **Start the five threads.** The handles come back so the suite can prove a
/// pass in flight finishes; the seat drops them, because a held lane ends
/// when the server lets go and never because it was asked (bl-9cef).
pub fn run(link: &Link, root: &Path) -> Vec<JoinHandle<()>> {
    let passes: [fn(&Link, &Path); 5] = [
        asker::tick,
        poster::tick,
        follow::tick,
        signin::tick,
        queue::tick,
    ];
    passes
        .into_iter()
        .map(|pass| {
            let link = link.clone();
            let root: PathBuf = root.to_path_buf();
            std::thread::spawn(move || pump(&link, || pass(&link, &root)))
        })
        .collect()
}

/// One worker's loop: pass, wait a beat, pass again, until the link says stop.
///
/// The wait is the **cadence** and not a timeout. A seat asks at the rate an
/// operator looks, and the two surfaces that move faster than that are held
/// reads rather than a faster loop.
pub fn pump(link: &Link, mut pass: impl FnMut()) {
    while !link.stopped() {
        pass();
        std::thread::sleep(link.beat());
    }
}

#[cfg(test)]
mod tests;
