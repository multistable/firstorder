// SPDX-License-Identifier: Apache-2.0
//! What the program answers and takes, read from a list of commands: a command planted in a list is run, taken and told by its entry alone. And the writing of a line that a command says before its answer, which no caller can show: `run` says one only for a `serve` that serves, which reads its policy from disk, and the tests of the command line read none.

use std::io::{self, ErrorKind, Write};

use serde_json::{Value, json};
use wire::{Effect, Envelope, Level, Saying};

use super::{Answer, after, answered, sayer, taken};
use crate::commands::{COMMANDS, Command};
use crate::testing::{program, words};
use crate::words::{Flag, Form, Need, Place, Places, Takes, Values};

/// A command that no list of the program holds: `dev planted`, which takes one word and `--flag` with its value, and answers the word and the flag's value.
const PLANTED: Command = Command {
    words: "dev planted",
    says: "Answer the word after these words, and the value of `--flag`.",
    effect: Effect::Reads,
    reversible: true,
    external: false,
    level: Level::Three,
    examples: &["dev planted card --flag on"],
    given: "and one word",
    form: Form {
        places: Places::These(&[Place::any("word")]),
        flags: &[Flag::valued("--flag")],
        either: None,
    },
    run: |_, given, _, _| {
        let said = json!({"places": given.places, "named": given.named});
        Answer::of(&Envelope::answered(
            "firstorder dev planted",
            said,
            Vec::new(),
        ))
    },
};

/// Returns a command that no list of the program holds, of the words `words`, which takes nothing after them and answers nothing.
const fn bare(words: &'static str) -> Command {
    Command {
        words,
        says: "Answer nothing.",
        effect: Effect::Reads,
        reversible: true,
        external: false,
        level: Level::Three,
        examples: &[],
        given: "and nothing after it",
        form: Form::NOTHING,
        run: |_, _, _, _| Answer::of(&Envelope::answered("firstorder bare", (), Vec::new())),
    }
}

/// Two commands that no list of the program holds, side by side, which take the same: nothing.
const BARE: &[Command] = &[bare("planted first"), bare("planted second")];

/// Returns the line that `list` answers `line` with, read as JSON, and the status to exit with.
fn answer(list: &[Command], line: &str) -> (Value, u8) {
    let answer = answered(
        list,
        &program(),
        &words(line),
        &mut std::io::empty(),
        &mut |_| true,
    )
    .unwrap();
    (serde_json::from_str(&answer.line).unwrap(), answer.exit)
}

