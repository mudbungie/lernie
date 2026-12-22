//! **The chat row's fixed columns** (DESIGN §4.48 item 9): the triangle, the
//! name, the one mark, the two counts and the title, each at one x down the
//! whole list whatever a row holds; the triangle showing a chat's
//! sub-agents; and the collapsed row, the mark and a cut name.

use super::{DESK, ROW, bar, click_bar, tick};
use crate::paint_probe::{Seen, frame::Window};
use crate::test_support::window::{conv, seated};
use crate::ui::{Model, theme};

/// The second chat's root, its two sub-agents, and a third chat.
const CHAT: &str = "20260830T051300Z-c3d4";
const FIRST: &str = "20260830T051400Z-e5f6";
const SECOND: &str = "20260830T051500Z-a7b8";

/// **A seat with three chats**, the bar pinned open: the seated one, quiet
/// and alone; one named `TidyHeron` titled *talking about sports*, started
/// on a ball, with a running sub-agent and one whose call failed; and one
/// asking.
fn listed() -> Model {
    let mut model = seated();
    model.bar.pinned = true;
    let mut chat = conv(CHAT, "talking about sports");
    chat.name = Some("TidyHeron".to_owned());
    chat.members = 3;
    chat.ball = Some("bl-0001".to_owned());
    let mut first = conv(FIRST, "BriskOtter");
    first.depth = 1;
    first.driven = true;
    first.ball = Some("bl-0002".to_owned());
    let mut second = conv(SECOND, "CalmWren");
    second.depth = 1;
    second.failure = Some("no credential".to_owned());
    let mut asking = conv("20260830T051600Z-c9d0", "QuietMoth");
    asking.attention = 1;
    model.convs.extend([chat, first, second, asking]);
    model
}

/// What the bar painted on one frame.
fn painted(model: &mut Model) -> Vec<Seen> {
    bar(&tick(&egui::Context::default(), model, 0.0, None))
}

/// The run reading `text`.
fn run(runs: &[Seen], text: &str) -> Seen {
    runs.iter()
        .find(|run| run.text == text)
        .unwrap_or_else(|| panic!("{text:?} in {runs:?}"))
        .clone()
}

/// **Every column stands at one x down the list**: the names of three
/// roots, the mark on a chat failing under it and on one asking, and the
/// counts and the title after them — a quiet row spending the same slots
/// on nothing.
#[test]
fn the_columns_line_up_and_an_empty_slot_keeps_its_width() {
    let mut model = listed();
    let runs = painted(&mut model);
    let names = [ROW, "TidyHeron", "QuietMoth"].map(|name| run(&runs, name));
    for name in &names {
        assert!(
            (name.laid.min.x - names[0].laid.min.x).abs() < 0.5,
            "{name:?}"
        );
    }
    assert_eq!(names[0].ink, theme::BRAND, "the selected one in the brand");
    assert_eq!(names[1].ink, theme::INK);
    let marks: Vec<&Seen> = runs
        .iter()
        .filter(|run| run.text == theme::glyph::ALERT)
        .collect();
    assert_eq!(marks.len(), 2, "one failing under it, one asking: {runs:?}");
    assert!((marks[0].laid.min.x - marks[1].laid.min.x).abs() < 0.5);
    assert!(marks[0].laid.min.x > names[1].laid.max.x, "after the name");
    assert_eq!(marks[0].ink, theme::accent(theme::State::Attention));
    let balls = run(&runs, &format!("{}2", theme::glyph::BALLS));
    let agents = run(&runs, &format!("{}1", theme::glyph::AGENTS));
    assert_eq!(balls.ink, theme::INK_WEAK);
    assert_eq!(agents.ink, theme::accent(theme::State::Working));
    assert!(
        balls.laid.min.x > marks[0].laid.max.x,
        "balls after the mark"
    );
    assert!(
        agents.laid.min.x > balls.laid.max.x,
        "agents after the balls"
    );
    let title = run(&runs, "talking about sports");
    assert_eq!(title.ink, theme::INK_WEAK);
    assert!(title.laid.min.x > agents.laid.max.x, "the title last");
    assert!(
        (title.laid.center().y - names[1].laid.center().y).abs() < 1.0,
        "on one line"
    );
    let counts = |lead: &str| runs.iter().filter(|run| run.text.starts_with(lead)).count();
    assert_eq!(counts(theme::glyph::BALLS), 1, "blank at zero: {runs:?}");
    assert_eq!(counts(theme::glyph::AGENTS), 1, "blank at zero: {runs:?}");
}

