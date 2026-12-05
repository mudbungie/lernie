//! **The reaches `pass` is offered at follow the held row** (yog bl-0da6;
//! bl-da16): the list, in the wire's order, and what each choice says and
//! fires.

use super::{Choice, choices};
use crate::reply::queue::QueueRow;
use crate::test_support::window::queued;

/// The queue's held row, listing `scopes`.
fn listing(scopes: &[&str]) -> QueueRow {
    let mut row = queued().waiting[0].rows[0].clone();
    let held = row.held.as_mut().expect("a parked call");
    held.scopes = scopes.iter().map(|s| (*s).to_owned()).collect();
    row
}

/// The words on the choices a row is offered.
fn words(row: &QueueRow) -> Vec<String> {
    choices(row).into_iter().map(Choice::word).collect()
}

/// **The choices are the queue's acts**: `seen` alone where nothing is
/// parked; `seen`, the reaches of `pass`, then `refuse` and `hold` where a
/// call is — each firing the queue's own op.
#[test]
fn the_choices_are_the_queue_s_acts() {
    let quiet = QueueRow {
        held: None,
        ..listing(&[])
    };
    assert_eq!(choices(&quiet), vec![Choice::Seen]);
    assert_eq!(Choice::Seen.op(), "seen");
    assert_eq!(Choice::Verdict("pass", "call").op(), "answer");
}

/// **A row that lists `call` alone offers no wider pass**: a secret or
/// destructive call, which the server answers for the call in front of the
/// operator and refuses at any other reach.
#[test]
fn a_row_that_lists_call_alone_offers_no_wider_pass() {
    assert_eq!(
        words(&listing(&["call"])),
        vec!["seen", "pass", "refuse", "hold"]
    );
}

/// **A row that lists all three offers the five verdicts**, in the wire's
/// order whatever order the row said them in; **a row that lists none is an
/// older server, and offers the same**; **a word this build cannot spell is
/// not offered**, and the ones it can are.
#[test]
fn the_listed_reaches_are_offered_in_the_wire_s_order_and_only_the_known_ones() {
    let five = vec![
        "seen",
        "pass",
        "pass for this conversation",
        "pass for this workspace",
        "refuse",
        "hold",
    ];
    assert_eq!(
        words(&listing(&["workspace", "call", "conversation"])),
        five
    );
    assert_eq!(words(&listing(&[])), five);
    assert_eq!(
        words(&listing(&["call", "everywhere"])),
        vec!["seen", "pass", "refuse", "hold"]
    );
    assert_eq!(
        words(&listing(&["everywhere", "workspace"])),
        vec!["seen", "pass for this workspace", "refuse", "hold"]
    );
    assert!(Choice::Verdict("pass", "workspace").wider());
    assert!(!Choice::Verdict("refuse", "call").wider());
    assert!(!Choice::Seen.wider());
}

/// **Every choice says what it does to the call** (DESIGN §4.46 item 2),
/// and a verdict wider than the call says so.
#[test]
fn every_choice_tells_and_a_wide_verdict_names_its_scope() {
    let call = crate::verbs::capability::CALL;
    assert!(Choice::Seen.help().contains("parked"));
    assert!(Choice::Verdict("pass", call).help().contains("lets"));
    assert!(Choice::Verdict("refuse", call).help().contains("refuses"));
    assert!(Choice::Verdict("hold", call).help().contains("parked"));
    let wide = Choice::Verdict("pass", "workspace").help();
    assert!(
        wide.contains("every call like it in this workspace"),
        "{wide}"
    );
}
