//! The status rule: its state slot, its runs, its name, and what fits.

use super::diagnostics::{PLAN, count, diagnostics};
use super::{NO_CHAT, READY, SEP, SERVERS, name, state};
use crate::reply::convs::AgentState;
use crate::test_support::window::{painted, seated, selecting, workspace};
use crate::ui::{Model, Notice, theme};

/// The texts of the chat's controls, then its diagnostics.
fn texts(model: &Model) -> Vec<String> {
    super::selectors::chat(model, false)
        .into_iter()
        .chain(diagnostics(model))
        .map(|run| run.text)
        .collect()
}

/// **The state slot is the selected conversation's word and age, in its ink**,
/// `ready` where nothing is selected, and the notice while there is one.
#[test]
fn the_state_slot_follows_the_selection_and_the_notice() {
    let quiet = state(&Model::default());
    assert_eq!(quiet.text, READY);
    assert_eq!(quiet.ink, theme::INK_WEAK);
    let talking = state(&seated());
    assert!(talking.text.contains("quiescent"), "{}", talking.text);
    assert!(talking.text.contains("42s"), "{}", talking.text);
    assert_eq!(talking.ink, theme::state_ink(&AgentState::Quiescent));
    let mut heard = seated();
    heard.notice = Some(Notice::Refused("no".to_owned()));
    let said = state(&heard);
    assert!(said.text.contains("refused"), "{}", said.text);
    assert_eq!(said.ink, theme::accent(theme::State::Error));
    heard.notice = Some(Notice::Said("the act landed".to_owned()));
    let noted = state(&heard);
    assert!(noted.text.contains("the act landed"), "{}", noted.text);
    assert_eq!(noted.ink, theme::accent(theme::State::Annotation));
}

/// **The chat's controls, left to right**: the machine, the provider (said
/// as its machine spells it — DESIGN §4.44 item 3), the model, the effort
/// and the options, each saying its value, then the chat's state — and no
/// seat-wide count among them: the waiting count is the right end's, once.
/// With no chat selected the five stand down and the line says so.
#[test]
fn the_runs_are_the_chat_s_five_then_its_facts() {
    let mut model = selecting();
    model.roster[0]
        .workspaces
        .push(crate::reply::roster::WsRow {
            attention: 2,
            ..workspace("annex")
        });
    assert_eq!(
        texts(&model),
        vec![
            "server",
            "housevendor",
            "house-model-1",
            "effort medium",
            "options",
            "quiescent · 42s"
        ]
    );
    let short: Vec<String> = super::selectors::chat(&model, true)
        .into_iter()
        .map(|run| run.text)
        .collect();
    assert_eq!(
        short[3], "medium",
        "the level alone where the line is short"
    );
    assert_eq!(texts(&Model::default()), vec![NO_CHAT, READY]);
    // **With no chat selected the five are the next chat's** (bl-4a73), in
    // weak ink while they are the workspace's and body ink once one is its
    // own; with no workspace aimed they are one run that opens nothing.
    let mut unselected = model.clone();
    unselected.conversation = None;
    let next = super::selectors::chat(&unselected, false);
    assert_eq!(next.len(), 5);
    assert!(next.iter().all(|run| run.ink == theme::INK_WEAK));
    unselected.chosen = unselected.worker().cloned();
    let own = super::selectors::chat(&unselected, false);
    assert!(own.iter().take(4).all(|run| run.ink == theme::INK));
    unselected.aim = None;
    let stood_down = super::selectors::chat(&unselected, false);
    assert_eq!(stood_down.len(), 1);
    assert_eq!(stood_down[0].door, None, "nothing to open with no chat");
    if let Some(worker) = model.roles.iter_mut().flatten().next() {
        worker.provider = "housevendor@attic".to_owned();
        worker.on = Some(crate::test_support::window::place("housevendor", "attic"));
        worker.priority = true;
    }
    assert_eq!(texts(&model)[..2], ["attic", "housevendor"]);
    assert_eq!(
        texts(&model)[4],
        "fast",
        "the option that is on is the label"
    );
    let glass = painted(&mut model);
    assert_eq!(glass.matches("2 waiting").count(), 1, "{glass}");
    assert!(!glass.contains("1 server"), "{glass}");
}

/// **The name**: the conversation, else the window — the workspace is said
/// once, at the line's other end.
#[test]
fn the_name_is_the_conversation_or_the_window() {
    assert_eq!(name(&seated()).text, "port the paint probe");
    let mut starting = seated();
    starting.conversation = None;
    assert_eq!(name(&starting).text, SERVERS);
    assert_eq!(name(&Model::default()).text, SERVERS);
    let mut unaimed = Model::default();
    let glass = painted(&mut unaimed);
    assert!(
        glass.contains(NO_CHAT),
        "the five stand down and say so: {glass}"
    );
    let glass = painted(&mut starting);
    assert_eq!(
        glass.matches("home").count(),
        2,
        "the bar's and the hint's: {glass}"
    );
}

