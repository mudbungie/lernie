//! **The box's trailing end** (DESIGN §4.48 item 4, as bl-0baf amends it):
//! the send door. It fires what Enter fires; the caller decides what that
//! is, so there is one deposit door and not two.
//!
//! The model and effort pills that stood here are the status bar's
//! (`crate::ui::status`): what a chat runs on is said in one place.

use crate::ui::theme;

/// **The send door of one mode of the box**: whether there is anything to
/// send, what the door does, and the ops it spends.
pub struct Send {
    pub live: bool,
    pub help: &'static str,
    pub ops: &'static [&'static str],
}

/// **What the trailing end holds this frame**: the send door, where the mode
/// has one.
pub struct Trail(pub Option<Send>);

impl Trail {
    /// **The width the trailing end takes**, which the field leaves it.
    pub fn width(&self, ui: &egui::Ui) -> f32 {
        let gap = ui.spacing().item_spacing.x;
        self.0.as_ref().map_or(0.0, |_| theme::ROW + gap)
    }

    /// **Lay the door**, answering whether it was pressed.
    pub fn paint(&self, ui: &mut egui::Ui) -> bool {
        let Some(send) = &self.0 else {
            return false;
        };
        let seat = theme::paint::send(ui, send.live, send.help);
        crate::ui::act::tag(&seat, send.ops);
        seat.clicked()
    }
}
