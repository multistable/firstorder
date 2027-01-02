// SPDX-License-Identifier: Apache-2.0
//! The commands against `contracts/commands.json`.

use firstorder_wire::board::{AskDefault, Command};
use firstorder_wire::{Open, Sample, endpoints};
use serde_json::{Value, json};

use crate::contracts::{COMMANDS, EVENTS, admits, bare, definition, open_fields, schema};

/// The commands that the brief of this crate declares, in its order.
const NAMES: &[&str] = &[
    "create",
    "edit",
    "move",
    "accept",
    "decline",
    "close",
    "reopen",
    "split",
    "take",
    "hand-back",
    "assign",
    "set-owner",
    "comment",
    "edit-comment",
    "withdraw-comment",
    "pass",
    "note",
    "tag",
    "untag",
    "pause",
    "resume",
    "link",
    "unlink",
    "attach",
    "ask",
    "answer",
    "withdraw-ask",
    "confirm-shown",
    "check",
    "waive",
    "proof",
    "consult",
    "handover",
];

/// Each command, with the kind of the event that it writes, and of the two that `handover` writes the one that is its own.
const WRITES: &[(&str, &str)] = &[
    ("create", "card.created"),
    ("edit", "card.edited"),
    ("move", "card.moved"),
    ("accept", "card.accepted"),
    ("decline", "card.declined"),
    ("close", "card.closed"),
    ("reopen", "card.reopened"),
    ("split", "card.split"),
    ("take", "card.taken"),
    ("hand-back", "card.handed_back"),
    ("assign", "card.assigned"),
    ("set-owner", "card.owner_set"),
    ("comment", "comment.added"),
    ("edit-comment", "comment.edited"),
    ("withdraw-comment", "comment.withdrawn"),
    ("pass", "comment.added"),
    ("note", "note.added"),
    ("tag", "tag.added"),
    ("untag", "tag.removed"),
    ("pause", "tag.added"),
    ("resume", "tag.removed"),
    ("link", "link.added"),
    ("unlink", "link.removed"),
    ("attach", "file.attached"),
    ("ask", "ask.put"),
    ("answer", "ask.answered"),
    ("withdraw-ask", "ask.withdrawn"),
    ("confirm-shown", "ask.shown"),
    ("check", "check.set"),
    ("waive", "check.waived"),
    ("proof", "proof.given"),
    ("consult", "consult.asked"),
    ("handover", "handover.given"),
];

/// Returns each sample command as it is written, as its name and its arguments.
fn written() -> Vec<Value> {
    Command::samples()
        .iter()
        .map(|command| serde_json::to_value(command).unwrap())
        .collect()
}

/// Each sample command's arguments are admitted by the definition named for the command, and the command reads back as it was.
///
/// Scenario: every sample command, one of each, is written as its name and its arguments, the arguments are held to the committed definition of its name, and the command is read again.
///
/// Expected behavior:
/// - the definition admits the arguments;
/// - read back, it is the sample.
#[test]
fn each_sample_command_is_admitted_and_reads_back() {
    let root = schema(COMMANDS);
    let samples = Command::samples();
    assert_ne!(samples.len(), 0);

    for (command, written) in samples.iter().zip(written()) {
        let name = written["command"].as_str().unwrap();

        assert!(
            admits(&definition(&root, name), &written["args"]),
            "{written}"
        );
        assert_eq!(
            &serde_json::from_value::<Command>(written.clone()).unwrap(),
            command
        );
    }
}

/// The commands are the brief's, each with a definition, and no union of them is published.
///
/// Scenario: the names of the sample commands are compared with the brief's list, and the committed file is read for a definition of each and for a top that says more.
///
/// Expected behavior:
/// - the samples hold the brief's commands, in its order;
/// - each has a definition named for it;
/// - the file's top holds no union and no field.
#[test]
fn the_commands_are_the_briefs_each_with_a_definition() {
    let root = schema(COMMANDS);
    let mut names: Vec<String> = written()
        .iter()
        .map(|written| written["command"].as_str().unwrap().to_owned())
        .collect();
    names.dedup();

    assert_eq!(names, NAMES);
    for &name in NAMES {
        assert!(root["$defs"].get(name).is_some(), "{name}");
    }
    assert_eq!(root.get("oneOf"), None);
    assert_eq!(root.get("properties"), None);
}

