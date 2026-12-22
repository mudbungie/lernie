//! The fold as a value: what a closed subtree hides, what an open one shows,
//! and that the one list is what both surfaces read.

use crate::reply::convs::ConvRow;
use crate::test_support::window::{conv, seated};
use crate::ui::Model;

/// The session the ball measured, in the shape the wire answers it: a root
/// with four compactors under it, and a second root beside them.
fn session() -> Vec<ConvRow> {
    let mut rows = Vec::new();
    let mut root = conv("c-root", "ShorelineGuppy");
    root.members = 5;
    rows.push(root);
    for name in [
        "CardboardFoothill",
        "CrispGorge",
        "DuneBreeze",
        "TortillaSaucepan",
    ] {
        let mut child = conv(name, name);
        child.depth = 1;
        child.preview = "You are the compactor for branch `20260906T034041Z`.".to_owned();
        rows.push(child);
    }
    rows.push(conv("c-other", "WhiskFrost"));
    rows
}

fn named(model: &Model) -> Vec<String> {
    model.rows().into_iter().map(|row| row.display).collect()
}

#[test]
fn a_conversation_s_machinery_is_under_it_and_not_beside_it() {
    let model = Model {
        convs: session(),
        ..seated()
    };
    assert_eq!(named(&model), vec!["ShorelineGuppy", "WhiskFrost"]);
}

#[test]
fn opening_one_subtree_shows_it_and_leaves_the_others_alone() {
    let mut model = Model {
        convs: session(),
        ..seated()
    };
    model.toggle_subtree("c-root");
    assert!(model.subtree_open("c-root"));
    assert_eq!(
        named(&model),
        vec![
            "ShorelineGuppy",
            "CardboardFoothill",
            "CrispGorge",
            "DuneBreeze",
            "TortillaSaucepan",
            "WhiskFrost",
        ]
    );
    model.toggle_subtree("c-root");
    assert!(!model.subtree_open("c-root"));
    assert_eq!(named(&model), vec!["ShorelineGuppy", "WhiskFrost"]);
}

/// **A subtree under a subtree is its own gesture.** Opening a root shows its
/// children; what hangs under one of THOSE is under it, on the same rule.
#[test]
fn a_deeper_subtree_is_folded_under_the_child_that_holds_it() {
    let mut rows = session();
    let mut deep = conv("c-deep", "MetronomeHumble");
    deep.depth = 2;
    rows.insert(2, deep);
    let mut model = Model {
        convs: rows,
        ..seated()
    };
    model.toggle_subtree("c-root");
    assert!(!named(&model).contains(&"MetronomeHumble".to_owned()));
    model.toggle_subtree("CardboardFoothill");
    assert!(named(&model).contains(&"MetronomeHumble".to_owned()));
}

/// **The tally is read off the listing whole**, folded or not: the mark for
/// an asking row or a failed call anywhere under it, the balls its
/// conversations were started on with its own, and the agents under it —
/// never itself — holding a driver; a sibling chat is none of it, and a row
/// the listing does not hold is itself alone.
#[test]
fn the_tally_counts_what_stands_under_a_row_and_stops_at_the_next_chat() {
    let mut rows = session();
    rows[0].ball = Some("bl-0001".to_owned());
    rows[0].driven = true;
    rows[1].driven = true;
    rows[2].ball = Some("bl-0002".to_owned());
    rows[3].failure = Some("no credential".to_owned());
    rows[5].ball = Some("bl-0003".to_owned());
    let model = Model {
        convs: rows,
        ..seated()
    };
    let root = model.tally(&model.convs[0]);
    assert!(root.alert, "a member under it failed");
    assert_eq!((root.balls, root.agents), (2, 1));
    let child = model.tally(&model.convs[1]);
    assert_eq!(
        child,
        super::Tally::default(),
        "a leaf drives nothing under it"
    );
    let other = model.tally(&model.convs[5]);
    assert_eq!((other.alert, other.balls, other.agents), (false, 1, 0));
    let mut claimed = conv("not-listed", "a claim");
    claimed.attention = 1;
    let alone = model.tally(&claimed);
    assert_eq!((alone.alert, alone.balls, alone.agents), (true, 0, 0));
}
