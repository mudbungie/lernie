//! The two envelopes.

use serde_json::json;

use super::{RESTORE, REVOKE, restore, revoke};
use crate::verbs::find;

/// **Each door builds the envelope the wire requires.**
#[test]
fn each_door_builds_the_envelope_the_wire_requires() {
    assert_eq!(
        revoke("home".to_owned(), "c-1".to_owned()),
        json!({"op": "revoke", "workspace": "home", "agent": "c-1"})
    );
    assert_eq!(
        restore("home".to_owned(), "c-1".to_owned()),
        json!({"op": "restore", "workspace": "home", "agent": "c-1"})
    );
}

/// Both are rows in the one table `lernie help` prints.
#[test]
fn both_are_rows_in_the_one_table() {
    for verb in [REVOKE, RESTORE] {
        assert_eq!(find(verb.word), Some(verb), "{}", verb.word);
    }
}
