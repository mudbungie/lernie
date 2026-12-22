//! **The search** (DESIGN §4.48 item 7): a box at the overlay's head that
//! finds a row by its label or its help on every page, and jumps to it. The
//! baseline binds Ctrl+K to it; here a box in the overlay is enough, and no
//! global chord is spent on it.
//!
//! **What it reads is the table**: the knob rows, the pin's row, the pages
//! themselves by their labels and help, and the fixed rows of the pages that
//! have them (balls, agents, history, prices — each page's own `ROWS`). The
//! rows the wire sends — a role, a provider, a machine, a ball — are what
//! their page shows, not what a search over this seat's words can promise.
//!
//! While the box holds text the hits stand where the page would; picking one
//! clears the box, turns the overlay to the hit's page and names the row for
//! that page to scroll to (`super::rows::knob`).

use crate::settings::KNOBS;
use crate::ui::{Model, Page, Seeking, theme};

/// What the box says while it is empty, and under the pointer.
pub const HINT: &str = "search settings";
pub const HELP: &str = "finds a row by its label or its help, on every page";
/// What stands where the hits would, when nothing matches.
pub const NOTHING: &str = "no row says that";
/// The word on a hit's door.
pub const OPEN: &str = "open";
/// The id the box wears.
const BOX: &str = "the settings' search box";

/// One row the search found: the words it matched on, the page it is on, and
/// the knob it is, where it is one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Hit {
    pub label: &'static str,
    pub help: &'static str,
    pub page: Page,
    pub key: Option<&'static str>,
}

/// Paint the box, and the hits in the page's place while it holds text.
/// Answers whether the hits stand.
pub fn render(ui: &mut egui::Ui, model: &mut Model) -> bool {
    theme::paint::field(ui, egui::Id::new(BOX), &mut model.seeking.text, HINT, HELP);
    ui.add_space(theme::space::XS);
    let needle = model.seeking.text.trim().to_lowercase();
    if needle.is_empty() {
        return false;
    }
    let found = hits(&needle);
    if found.is_empty() {
        ui.colored_label(theme::INK_WEAK, NOTHING);
        return true;
    }
    let mut picked = None;
    for hit in found {
        super::rows::row(ui, hit.label, hit.help, |ui| {
            let door = theme::paint::link(ui, OPEN, theme::INK_WEAK, &super::tree::path(hit.page));
            if door.clicked() {
                picked = Some(hit.clone());
            }
        });
    }
    if let Some(hit) = picked {
        model.seeking = Seeking {
            text: String::new(),
            jump: hit.key,
        };
        model.turn_to(hit.page);
    }
    true
}

/// **The fixed rows of the pages that are not knob tables**: each page's
/// own list of what it labels and says.
fn fixed() -> Vec<Hit> {
    use crate::ui::{board, fleet, prices, trail};
    let on = |page: Page, rows: &[(&'static str, &'static str)]| -> Vec<Hit> {
        rows.iter()
            .map(|(label, help)| Hit {
                label,
                help,
                page,
                key: None,
            })
            .collect()
    };
    [
        on(Page::Balls, &board::ROWS),
        on(Page::Balls, &fleet::candidates::ROWS),
        on(Page::Agents, &fleet::ROWS),
        on(Page::History, &trail::ROWS),
        on(Page::Prices, &prices::ROWS),
    ]
    .concat()
}

/// **Every row whose label or help says `needle`** (lower-cased): the knobs,
/// the pin, the pages, then the pages' fixed rows.
pub fn hits(needle: &str) -> Vec<Hit> {
    let says = |label: &str, help: &str| {
        label.to_lowercase().contains(needle) || help.to_lowercase().contains(needle)
    };
    let pin = Hit {
        label: super::rows::PINNED,
        help: super::rows::PINNED_HELP,
        page: Page::Seat(crate::settings::Page::Bar),
        key: None,
    };
    KNOBS
        .iter()
        .map(|knob| Hit {
            label: knob.label,
            help: knob.help,
            page: Page::Seat(knob.page),
            key: Some(knob.key),
        })
        .chain([pin])
        .chain(Page::ALL.into_iter().map(|page| Hit {
            label: page.label(),
            help: page.help(),
            page,
            key: None,
        }))
        .chain(fixed())
        .filter(|hit| says(hit.label, hit.help))
        .collect()
}
