//! One chat's settings: what the seam reads, whose it says they are, and the
//! one binding a pick posts.

use serde_json::json;

use super::{ChatSetting, ChatSettings, DEFAULT, OLDER, OWN};
use crate::reply::governing::{Binding, Governance, Governing};
use crate::test_support::window::{provider, role, seated, selecting};
use crate::ui::{Model, Notice, Selector};

/// A governing answer saying the conversation runs `model`, its own or not.
pub(crate) fn governed(model: &str, marked: bool) -> Governing {
    let mut row = role("worker");
    model.clone_into(&mut row.model);
    Governing {
        oid: "0f1e2d3c".to_owned(),
        short_oid: "0f1e2d3".to_owned(),
        governance: Governance::Follows("default".to_owned()),
        files: Vec::new(),
        workflow_mark: None,
        binding: Some(Box::new(Binding { row, marked })),
    }
}

/// The envelope the last gesture composed.
fn last(model: &Model) -> Option<serde_json::Value> {
    model.outbox.last().map(|posted| posted.envelope.clone())
}

/// **The five are the selected chat's own binding where the server has
/// stated one**, its workspace's worker role until then — and whose they are
/// is said either way.
#[test]
fn the_settings_are_the_selected_chat_s() {
    let mut model = selecting();
    let chat = model.chat_settings().expect("a workspace is aimed");
    let role_s = ChatSettings {
        machine: Some("server".to_owned()),
        provider: Some("housevendor".to_owned()),
        model: Some("house-model-1".to_owned()),
        effort: Some("medium".to_owned()),
        fast: Some(false),
        choosable: true,
        own: false,
    };
    assert_eq!(chat, role_s);
    assert_eq!(chat.whose(), DEFAULT);
    assert_eq!(chat.selectors().len(), 5);
    assert_eq!(chat.said(Selector::Priority), None, "no option is on");
    assert_eq!(chat.said(Selector::Workspace), None, "not a chat's");
    assert_eq!(chat.short(Selector::Model), chat.said(Selector::Model));
    model.records.governing = Some(governed("house-model-2", false));
    let chat = model.chat_settings().expect("a workspace is aimed");
    assert_eq!(chat.model.as_deref(), Some("house-model-2"));
    assert!(!chat.own, "its role's entry answered");
    model.records.governing = Some(governed("house-model-2", true));
    let chat = model.chat_settings().expect("a workspace is aimed");
    assert!(chat.own);
    assert_eq!(chat.whose(), OWN);
    model.servers.editions.clear();
    let chat = model.chat_settings().expect("a workspace is aimed");
    assert!(!chat.choosable, "a server not heard from is at the floor");
    assert_eq!(chat.whose(), OLDER);
    model.aim = None;
    assert_eq!(model.chat_settings(), None);
}

/// **With no chat selected the five are what the next one starts on**: the
/// worker role's, or what was picked for it — and a provider that takes no
/// effort and has no lane stands neither.
#[test]
fn a_chat_being_composed_shows_what_it_will_start_on() {
    let mut model = selecting();
    model.conversation = None;
    let chat = model.chat_settings().expect("a workspace is aimed");
    assert_eq!(chat.model.as_deref(), Some("house-model-1"));
    assert!(!chat.own);
    let mut picked = role("worker");
    picked.provider = "plainvendor".to_owned();
    model.chosen = Some(picked);
    let mut plain = provider("plainvendor");
    (plain.effort, plain.priority) = (false, false);
    model.providers.get_or_insert_default().push(plain);
    let chat = model.chat_settings().expect("a workspace is aimed");
    assert!(chat.own);
    assert_eq!(
        chat.selectors(),
        vec![Selector::Machine, Selector::Provider, Selector::Model]
    );
}

/// **Where nothing has said what the chat runs on, the model is the one the
/// conversation's own records name**: the one its context was measured
/// against, else the last that answered on its transcript — and the effort
/// and the options, which nothing has said, do not stand.
#[test]
fn the_model_falls_back_to_the_conversation_s_own_records() {
    let mut model = seated();
    assert_eq!(model.answered_by(), None);
    let bare = model.chat_settings().expect("a workspace is aimed");
    assert_eq!(bare.model, None);
    assert_eq!(
        bare.selectors(),
        vec![Selector::Machine, Selector::Provider, Selector::Model]
    );
    model
        .transcript
        .entries
        .push(crate::reply::transcript::Entry {
            name: "002-model-a.json".to_owned(),
            raw: "{}".to_owned(),
            kind: crate::reply::transcript::EntryKind::Model {
                model_id: "model-a".to_owned(),
                blocks: Vec::new(),
                usage: crate::reply::transcript::Usage::new(),
            },
        });
    model
        .transcript
        .entries
        .push(crate::test_support::window::said("op", "and then"));
    assert_eq!(model.answered_by().as_deref(), Some("model-a"));
    let mut own = crate::test_support::window::panes::records::own_row();
    own.context = Some(crate::reply::agent::Fullness {
        model: "model-b".to_owned(),
        prompt_tokens: 1,
        window: 2,
        percent: 50,
    });
    model.records.agent = Some(own);
    let chat = model.chat_settings().expect("a workspace is aimed");
    assert_eq!(chat.model.as_deref(), Some("model-b"));
}

