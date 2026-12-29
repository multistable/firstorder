// SPDX-License-Identifier: Apache-2.0
//! The reader of words, as a caller meets it: a wrong line is refused with the closest commands, the closest flags or the valid values as data, before anything runs.

use std::ffi::OsString;

use client::testing::Answering;
use firstorder_cli::{Program, takes};
use serde_json::{Value, json};

use firstorder_cli::testing::{answered_json, describe_action, program, words};

use super::cards::answered;

/// Returns `describe`, as the one command that the refusal of a line that its command's form does not take offers to run next.
fn describe() -> Value {
    json!([describe_action()])
}

/// Returns the program's listing and `describe`, as the commands that the refusal of a line that names no command offers to run next.
fn listed_then_describe() -> Value {
    json!([
        {
            "command": "firstorder",
            "description": "List the program's groups and commands, the lowest level first.",
        },
        describe_action(),
    ])
}

/// A line whose words name no command is refused with the closest built commands as data, and nothing is run or offered but the program's listing and `describe`.
///
/// Scenario: `card shwo ABC-1`, whose command is misspelt, is answered by a program whose server keeps each call that it is given.
///
/// Expected behavior:
/// - it is refused `usage`, exit 2, with `card show`, the closest, first under `closest` in its details, and then two of the others of `card`, the group that the line names;
/// - the commands offered to run next are the program's listing and `describe`, never the guess, and the server is never called.
#[test]
fn a_wrong_commands_words_give_the_closest_built_commands() {
    let server = Answering::new(Vec::new());

    let (exit, said) = answered("card shwo ABC-1", &server);

    assert_eq!((exit, &said["error"]["code"]), (2, &json!("usage")));
    assert_eq!(
        said["error"]["details"],
        json!({"closest": ["card show", "card create", "card move"]})
    );
    assert_eq!(said["next_actions"], listed_then_describe());
    assert_eq!(server.calls(), Vec::<Value>::new());
}

/// A flag that a built command does not take is refused with the closest of its flags as data, before the command runs.
///
/// Scenario: `card edit ABC-1 --titel Mend`, whose flag is misspelt, is answered by a program whose server keeps each call that it is given.
///
/// Expected behavior:
/// - it is refused `usage`, exit 2, for `card edit`, saying that it takes no flag `--titel`, with the flag and `--title`, the closest, in its details;
/// - its fix names each flag that `card edit` takes; `describe` alone is offered to run next, and the server is never called.
#[test]
fn a_flag_that_a_command_does_not_take_gives_its_closest_flags() {
    let server = Answering::new(Vec::new());

    let (exit, said) = answered("card edit ABC-1 --titel Mend", &server);

    let refused = json!({
        "ok": false,
        "command": "firstorder card edit",
        "error": {
            "code": "usage",
            "class": "usage",
            "message": "`card edit` takes no flag `--titel`.",
            "retryable": false,
            "details": {"flag": "--titel", "closest": ["--title"]},
        },
        "fix": "Give `card edit` no flag but `--title`, `--body`, `--type`, `--priority`, `--expect` or `--key`.",
        "next_actions": describe(),
    });
    assert_eq!((exit, said), (2, refused));
    assert_eq!(server.calls(), Vec::<Value>::new());
}

/// A value given in one word with its flag, as a caller that quotes the two together gives it, is never said back, since it may be a card's words or a database's address: the flag is named by its name alone.
///
/// Scenario: `card edit` is given in one word `--title` and a title, parted by a space, and then by a line's end; in one word `--titel`, which it does not take, and a title; and `doctor --replay` in one word `--database` and an address, by a space and by a tab. Each value holds `keeper_s3cret`, and a program whose server keeps each call that it is given answers each line.
///
/// Expected behavior:
/// - each is refused `usage`, exit 2, with the flag alone under `flag` in its details;
/// - a flag of the command's own is said to have its value in one word with it, and `--titel` to be no flag of `card edit`;
/// - no part of what is printed holds `keeper_s3cret`, and the server is never called.
#[test]
fn a_value_in_one_word_with_its_flag_is_never_said_back() {
    let server = Answering::new(Vec::new());
    let program = Program {
        transport: &server,
        ..program()
    };
    let joined = |flag: &str, command: &str| {
        format!(
            "This line gives `{flag}` its value in one word with it, and `{command}` takes it as the next word."
        )
    };
    let title = joined("--title", "card edit");
    let database = joined("--database", "doctor --replay");
    let untaken = "`card edit` takes no flag `--titel`.".to_owned();
    let lines = [
        (
            "card edit ABC-1",
            "--title keeper_s3cret words",
            "--title",
            &title,
        ),
        (
            "card edit ABC-1",
            "--title\nkeeper_s3cret words",
            "--title",
            &title,
        ),
        (
            "card edit ABC-1",
            "--titel keeper_s3cret words",
            "--titel",
            &untaken,
        ),
        (
            "doctor --replay",
            "--database postgresql://db.example/keeper_s3cret",
            "--database",
            &database,
        ),
        (
            "doctor --replay",
            "--database\tpostgresql://db.example/keeper_s3cret",
            "--database",
            &database,
        ),
    ];

    for (command, word, flag, sentence) in lines {
        let mut line = words(command);
        line.push(OsString::from(word));

        let (exit, said) = answered_json(&program, &line, std::io::empty()).unwrap();

        assert!(
            !said.to_string().contains("keeper_s3cret"),
            "{word:?}: {said}"
        );
        assert_eq!((exit, &said["error"]["code"]), (2, &json!("usage")));
        assert_eq!(said["error"]["message"], **sentence, "{word:?}");
        assert_eq!(said["error"]["details"]["flag"], flag, "{word:?}");
    }
    assert_eq!(server.calls(), Vec::<Value>::new());
}

