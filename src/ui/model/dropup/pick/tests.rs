//! What a pick fires: the aim, the steps toward a model, one chat's own
//! setting — and the gear beside a workspace.

use serde_json::json;

use crate::reply::{Read, Reply};
use crate::test_support::window::{own, selecting};
use crate::ui::{Aim, Model, Pick, Selector};

/// The envelope the last gesture composed.
fn last(model: &Model) -> Option<serde_json::Value> {
    model.outbox.last().map(|posted| posted.envelope.clone())
}

/// **Each pick fires its door**: a workspace aims, and a provider, a model,
/// an effort or an option — one chat's own — posts that chat's binding and
/// never the workspace's role write (bl-4a73). **A provider is set with a
/// model it offers**: at once where its listing is in hand, keeping the
/// model in force where it offers that one; else its model list stands until
/// the listing answers, and the answer sets its first.
#[test]
fn each_pick_fires_its_door() {
    let mut model = selecting();
    let channel = own().channel;
    model.drop_up(Selector::Provider);
    model.pick(1);
    let open = model
        .dropup
        .clone()
        .expect("the model list on the picked row");
    assert_eq!(
        (open.selector, open.provider.as_deref(), open.settling),
        (Selector::Model, Some("othervendor"), true)
    );
    let asked = crate::verbs::models("home".to_owned(), "othervendor".to_owned());
    assert_eq!(last(&model), Some(asked));
    let none = Read::Answer(Reply::Models(Vec::new()));
    model.absorb(&channel, none);
    assert!(
        model.dropup.is_some(),
        "a listing of nothing settles nothing"
    );
    let listed = Read::Answer(Reply::Models(vec!["other-1".to_owned()]));
    model.absorb(&channel, listed);
    assert_eq!(model.dropup, None);
    let sent = |model: &Model, key: &str| last(model).map(|sent| sent[key].clone());
    assert_eq!(sent(&model, "op"), Some(json!("binding")));
    assert_eq!(sent(&model, "provider"), Some(json!("othervendor")));
    assert_eq!(sent(&model, "model"), Some(json!("other-1")));
    model.drop_up(Selector::Provider);
    model.pick(0);
    assert_eq!(model.dropup, None, "its listing was in hand");
    assert_eq!(sent(&model, "provider"), Some(json!("housevendor")));
    assert_eq!(sent(&model, "model"), Some(json!("house-model-1")));
    model.drop_up(Selector::Model);
    model.pick(1);
    assert_eq!(sent(&model, "model"), Some(json!("house-model-2")));
    model.drop_up(Selector::Priority);
    model.pick(0);
    assert_eq!(sent(&model, "priority"), Some(json!(true)));
    model.drop_up(Selector::Effort);
    model.pick(3);
    assert_eq!(sent(&model, "effort"), Some(json!(null)));
    let writes = crate::ui::model::tuning::WRITES;
    assert!(
        model
            .outbox
            .iter()
            .all(|posted| !writes.iter().any(|op| posted.envelope["op"] == **op)),
        "no pick wrote the workspace's role"
    );
    model.drop_up(Selector::Workspace);
    model.pick(9);
    assert!(
        model.dropup.is_some(),
        "a row that is not there picks nothing"
    );
    model.dropup = Some(crate::ui::Dropup {
        selector: Selector::Model,
        provider: None,
        machine: None,
        cursor: 0,
        reload: None,
        settling: false,
    });
    model
        .offers
        .insert(String::new(), vec!["orphan".to_owned()]);
    let before = model.outbox.len();
    model.pick(0);
    assert_eq!(
        model.outbox.len(),
        before,
        "a model on no provider binds nothing"
    );
    model.conversation = None;
    model.drop_up(Selector::Workspace);
    model.pick(0);
    assert_eq!(
        model.aim,
        Some(Aim {
            channel: own().channel.name,
            address: "home".to_owned()
        })
    );
    assert!(matches!(
        Pick::Workspace(model.aim.clone().unwrap_or_else(|| unreachable!())),
        Pick::Workspace(_)
    ));
}

/// **The list the five fold into says each whole and opens the one picked**
/// (bl-0baf): its own value where one is said, its name where none is — and
/// a pick there is a step, opening that selector's own list.
#[test]
fn the_folded_list_names_all_five_and_opens_the_one_picked() {
    let mut model = selecting();
    model.drop_up(Selector::More);
    let texts: Vec<String> = model.choices().into_iter().map(|c| c.text).collect();
    assert_eq!(
        texts,
        vec![
            "server",
            "housevendor",
            "house-model-1",
            "effort medium",
            "options"
        ]
    );
    model.pick(3);
    assert_eq!(
        model.dropup.as_ref().map(|open| open.selector),
        Some(Selector::Effort)
    );
    assert_eq!(model.dropup.as_ref().map(|open| open.cursor), Some(1));
    assert!(Selector::More.of_chat() && !Selector::Workspace.of_chat());
}

/// **The gear beside a workspace aims at it and opens its settings** on the
/// Workspace pages (bl-0baf) — and a row that is no workspace has no gear.
#[test]
fn a_workspace_s_gear_aims_at_it_and_opens_its_settings() {
    let mut model = selecting();
    model.roster[0]
        .workspaces
        .push(crate::test_support::window::workspace("annex"));
    model.drop_up(Selector::Workspace);
    let last = model.choices().len() - 1;
    model.settings_of(last);
    assert!(
        model.dropup.is_some(),
        "the door to the servers has no gear"
    );
    model.settings_of(99);
    assert!(model.dropup.is_some(), "nor has a row that is not there");
    model.settings_of(1);
    assert_eq!(model.dropup, None);
    assert_eq!(
        model.aim.as_ref().map(|aim| aim.address.as_str()),
        Some("annex")
    );
    assert_eq!(model.page(), Some(crate::ui::Page::Roles));
    assert_eq!(
        model.page().map(crate::ui::Page::group),
        Some(crate::ui::Group::Workspace)
    );
}

/// **A chat with its own values lists the row that gives them up**, last,
/// on each list that sets one — and picking it posts the clear. A chat on
/// its workspace's has no such row, nor has one a server takes no pick for.
#[test]
fn a_chat_s_own_values_can_be_given_back() {
    let mut model = selecting();
    let unset = |model: &Model| {
        model
            .choices()
            .last()
            .is_some_and(|row| row.pick == Pick::Unset)
    };
    model.drop_up(Selector::Effort);
    assert!(!unset(&model), "the workspace's are in force");
    model.records.governing = Some(crate::ui::model::chat::tests::governed("m", true));
    for selector in [Selector::Provider, Selector::Model, Selector::Priority] {
        model.drop_up(selector);
        assert!(unset(&model), "{selector:?}");
    }
    model.drop_up(Selector::Machine);
    assert!(!unset(&model), "a machine sets nothing by itself");
    model.servers.editions.clear();
    model.drop_up(Selector::Effort);
    assert!(!unset(&model), "this server takes no pick");
    model.servers = selecting().servers;
    let at = model.choices().len() - 1;
    model.pick(at);
    assert_eq!(model.dropup, None);
    assert_eq!(
        last(&model).map(|sent| sent["op"].clone()),
        Some(json!("clear-binding"))
    );
}
