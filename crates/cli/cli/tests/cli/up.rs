// SPDX-License-Identifier: Apache-2.0
//! `up` as the command line reads its words and its database's address, and hands on what its part says and answers. What it brings up is held by the built program's tests, in `crates/hosts/firstorder/`, which reach a database.

use std::cell::RefCell;
use std::ffi::OsString;

use firstorder_cli::{AddressRead, COMMANDS, Program, Refused, Start};
use serde_json::{Value, json};
use wire::{Code, Effect, Sample, Saying, Up};

use firstorder_cli::testing::{self, Named, describe_action, program};

/// The address that every line names its database by.
const ADDRESS: &str = "postgresql://keeper@db.example/firstorder";

/// A machine that says the line that it listens and answers the sample of `up`, or refuses `away`, and keeps each address that it was asked to come up on.
#[derive(Default)]
struct Notes {
    /// The code that it refuses with, where it refuses.
    refuses: Option<Code>,
    /// Each address that it was asked to come up on, in order, none where none was named.
    asked: RefCell<Vec<Option<String>>>,
}

impl Start for Notes {
    fn up(
        &self,
        database: Option<&str>,
        saying: &mut dyn FnMut(&Saying) -> bool,
    ) -> Result<Up, Box<Refused>> {
        self.asked.borrow_mut().push(database.map(str::to_owned));
        if let Some(code) = self.refuses {
            return Err(Refused::new(code, "It is away.", "Start it."));
        }
        assert!(saying(&Saying::samples()[1]));
        Ok(Up::sample())
    }
}

/// Runs the words of `line`, parted by a space, with `variable` as the value of `FIRSTORDER_DATABASE`, a reader that finds `reading` in every text and `notes` as the machine, and returns the exit status and each line printed, read as JSON, none of which holds the user of an address.
fn answered(
    line: &str,
    variable: Option<&str>,
    reading: AddressRead,
    notes: &Notes,
) -> (u8, Vec<Value>) {
    let program = Program {
        database: &Named {
            variable: variable.map(OsString::from),
            reading,
        },
        up: notes,
        ..program()
    };
    let (exit, text) = testing::answered(&program, line, std::io::empty()).unwrap();
    assert!(!text.contains("keeper"), "{text}");
    let lines = text.lines().map(|line| serde_json::from_str(line).unwrap());
    (exit, lines.collect())
}

/// `up` hands its part the database that the line or the variable names, or none where neither does, and writes the line that the part says and then its answer.
///
/// Scenario: `up` is run with `--database` and an address; with none and `FIRSTORDER_DATABASE` holding that address; with none and the variable not set; and with none and the variable empty.
///
/// Expected behavior:
/// - each exits 0, with the line that it listens, the organisation and the person, and then the answer of the same three, which holds no part of the database's address;
/// - the part was asked twice to come up on that address, and then twice on none.
#[test]
fn up_says_where_it_listens_and_then_answers_whom_it_served() {
    let notes = Notes::default();
    let given = format!("up --database {ADDRESS}");

    let runs = [
        answered(&given, None, AddressRead::Address, &notes),
        answered("up", Some(ADDRESS), AddressRead::Address, &notes),
        answered("up", None, AddressRead::Address, &notes),
        answered("up", Some(""), AddressRead::Address, &notes),
    ];

    for (exit, lines) in runs {
        assert_eq!(exit, 0, "{lines:?}");
        assert_eq!(
            lines,
            [
                json!({
                    "said": "listening",
                    "address": "127.0.0.1:54321",
                    "organisation": "local",
                    "person": "ada@localhost",
                }),
                json!({
                    "ok": true,
                    "command": "firstorder up",
                    "result": {
                        "listened": "127.0.0.1:54321",
                        "organisation": "local",
                        "person": "ada@localhost",
                    },
                    "next_actions": [],
                }),
            ]
        );
    }
    let named = Some(ADDRESS.to_owned());
    assert_eq!(*notes.asked.borrow(), [named.clone(), named, None, None]);
}

/// A line that `up` does not take, and a database whose name does not read or holds its password in an argument, are refused before the part is asked, so that a wrong address is never taken for none.
///
/// Scenario: `up` is given a word; `--database` twice; and a flag that it does not take; then no `--database`, with a variable in which the reader finds no address; and an address in which the reader finds a password.
///
/// Expected behavior:
/// - each is refused `usage`, exit 2, with the one line of `up`;
/// - the last two have a fix that names `FIRSTORDER_DATABASE`;
/// - the part is never asked.
#[test]
fn a_line_that_up_does_not_take_is_refused_before_anything_starts() {
    let notes = Notes::default();
    let twice = format!("up --database {ADDRESS} --database {ADDRESS}");
    let given = format!("up --database {ADDRESS}");
    let runs = [
        ("up local", Some(ADDRESS), AddressRead::Address, ""),
        (&twice, None, AddressRead::Address, ""),
        (
            "up --listen 127.0.0.1:0",
            Some(ADDRESS),
            AddressRead::Address,
            "",
        ),
        (
            "up",
            Some("no address"),
            AddressRead::Unread {
                why: "It is none.".to_owned(),
                fix: None,
            },
            "`FIRSTORDER_DATABASE`",
        ),
        (&given, None, AddressRead::Password, "`FIRSTORDER_DATABASE`"),
    ];

    for (line, variable, reading, named) in runs {
        let (exit, lines) = answered(line, variable, reading, &notes);
        let [said] = lines.as_slice() else {
            panic!("one line: {lines:?}");
        };
        assert_eq!(
            (exit, &said["command"], &said["error"]["code"]),
            (2, &json!("firstorder up"), &json!("usage")),
            "{line}"
        );
        assert!(said["fix"].as_str().unwrap().contains(named), "{said}");
    }
    assert_eq!(*notes.asked.borrow(), Vec::<Option<String>>::new());
}

/// What the part refuses is answered as it came, with the line to run again first where that may mend it, and the database's address in it left for the caller to fill.
///
/// Scenario: `up` is run with `--database` and an address, on a machine that refuses `away`.
///
/// Expected behavior:
/// - it is refused `away`, exit 7, with no arguments printed;
/// - it offers `up --database <database>` and then `describe`.
#[test]
fn a_refusal_of_up_offers_its_line_again_without_the_address() {
    let notes = Notes {
        refuses: Some(Code::Away),
        ..Notes::default()
    };
    let line = format!("up --database {ADDRESS}");

    let (exit, lines) = answered(&line, None, AddressRead::Address, &notes);

    let [said] = lines.as_slice() else {
        panic!("one line: {lines:?}");
    };
    assert_eq!((exit, &said["error"]["code"]), (7, &json!("away")));
    assert_eq!(said.get("args"), None);
    let next = said["next_actions"].as_array().unwrap();
    assert_eq!(next[0]["command"], "firstorder up --database <database>");
    assert_eq!(next[1], describe_action());
}

/// `up` declares that it writes, that nothing puts back what it writes, and that it reaches outside the program's own, since its engine asks the forge.
///
/// Scenario: the command whose words are `up` is found among every command.
///
/// Expected behavior:
/// - its effect is `Writes`, it cannot be undone, and it is external.
#[test]
fn up_declares_what_it_does() {
    let up = COMMANDS.iter().find(|command| command.words == "up");

    assert_eq!(
        up.map(|command| (command.effect, command.reversible, command.external)),
        Some((Effect::Writes, false, true))
    );
}