/// A command is run, taken and told by its entry in a list alone, so that a new command changes no code that reads the list.
///
/// Scenario: `dev planted` is planted at the end of a list of the test's own, `planted first` and `planted second`, which take nothing; that list answers and takes a line of it, a line of it that gives no word, and the line of no word; the list of two alone is asked the same. No command here is the program's, so a command listed there changes nothing here.
///
/// Expected behavior:
/// - the list with the planted command answers `dev planted card --flag on` with what the planted command answers: the word and the flag's value, exit 0; and takes the line;
/// - it does not take `dev planted --flag on`, which gives no word;
/// - the line of no word lists its groups, `planted` with its two commands and then `dev` with the planted one, each of level 3, and offers to list each;
/// - the list of two neither takes `dev planted card --flag on` nor answers it but with the refusal of a line that names no command, whose closest are its two, whose word `planted` the line holds, whose fix points at the program's listing and which offers it, and then `describe`; its line of no word lists `planted` alone.
#[test]
fn a_command_is_run_taken_and_told_by_its_entry_alone() {
    let planted = [BARE, &[PLANTED]].concat();
    let line = "dev planted card --flag on";
    let expected = json!({
        "ok": true,
        "command": "firstorder dev planted",
        "result": {"places": ["card"], "named": {"--flag": "on"}},
        "next_actions": [],
    });
    assert_eq!(answer(&planted, line), (expected, 0));
    assert!(taken(&planted, &words(line)));
    assert!(!taken(&planted, &words("dev planted --flag on")));
    let listed = json!({
        "ok": true,
        "command": "firstorder",
        "result": {
            "listed": [
                {"words": "planted", "level": 3, "commands": 2},
                {"words": "dev", "level": 3, "commands": 1},
            ],
            "more": 0,
        },
        "next_actions": [
            {
                "command": "firstorder planted",
                "description": "List each command of `planted`, the lowest level first.",
            },
            {
                "command": "firstorder dev",
                "description": "List each command of `dev`, the lowest level first.",
            },
        ],
    });
    assert_eq!(answer(&planted, ""), (listed, 0));
    assert!(!taken(BARE, &words(line)));
    let refused = json!({
        "ok": false,
        "command": "firstorder",
        "error": {
            "code": "usage",
            "class": "usage",
            "message": "This line names no command and no group of commands, or gives a command more than it takes.",
            "retryable": false,
            "details": {"closest": ["planted first", "planted second"]},
        },
        "fix": "Give the words of a command, as `firstorder` lists them group by group, and what it takes.",
        "next_actions": [
            {
                "command": "firstorder",
                "description": "List the program's groups and commands, the lowest level first.",
            },
            {
                "command": "firstorder describe",
                "description": "Say what the program is, and the parts that it is made of; or, with a command's words after it, say that command whole.",
            },
        ],
    });
    assert_eq!(answer(BARE, line), (refused, 2));
    let entries = &answer(BARE, "").0["result"]["listed"];
    assert_eq!(
        entries,
        &json!([{"words": "planted", "level": 3, "commands": 2}])
    );
}

/// A line is read by the form of the command that it names before that command runs: a flag may stand before the word by place, and a line that the form does not take is refused with the closest flags as data, and the command never runs; a line that names no command gives the closest commands.
///
/// Scenario: a list of the test's own, `planted first`, `planted second` and `dev planted`, which takes one word and `--flag` with its value, and answers both when it runs, is given `dev planted` with `--flag` before its word; then with a flag misspelt; then a line whose command is misspelt.
///
/// Expected behavior:
/// - the flag before the word is read as after it: the planted command answers the word and the flag's value, exit 0;
/// - the misspelt flag is refused `usage`, exit 2, for `dev planted`, saying that it takes no such flag, with the flag and the closest of its flags, `--flag`, in its details, a fix that names its one flag, and `describe` alone to run next: the planted command, which would answer, did not run;
/// - the misspelt command is refused for no command, with `dev planted`, the closest, first under `closest`, before the two whose word `planted` is close to one of the line's, and the program's listing and then `describe` to run next, never the closest.
#[test]
fn a_line_is_read_by_its_commands_form_before_the_command_runs() {
    let planted = [BARE, &[PLANTED]].concat();
    let describe = json!([{
        "command": "firstorder describe",
        "description": "Say what the program is, and the parts that it is made of; or, with a command's words after it, say that command whole.",
    }]);

    let before = answer(&planted, "dev planted --flag on card");
    let misspelt = answer(&planted, "dev planted card --flga on");
    let unnamed = answer(&planted, "dev plantd card");

    let answered = json!({
        "ok": true,
        "command": "firstorder dev planted",
        "result": {"places": ["card"], "named": {"--flag": "on"}},
        "next_actions": [],
    });
    assert_eq!(before, (answered, 0));
    let refused = json!({
        "ok": false,
        "command": "firstorder dev planted",
        "error": {
            "code": "usage",
            "class": "usage",
            "message": "`dev planted` takes no flag `--flga`.",
            "retryable": false,
            "details": {"flag": "--flga", "closest": ["--flag"]},
        },
        "fix": "Give `dev planted` no flag but `--flag`.",
        "next_actions": describe,
    });
    assert_eq!(misspelt, (refused, 2));
    assert_eq!(
        unnamed.0["error"]["details"],
        json!({"closest": ["dev planted", "planted first", "planted second"]})
    );
    let offered: Vec<&Value> = unnamed.0["next_actions"]
        .as_array()
        .unwrap()
        .iter()
        .map(|action| &action["command"])
        .collect();
    assert_eq!(
        offered,
        [&json!("firstorder"), &json!("firstorder describe")]
    );
    assert_eq!(unnamed.1, 2);
}

