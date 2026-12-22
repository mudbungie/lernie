//! The records pane's reads stand on their pane (bl-2cf7) — split from
//! [`super::nesting`] at the design-time budget (bl-1d79).

use super::super::tick;
use super::asking;
use crate::test_support::Scratch;
use crate::test_support::wire::{flat, wired};
use crate::ui::{Aim, Channel, Chunk, Model};
use serde_json::{Value, json};

/// **The records pair stands on its pane exactly as the roles read does**
/// (bl-2cf7): the selected conversation is asked what its loop did and what
/// its worktree holds only while somebody is looking — and both answers are
/// filed through the one door.
#[test]
fn the_records_reads_stand_only_while_the_records_pane_is_open() {
    let scratch = Scratch::new();
    let server = wired(
        &scratch,
        &flat(),
        vec![
            vec![json!({"ok": true, "kind": "transcript", "rows": []})],
            vec![json!({"ok": true, "kind": "refused", "why": "no such agent"})],
            vec![json!({"ok": true, "kind": "rail", "rows": [], "cards": []})],
            vec![
                json!({"ok": true, "kind": "governing", "oid": "0f1e2d3c", "short_oid": "0f1e2d3", "follows": "default", "diverged_lineages": 0, "files": []}),
            ],
            vec![json!({"ok": true, "kind": "workspaces", "rows": []})],
            vec![json!({"ok": true, "kind": "conversations", "rows": []})],
            vec![json!({"ok": true, "kind": "roles", "rows": []})],
            vec![json!({"ok": true, "kind": "providers", "rows": []})],
            vec![json!({"ok": true, "kind": "transcript", "rows": []})],
            vec![json!({"ok": true, "kind": "refused", "why": "no such agent"})],
            vec![json!({"ok": true, "kind": "rail", "rows": [], "cards": []})],
            vec![
                json!({"ok": true, "kind": "governing", "oid": "0f1e2d3c", "short_oid": "0f1e2d3", "follows": "default", "diverged_lineages": 0, "files": []}),
            ],
            vec![json!({"ok": true, "kind": "steps", "rows": [], "orphan": "none"})],
            vec![json!({"ok": true, "kind": "files", "worktree": false})],
        ],
    );
    let own = Channel {
        name: crate::seat::OWN.to_owned(),
        named_there: None,
        dials: None,
    };
    let mut model = Model {
        roster: vec![Chunk::of(own.clone())],
        aim: Some(Aim {
            channel: own.name.clone(),
            address: "home".to_owned(),
        }),
        conversation: Some("20260830T051200Z-a1b2".to_owned()),
        ..Model::default()
    };
    let link = asking(&model);
    tick(&link, scratch.path());
    model.begin_records();
    link.settle(&mut model);
    tick(&link, scratch.path());
    let ops: Vec<String> = server
        .heard()
        .iter()
        .filter_map(|said| said.get("op").and_then(Value::as_str))
        .map(str::to_owned)
        .collect();
    // **`agent` rides with the transcript on both passes** (bl-7b03): the
    // conversation pane's header needs the row whether or not this pane is
    // open, so it is the selection's read and no longer this pane's.
    assert_eq!(
        ops,
        vec![
            "transcript",
            "agent",
            "rail",
            "governing",
            "workspaces",
            "conversations",
            "roles",
            "providers",
            "transcript",
            "agent",
            "rail",
            "governing",
            "steps",
            "files",
        ]
    );
    link.settle(&mut model);
    assert!(
        model.records.steps.is_some() && model.records.files.is_some(),
        "both answers are filed"
    );
}

/// The seated model with the pane open on its files and pointed at `file`.
fn reading(file: crate::ui::FileAt) -> Model {
    let own = Channel {
        name: crate::seat::OWN.to_owned(),
        named_there: None,
        dials: None,
    };
    Model {
        roster: vec![Chunk::of(own.clone())],
        aim: Some(Aim {
            channel: own.name,
            address: "home".to_owned(),
        }),
        conversation: Some("20260830T051200Z-a1b2".to_owned()),
        pane: crate::ui::Pane {
            open: true,
            file: Some(file),
            ..Default::default()
        },
        ..Model::default()
    }
}

