//! A pick made on the status bar before the chat had a name (bl-4a73): held
//! with the draft, carried by the start, and sent the moment the receipt
//! names the conversation.

use serde_json::json;

use super::staged;
use crate::reply::{Read, read};
use crate::test_support::window::{own, role, selecting};
use crate::ui::Model;

/// A window composing a new chat with a model picked for it.
fn composing() -> Model {
    let mut picked = role("worker");
    picked.model = "house-model-2".to_owned();
    Model {
        conversation: None,
        draft: "do the thing".to_owned(),
        chosen: Some(picked),
        ..selecting()
    }
}

/// **The binding goes out on the frame that takes the start's receipt** —
/// the first moment the conversation can be addressed — as an act, whole.
#[test]
fn a_pick_made_before_the_first_message_is_sent_on_the_receipt() {
    let mut model = composing();
    model.stage("home");
    assert_eq!(model.chosen, None, "the start carries it now");
    model.absorb(&own().channel, staged("home", ""));
    assert!(
        model.outbox.iter().all(|p| p.envelope["op"] != "binding"),
        "nothing to address before the receipt"
    );
    let receipt = json!({"ok": true, "kind": "started", "conversation": "brisk-otter"});
    model.absorb(&own().channel, read(&receipt));
    let binding = json!({
        "op": "binding", "workspace": "home", "agent": "brisk-otter",
        "provider": "housevendor", "model": "house-model-2",
        "effort": "medium", "priority": false,
    });
    let sent = model.outbox.iter().find(|p| p.envelope == binding);
    assert!(sent.is_some_and(|posted| posted.act), "{:?}", model.outbox);
}

/// **A start that did not happen hands the pick back with the goal** — a
/// refusal and an answer nobody could read alike — and never over a pick
/// made since.
#[test]
fn a_start_that_did_not_happen_hands_the_pick_back() {
    let mut model = composing();
    let picked = model.chosen.clone();
    model.stage("home");
    let refused = Read::Refusal("sign in first".to_owned());
    model.receipt(&own().channel, crate::verbs::PREPARE, refused);
    assert_eq!(model.chosen, picked);
    assert_eq!(model.draft, "do the thing");
    model.stage("home");
    model.take_back_start();
    assert_eq!(model.chosen, picked);
    model.stage("home");
    let newer = Some(role("worker"));
    model.chosen.clone_from(&newer);
    model.take_back_start();
    assert_eq!(model.chosen, newer, "a pick made since is the operator's");
}

/// **The pick goes with the workspace it was made on**: its provider is a
/// row of that workspace's table.
#[test]
fn aiming_elsewhere_drops_the_pick() {
    let mut model = composing();
    let channel = own().channel.name;
    model.aim_at(&channel, "home");
    assert!(model.chosen.is_some(), "the same workspace, the same pick");
    model.aim_at(&channel, "annex");
    assert_eq!(model.chosen, None);
}