/// No two commands of the program's list have words of which one's open the other's, by whole words, so that a line names one command at most.
///
/// Scenario: the words of each command of the program's list are read as a line, and each other entry of the list, the same words listed twice among them, is asked whether its words open that line.
///
/// Expected behavior:
/// - none does.
#[test]
fn no_two_commands_words_open_one_another() {
    for (place, command) in COMMANDS.iter().enumerate() {
        let line = words(command.words);
        let opening: Vec<&str> = COMMANDS
            .iter()
            .enumerate()
            .filter(|(other, opens)| *other != place && after(opens, &line).is_some())
            .map(|(_, opens)| opens.words)
            .collect();

        assert_eq!(opening, Vec::<&str>::new(), "{}", command.words);
    }
}

/// An output that refuses every write and every flush with `0`.
struct Refusing(ErrorKind);

impl Write for Refusing {
    fn write(&mut self, _: &[u8]) -> io::Result<usize> {
        Err(io::Error::from(self.0))
    }

    fn flush(&mut self) -> io::Result<()> {
        Err(io::Error::from(self.0))
    }
}

/// No usage refusal holds a value that a line gave a flag, so that a secret given as one, a database's address with its password among them, is printed nowhere: a flag is named, and never written with its value.
///
/// Scenario: each flag of each command of the program's list is given a secret, `keeper_s3cret`, joined by `=`, and then as its value before the flag is given again; and each command is given a flag that it does not take, joined to the secret by `=`; then the program's listing is given `--detail` joined to the secret, and `card`'s the secret as the value of `--detail`, and a flag that it does not take joined to it.
///
/// Expected behavior:
/// - each line is refused `usage`, exit 2, before the command runs: for its command, with the flag under `details.flag`, or, where the secret is the value of a flag that is held to a choice or to how it is written, and is refused as no such value, under `details.argument`, where the command takes words after its own, but for `describe`, whose words should name a command, with none close under `details.closest`; and as naming no command where it takes none;
/// - no part of the line printed holds the secret.
#[test]
fn no_usage_refusal_holds_a_value_given_to_a_flag() {
    const SECRET: &str = "keeper_s3cret";
    for command in COMMANDS {
        let words = command.words;
        let mut lines = vec![(format!("{words} --nosuch={SECRET}"), "flag", "--nosuch")];
        for flag in command.form.flags {
            let name = flag.name;
            let twice = match flag.takes {
                Takes::Value(Values::OneOf(_) | Values::Written(_)) => "argument",
                Takes::Nothing
                | Takes::Value(Values::Any | Values::Withheld | Values::Read(_) | Values::Path) => {
                    "flag"
                }
            };
            lines.push((format!("{words} {name}={SECRET}"), "flag", name));
            lines.push((format!("{words} {name} {SECRET} {name} again"), twice, name));
        }
        for (line, under, flag) in lines {
            let (said, exit) = answer(COMMANDS, &line);

            assert_eq!(
                (exit, &said["error"]["code"]),
                (2, &json!("usage")),
                "{line}"
            );
            assert!(!said.to_string().contains(SECRET), "{line}: {said}");
            if command.form.takes_nothing() {
                continue;
            }
            assert_eq!(said["command"], format!("firstorder {words}"), "{line}");
            let details = &said["error"]["details"];
            match command.form.places {
                Places::Command(_, _) => assert_eq!(*details, json!({"closest": []}), "{line}"),
                Places::These(_) | Places::OneOrMore(_) => {
                    assert_eq!(details[under], flag, "{line}");
                }
            }
        }
    }
    for line in [
        format!("--detail={SECRET}"),
        format!("card --detail {SECRET}"),
        format!("card --nosuch={SECRET}"),
    ] {
        let (said, exit) = answer(COMMANDS, &line);

        assert_eq!(
            (exit, &said["error"]["code"]),
            (2, &json!("usage")),
            "{line}"
        );
        assert!(!said.to_string().contains(SECRET), "{line}: {said}");
    }
}

