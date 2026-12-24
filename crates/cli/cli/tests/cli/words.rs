// SPDX-License-Identifier: Apache-2.0
//! The reader of words, as a caller meets it: each built command takes the lines that it took, and a wrong line is refused with the closest commands, the closest flags or the valid values as data, before anything runs.

use std::cell::Cell;
use std::ffi::OsString;

use client::{Call, Response, Stop, Transport};
use firstorder_cli::{COMMANDS, Program, run, takes};
use serde_json::{Value, json};

use firstorder_cli::testing::program;

/// Each built command, by its words, with lines that it takes, as its tests and the guides give them: a flag before its place among them.
const LINES: &[(&str, &[&str])] = &[
    ("describe", &["describe"]),
    ("dev cases", &["dev cases"]),
    (
        "dev read",
        &[
            "dev read multistable/firstorder#12",
            "dev read multistable/firstorder#12 multistable/firstorder#13",
        ],
    ),
    (
        "doctor --replay",
        &[
            "doctor --replay",
            "doctor --replay --database postgresql://db.example/firstorder",
        ],
    ),
    ("policy check", &["policy check policy"]),
    (
        "serve",
        &[
            "serve --policy policy",
            "serve --listen 127.0.0.1:0 --policy policy",
            "serve --policy policy --database postgresql://db.example/firstorder --first-token token",
        ],
    ),
    (
        "card create",
        &[
            "card create --title Mend",
            "card create --title Mend --body Why --board ABC --key k1",
        ],
    ),
    ("card show", &["card show ABC-1"]),
    (
        "card move",
        &[
            "card move ABC-1 working",
            "card move --key k1 ABC-1 done --cites 7",
        ],
    ),
    (
        "card link",
        &[
            "card link ABC-1 --kind pull --address multistable/firstorder#12",
            "card link --kind duplicate --card 0190f7a0-1d2b-7c3d-8e4f-5a6b7c8d9e0f ABC-1",
        ],
    ),
];

/// A server that answers no call, and counts each call that it is given.
#[derive(Default)]
struct Counting {
    /// How many calls it was given.
    calls: Cell<usize>,
}

impl Transport for Counting {
    fn call(&self, _: &Call<'_>) -> Result<Response, Box<Stop>> {
        self.calls.set(self.calls.get() + 1);
        Err(Box::new(Stop {
            refusal: Box::new(wire::Refusal::new(
                wire::Code::Bug,
                "No test of the reader of words calls a server.",
            )),
            fix: None,
        }))
    }
}

/// Returns the words of `line`, parted by a space.
fn words(line: &str) -> Vec<OsString> {
    line.split_whitespace().map(Into::into).collect()
}

/// Answers the words of `line`, which follow the program's name, as the program would with `transport`: the line read as JSON, and the status to exit with.
fn answered(line: &str, transport: &Counting) -> (Value, u8) {
    let mut output = Vec::new();
    let program = Program {
        transport,
        ..program()
    };
    let exit = run(&program, &words(line), std::io::empty(), &mut output).unwrap();
    (serde_json::from_slice(&output).unwrap(), exit)
}

/// Returns `describe`, as the one command that a usage refusal offers to run next.
fn describe() -> Value {
    json!([{
        "command": "firstorder describe",
        "description": "Say what the program is, and the parts that it is made of.",
    }])
}

/// Each built command takes the lines that it took before the reader took flags before their places, flags that stand alone and declared choices.
///
/// Scenario: the lines of each built command, as its tests and the guides give them, are asked of the program, one command after another in the order of the list.
///
/// Expected behavior:
/// - the table names each command of the list, in its order, and no other;
/// - each command has one line at least, and each line opens with its command's words and is taken.
#[test]
fn each_built_command_takes_its_lines() {
    let listed: Vec<&str> = COMMANDS.iter().map(|command| command.words).collect();
    let tabled: Vec<&str> = LINES.iter().map(|(command, _)| *command).collect();
    assert_eq!(tabled, listed);

    for (command, lines) in LINES {
        assert!(!lines.is_empty(), "{command}");
        for line in *lines {
            assert!(
                line.starts_with(&format!("{command} ")) || line == command,
                "{line}"
            );
            assert!(takes(&words(line)), "{line}");
        }
    }
}

/// A line whose words name no command is refused with the closest built commands as data, and nothing is run or offered but `describe`.
///
/// Scenario: `card shwo ABC-1`, whose command is misspelt, is answered by a program whose server counts its calls.
///
/// Expected behavior:
/// - it is refused `usage`, exit 2, with `card show`, the one command alike enough, under `closest` in its details;
/// - the one command offered to run next is `describe`, never the guess, and the server is never called.
#[test]
fn a_wrong_commands_words_give_the_closest_built_commands() {
    let server = Counting::default();

    let (said, exit) = answered("card shwo ABC-1", &server);

    assert_eq!((exit, &said["error"]["code"]), (2, &json!("usage")));
    assert_eq!(said["error"]["details"], json!({"closest": ["card show"]}));
    assert_eq!(said["next_actions"], describe());
    assert_eq!(server.calls.get(), 0);
}