/// A command names each thing by the field that the event it writes names it by, so that a value copied from the one into the other keeps its name.
///
/// Scenario: for each command and the kind of the event that it writes, each argument that holds an id or a name of the board is looked up in the definition of the kind.
///
/// Expected behavior:
/// - the kind has a field of the same name, of the same definition;
/// - every command is paired, in the order of the brief, and 25 such arguments are found.
#[test]
fn a_command_names_each_thing_as_its_event_does() {
    let commands = schema(COMMANDS);
    let events = schema(EVENTS);
    let mut named = 0;

    assert_eq!(
        WRITES
            .iter()
            .map(|(command, _)| *command)
            .collect::<Vec<_>>(),
        NAMES
    );
    for &(command, kind) in WRITES {
        let of = &commands["$defs"][command]["properties"];
        let payload = &events["$defs"][kind]["properties"];
        for (field, argument) in of.as_object().into_iter().flatten() {
            let Some(reference) = argument["$ref"].as_str() else {
                continue;
            };
            if !(reference.ends_with("Id") || reference.ends_with("Name")) {
                continue;
            }
            assert_eq!(
                payload[field]["$ref"].as_str(),
                Some(reference),
                "{command}.{field} against {kind}"
            );
            named += 1;
        }
    }
    assert_eq!(named, 25);
}

/// A command with every argument that it may leave out left out is written with none of them.
///
/// Scenario: each sample command's arguments are stripped of every field that its definition does not require, read into the command, and written again.
///
/// Expected behavior:
/// - it is written as it was read, with no field written as null;
/// - its definition admits what is written.
#[test]
fn each_command_with_its_optional_arguments_left_out_writes_none_of_them() {
    let root = schema(COMMANDS);

    for written in written() {
        let name = written["command"].as_str().unwrap();
        let args = bare(&written["args"], &root["$defs"][name]);
        let command = json!({ "command": name, "args": args });
        let read: Command = serde_json::from_value(command.clone()).unwrap();

        assert_eq!(serde_json::to_value(&read).unwrap(), command, "{name}");
        assert!(admits(&definition(&root, name), &args), "{name}");
    }
}

/// A command reads past a field that it does not know, which a newer caller may send, but for the four that once took a person's words, as the test after this one says.
///
/// Scenario: the sample of `note` is given a field that no program knows yet, and read.
///
/// Expected behavior:
/// - it reads as the sample.
#[test]
fn a_command_reads_past_a_field_that_it_does_not_know() {
    let note = written()
        .into_iter()
        .find(|command| command["command"] == "note")
        .unwrap();
    let mut newer = note.clone();
    newer["args"]["mood"] = json!("cheerful");

    assert_eq!(note["command"], "note");
    assert_eq!(
        serde_json::from_value::<Command>(newer).unwrap(),
        serde_json::from_value::<Command>(note).unwrap()
    );
}

/// A command that cites a person's words is refused as it is read, and never taken with its citation passed over in silence: nobody acts by what another wrote.
///
/// Scenario: `move`, `accept`, `decline` and `waive` are each given, beside the arguments of their sample, the id of a comment as `cites`; each is read as an endpoint reads it, with the citation and without it, and held to its command's definition.
///
/// Expected behavior:
/// - with the citation, each is refused by a sentence that says that it does not know the field `cites`, and no definition admits it;
/// - without it, each is read, and admitted.
#[test]
fn a_command_that_cites_a_persons_words_is_refused_as_it_is_read() {
    let root = schema(COMMANDS);
    for name in ["move", "accept", "decline", "waive"] {
        let plain = written()
            .into_iter()
            .find(|command| command["command"] == name)
            .unwrap()["args"]
            .clone();
        let mut citing = plain.clone();
        citing["cites"] = json!("00000000-0000-0000-0000-000000000015");

        let refused = endpoints::read(name, citing.to_string().as_bytes()).unwrap_err();
        assert!(
            refused.starts_with("unknown field `cites`, expected "),
            "{name}: {refused}"
        );
        assert!(!admits(&definition(&root, name), &citing), "{name}");
        let read = endpoints::read(name, plain.to_string().as_bytes());
        assert!(read.is_ok(), "{name}: {read:?}");
        assert!(admits(&definition(&root, name), &plain), "{name}");
    }
}