/// Returns the line that a server says once it listens on `127.0.0.1:54321`.
fn listening() -> Saying {
    Saying::Listening {
        address: "127.0.0.1:54321".to_owned(),
    }
}

/// A line that goes out is written whole, on a line of its own, and the command learns that it went out.
///
/// Scenario: a line that says where a server listens is said to an output that takes it.
///
/// Expected behavior:
/// - it went out, and no failure is kept;
/// - the output holds the line as JSON, and its newline.
#[test]
fn a_line_that_goes_out_is_written_on_a_line_of_its_own() {
    let mut output = Vec::new();
    let mut unwritten = None;

    let out = sayer(&mut output, &mut unwritten)(&listening());

    assert!(out);
    assert!(unwritten.is_none());
    assert_eq!(
        String::from_utf8(output).unwrap(),
        "{\"said\":\"listening\",\"address\":\"127.0.0.1:54321\"}\n"
    );
}

/// A line that the output refuses did not go out: the command learns so, and keeps the failure that it ends with.
///
/// Scenario: a line that says where a server listens is said to an output that refuses every write, as a full device does.
///
/// Expected behavior:
/// - it did not go out;
/// - the failure kept is the output's own.
#[test]
fn a_line_that_the_output_refuses_did_not_go_out() {
    let mut output = Refusing(ErrorKind::StorageFull);
    let mut unwritten = None;

    let out = sayer(&mut output, &mut unwritten)(&listening());

    assert!(!out);
    assert_eq!(
        unwritten.map(|error| error.kind()),
        Some(ErrorKind::StorageFull)
    );
}

/// A line whose reader went away is no failure, as everywhere: the command goes on as though it went out.
///
/// Scenario: a line that says where a server listens is said to an output whose reader went away, which refuses every write with a broken pipe.
///
/// Expected behavior:
/// - it went out, as far as the command goes, and no failure is kept.
#[test]
fn a_line_whose_reader_went_away_is_no_failure() {
    let mut output = Refusing(ErrorKind::BrokenPipe);
    let mut unwritten = None;

    let out = sayer(&mut output, &mut unwritten)(&listening());

    assert!(out);
    assert!(unwritten.is_none());
}

/// A flag that stands alone and is given a value after `=` is refused with the fix that gives it alone, and never with one that asks for a value.
///
/// Scenario: `dev alone`, a command of the test's own whose one flag, `--yes`, stands alone, is given `--yes=sure`.
///
/// Expected behavior:
/// - it is refused `usage`, exit 2, with `--yes` alone under `details`;
/// - its fix gives `--yes` alone, with no value, and the line printed never holds `sure`.
#[test]
fn a_flag_that_stands_alone_given_a_value_is_refused_with_the_fix_that_gives_it_alone() {
    const ALONE: Command = Command {
        words: "dev alone",
        says: "Answer nothing.",
        effect: Effect::Reads,
        reversible: true,
        external: false,
        level: Level::Three,
        examples: &["dev alone --yes"],
        given: "and at most `--yes`",
        form: Form {
            places: Places::These(&[]),
            flags: &[Flag {
                name: "--yes",
                takes: Takes::Nothing,
                need: Need::Optional,
            }],
            either: None,
        },
        run: |_, _, _, _| Answer::of(&Envelope::answered("firstorder dev alone", (), Vec::new())),
    };

    let (said, exit) = answer(&[ALONE], "dev alone --yes=sure");

    assert_eq!(
        (exit, &said["error"]["details"]),
        (2, &json!({"flag": "--yes"}))
    );
    assert_eq!(
        said["fix"],
        "Give `dev alone` `--yes` alone, with no value."
    );
    assert!(!said.to_string().contains("sure"), "{said}");
}