/// A flag that a built command does not take is refused with the closest of its flags as data, before the command runs.
///
/// Scenario: `card create --titel Mend`, whose flag is misspelt, is answered by a program whose server counts its calls.
///
/// Expected behavior:
/// - it is refused `usage`, exit 2, for `card create`, saying that it takes no flag `--titel`, with the flag and `--title`, the closest, in its details;
/// - its fix names each flag that `card create` takes; `describe` alone is offered to run next, and the server is never called.
#[test]
fn a_flag_that_a_command_does_not_take_gives_its_closest_flags() {
    let server = Counting::default();

    let (said, exit) = answered("card create --titel Mend", &server);

    let refused = json!({
        "ok": false,
        "command": "firstorder card create",
        "error": {
            "code": "usage",
            "class": "usage",
            "message": "`card create` takes no flag `--titel`.",
            "retryable": false,
            "details": {"flag": "--titel", "closest": ["--title"]},
        },
        "fix": "Give `card create` no flag but `--title`, `--body`, `--board` or `--key`.",
        "next_actions": describe(),
    });
    assert_eq!((said, exit), (refused, 2));
    assert_eq!(server.calls.get(), 0);
}

/// A card is moved to a role of the declared choice that the published language's roles give: each is taken, and another is refused with them all as data, before the command runs.
///
/// Scenario: `card move ABC-1` is asked with each role of the published language; then answered with `sideways`, which is none, by a program whose server counts its calls.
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
    let server = Counting::default();

    let (said, exit) = answered("card move ABC-1 sideways", &server);

    assert_eq!((exit, &said["error"]["code"]), (2, &json!("usage")));
    assert_eq!(said["command"], "firstorder card move");
    let details = json!({"argument": "role", "valid": roles});
    assert_eq!(said["error"]["details"], details);
    assert!(!said.to_string().contains("sideways"), "{said}");
    assert_eq!(said["next_actions"], describe());
    assert_eq!(server.calls.get(), 0);
}

/// A flag given to a command that takes none is refused with what the command takes, and a word by place that opens with `--` is read as a flag: a path that opens so is given as `./--…`, which only a command that takes a path says.
///
/// Scenario: `policy check --odd` and `card show ABC-1 --brief` are answered by a program whose server counts its calls; then `policy check ./--odd` is asked whether the program takes it.
///
/// Expected behavior:
/// - `policy check --odd` is refused `usage`, exit 2, as taking no flag `--odd`, none close; its fix says that it takes no flag but its words and one folder, and how to give a path that opens with `--`;
/// - `card show ABC-1 --brief` is refused with the fix that it takes nothing but its words and one card, and nothing of a path, since it takes none;
/// - `policy check ./--odd` is taken; the server is never called.
#[test]
fn a_flag_given_to_a_command_that_takes_none_is_refused_with_what_it_takes() {
    let server = Counting::default();

    let (odd, exit) = answered("policy check --odd", &server);
    let (brief, _) = answered("card show ABC-1 --brief", &server);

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
    assert_eq!((odd, exit), (refused, 2));
    assert_eq!(
        brief["fix"],
        "Give `card show` no flag: it takes nothing but its words and one card."
    );
    assert!(takes(&words("policy check ./--odd")));
    assert_eq!(server.calls.get(), 0);
}

/// A line that leaves out what its command's form requires, gives both or neither of a pair, or a word not written as the form holds it, is refused with what is wrong as data, before the command runs; and the program does not take it.
///
/// Scenario: `serve` with no `--policy`, `card create` with no `--title`, `card link` with no `--kind`, and with neither and with both of `--card` and `--address`, and `dev read` with a word that is no pull, are each answered by a program whose server counts its calls.
///
/// Expected behavior:
/// - each is refused `usage`, exit 2, for its command, with the facts under `details`: `--policy`, `--title` and `--kind` under `flag`; the pair under `flags`; `pull` and `owner/name#number` under `argument` and `written`;
/// - each fix names its command and what to give; `describe` alone is offered to run next; no line is taken, and the server is never called.
#[test]
fn a_line_that_leaves_out_what_its_form_requires_is_refused_with_it_as_data() {
    let server = Counting::default();
    let pair = json!({"flags": ["--card", "--address"]});
    let lines = [
        (
            "serve --listen 127.0.0.1:0",
            "firstorder serve",
            json!({"flag": "--policy"}),
            "Give `serve` `--policy` and its value.",
        ),
        (
            "card create --body Why",
            "firstorder card create",
            json!({"flag": "--title"}),
            "Give `card create` `--title` and its value.",
        ),
        (
            "card link ABC-1 --card XYZ-2",
            "firstorder card link",
            json!({"flag": "--kind"}),
            "Give `card link` `--kind` and its value.",
        ),
        (
            "card link ABC-1 --kind pull",
            "firstorder card link",
            pair.clone(),
            "Give `card link` either `--card` or `--address`, with its value, and not both.",
        ),
        (
            "card link ABC-1 --kind pull --card XYZ-2 --address example/widgets#12",
            "firstorder card link",
            pair,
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
        let (said, exit) = answered(line, &server);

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
    assert_eq!(server.calls.get(), 0);
}