/// **A pick posts ONE binding: the four in force with the picked one
/// replaced** (REMOTE §9.29) — never the workspace's role write.
#[test]
fn a_pick_posts_the_four_in_force_with_the_one_replaced() {
    let mut model = selecting();
    let agent = model.conversation.clone().expect("a chat is selected");
    let binding = |model: &str, effort: serde_json::Value, priority: bool| {
        Some(json!({
            "op": "binding", "workspace": "home", "agent": agent,
            "provider": "housevendor", "model": model,
            "effort": effort, "priority": priority,
        }))
    };
    model.set_chat(&ChatSetting::Effort(None));
    assert_eq!(last(&model), binding("house-model-1", json!(null), false));
    model.set_chat(&ChatSetting::Fast(true));
    assert_eq!(
        last(&model),
        binding("house-model-1", json!("medium"), true)
    );
    model.set_chat(&ChatSetting::Model {
        provider: "housevendor".to_owned(),
        model: "house-model-2".to_owned(),
    });
    assert_eq!(
        last(&model),
        binding("house-model-2", json!("medium"), false)
    );
    assert_eq!(model.notice, None);
    assert_eq!(
        model.chosen, None,
        "a started chat's pick is posted, not held"
    );
    model.unset_chat();
    let cleared = json!({"op": "clear-binding", "workspace": "home", "agent": agent});
    assert_eq!(last(&model), Some(cleared));
}

/// **A model on a provider that takes no effort and has no lane carries
/// neither**, whatever the last one had; and on a row the table does not
/// name it keeps what it had, since nothing says otherwise.
#[test]
fn a_model_keeps_only_the_knobs_its_provider_takes() {
    let mut model = selecting();
    let mut fast = role("worker");
    fast.priority = true;
    model.roles = Some(vec![fast]);
    let mut plain = provider("plainvendor");
    (plain.effort, plain.priority) = (false, false);
    model.providers.get_or_insert_default().push(plain);
    let on = |provider: &str| ChatSetting::Model {
        provider: provider.to_owned(),
        model: "m".to_owned(),
    };
    model.set_chat(&on("plainvendor"));
    let sent = last(&model).expect("a binding");
    assert_eq!(
        (&sent["effort"], &sent["priority"]),
        (&json!(null), &json!(false))
    );
    model.set_chat(&on("unlisted"));
    let sent = last(&model).expect("a binding");
    assert_eq!(
        (&sent["effort"], &sent["priority"]),
        (&json!("medium"), &json!(true))
    );
}

/// **Before the chat has a name its pick is held**, whole, and giving it up
/// drops what was held; an effort or a lane with no row to ride on is no
/// binding at all.
#[test]
fn a_pick_before_the_first_message_is_held() {
    let mut model = selecting();
    model.conversation = None;
    model.set_chat(&ChatSetting::Fast(true));
    assert!(model.outbox.is_empty());
    assert!(model.chosen.as_ref().is_some_and(|row| row.priority));
    model.unset_chat();
    assert_eq!(model.chosen, None);
    assert!(model.outbox.is_empty());
    model.roles = None;
    model.set_chat(&ChatSetting::Effort(None));
    assert_eq!(model.chosen, None);
    model.set_chat(&ChatSetting::Model {
        provider: "housevendor".to_owned(),
        model: "house-model-2".to_owned(),
    });
    let held = model.chosen.clone().expect("a model alone is a binding");
    assert_eq!((held.effort, held.priority), (None, false));
}

/// **Against a server that takes no pick for one chat nothing is posted**,
/// and the notice names what was asked and why it was not set.
#[test]
fn an_older_server_is_sent_nothing_and_told_why() {
    let mut model = selecting();
    model.spelled(&crate::test_support::window::own().channel, 33);
    for (setting, named) in [
        (
            ChatSetting::Model {
                provider: "housevendor".to_owned(),
                model: "house-model-2".to_owned(),
            },
            "house-model-2",
        ),
        (ChatSetting::Effort(None), "effort off"),
        (ChatSetting::Fast(true), "fast on"),
    ] {
        model.set_chat(&setting);
        assert!(model.outbox.is_empty(), "{setting:?}");
        let said = format!("{named} was not set: {OLDER}");
        assert_eq!(model.notice, Some(Notice::Said(said)));
    }
}
