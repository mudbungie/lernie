//! **What the transcript says when no answer comes** (DESIGN §4.45 item 5,
//! §4.48 item 2; bl-8b6a): a working with no final prose after it never
//! folds to its counted line, a running turn with nothing in flight says
//! what it waits on, and an opened call shows its whole input.

use super::super::{RESPONSE, rows};
use super::idiom::{entry, glass, prose, result, running, with, working};
use super::line::head;
use crate::paint_probe::frame::Window;
use crate::paint_probe::seen_of;
use crate::reply::stream::{Delta, Stream};
use crate::reply::transcript::{Block, Entry, EntryKind, Usage};
use crate::test_support::window::{click, said};
use crate::ui::chat::LIVE;
use crate::ui::chat::rows::{OPEN, THINKING, Turn, WAITING, WOUND, doing};
use crate::ui::theme::glyph;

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

/// What the running turn's foot says, as the projection answers it.
fn says(entries: Vec<Entry>, live: Option<&Stream>) -> Option<String> {
    let transcript = with(entries).transcript;
    doing(&transcript, live, &rows(&transcript, live)).map(|row| row.who)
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

/// A model turn that calls `bash` with [`COMMAND`].
fn bash() -> Entry {
    entry(EntryKind::Model {
        model_id: "model-a".to_owned(),
        blocks: vec![Block::ToolUse {
            id: "tu-1".to_owned(),
            name: "bash".to_owned(),
            input: serde_json::json!({ "command": COMMAND }).to_string(),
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
}
