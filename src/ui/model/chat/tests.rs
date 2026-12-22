//! One chat's settings: what the seam reads, and that a pick writes nothing
//! to the workspace's role.

use super::{ChatSetting, ChatSettings, NEEDS};
use crate::test_support::window::{seated, selecting};
use crate::ui::{Notice, Selector};

/// **With no chat selected there are no settings to say**; with one, the
/// five are what its workspace's worker role runs on — and no pick is taken
/// for one chat yet.
#[test]
fn the_settings_are_the_selected_chat_s() {
    let mut model = selecting();
    let chat = model.chat_settings().expect("a chat is selected");
    assert_eq!(
        chat,
        ChatSettings {
            machine: Some("server".to_owned()),
            provider: Some("housevendor".to_owned()),
            model: Some("house-model-1".to_owned()),
            effort: Some("medium".to_owned()),
            fast: Some(false),
            choosable: false,
        }
    );
    assert_eq!(chat.selectors().len(), 5);
    assert_eq!(chat.said(Selector::Priority), None, "no option is on");
    assert_eq!(chat.said(Selector::Workspace), None, "not a chat's");
    assert_eq!(chat.short(Selector::Model), chat.said(Selector::Model));
    model.conversation = None;
    assert_eq!(model.chat_settings(), None);
}

/// **Where the roles read has not answered, the model is the one the
/// conversation's own records name**: the one its context was measured
/// against, else the last that answered on its transcript — and the effort
/// and the options, which nothing has said, do not stand.
#[test]
fn the_model_falls_back_to_the_conversation_s_own_records() {
    let mut model = seated();
    assert_eq!(model.answered_by(), None);
    let bare = model.chat_settings().expect("a chat is selected");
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
    let chat = model.chat_settings().expect("a chat is selected");
    assert_eq!(chat.model.as_deref(), Some("model-b"));
}

/// **A pick for one chat posts nothing** — the workspace's role write would
/// rebind every chat on it — and the notice names what was asked and why it
/// was not set.
#[test]
fn a_pick_for_one_chat_posts_nothing_and_says_why() {
    let mut model = selecting();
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
        let said = format!("{named} was not set: {NEEDS}");
        assert_eq!(model.notice, Some(Notice::Said(said)));
    }
}
