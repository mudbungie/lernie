//! The pairing and the head, as values.

use super::{Kind, Row, head, met, whole};

/// **A call's head is its name and its input's first value**, one line,
/// elided where it was cut — and a bare name where there is no input.
#[test]
fn a_head_names_the_tool_and_the_head_of_its_input() {
    assert_eq!(head("bash", r#"{"command":"ls -la"}"#), r#"bash("ls -la")"#);
    assert_eq!(head("read", "src/ui.rs"), "read(src/ui.rs)");
    assert_eq!(head("n", "[1,2]"), "n([1,2])");
    assert_eq!(head("n", "{}"), "n()");
    assert_eq!(head("toolu_09", ""), "toolu_09");
    assert_eq!(head("p", "one\ntwo"), "p(one…)");
    let long = "x".repeat(200);
    assert_eq!(head("w", &long), format!("w({}…)", "x".repeat(60)));
}

/// **A result meets its call; one with no call stands alone**, and a call
/// with nothing back yet stays a call.
#[test]
fn a_result_meets_its_call_and_the_unmet_stand_as_they_are() {
    let rows = met(vec![
        Row::call("bash", "", "a"),
        Row::call("read", "", "b"),
        Row::result("a", "done".to_owned(), true, None, None),
        Row::result("z", "orphan".to_owned(), false, None, None),
    ]);
    assert_eq!(rows.len(), 3, "{rows:?}");
    assert_eq!(rows[0].kind, Kind::Answered);
    assert_eq!(rows[0].said, "done");
    assert!(rows[0].failed);
    assert_eq!(rows[1].kind, Kind::Call);
    assert_eq!(rows[2].kind, Kind::Result);
    assert_eq!(rows[2].who, "returned");
}

/// **A call's whole input is what ran, nothing elided** (bl-8b6a, bl-81d0):
/// an object's first string value as written, real newlines and all, then
/// every other key as a compact `key: value` line; one key is its words
/// alone; any other JSON pretty-printed; anything else as itself.
#[test]
fn a_call_s_whole_input_is_what_ran() {
    let said = |words: &str, fields: &str| (words.to_owned(), fields.to_owned());
    assert_eq!(
        whole(r#"{"command":"date; uptime\necho hi","timeout":5}"#),
        said("date; uptime\necho hi", "timeout: 5")
    );
    assert_eq!(
        whole(r#"{"a":[1],"path":"x","z":{"k":"v"}}"#),
        said("x", "a: [1]\nz: {\"k\":\"v\"}")
    );
    assert_eq!(whole(r#"{"command":"ls"}"#), said("ls", ""));
    assert_eq!(
        whole(r#"{"n":[1,2]}"#),
        said("{\n  \"n\": [\n    1,\n    2\n  ]\n}", "")
    );
    assert_eq!(whole("[1,2]"), said("[\n  1,\n  2\n]", ""));
    assert_eq!(whole("src/ui.rs"), said("src/ui.rs", ""));
    assert_eq!(whole(""), said("", ""));
    let long = "x".repeat(200);
    assert_eq!(Row::call("w", &long, "a").input, long);
}
