//! **What the transcript says when no answer comes** (DESIGN §4.45 item 5,
//! §4.48 item 2; bl-8b6a, bl-81d0): a working with no final prose after it
//! never folds to its counted line, a running turn with nothing in flight
//! says what it waits on — and so does a sent message a driver is answering
//! — an opened call shows its whole input, every field of it, and the prompt
//! under it all carries no asking cue.

use super::super::{RESPONSE, rows};
use super::idiom::{entry, glass, prose, result, running, with, working};
use super::line::head;
use crate::paint_probe::frame::Window;
use crate::paint_probe::seen_of;
use crate::reply::convs::AgentState;
use crate::reply::stream::{Delta, Stream};
use crate::reply::transcript::{Block, Entry, EntryKind, Usage};
use crate::test_support::window::{click, said};
use crate::ui::chat::LIVE;
use crate::ui::chat::rows::{OPEN, THINKING, Turn, WAITING, WOUND, doing};
use crate::ui::theme::{self, glyph};

/// What one settled frame put on the glass, as whole runs.
fn seen(entries: Vec<Entry>) -> Vec<String> {
    seen_of(&glass(&mut with(entries)))
        .into_iter()
        .map(|run| run.text)
        .collect()
}

/// **A turn that ended on a tool result, then the operator spoke** — the
/// shape the operator met: the turn reads settled, and no answer stands.
fn spoken_over() -> Vec<Entry> {
    vec![
        said("op", "port it"),
        working(),
        result("done", false),
        said("op", "respond?"),
    ]
}

/// **An unanswered working stands open with its compact steps**, whether
/// the operator spoke again first or the turn died — and the counted line is
/// for a turn whose final prose stands. No `response` elbow over a wound:
/// the elbow parts a working from its answer.
#[test]
fn an_unanswered_working_never_folds_to_its_counted_line() {
    let shown = rows(&with(spoken_over()).transcript, None);
    let first = shown.iter().take_while(|row| row.said != "respond?");
    assert!(first.clone().count() > 0, "{shown:?}");
    assert!(
        first.into_iter().all(|row| row.turn == Turn::Unanswered),
        "{shown:?}"
    );
    let call = format!("{} read(src/ui.rs)", glyph::DONE);
    let over = seen(spoken_over());
    assert!(over.contains(&head(true, [1, 1, 0, 0])), "{over:?}");
    assert!(over.contains(&call), "compact: {over:?}");
    let wound = entry(EntryKind::Wounded {
        wound: "refused".to_owned(),
        reason: None,
        auth_row: None,
    });
    let died = seen(vec![
        said("op", "port it"),
        working(),
        result("done", false),
        wound,
    ]);
    assert!(died.contains(&head(true, [1, 1, 0, 0])), "{died:?}");
    assert!(died.iter().any(|t| t == WOUND), "{died:?}");
    assert!(!died.iter().any(|t| t == RESPONSE), "{died:?}");
    let answered = with(vec![
        said("op", "port it"),
        working(),
        result("done", false),
        prose("the seam is real"),
    ]);
    let settled = rows(&answered.transcript, None);
    assert!(
        settled.iter().all(|row| row.turn == Turn::Answered),
        "{settled:?}"
    );
    let folded = seen(answered.transcript.entries);
    assert!(folded.contains(&head(false, [1, 1, 0, 0])), "{folded:?}");
}

/// What the running turn's foot says, as the projection answers it, with no
/// driver on the roster.
fn says(entries: Vec<Entry>, live: Option<&Stream>) -> Option<String> {
    driven(entries, live, false)
}

/// [`says`], with the roster's word on whether a driver runs it.
fn driven(entries: Vec<Entry>, live: Option<&Stream>, driver: bool) -> Option<String> {
    let transcript = with(entries).transcript;
    doing(&transcript, live, &rows(&transcript, live), driver).map(|row| row.who)
}

/// **A running turn always says what it is doing**: nothing where it is at
/// rest or a row of it is in flight; where nothing is, what the shape gives
/// — waited on after a result, responding with an open response that said
/// nothing yet, thinking where its last delta was reasoning.
#[test]
fn a_running_turn_with_nothing_in_flight_says_what_it_waits_on() {
    let line = |words: &str| Some(format!("{LIVE} {words}"));
    let turn = || vec![said("op", "port it"), working(), result("done", false)];
    assert_eq!(says(turn(), None), line(WAITING));
    assert_eq!(says(vec![said("op", "port it"), working()], None), None);
    let mut done = turn();
    done.push(prose("the seam is real"));
    assert_eq!(says(done, None), None, "at rest");
    let mut open = turn();
    open.push(running(""));
    assert_eq!(says(open.clone(), None), line(OPEN));
    let mut speaking = turn();
    speaking.push(running("so"));
    assert_eq!(says(speaking, None), None, "the prose says it");
    let thinking = Stream {
        last_delta: Some(Delta::Thinking),
        ..Stream::default()
    };
    assert_eq!(says(open.clone(), Some(&thinking)), line(THINKING));
    let worded = Stream {
        thinking: Some("weighing".to_owned()),
        ..thinking
    };
    assert_eq!(says(open.clone(), Some(&worded)), None);
    let painted = seen(turn());
    assert!(
        painted.iter().any(|t| *t == format!("{LIVE} {WAITING}")),
        "{painted:?}"
    );
}

/// The command: a first line longer than the head carries, then a second.
const COMMAND: &str =
    "date; uptime; df -h / /home /var /tmp; free -m; who; w; last -n 5\necho the whole of it";