/// **The pane's one file is asked through the read that serves it, after the
/// pane's own reads, and its answer is filed for that file** (bl-4124): a
/// worktree file as `files` carrying `path`, a config file as `config` — the
/// destination that names the server asked down the aimed channel.
#[test]
fn the_panes_file_is_asked_through_the_read_that_serves_it() {
    use crate::reply::files::Preview;
    use crate::ui::{Body, FileAt};
    use crate::verbs::Where;
    let lineage = Where::Branch {
        workspace: "home".to_owned(),
        lineage: "default".to_owned(),
        path: "workflow.yaml".to_owned(),
    };
    let preview = json!({"ok": true, "kind": "files", "worktree": false,
        "preview": {"kind": "text", "text": "hi"}});
    let config = json!({"ok": true, "kind": "config", "text": "x", "settings": []});
    let cases = [
        (
            FileAt::Worktree("goal.md".to_owned()),
            preview,
            json!("goal.md"),
            Body::Preview(Some(Preview::Text("hi".to_owned()))),
        ),
        (
            FileAt::Config(lineage.clone()),
            config.clone(),
            lineage.target(),
            Body::Config("x".to_owned()),
        ),
        (
            FileAt::Config(Where::Cadence),
            config,
            Where::Cadence.target(),
            Body::Config("x".to_owned()),
        ),
    ];
    for (file, answer, named, body) in cases {
        let scratch = Scratch::new();
        let unread = || vec![json!({"ok": true, "kind": "refused", "why": "not this test's"})];
        let mut script: Vec<Vec<Value>> = (0..8).map(|_| unread()).collect();
        script.push(vec![answer]);
        let server = wired(&scratch, &flat(), script);
        let mut model = reading(file.clone());
        let link = asking(&model);
        tick(&link, scratch.path());
        let heard: Vec<Value> = server
            .heard()
            .into_iter()
            .filter(|said| said.get("op").is_some())
            .collect();
        let asked = heard.get(8).expect("the ninth ask is the file's");
        let subject = asked.get("path").or(asked.get("target"));
        assert_eq!(subject, Some(&named), "{file:?}: {asked}");
        link.settle(&mut model);
        assert_eq!(model.pane.body, Some(body), "{file:?}");
    }
}

/// **A file's answer is dropped once the selection has moved**, as a stale
/// tail is, and a leg that reached nothing is the channel's own sentence.
#[test]
fn a_files_answer_is_dropped_for_a_conversation_the_operator_left() {
    use crate::reply::{Read, Reply};
    use crate::ui::FileAt;
    let file = FileAt::Config(crate::verbs::Where::Cadence);
    let mut model = reading(file.clone());
    let link = asking(&model);
    let channel = model.roster[0].channel.clone();
    let held = || {
        Read::Answer(Reply::Config(crate::reply::config::Config {
            text: "x".to_owned(),
            settings: Vec::new(),
        }))
    };
    link.filed(&channel, "another conversation", &file, held());
    link.settle(&mut model);
    assert_eq!(
        model.pane.body, None,
        "asked about a conversation since left"
    );
    link.filed(&channel, "20260830T051200Z-a1b2", &file, held());
    link.settle(&mut model);
    assert!(model.pane.body.is_some());
    // Nothing is wired under this root, so every leg reaches nothing — the
    // file's among them — and each says so on the channel.
    let scratch = Scratch::new();
    tick(&link, scratch.path());
    link.settle(&mut model);
    assert_ne!(
        model.roster[0].held,
        crate::ui::Held::Unheard,
        "the channel says what it could not reach"
    );
}