/// A value that something else than `=` or white space joins to its flag, or nothing, is never said back either: the flag is named by its name alone, whatever follows it.
///
/// Scenario: `doctor --replay` is given in one word `--database` and an address, joined by a colon, by a quote, by a space of no width and by nothing; `--databse`, which it does not take, and an address, by a colon; and `card`, a group, `--detail` and a word, by a colon. Each value holds `keeper_s3cret`, and a program whose server keeps each call that it is given answers each line.
///
/// Expected behavior:
/// - each is refused `usage`, exit 2, with the flag alone under `flag` in its details;
/// - `--database` and `--detail` are said to have their value in one word with them, and `--databse` to be no flag of `doctor --replay`;
/// - no part of what is printed holds `keeper_s3cret`, and the server is never called.
#[test]
fn a_value_that_anything_joins_to_its_flag_is_never_said_back() {
    let server = Answering::new(Vec::new());
    let own = "its value in one word with it";
    let lines = [
        ("doctor --replay", "--database", ":", own),
        ("doctor --replay", "--database", "\"", own),
        ("doctor --replay", "--database", "\u{200b}", own),
        ("doctor --replay", "--database", "", own),
        ("doctor --replay", "--databse", ":", "takes no flag"),
        ("card", "--detail", ":", own),
    ];

    for (command, flag, joint, sentence) in lines {
        let line = format!("{command} {flag}{joint}postgresql://db.example/keeper_s3cret");

        let (exit, said) = answered(&line, &server);

        assert_eq!(
            (exit, &said["error"]["code"]),
            (2, &json!("usage")),
            "{line}"
        );
        assert_eq!(said["error"]["details"]["flag"], flag, "{line}");
        let message = said["error"]["message"].as_str().unwrap();
        assert!(message.contains(sentence), "{line}: {message}");
        assert!(
            !said.to_string().contains("keeper_s3cret"),
            "{line}: {said}"
        );
    }
    assert_eq!(server.calls(), Vec::<Value>::new());
}

/// The name of a flag that a command lacks ends at the first character that is no lower-case letter and no `-`, as every flag of the program is written, so that a value that such a character joins to it is never said back.
///
/// Scenario: `card create` is given `--tokn`, which it does not take, and `keeper_s3cret` in one word with it, joined by `_`, by a capital, by a digit, by a quote and by `/`; a program whose server keeps each call that it is given answers each line.
///
/// Expected behavior:
/// - each is refused `usage`, exit 2, saying that `card create` takes no flag `--tokn`, with `--tokn` under `flag` in its details;
/// - no part of what is printed holds `s3cret`, and the server is never called.
#[test]
fn the_name_of_a_flag_that_a_command_lacks_ends_where_no_flags_name_goes_on() {
    let server = Answering::new(Vec::new());

    for joint in ["_", "A", "2", "\"", "/"] {
        let line = format!("card create --tokn{joint}keeper_s3cret");

        let (exit, said) = answered(&line, &server);

        assert_eq!(
            (exit, &said["error"]["code"]),
            (2, &json!("usage")),
            "{line}"
        );
        assert_eq!(
            said["error"]["message"], "`card create` takes no flag `--tokn`.",
            "{line}"
        );
        assert_eq!(said["error"]["details"]["flag"], "--tokn", "{line}");
        assert!(!said.to_string().contains("s3cret"), "{line}: {said}");
    }
    assert_eq!(server.calls(), Vec::<Value>::new());
}

/// A card is moved to a role of the declared choice that the published language's roles give: each is taken, and another is refused with them all as data, before the command runs.
///
/// Scenario: `card move ABC-1` is asked with each role of the published language; then answered with `sideways`, which is none, by a program whose server keeps each call that it is given.
///
/// Expected behavior:
/// - each role is taken;
/// - `sideways` is refused `usage`, exit 2, for `card move`, naming the argument `role` and each role under `valid`, in the order of the board's columns, and never `sideways`;
/// - `describe` alone is offered to run next, and the server is never called.
#[test]
fn a_role_outside_the_declared_choice_is_refused_with_the_roles() {
    let roles = [
        "intake",
        "waiting_for_yes",
        "waiting_to_start",
        "working",
        "needs_person",
        "awaiting_signoff",
        "landing",
        "done",
        "dropped",
    ];
    for role in roles {
        assert!(takes(&words(&format!("card move ABC-1 {role}"))), "{role}");
    }
    let server = Answering::new(Vec::new());

    let (exit, said) = answered("card move ABC-1 sideways", &server);

    assert_eq!((exit, &said["error"]["code"]), (2, &json!("usage")));
    assert_eq!(said["command"], "firstorder card move");
    let details = json!({"argument": "role", "valid": roles});
    assert_eq!(said["error"]["details"], details);
    assert!(!said.to_string().contains("sideways"), "{said}");
    assert_eq!(said["next_actions"], describe());
    assert_eq!(server.calls(), Vec::<Value>::new());
}

