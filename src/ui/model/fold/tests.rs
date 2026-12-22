//! The fold: two channels dialling one address are one server, counted and
//! painted once, with every name it is held under beside it (bl-13b9).

use super::ALSO;
use crate::test_support::window::{own, painted, seated, workspace};
use crate::ui::{Channel, Chunk, Held, Model};

/// A workspace entry naming `there` on the server the default server is.
fn entry(name: &str, there: &str, dials: &str) -> Chunk {
    Chunk {
        channel: Channel {
            name: name.to_owned(),
            named_there: Some(there.to_owned()),
            dials: Some(dials.to_owned()),
        },
        workspaces: vec![crate::reply::roster::WsRow {
            attention: 2,
            ..workspace("home")
        }],
        ..own()
    }
}

/// A seat whose own server and one entry both dial `127.0.0.1:7747`, the
/// entry held FIRST — the lead is still the box's own, which addresses every
/// workspace by its own name.
fn doubled() -> Model {
    let mut model = seated();
    model.conversation = None;
    model.roster[0].channel.dials = Some("127.0.0.1:7747".to_owned());
    model.roster[0].workspaces[0].attention = 2;
    model
        .roster
        .insert(0, entry("annex", "home", "127.0.0.1:7747"));
    model
}

/// **One server, its names beside it, and each workspace once**; the aim goes
/// down the lead, and an unknown address folds nothing.
#[test]
fn two_channels_dialling_one_address_fold_into_one_server() {
    let model = doubled();
    let servers = model.folded();
    assert_eq!(servers.len(), 1);
    let one = &servers[0];
    assert_eq!(one.name(), "(default server)");
    assert!(one.holds("annex"));
    assert_eq!(one.workspaces().len(), 1);
    assert_eq!(one.held(), Held::Heard);
    assert!(
        one.header().ends_with(&format!("{ALSO} annex")),
        "{}",
        one.header()
    );
    let aim = one.aim(&one.workspaces()[0]).expect("addressable");
    assert_eq!(aim.channel, "(default server)");
    assert_eq!(model.lead_of("annex").as_deref(), Some(one.name()));
    let mut apart = doubled();
    apart.roster[1].channel.dials = None;
    apart.roster[0].channel.dials = None;
    assert_eq!(apart.folded().len(), 2, "no address, no fold");
    assert_eq!(apart.lead_of("nowhere"), None);
    assert_eq!(apart.server_of("nowhere"), "nowhere");
    assert_eq!(model.server_of("annex"), one.name());
}

/// **On the glass**: the switcher lists the server once, its names beside
/// it, and the status bar's seat-wide count says two asking, not four.
#[test]
fn the_switcher_and_the_waiting_count_hold_one_server_once() {
    let mut model = doubled();
    let text = painted(&mut model);
    assert_eq!(text.matches("2 !").count(), 1, "{text}");
    assert!(!text.contains("4 !"), "{text}");
    model.switching = true;
    let text = painted(&mut model);
    assert_eq!(text.matches(ALSO).count(), 1, "{text}");
}

/// **A reached name outranks a broken one**, and a fold none of whose names
/// answered says the first sentence it has.
#[test]
fn an_server_is_reached_if_any_name_answered() {
    let mut model = doubled();
    model.roster[0].held = Held::Unheld("no leaf".to_owned());
    assert_eq!(model.folded()[0].held(), Held::Heard);
    model.roster[1].held = Held::Unheard;
    assert_eq!(model.folded()[0].held(), Held::Unheld("no leaf".to_owned()));
    model.roster[0].held = Held::Unheard;
    assert_eq!(model.folded()[0].held(), Held::Unheard);
}
