//! One pane, two homes: the query, the cover, the standing set and the
//! one-overlay rule where the home changes under two standing panes.

use crate::settings::Mode;
use crate::state::{Open, Standing};
use crate::test_support::window::{configured, recorded, seated, trailing};
use crate::ui::{Model, Rail};

/// The seated model in the advanced mode with room for both rails.
pub(crate) fn docked() -> Model {
    let mut model = seated();
    model.housed(2);
    model.settings.mode = Mode::Advanced;
    model
}

/// **The home is the mode AND the room**: advanced without room floats, as
/// simple does with it.
#[test]
fn docked_is_the_mode_with_room() {
    let mut model = seated();
    assert!(!model.docked());
    model.housed(2);
    assert!(!model.docked(), "simple floats whatever the room");
    model.settings.mode = Mode::Advanced;
    assert!(model.docked());
    model.housed(1);
    assert!(!model.docked(), "room for one is no room for the trail");
    assert!(model.pane.beside, "and is room for the conversation's pane");
}

/// **A railed pane stands and is no cover; a floating one is** — and each
/// rail answers for its own pane: the trail's by the mode, the
/// conversation's by the room alone.
#[test]
fn a_rail_stands_for_its_pane_and_covers_nothing_railed() {
    let mut model = docked();
    assert!(!model.standing_on(Rail::Branch) && !model.standing_on(Rail::Context));
    model.begin_trail();
    model.begin_records();
    assert!(model.railed(Rail::Branch) && model.railed(Rail::Context));
    assert!(!model.covered());
    model.settings.mode = Mode::Simple;
    assert!(!model.railed(Rail::Branch), "the same pane, floating");
    assert!(model.standing_on(Rail::Branch));
    assert!(model.railed(Rail::Context), "the mode does not move it");
    assert!(model.covered());
}

/// **The config pane is a page of the settings overlay in either mode**: it
/// covers, Esc puts it down, and the conversation's pane stands through it.
#[test]
fn the_config_pane_floats_in_either_mode_beside_the_conversations_pane() {
    let mut model = docked();
    model.begin_records();
    model.begin_configuring();
    assert!(model.recording() && model.configuring().is_some());
    assert_eq!(model.page(), Some(crate::ui::Page::Config));
    assert!(model.covered());
    model.escape();
    assert_eq!(model.configuring(), None);
    assert!(model.recording() && !model.covered());
    model.notice = Some(crate::ui::Notice::Said("done".to_owned()));
    model.escape();
    assert!(
        model.recording() && model.notice.is_none(),
        "a notice is put down first, and the pane stays"
    );
    model.escape();
    assert!(
        !model.recording(),
        "Esc collapses the pane beside the column once nothing else has it"
    );
    model.escape();
    assert!(!model.recording() && !model.covered(), "and then nothing");
}

/// **Two panes may not both float**: when a home goes — the mode set back,
/// the window narrowed — the branch rail's yields and the other stays, so
/// one overlay stands as the rule says.
#[test]
fn losing_the_home_under_two_panes_keeps_one() {
    let mut model = docked();
    model.begin_trail();
    model.begin_records();
    model.housed(2);
    assert!(
        model.trailing() && model.recording(),
        "room kept, both stand"
    );
    model.housed(1);
    assert!(model.trailing() && model.recording());
    assert!(model.covered(), "the trail floats beside the railed pane");
    model.housed(0);
    assert!(!model.trailing() && model.recording());
    assert!(model.covered());
    let mut again = docked();
    again.begin_trail();
    again.configuring = Some(crate::ui::Configuring::default());
    again.settings.mode = Mode::Simple;
    again.housed(2);
    assert!(!again.trailing() && again.configuring().is_some());
    let mut alone = docked();
    alone.begin_trail();
    alone.housed(0);
    assert!(alone.trailing(), "one pane floats as it is");
}

/// **Every standing read keys on being shown, wherever shown**: docked, the
/// trail's and the records' stand beside the floating pane's.
#[test]
fn the_standing_set_holds_every_shown_pane() {
    let mut model = docked();
    model.begin_trail();
    model.begin_records();
    model.begin_tuning();
    let standing = Standing::of(&model);
    assert_eq!(
        standing.open,
        vec![Open::Tuning(model.tuned()), Open::Records, Open::Trail]
    );
    assert!(standing.standing(&Open::Trail) && standing.standing(&Open::Records));
    assert_eq!(standing.tuned(), Some(&model.tuned()));
    assert_eq!(standing.signin(), None);
    assert_eq!(Standing::of(&seated()).open, Vec::new());
    assert_eq!(Standing::of(&seated()).tuned(), None);
    let config = Standing::of(&configured());
    assert_eq!(config.open.len(), 1);
    assert_eq!(config.at(), configured().configured());
}

/// The fixtures stand on the fields the rails read.
#[test]
fn the_fixtures_stand_on_the_rails_fields() {
    assert!(trailing().trailing());
    assert!(recorded().recording());
    assert!(configured().configuring().is_some());
    assert_eq!(Rail::Branch.name(), "the branch rail");
    assert_eq!(Rail::Context.name(), "the context rail");
}