/// A flag given to a command that takes none is refused with what the command takes, and a word by place that opens with `--` is read as a flag: a path that opens so is given as `./--…`, which only a command that takes a path says.
///
/// Scenario: `policy check --odd` and `card show ABC-1 --brief` are answered by a program whose server keeps each call that it is given; then `policy check ./--odd` is asked whether the program takes it.
///
/// Expected behavior:
/// - `policy check --odd` is refused `usage`, exit 2, as taking no flag `--odd`, none close; its fix says that it takes no flag but its words and one folder, and how to give a path that opens with `--`;
/// - `card show ABC-1 --brief` is refused with the fix that it takes nothing but its words and one card, and nothing of a path, since it takes none;
/// - `policy check ./--odd` is taken; the server is never called.
#[test]
fn a_flag_given_to_a_command_that_takes_none_is_refused_with_what_it_takes() {
    let server = Answering::new(Vec::new());

    let (exit, odd) = answered("policy check --odd", &server);
    let (_, brief) = answered("card show ABC-1 --brief", &server);

    let refused = json!({
        "ok": false,
        "command": "firstorder policy check",
        "error": {
            "code": "usage",
            "class": "usage",
            "message": "`policy check` takes no flag `--odd`.",
            "retryable": false,
            "details": {"flag": "--odd", "closest": []},
        },
        "fix": "Give `policy check` no flag: it takes nothing but its words and one folder; give a path that opens with `--` as `./--…`.",
        "next_actions": describe(),
    });
    assert_eq!((exit, odd), (2, refused));
    assert_eq!(
        brief["fix"],
        "Give `card show` no flag: it takes nothing but its words and one card."
    );
    assert!(takes(&words("policy check ./--odd")));
    assert_eq!(server.calls(), Vec::<Value>::new());
}

/// A line that leaves out what its command's form requires, gives both or neither of an either, or a word not written as the form holds it, is refused with what is wrong as data, before the command runs; and the program does not take it.
///
/// Scenario: `migrate` with no `--callers-role`, `card create` with no title, `card link` with no `--kind`, and with neither and with both of `--card` and `--address`, and `dev read` with a word that is no pull, are each answered by a program whose server keeps each call that it is given.
///
/// Expected behavior:
/// - each is refused `usage`, exit 2, for its command, with the facts under `details`: `--callers-role` and `--kind` under `flag`; how many words by place `card create` was given, none, under `places`; the two of an either under `flags`; `pull` and `owner/name#number` under `argument` and `written`;
/// - each fix names its command and what to give; `describe` alone is offered to run next; no line is taken, and the server is never called.
#[test]
fn a_line_that_leaves_out_what_its_form_requires_is_refused_with_it_as_data() {
    let server = Answering::new(Vec::new());
    let either = json!({"flags": ["--card", "--address"]});
    let lines = [
        (
            "migrate --platform-role engine",
            "firstorder migrate",
            json!({"flag": "--callers-role"}),
            "Give `migrate` `--callers-role` and its value.",
        ),
        (
            "card create --body Why",
            "firstorder card create",
            json!({"places": 0}),
            "Give `card create` and one title, between quotes where it holds a space.",
        ),
        (
            "card link ABC-1 --card 0190f7a0-1d2b-7c3d-8e4f-5a6b7c8d9e0f",
            "firstorder card link",
            json!({"flag": "--kind"}),
            "Give `card link` `--kind` and its value.",
        ),
        (
            "card link ABC-1 --kind pull",
            "firstorder card link",
            either.clone(),
            "Give `card link` either `--card` or `--address`, with its value, and not both.",
        ),
        (
            "card link ABC-1 --kind pull --card 0190f7a0-1d2b-7c3d-8e4f-5a6b7c8d9e0f --address example/widgets#12",
            "firstorder card link",
            either,
            "Give `card link` either `--card` or `--address`, with its value, and not both.",
        ),
        (
            "dev read multistable/firstorder#12 nopull",
            "firstorder dev read",
            json!({"argument": "pull", "written": "owner/name#number"}),
            "Give `dev read` each `pull` written `owner/name#number`.",
        ),
    ];

    for (line, command, details, fix) in lines {
        let (exit, said) = answered(line, &server);

        assert_eq!(
            (exit, &said["error"]["code"]),
            (2, &json!("usage")),
            "{line}"
        );
        assert_eq!(said["command"], command, "{line}");
        assert_eq!(said["error"]["details"], details, "{line}");
        assert_eq!(said["fix"], fix, "{line}");
        assert_eq!(said["next_actions"], describe(), "{line}");
        assert!(!takes(&words(line)), "{line}");
    }
    assert_eq!(server.calls(), Vec::<Value>::new());
}