/// **The diagnostics are the selected conversation's row**: tokens in and
/// out, the cache where it moved, the money where a rate priced it, and the
/// context — and none of it for a row that answered another conversation.
#[test]
fn the_diagnostics_are_the_conversation_s_own_figures() {
    let mut own = crate::test_support::window::panes::records::own_row();
    own.spend.tokens = crate::reply::steps::Spend {
        input: 12_345,
        output: 678,
        cache_read: 0,
        cache_write: 0,
        total: 13_023,
    };
    own.context = Some(crate::reply::agent::Fullness {
        model: "m".to_owned(),
        prompt_tokens: 340,
        window: 1000,
        percent: 34,
    });
    let mut model = seated();
    model.records.agent = Some(own.clone());
    let said: Vec<String> = diagnostics(&model).into_iter().map(|r| r.text).collect();
    assert!(said.contains(&"12.3k in · 678 out".to_owned()), "{said:?}");
    assert!(said.contains(&"context 34%".to_owned()), "{said:?}");
    assert!(!said.iter().any(|s| s.starts_with("cache")), "{said:?}");
    let priced = own.spend.cost.as_ref().map(crate::reply::spend::Cost::said);
    assert_eq!(
        priced.is_some(),
        said.iter().any(|s| Some(s) == priced.as_ref())
    );
    own.spend.tokens.cache_read = 2_000_000;
    own.spend.cost = Some(crate::reply::spend::Cost {
        usd: "$0.42".to_owned(),
        unpriced_tokens: 0,
    });
    model.records.agent = Some(own.clone());
    let said: Vec<String> = diagnostics(&model).into_iter().map(|r| r.text).collect();
    assert!(
        said.contains(&"cache 2.0M read · 0 write".to_owned()),
        "{said:?}"
    );
    assert!(said.contains(&"$0.42".to_owned()), "{said:?}");
    model.conversation = None;
    assert_eq!(diagnostics(&model).len(), 1, "a start has only its state");
}

/// **A count is whole, then `k`, then `M`.**
#[test]
fn a_count_is_whole_then_thousands_then_millions() {
    assert_eq!(count(9_999), "9999");
    assert_eq!(count(10_000), "10.0k");
    assert_eq!(count(12_345_678), "12.3M");
}

/// **The rule reaches the glass whole** on a seated window: the lead, the
/// selectors, a separator, the state, the name.
#[test]
fn the_rule_reaches_the_glass() {
    let mut model = selecting();
    let text = painted(&mut model);
    for word in [SEP, "housevendor", "quiescent · 42s"] {
        assert!(text.contains(word), "{word:?}:\n{text}");
    }
    assert!(text.contains("port the paint probe"), "{text}");
}

/// The rule's doors and its dropups.
mod doors;
mod dropup;
/// The divider on the pane's edge, and what folds as it moves.
mod edge;
/// How the line degrades as its room runs out.
mod fit;
/// What a pick on the glass posts.
mod pick;
/// The workspace's selector, its list and its gear.
mod workspace;

/// **`/plan` stands on the rule while it is on** (bl-6f3f), first among the
/// diagnostics and in the brand — the operator's own arming — and not
/// otherwise.
#[test]
fn the_plan_stands_on_the_rule_while_it_is_on() {
    let mut model = seated();
    model.conversation = None;
    assert!(!diagnostics(&model).iter().any(|run| run.text == PLAN));
    model.plan = true;
    let first = diagnostics(&model).into_iter().next().expect("a fact");
    assert_eq!(first.text, PLAN);
    assert_eq!(first.ink, theme::BRAND);
    let glass = painted(&mut model);
    assert!(glass.lines().any(|line| line == PLAN), "{glass}");
}

/// A notice longer than the rule.
mod notice;

/// **A server that will not dial says so at the right end** (DESIGN §4.48
/// item 4), named and in its own sentence — the aimed one's where a
/// workspace is aimed, else the first that says why — and never in the
/// state slot, so the fact is said once.
#[test]
fn a_server_that_will_not_dial_says_so_at_the_right_end() {
    let mut model = seated();
    assert_eq!(super::seat::dial(&model), None);
    model.roster[0].held = crate::ui::Held::Unheld("nothing provisioned".to_owned());
    let said = format!(
        "(default server) — {}nothing provisioned",
        crate::ui::model::UNHELD
    );
    assert_eq!(super::seat::dial(&model), Some(said.clone()));
    assert_ne!(state(&model).ink, theme::accent(theme::State::Error));
    model.aim = None;
    assert_eq!(super::seat::dial(&model), Some(said));
    let glass = painted(&mut model);
    assert!(glass.contains("nothing provisioned"), "{glass}");
}
