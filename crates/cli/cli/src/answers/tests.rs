// SPDX-License-Identifier: Apache-2.0
//! What the program answers and takes, read from a list of commands: a command planted in a list is run, taken and told by its entry alone.

use std::ffi::OsString;

use serde_json::{Value, json};
use client::{Call, Reply, Stop, Transport};
use wire::board::CommandKey;
use wire::landing::{ForgeFailure, PullFound, PullRef};
use wire::policy::{Policy, Problem};
use wire::{Code, Envelope, Refusal, Served};

use super::{Answer, Program, answered, taken};
use crate::card::Keys;
use crate::cases::{Ruled, Rules};
use crate::commands::{Command, DESCRIBE, DEV_CASES, Effect, POLICY_CHECK};
use crate::policy::Judgements;
use crate::read::{Pulls, Unasked};
use crate::serve::{Reading, Serve, Serving, Unserved};
use crate::words::{Form, Places, read};

/// A part of the program that no planted command asks.
struct Nothing;

impl Rules for Nothing {
    fn answer(&self, _: &str, _: &Value) -> Ruled {
        Ruled::NoSuchRule
    }
}

impl Judgements for Nothing {
    fn judge(&self, _: &Policy) -> Vec<Problem> {
        Vec::new()
    }
}

impl Pulls for Nothing {
    fn read(&self, _: &[PullRef]) -> Result<Vec<Result<PullFound, ForgeFailure>>, Box<Unasked>> {
        Ok(Vec::new())
    }
}

impl Transport for Nothing {
    fn call(&self, _: &Call<'_>) -> Result<Reply, Box<Stop>> {
        Err(Box::new(Stop {
            refusal: Box::new(Refusal::new(Code::Bug, "No test here calls a server.")),
            fix: None,
        }))
    }
}

impl Keys for Nothing {
    fn fresh(&self) -> Result<CommandKey, Box<Stop>> {
        Err(Box::new(Stop {
            refusal: Box::new(Refusal::new(Code::Bug, "No test here makes a key.")),
            fix: None,
        }))
    }
}

impl Serve for Nothing {
    fn variable(&self) -> Option<OsString> {
        None
    }

    fn read(&self, _: &str) -> Reading {
        Reading::Address
    }

    fn serve(&self, _: Serving) -> Result<Served, Box<Unserved>> {
        let refusal = Refusal::new(Code::Bug, "No planted command serves.");
        let fix = "Serve in a test of the built program.".to_owned();
        Err(Box::new(Unserved { refusal, fix }))
    }
}

/// A command that no list of the program holds: `dev planted`, which takes one word and `--flag` with its value, and answers the word and the flag's value.
const PLANTED: Command = Command {
    words: "dev planted",
    says: "Answer the word after these words, and the value of `--flag`.",
    effect: Effect::Reads,
    given: "and one word",
    form: Form {
        places: Places::Exactly(1),
        names: &["--flag"],
    },
    takes: |words| read(&PLANTED.form, words).is_some(),
    run: |_, words, _| {
        let given = read(&PLANTED.form, words);
        let said = given.map(|given| json!({"places": given.places, "named": given.named}));
        Answer::of(&Envelope::answered(
            "firstorder dev planted",
            said,
            Vec::new(),
        ))
    },
};

/// Returns the words of `line`, parted by a space.
fn words(line: &str) -> Vec<OsString> {
    line.split_whitespace().map(OsString::from).collect()
}

/// Returns the line that `list` answers `line` with, read as JSON, and the status to exit with.
fn answer(list: &[Command], line: &str) -> (Value, u8) {
    let program = Program {
        version: "1.2.3",
        rules: &Nothing,
        judgements: &Nothing,
        serve: &Nothing,
        forge: &Nothing,
        server: &Nothing,
        keys: &Nothing,
    };
    let answer = answered(list, &program, &words(line), &mut std::io::empty()).unwrap();
    (serde_json::from_str(&answer.line).unwrap(), answer.exit)
}

/// A command is run, taken and told by its entry in the list alone, so that a new command adds its entry and its leaf and nothing else.
///
/// Scenario: `dev planted` is planted at the end of a list of three of the program's commands, `describe`, `dev cases` and `policy check`, and that list answers and takes a line of it, a line of it that gives no word, and a line of no command; the list of three alone is asked the same. No list here is the program's own, so a command listed there changes nothing here.
///
/// Expected behavior:
/// - the list with the planted command answers `dev planted card --flag on` with what the planted command answers: the word and the flag's value, exit 0; and takes the line;
/// - it does not take `dev planted --flag on`, which gives no word;
/// - a line of no command is refused with a fix that names each command of the list, the planted one last, with what it takes;
/// - the list of three neither takes `dev planted card --flag on` nor answers it but with that refusal, whose fix names its three commands.
#[test]
fn a_command_is_run_taken_and_told_by_its_entry_alone() {
    let three = [DESCRIBE, DEV_CASES, POLICY_CHECK];
    let planted = [three.as_slice(), &[PLANTED]].concat();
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
    let fix = "Give `describe` or `dev cases` and nothing after it, `policy check` and one folder, or `dev planted` and one word.";
    assert_eq!(answer(&planted, "nosuch").0["fix"], fix);
    assert!(!taken(&three, &words(line)));
    let own = "Give `describe` or `dev cases` and nothing after it, or `policy check` and one folder.";
    let refused = json!({
        "ok": false,
        "command": "firstorder",
        "error": {
            "code": "usage",
            "class": "usage",
            "message": "This line names no command, or gives one more than it takes.",
            "retryable": false,
        },
        "fix": own,
        "next_actions": [{
            "command": "firstorder describe",
            "description": "Say what the program is, and the parts that it is made of.",
        }],
    });
    assert_eq!(answer(&three, line), (refused, 2));
}

/// The parts of the program are written by its version alone.
///
/// Scenario: a program of version `1.2.3` is written for debugging.
///
/// Expected behavior:
/// - it is written as `Program` with its version, and no part.
#[test]
fn a_program_is_written_by_its_version_alone() {
    let program = Program {
        version: "1.2.3",
        rules: &Nothing,
        judgements: &Nothing,
        serve: &Nothing,
        forge: &Nothing,
        server: &Nothing,
        keys: &Nothing,
    };
    assert_eq!(
        format!("{program:?}"),
        r#"Program { version: "1.2.3", .. }"#
    );
}