/// A model turn that calls `bash` with [`COMMAND`] alone.
fn bash() -> Entry {
    calls(serde_json::json!({ "command": COMMAND }))
}

/// A model turn that calls `bash` with `input`.
fn calls(input: serde_json::Value) -> Entry {
    entry(EntryKind::Model {
        model_id: "model-a".to_owned(),
        blocks: vec![Block::ToolUse {
            id: "tu-1".to_owned(),
            name: "bash".to_owned(),
            input: input.to_string(),
        }],
        usage: Usage::new(),
    })
}

/// **An opened call shows its whole input above its output**, real newlines
/// and nothing elided — in flight and opened whole; compact, the line keeps
/// its elided head and no input stands under it.
#[test]
fn an_opened_call_shows_its_whole_input() {
    let whole = |text: &str| text.contains("last -n 5") && text.contains("echo the whole of it");
    let flying = seen(vec![said("op", "check"), bash()]).join("\n");
    assert!(whole(&flying), "{flying}");
    let mut model = with(vec![
        said("op", "check"),
        bash(),
        result("Exit code: 0\nup 3 days", false),
        prose("it is up"),
    ]);
    let window = Window::sized(1400.0, 900.0);
    window.frame(Vec::new(), |ctx| crate::ui::render(ctx, &mut model));
    click(&window, &head(false, [1, 0, 0, 0]), |ctx| {
        crate::ui::render(ctx, &mut model);
    });
    let head_of = rows(&model.transcript, None)
        .into_iter()
        .find(|row| row.kind == crate::ui::chat::Kind::Answered)
        .map(|row| row.who)
        .expect("the call, met with its result");
    assert!(
        head_of.ends_with(&format!("{})", glyph::ELIDED)),
        "{head_of}"
    );
    let line = format!("{} {head_of}", glyph::DONE);
    let compact = window.text(|ctx| crate::ui::render(ctx, &mut model));
    assert!(compact.contains(&line), "{compact}");
    assert!(!compact.contains("echo the whole of it"), "{compact}");
    click(&window, &line, |ctx| crate::ui::render(ctx, &mut model));
    let opened = window.text(|ctx| crate::ui::render(ctx, &mut model));
    assert!(whole(&opened), "{opened}");
    assert!(opened.contains("up 3 days"), "{opened}");
    assert!(!opened.contains("\\n"), "not JSON-escaped: {opened}");
    assert!(
        !opened.contains("command:"),
        "one key is its words: {opened}"
    );
}

/// **An opened call shows every field of its input** (bl-81d0): the first
/// string value as written in the body ink, then each other key on its own
/// `key: value` line in the weak ink, compact JSON, nothing elided.
#[test]
fn an_opened_call_shows_every_input_field() {
    let input = serde_json::json!({
        "command": COMMAND,
        "description": "what the box is doing",
        "timeout": 5,
    });
    let output = glass(&mut with(vec![said("op", "check"), calls(input)]));
    let runs = seen_of(&output);
    let ink = |words: &str| {
        runs.iter()
            .find(|run| run.text.contains(words))
            .map(|run| run.ink)
    };
    assert_eq!(ink("echo the whole of it"), Some(theme::INK), "{runs:?}");
    for field in ["description: \"what the box is doing\"", "timeout: 5"] {
        assert_eq!(ink(field), Some(theme::INK_WEAK), "{field}: {runs:?}");
    }
    assert!(ink("command:").is_none(), "{runs:?}");
}

/// **A sent message a driver is answering says the model is waited on**
/// (bl-81d0): a deposit at the end reads at rest by the shape, so there and
/// only there the roster's word decides — live or in flight, the line;
/// at rest or stopped, none. A turn whose answer stands says nothing
/// whatever the roster says.
#[test]
fn a_sent_message_a_driver_is_answering_says_the_model_is_waited_on() {
    let line = Some(format!("{LIVE} {WAITING}"));
    let sent = || {
        vec![
            said("op", "port it"),
            prose("ported"),
            said("op", "and the rule?"),
        ]
    };
    assert_eq!(driven(sent(), None, true), line);
    assert_eq!(driven(sent(), None, false), None, "nobody drives it");
    let mut answered = sent();
    answered.push(prose("the rule too"));
    assert_eq!(driven(answered, None, true), None, "at rest");
    for (state, shown) in [
        (AgentState::Live, true),
        (AgentState::InFlight, true),
        (AgentState::Quiescent, false),
        (AgentState::Stopped, false),
    ] {
        let mut model = with(sent());
        model.convs[0].state = state.clone();
        let painted: Vec<String> = seen_of(&glass(&mut model))
            .into_iter()
            .map(|run| run.text)
            .collect();
        let waits = painted.iter().any(|t| *t == format!("{LIVE} {WAITING}"));
        assert_eq!(waits, shown, "{state:?}: {painted:?}");
    }
}

/// **The prompt carries no asking cue** (bl-81d0): its hint reads the same
/// on a conversation that asks as on one that does not, and no words about
/// the asking stand on it — the status bar's count says it waits.
#[test]
fn the_prompt_reads_the_same_whether_or_not_the_conversation_asks() {
    let hint = |model: &mut crate::ui::Model| {
        seen_of(&glass(model))
            .into_iter()
            .map(|run| run.text)
            .filter(|text| text.starts_with(crate::ui::composer::HINT) || text.contains("asking"))
            .collect::<Vec<_>>()
    };
    let quiet = hint(&mut crate::test_support::window::seated());
    assert!(!quiet.is_empty(), "the hint stands");
    assert_eq!(hint(&mut crate::test_support::window::asked()), quiet);
}
