//! **The bar's head is a comfortable target** (DESIGN §4.44 item 1;
//! bl-bc9d): the gear, always, and the pin, while the bar is open (§4.48
//! item 9), are doors at the heading size with `S` of air inside the seat;
//! `+ new` is the first row under them, a whole row's seat.

use super::{ROW, bar, said, tick};
use crate::paint_probe::fills_of;
use crate::paint_probe::frame::Window;
use crate::test_support::window::seated;
use crate::ui::theme;

/// The heading's line height on `ctx`.
fn heading(ctx: &egui::Context) -> f32 {
    let font = egui::TextStyle::Heading.resolve(&ctx.style());
    ctx.fonts(|fonts| fonts.row_height(&font))
}

/// **The head's doors are at least a heading line tall, and a seat holds
/// `S` of air besides**: collapsed, the gear is laid at the heading size
/// with no pin beside it, and `+` stands under it; open and under the pointer, the wash that fills the
/// pin's seat stands the heading line plus the air each side.
#[test]
fn the_pin_is_heading_sized_with_air_inside_the_seat() {
    let ctx = egui::Context::default();
    let mut model = seated();
    let shut = bar(&tick(&ctx, &mut model, 0.0, None));
    let tall = heading(&ctx);
    let pin = shut
        .iter()
        .find(|run| run.text == theme::glyph::GEAR)
        .unwrap_or_else(|| panic!("the gear in {shut:?}"));
    assert!(
        !shut.iter().any(|run| run.text.contains(theme::glyph::PIN)),
        "a shut bar has no pin: {shut:?}"
    );
    assert!(pin.laid.height() >= tall, "{:?}", pin.laid);
    let plus = shut
        .iter()
        .find(|run| run.text == super::super::PLUS)
        .unwrap_or_else(|| panic!("+ in {shut:?}"));
    assert!(plus.laid.min.y >= pin.laid.max.y, "+ stands under the pin");
    model.bar.pinned = true;
    let unpin = theme::worded(theme::glyph::PIN, super::super::UNPIN);
    let at = bar(&tick(&ctx, &mut model, 1.0, None))
        .into_iter()
        .find(|run| run.text == unpin)
        .expect("the open pin")
        .laid
        .center();
    tick(&ctx, &mut model, 1.1, Some(at));
    let lit = tick(&ctx, &mut model, 1.2, Some(at));
    let wash = fills_of(&lit)
        .into_iter()
        .find(|(rect, fill)| *fill == theme::hover() && rect.contains(at))
        .map(|(rect, _)| rect)
        .expect("the pin's seat lit");
    assert!(
        wash.height() >= tall + 2.0 * theme::space::S,
        "the seat holds the air: {wash:?} against {tall}"
    );
}

/// **Pinned, it stands open whatever the pointer does**; the pin is one
/// toggle wearing the act it would do, and it stands only while the bar is
/// open.
#[test]
fn the_pin_holds_it_open_and_says_what_it_would_do() {
    let window = Window::new();
    let mut model = seated();
    model.bar.left_at = Some(0.0);
    let ctx = egui::Context::default();
    let open = said(&tick(&ctx, &mut model, 0.5, None));
    let pin = theme::worded(theme::glyph::PIN, super::super::PIN);
    assert!(open.contains(&pin), "{open:?}");
    model.bar.pinned = true;
    let unpin = theme::worded(theme::glyph::PIN, super::super::UNPIN);
    let pinned = said(&tick(&ctx, &mut model, 9.0, None));
    assert!(pinned.contains(&unpin), "{pinned:?}");
    assert!(pinned.contains(&ROW.to_owned()), "{pinned:?}");
    super::click_bar(&window, &mut model, &unpin);
    assert!(!model.bar.pinned, "the pin's click lets it go");
}

/// **The gear opens the preferences, collapsed and open**: the settings
/// overlay, through the word's own door.
#[test]
fn the_gear_opens_the_preferences_shut_and_open() {
    for pinned in [false, true] {
        let window = Window::new();
        let mut model = seated();
        model.bar.pinned = pinned;
        assert_eq!(model.page(), None);
        super::click_bar(&window, &mut model, theme::glyph::GEAR);
        assert_eq!(model.page(), Some(crate::ui::Page::default()), "{pinned}");
    }
}