/// A command that names a tag by a text that is no slug is refused as it is read, by the sentence of every id that is a slug, and its definition refuses it alike: an endpoint reads a request's body so, before the board judges anything.
///
/// Scenario: the arguments of `tag`, of `untag` and of `create` name the tag `channel:night`, and then `channel-night`; each is read as an endpoint reads it, and held to its command's definition.
///
/// Expected behavior:
/// - `channel:night` is refused of each command, by a sentence that says it, that it is no tag's id, and what an id is, and no definition admits it;
/// - `channel-night` is read, and admitted, of each.
#[test]
fn a_command_that_names_a_tag_by_no_slug_is_refused_as_it_is_read() {
    let root = schema(COMMANDS);
    let naming = |tag: &str| {
        [
            ("tag", json!({"tag": tag})),
            ("untag", json!({"tag": tag})),
            (
                "create",
                json!({"id": "00000000-0000-0000-0000-000000000001", "title": "Export", "tags": [tag]}),
            ),
        ]
    };
    let read = |name: &str, args: &Value| endpoints::read(name, args.to_string().as_bytes());

    for (name, args) in naming("channel:night") {
        let refused = read(name, &args).unwrap_err();
        assert!(
            refused.starts_with("`channel:night` is no tag's id: an id is a lower-case letter,"),
            "{name}: {refused}"
        );
        assert!(!admits(&definition(&root, name), &args), "{name}");
    }
    for (name, args) in naming("channel-night") {
        assert!(read(name, &args).is_ok(), "{name}");
        assert!(admits(&definition(&root, name), &args), "{name}");
    }
}

/// An ask's wait before its default is whole seconds from 1, in its type and in its published definition alike.
///
/// Scenario: the definition of an ask's default, in each contract, and its type are each given a wait at each bound, past each, and in other forms.
///
/// Expected behavior:
/// - each reads 1 and 4294967295;
/// - each refuses 0, 4294967296, -1, 1.5 and `PT1H`.
#[test]
fn an_asks_wait_is_whole_seconds_from_1() {
    let default = |after: Value| json!({"option": "keep", "after_seconds": after});
    let read = [json!(1), json!(4_294_967_295_u32)];
    let refused = [
        json!(0),
        json!(4_294_967_296_u64),
        json!(-1),
        json!(1.5),
        json!("PT1H"),
    ];

    for root in [schema(COMMANDS), schema(EVENTS)] {
        let of = definition(&root, "AskDefault");
        for after in &read {
            assert!(admits(&of, &default(after.clone())), "{after}");
        }
        for after in &refused {
            assert!(!admits(&of, &default(after.clone())), "{after}");
        }
    }
    for after in read {
        assert!(serde_json::from_value::<AskDefault>(default(after)).is_ok());
    }
    for after in refused {
        assert!(serde_json::from_value::<AskDefault>(default(after)).is_err());
    }
}

/// Returns whether the definition `name` of `root` says that its field `field`, of a set that may grow, refuses a value that the program does not know, as each such set but a name says.
fn refuses_newer(root: &Value, name: &str, field: &str) -> bool {
    let of = &root["$defs"][name]["properties"][field];
    let set = of["$ref"].as_str().or_else(|| of["items"]["$ref"].as_str());
    set.and_then(|reference| root.pointer(reference.trim_start_matches('#')))
        .and_then(|set| set["description"].as_str())
        .is_some_and(|said| said.contains("is refused as invalid"))
}

/// A command refuses a value of a set that may grow that the program does not know, which its definition admits, wherever the set says so.
///
/// Scenario: in each sample command, each value of a set that may grow that says it refuses one is in turn replaced by `newer`, which no program knows; then the command is read.
///
/// Expected behavior:
/// - the definition of each admits it, and the type refuses each;
/// - the samples hold 14 such values: `move`'s `to`, `close`'s `how`, `comment`'s `to` and `pass`'s, the `kind`, `to` and `need` of each of the two samples of `ask`, `confirm-shown`'s `where`, `check`'s `subject` and `state`, and `waive`'s `subject`;
/// - the one such value left out, `link`'s `kind`, is a name, and its set says that it takes a kind that the program does not know.
#[test]
fn a_command_refuses_a_value_that_it_does_not_know() {
    let root = schema(COMMANDS);
    let mut planted = 0;
    let mut taken = Vec::new();

    for command in written() {
        let name = command["command"].as_str().unwrap();
        for (field, list) in open_fields(&root, &root["$defs"][name]) {
            let mut newer = command.clone();
            if newer["args"].get(&field).is_none() {
                continue;
            }
            if !refuses_newer(&root, name, &field) {
                taken.push(format!("{name}.{field}"));
                continue;
            }
            newer["args"][&field] = if list {
                json!(["newer"])
            } else {
                json!("newer")
            };

            assert!(admits(&definition(&root, name), &newer["args"]), "{newer}");
            assert!(
                serde_json::from_value::<Command>(newer.clone()).is_err(),
                "{newer}"
            );
            planted += 1;
        }
    }
    assert_eq!(planted, 14);
    assert_eq!(taken, ["link.kind"]);
}

