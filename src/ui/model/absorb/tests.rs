//! The door's receipts: what an act that answered with no content leaves on
//! the glass (bl-9760, bl-7ec8).

use super::{Model, Notice};
use crate::reply::{Outcome, Read, Reply};
use crate::test_support::window::{own, seated, seen};
use crate::ui::theme;

/// A run's receipt, exiting as `exit` and saying `stdout` and `stderr`.
fn ran(exit: i32, stdout: &str, stderr: &str) -> Read {
    Read::Answer(Reply::Outcome(Outcome {
        exit,
        stdout: stdout.to_owned(),
        stderr: stderr.to_owned(),
    }))
}

/// **Every receipt replaces the notice with a sentence, and none clears it.**
/// A run that failed is told in the child's own words; one that succeeded,
/// and each of the four bare receipts, is the CLI's own line — so an act that
/// did nothing still says so, and never reads as a key that went nowhere.
#[test]
fn a_receipt_replaces_the_notice_and_never_clears_it() {
    let mut model = Model {
        notice: Some(Notice::Refused("stale".to_owned())),
        ..Model::default()
    };
    let flat = own().channel;
    for (reply, said) in [
        (Reply::Nudged, "nudged — it is working again"),
        (Reply::Flagged, "flagged — it asks for attention now"),
        (Reply::Acked, "every alarm on the trail is marked seen"),
        (Reply::TrailCleared, "the trail is cleared"),
    ] {
        model.absorb(&flat, Read::Answer(reply));
        assert_eq!(model.notice, Some(Notice::Said(said.to_owned())));
    }
    model.absorb(&flat, ran(1, "", "the gate said no"));
    assert_eq!(
        model.notice,
        Some(Notice::Refused("the gate said no".to_owned()))
    );
    model.absorb(&flat, ran(0, "", ""));
    assert_eq!(model.notice, Some(Notice::Said("ok".to_owned())));
}

/// **A retarget that had nothing to do says so, in the Annotation ink, on the
/// glass** — the server's sentence read back off the painted glyphs, not off
/// the model, with no `ok ·` of the seat's ahead of it (bl-401b), and Escape
/// puts it down. The `litany:` prefix and the id inside the sentence are the
/// engine's words relayed verbatim, which is yog's to change.
#[test]
fn a_successful_run_paints_its_own_sentence_in_the_annotation_ink() {
    let mut model = seated();
    model.absorb(
        &own().channel,
        ran(
            0,
            "litany: config/default already governs — nothing to retarget\n",
            "",
        ),
    );
    let window = crate::paint_probe::frame::Window::new();
    let shown = seen(&window, |ctx| crate::ui::render(ctx, &mut model));
    let line = shown
        .iter()
        .find(|run| run.text.contains("nothing to retarget"))
        .expect("the receipt reached the glass");
    assert!(
        line.text.starts_with("litany: config/default"),
        "the engine's sentence alone, under no `ok ·` of the seat's (bl-401b): {}",
        line.text
    );
    assert_eq!(line.ink, theme::accent(theme::State::Annotation));
    crate::test_support::window::escape(&window, |ctx| crate::ui::render(ctx, &mut model));
    assert_eq!(model.notice, None);
}

/// **A deposit's receipt leaves the slot to the conversation**: the words sent
/// are on the transcript, so a send must not stand `ok` over its state — and
/// nor must a role write the rule's selectors spend (bl-a7f5), whose receipt
/// is the segment repainting.
#[test]
fn a_witnessed_act_s_receipt_says_nothing_in_the_slot() {
    let mut model = Model {
        notice: Some(Notice::Refused("stale".to_owned())),
        ..Model::default()
    };
    let flat = own().channel;
    for op in [
        crate::verbs::MESSAGE.word,
        crate::verbs::INTERRUPT.word,
        crate::verbs::MODEL.word,
        crate::verbs::EFFORT,
        crate::verbs::PRIORITY,
    ] {
        model.receipt(&flat, op, ran(0, "deposited", ""));
        assert_eq!(model.notice, None, "{op}");
    }
    model.receipt(&flat, "retarget", ran(0, "nothing to retarget", ""));
    assert_eq!(
        model.notice,
        Some(Notice::Said("nothing to retarget".to_owned()))
    );
}

/// **A role write's receipt re-asks the roles read at once** (bl-3abe): a
/// good `model`, `effort` or `priority` outcome leaves the aimed workspace's
/// `roles` read in the outbox — one read, never an act — while a refusal, a
/// failed run and a deposit's receipt leave none.
#[test]
fn a_role_write_s_receipt_posts_the_aimed_roles_read() {
    let mut model = seated();
    let flat = own().channel;
    for op in super::super::tuning::WRITES {
        model.outbox.clear();
        model.receipt(&flat, op, ran(0, "", ""));
        let posted = model.outbox.pop().expect(op);
        assert!(model.outbox.is_empty(), "{op}: one read");
        assert!(!posted.act, "{op}: a read, asked freely");
        assert_eq!(posted.envelope, crate::verbs::roles("home".to_owned()));
    }
    model.receipt(
        &flat,
        crate::verbs::MODEL.word,
        Read::Refusal("no".to_owned()),
    );
    assert!(model.outbox.is_empty(), "a refusal asks nothing");
    model.receipt(
        &flat,
        crate::verbs::MODEL.word,
        ran(1, "", "config said no"),
    );
    assert!(model.outbox.is_empty(), "a failed run asks nothing");
    model.receipt(&flat, crate::verbs::MESSAGE.word, ran(0, "deposited", ""));
    assert!(model.outbox.is_empty(), "a deposit's receipt asks nothing");
}

/// **A receipt goes with the conversation it was about** (bl-a7f5): moving the
/// selection — to another conversation, or off every one to begin — retires
/// it, so the slot says the new selection's state; re-selecting the same one
/// keeps it, and a refusal is never retired by a move.
#[test]
fn a_receipt_is_retired_when_the_selection_moves_and_a_refusal_is_not() {
    let said = || Some(Notice::Said("seen PortIt — off the queue".to_owned()));
    let mut model = seated();
    model.notice = said();
    model.select("20260830T051200Z-a1b2");
    assert_eq!(model.notice, said(), "the same selection keeps its receipt");
    model.select("20260830T051300Z-c3d4");
    assert_eq!(model.notice, None);
    model.notice = said();
    let aim = model.aim.clone().expect("seated is aimed");
    model.begin_at(&aim);
    assert_eq!(model.notice, None, "+ new leaves the conversation");
    model.notice = Some(Notice::Refused("no".to_owned()));
    model.select("20260830T051200Z-a1b2");
    assert_eq!(model.notice, Some(Notice::Refused("no".to_owned())));
}

/// **On the glass**: after `+ new` the state slot reads the start's own
/// `ready`, not the sentence about the conversation just left.
#[test]
fn after_a_move_the_slot_paints_the_new_selection_s_state() {
    let mut model = seated();
    model.notice = Some(Notice::Said("seen PortIt — off the queue".to_owned()));
    let aim = model.aim.clone().expect("seated is aimed");
    model.begin_at(&aim);
    let window = crate::paint_probe::frame::Window::new();
    let shown = seen(&window, |ctx| crate::ui::render(ctx, &mut model));
    assert!(!shown.iter().any(|run| run.text.contains("off the queue")));
    assert!(
        shown
            .iter()
            .any(|run| run.text == crate::ui::status::diagnostics::READY)
    );
}