/// **The triangle stands on a chat with sub-agents and shows them**: shut,
/// they are not listed; a click on it lists them indented inside the name's
/// column, the columns after it unmoved; a click on one selects it; and a
/// second click on the triangle hides them.
#[test]
fn the_triangle_shows_the_sub_agents_as_rows_of_the_same_shape() {
    let window = Window::sized(DESK, 900.0);
    let mut model = listed();
    let shut = painted(&mut model);
    let folds = |runs: &[Seen], glyph: &str| runs.iter().filter(|run| run.text == glyph).count();
    assert_eq!(folds(&shut, theme::glyph::FOLDED), 1, "{shut:?}");
    assert!(!shut.iter().any(|run| run.text == "BriskOtter"), "{shut:?}");
    click_bar(&window, &mut model, theme::glyph::FOLDED);
    assert!(model.subtree_open(CHAT));
    assert_eq!(model.conversation.as_deref(), Some("20260830T051200Z-a1b2"));
    let open = painted(&mut model);
    assert_eq!(folds(&open, theme::glyph::UNFOLDED), 1, "{open:?}");
    let (root, child) = (run(&open, "TidyHeron"), run(&open, "BriskOtter"));
    assert!(child.laid.min.x > root.laid.min.x, "indented");
    assert!(child.laid.min.y > root.laid.max.y - 1.0, "under it");
    let marks: Vec<&Seen> = open
        .iter()
        .filter(|run| run.text == theme::glyph::ALERT)
        .collect();
    assert_eq!(marks.len(), 3, "the chat, its failed member, the asker");
    for mark in &marks {
        assert!(
            (mark.laid.min.x - marks[0].laid.min.x).abs() < 0.5,
            "{mark:?}"
        );
    }
    click_bar(&window, &mut model, "BriskOtter");
    assert_eq!(model.conversation.as_deref(), Some(FIRST), "addressable");
    click_bar(&window, &mut model, theme::glyph::UNFOLDED);
    assert!(!model.subtree_open(CHAT));
}

/// **Collapsed, a row is the mark and a cut name**: no triangle, no count,
/// no title — and the mark's slot stands on a quiet row too, so the names
/// line up.
#[test]
fn the_collapsed_row_is_the_mark_and_the_name() {
    let mut model = listed();
    model.bar.pinned = false;
    let runs = painted(&mut model);
    let mark = run(&runs, theme::glyph::ALERT);
    let cut = |name: &str| {
        runs.iter()
            .find(|run| name.starts_with(run.text.trim_end_matches(theme::glyph::ELIDED)))
            .unwrap_or_else(|| panic!("{name} in {runs:?}"))
            .clone()
    };
    let (quiet, alerted) = (cut(ROW), cut("TidyHeron"));
    assert!((quiet.laid.min.x - alerted.laid.min.x).abs() < 0.5);
    assert!(
        mark.laid.max.x <= alerted.laid.min.x + 0.5,
        "the mark leads"
    );
    for gone in [
        theme::glyph::FOLDED,
        theme::glyph::BALLS,
        theme::glyph::AGENTS,
        "talking",
    ] {
        assert!(!runs.iter().any(|run| run.text.starts_with(gone)), "{gone}");
    }
}

/// **A chat is filtered and kept whole, and Shift+click on a sub-agent
/// selects it**: a filter one of its shown sub-agents answers keeps the
/// chat on the glass, and a kept chat takes them under `PINNED` with it.
#[test]
fn a_chat_goes_where_its_root_goes() {
    let mut model = listed();
    model.toggle_subtree(CHAT);
    model.bar.sift = "calm".to_owned();
    let runs = painted(&mut model);
    let says = |runs: &[Seen], text: &str| runs.iter().any(|run| run.text == text);
    assert!(
        says(&runs, "TidyHeron") && says(&runs, "CalmWren"),
        "{runs:?}"
    );
    assert!(!says(&runs, "QuietMoth"), "{runs:?}");
    model.bar.sift.clear();
    model.toggle_kept(CHAT);
    let runs = painted(&mut model);
    let y = |text: &str| run(&runs, text).laid.min.y;
    assert!(y(crate::ui::bar::rows::KEPT) < y("TidyHeron"));
    assert!(y("BriskOtter") < y(ROW), "the sub-agents went with it");
}

/// **The row's sentence says the counts in words**, then the state's own;
/// and the row and its triangle are named in the tree.
#[test]
fn the_help_says_the_counts_before_the_state() {
    use egui_kittest::kittest::Queryable;
    let model = listed();
    let chat = model.convs[1].clone();
    let said = crate::ui::bar::rows::told(&chat, model.tally(&chat));
    assert!(
        said.starts_with("2 balls tracked under it · 1 agent running under it · at rest"),
        "{said}"
    );
    let quiet = model.convs[0].clone();
    let said = crate::ui::bar::rows::told(&quiet, model.tally(&quiet));
    assert!(said.starts_with("at rest"), "{said}");
    let harness = crate::snapshot::seat(model, DESK, 900.0);
    let named = |label: &str| harness.query_by_label(label).is_some();
    assert!(named("TidyHeron talking about sports"));
    assert!(named(crate::ui::bar::rows::FOLD));
}

/// **A row keeps its seat as the bar opens over it**: the filter that
/// stands above the rows only while the bar is open takes none of their
/// ids, so the row a pointer opened the bar on is still the row under it.
#[test]
fn a_row_is_the_same_seat_shut_and_open() {
    use egui_kittest::kittest::Queryable;
    let seats = |pinned: bool| {
        let mut model = seated();
        model.bar.pinned = pinned;
        let harness = crate::snapshot::seat(model, DESK, 900.0);
        let mut ids: Vec<u64> = harness
            .query_all_by_label(ROW)
            .map(|node| node.id().0)
            .collect();
        ids.sort_unstable();
        ids
    };
    assert_eq!(seats(false), seats(true));
}