/// A link of a kind that no rule judges is taken, as its definition says, and the kinds that a rule reads are told.
///
/// Scenario: the sample `link` is given a kind that no program knows, and read; the definition of a link's kind is read for its known values.
///
/// Expected behavior:
/// - the definition of `link` admits the kind, and the type reads it as written;
/// - the kind's definition says that a kind the program does not know is taken, and gives `duplicate` and `pull` as its known values.
#[test]
fn a_link_of_a_kind_that_no_rule_judges_is_taken() {
    let root = schema(COMMANDS);
    let mut link = written()
        .into_iter()
        .find(|command| command["command"] == "link")
        .unwrap();
    link["args"]["kind"] = json!("newer");
    let kind = &root["$defs"]["LinkKind"];

    assert!(admits(&definition(&root, "link"), &link["args"]));
    assert!(serde_json::from_value::<Command>(link).is_ok());
    assert!(
        kind["description"]
            .as_str()
            .unwrap()
            .contains("A kind that the program does not know is taken and kept")
    );
    assert_eq!(kind["examples"], json!(["duplicate", "pull"]));
}

/// A link's target of a form that the program does not know is refused by `link`, which its definition admits.
///
/// Scenario: the sample `link` is given a target whose form no program knows, and read.
///
/// Expected behavior:
/// - the definition of `link` admits it, and the type refuses it.
#[test]
fn a_link_to_a_form_that_the_program_does_not_know_is_refused() {
    let root = schema(COMMANDS);
    let mut link = written()
        .into_iter()
        .find(|command| command["command"] == "link")
        .unwrap();
    link["args"]["target"] = json!({"form": "pull", "locator": {"number": 7}});

    assert!(admits(&definition(&root, "link"), &link["args"]));
    assert!(serde_json::from_value::<Command>(link).is_err());
}

/// A command that names itself and that this program does not read is kept as one that it does not know, and written back as it came, since a newer program may have written it.
///
/// Scenario: three commands are read as a kept command is read: one of a name that no program knows, a `move` to a role that no program knows, and a `note` whose text is under a field that no program knows.
///
/// Expected behavior:
/// - each reads as a command that this program does not know, which holds what was written;
/// - each is written back as it came.
#[test]
fn a_kept_command_that_the_program_does_not_read_is_kept_as_it_came() {
    let newer_name = json!({ "command": "newer-command", "args": {} });
    let newer_value = json!({ "command": "move", "args": { "to": "newer" } });
    let other_arguments = json!({ "command": "note", "args": { "words": "Ran the tests." } });

    for written in [newer_name, newer_value, other_arguments] {
        let read: Open<Command> = serde_json::from_value(written.clone()).unwrap();

        assert_eq!(read, Open::Unknown(written.clone()), "{written}");
        assert_eq!(serde_json::to_value(&read).unwrap(), written);
    }
}

/// What does not name itself as a command is no kept command, whoever wrote it.
///
/// Scenario: four values are read as a kept command is read: arguments with no name, a name that is a number, a text alone, and a list.
///
/// Expected behavior:
/// - none reads.
#[test]
fn what_does_not_name_itself_is_no_kept_command() {
    let unnamed = [
        json!({ "args": { "text": "Ran the tests." } }),
        json!({ "command": 7, "args": {} }),
        json!("note"),
        json!([]),
    ];

    for written in unnamed {
        assert!(
            serde_json::from_value::<Open<Command>>(written.clone()).is_err(),
            "{written}"
        );
    }
}
