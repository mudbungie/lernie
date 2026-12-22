//! **What fits the status bar's line** (DESIGN §4.42 item 11's width rule,
//! as bl-0baf amends it): the width a run takes at the bar's size, the cut a
//! run is held to, and how the chat's controls and the facts degrade.

use super::{Run, SEP};
use crate::ui::theme;

/// The width `text` takes at the rule's size.
pub fn width(ui: &egui::Ui, text: &str) -> f32 {
    let font = egui::TextStyle::Small.resolve(ui.style());
    ui.fonts(|fonts| {
        fonts
            .layout_no_wrap(text.to_owned(), font, theme::INK)
            .size()
            .x
    })
}

/// **`text` cut to `room`**, an ellipsis where it was cut.
pub fn elide(ui: &egui::Ui, text: &str, room: f32) -> String {
    let mut chars: Vec<char> = text.chars().collect();
    let mut said = text.to_owned();
    while width(ui, &said) > room && !chars.is_empty() {
        chars.pop();
        said = format!(
            "{}{}",
            chars.iter().collect::<String>(),
            theme::glyph::ELIDED
        );
    }
    said
}

/// **The width a control's words are held to once the line is short**
/// (bl-0baf): enough to tell one model from the next, and no more.
pub const CAP: f32 = 64.0;

/// One run's width saying `words`, the mark inside it and the separator
/// before it.
fn cost(ui: &egui::Ui, run: &Run, words: &str) -> f32 {
    let gap = ui.spacing().item_spacing.x;
    let mark = run
        .mark
        .map_or(0.0, |(glyph, _)| width(ui, &format!(" {glyph}")));
    width(ui, SEP) + 2.0 * gap + width(ui, words) + mark
}

/// What a line of runs takes, each saying its own words.
fn line(ui: &egui::Ui, runs: &[Run]) -> f32 {
    runs.iter().map(|run| cost(ui, run, &run.text)).sum()
}

/// **How the line is laid in the room it has**: the words each control on it
/// says, whether the rest fold into `more`, and how many facts stand at the
/// right.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Plan {
    pub words: Vec<String>,
    pub folded: bool,
    pub facts: usize,
}

/// **Lay the chat's controls and the facts in `room`**, `reserve` of it being
/// the right end's (bl-0baf). The controls degrade before anything overflows:
/// whole, with as many facts as fit beside them, dropped from the right;
/// then every label in its `short` spelling cut to [`CAP`]; then the
/// trailing ones folded into `more`, as many kept before it as fit. The
/// facts stand only beside controls that stand whole.
pub fn plan(
    ui: &egui::Ui,
    (whole, short, more): (&[Run], &[Run], &Run),
    facts: &[Run],
    reserve: f32,
    room: f32,
) -> Plan {
    let said = |runs: &[Run]| runs.iter().map(|run| run.text.clone()).collect();
    let mut used = line(ui, whole) + reserve;
    if used <= room {
        let mut shown = 0;
        for fact in facts {
            used += cost(ui, fact, &fact.text);
            if used > room {
                break;
            }
            shown += 1;
        }
        return Plan {
            words: said(whole),
            folded: false,
            facts: shown,
        };
    }
    let cut: Vec<Run> = short
        .iter()
        .map(|run| Run {
            text: elide(ui, &run.text, CAP),
            ..run.clone()
        })
        .collect();
    if line(ui, &cut) + reserve <= room {
        return Plan {
            words: said(&cut),
            folded: false,
            facts: 0,
        };
    }
    let mut used = cost(ui, more, &more.text) + reserve;
    let mut kept = 0;
    for run in &cut {
        used += cost(ui, run, &run.text);
        if used > room {
            break;
        }
        kept += 1;
    }
    Plan {
        words: cut.iter().take(kept).map(|run| run.text.clone()).collect(),
        folded: true,
        facts: 0,
    }
}

/// **Whether `runs` stand whole in `room`** beside `reserve` — the test a
/// sentence that may stand inline or above the line is judged by (the dial
/// sentence, `super::seat`).
pub fn fits(ui: &egui::Ui, runs: &[Run], reserve: f32, room: f32) -> bool {
    line(ui, runs) + reserve <= room
}
