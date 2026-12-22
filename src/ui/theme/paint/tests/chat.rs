//! The chat row's own paint: the ring on the one that holds the keyboard,
//! and the name column's width. Its columns are asserted where they are
//! composed (`crate::ui::bar::tests::columns`).

use crate::paint_probe::frame::Window;
use crate::ui::theme::paint::{Chat, name_column};
use crate::ui::theme::{BRAND, glyph};

/// A quiet chat named `name`, with sub-agents folded, in a 120-point column.
fn chat(name: &str) -> Chat {
    Chat {
        fold: Some(false),
        name: name.to_owned(),
        alert: false,
        balls: 0,
        agents: 0,
        title: String::new(),
        state: None,
        chosen: false,
        indent: 0.0,
        column: Some(120.0),
        door: None,
        fold_told: ("sub-agents", "shows them"),
        help: "shows it".to_owned(),
    }
}

/// **The row that holds the keyboard wears the brand ring**, as any row
/// does, and its triangle is the next stop after it.
#[test]
fn a_chat_row_rings_while_it_holds_the_keyboard() {
    let window = Window::sized(400.0, 100.0);
    let mut body = |ctx: &egui::Context| {
        egui::CentralPanel::default().show(ctx, |ui| {
            let seats = chat("first").paint(ui);
            assert!(seats.fold.is_some() && seats.door.is_none());
        });
    };
    let ringed = |output: &egui::FullOutput| {
        crate::paint_probe::strokes_of(output)
            .into_iter()
            .filter(|(_, ink)| *ink == BRAND)
            .count()
    };
    assert_eq!(ringed(&window.frame(Vec::new(), &mut body)), 0, "at rest");
    window.frame(
        vec![crate::paint_probe::frame::press(egui::Key::Tab)],
        &mut body,
    );
    assert_eq!(ringed(&window.frame(Vec::new(), &mut body)), 1);
    let text = window.text(&mut body);
    assert!(text.contains(glyph::FOLDED), "{text}");
}

/// **The name's column is the widest name with its indent, and never more
/// than 45% of the row**: a long name is cut so the title is not.
#[test]
fn the_name_column_is_the_widest_name_capped_at_its_share() {
    let ctx = egui::Context::default();
    let _ = ctx.run(egui::RawInput::default(), |ctx| {
        egui::CentralPanel::default().show(ctx, |ui| {
            let names = |list: &[(f32, &str)]| -> Vec<(f32, String)> {
                list.iter()
                    .map(|(at, name)| (*at, (*name).to_owned()))
                    .collect()
            };
            let short = name_column(ui, &names(&[(0.0, "ab")]), 1000.0);
            let stood_in = name_column(ui, &names(&[(0.0, "ab"), (16.0, "ab")]), 1000.0);
            assert!(
                (stood_in - short - 16.0).abs() < 0.01,
                "the indent is in it"
            );
            let long = "a name far longer than any column will hold whole";
            let capped = name_column(ui, &names(&[(0.0, long)]), 200.0);
            assert!((capped - 90.0).abs() < 0.01, "{capped}");
            assert!(name_column(ui, &[], 200.0).abs() < f32::EPSILON);
        });
    });
}

/// **A row too narrow for its columns loses the last of them** rather than
/// laying them past its edge: nothing it paints stands right of the row.
#[test]
fn a_narrow_row_paints_no_column_past_its_edge() {
    let window = Window::sized(190.0, 100.0);
    let mut edge = 0.0;
    let mut body = |ctx: &egui::Context| {
        egui::CentralPanel::default().show(ctx, |ui| {
            let mut row = chat("first");
            (row.alert, row.balls, row.agents) = (true, 3, 2);
            row.title = "a title with no room at all".to_owned();
            edge = row.paint(ui).row.rect.max.x;
        });
    };
    let runs = crate::test_support::window::seen(&window, &mut body);
    assert!(runs.iter().any(|run| run.text == glyph::ALERT), "{runs:?}");
    assert!(
        !runs.iter().any(|run| run.text.contains("title")),
        "{runs:?}"
    );
    for run in &runs {
        assert!(run.laid.max.x <= edge, "{run:?} past {edge}");
    }
}
