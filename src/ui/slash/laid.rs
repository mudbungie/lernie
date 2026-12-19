//! **One row of the menu, painted** (`super::menu`; `docs/STYLE.md` §5, *an
//! overlay*; bl-751f).

use super::{COLUMN, Row};
use crate::ui::theme;

/// **The word in its column, its sentence beside it in weak ink**:
/// twenty-eight rows of one ink run together read as prose, and the eye
/// could not find where a word ended. `heads` is whether the row is the
/// first of its subject, which it then says at its right end in faint ink —
/// a heading that costs no row — where the row has the room: on a narrow
/// window the sentence needs all of it.
pub(super) fn lay(ui: &mut egui::Ui, row: &Row, chosen: bool, heads: bool) -> egui::Response {
    let seat = theme::paint::row(
        ui,
        &row.typed(),
        theme::INK,
        None,
        chosen,
        0.0,
        // **A row a chord also opens cites it** (§4.46 item 3).
        &crate::ui::keys::cited_word(row.summary, row.word),
    );
    ui.painter().with_clip_rect(seat.rect).text(
        seat.rect.left_center() + egui::vec2(COLUMN, 0.0),
        egui::Align2::LEFT_CENTER,
        row.summary,
        egui::TextStyle::Body.resolve(ui.style()),
        theme::INK_WEAK,
    );
    if heads && seat.rect.width() >= 4.0 * COLUMN {
        ui.painter().text(
            seat.rect.right_center() - egui::vec2(theme::space::S, 0.0),
            egui::Align2::RIGHT_CENTER,
            row.of,
            egui::TextStyle::Small.resolve(ui.style()),
            theme::INK_FAINT,
        );
    }
    seat
}
