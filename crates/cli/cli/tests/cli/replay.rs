// SPDX-License-Identifier: Apache-2.0
//! `dev replay` as the command line reads its words and its database's address, and answers what the replay found or refuses it. The replay itself is held by the built program's tests, in `crates/hosts/firstorder/`, which reach a database.

use std::cell::RefCell;
use std::ffi::OsString;

use firstorder_cli::{AddressRead, COMMANDS, DevReplay, Program, Refused};
use serde_json::{Value, json};
use wire::board::{CardId, Replayed};
use wire::{Code, Effect};

use firstorder_cli::testing::{Named, answered_json, describe_action, program, words};

/// The address that every test names its database by.
const ADDRESS: &str = "postgresql://keeper@db.example/firstorder";

/// A replay that hands back what it is given to find, or refuses `away`, and keeps each address that it was asked to replay on.
struct Finds {
    /// The cards that drifted, by id, beside a replay of 3 cards of 12 lines, 1 of them left unfolded; none where it refuses `away`.
    drifted: Option<Vec<CardId>>,
    /// Each address that it was asked to replay on, in order.
    asked: RefCell<Vec<String>>,
}

impl Finds {
    /// Returns a replay that hands back `drifted`, or refuses `away` where it is none.
    fn new(drifted: Option<Vec<CardId>>) -> Self {
        Self {
            drifted,
            asked: RefCell::new(Vec::new()),
        }
    }
}

impl DevReplay for Finds {
    fn replay(&self, database: &str) -> Result<(Replayed, Vec<CardId>), Box<Refused>> {
        self.asked.borrow_mut().push(database.to_owned());
        match &self.drifted {
            Some(drifted) => Ok((Replayed::new(3, 12, 1).unwrap(), drifted.clone())),
            None => Err(Refused::new(
                Code::Away,
                "The database cannot be reached.",
                "Start the database.",
            )),
        }
    }
}

/// Returns the card whose id is numbered `n`.
fn card(n: u8) -> CardId {
    CardId::numbered(n.into())
}

/// Runs the words of `line`, parted by a space, with `variable` as the value of `FIRSTORDER_DATABASE`, a reader that finds `reading` in every text and `replay` as the part that replays, and returns the exit status and the one line printed, read as JSON.
fn answered(
    line: &str,
    variable: Option<&str>,
    reading: AddressRead,
    replay: &Finds,
) -> (u8, Value) {
    let program = Program {
        database: &Named {
            variable: variable.map(OsString::from),
            reading,
        },
        dev_replay: replay,
        ..program()
    };
    answered_json(&program, &words(line), std::io::empty()).unwrap()
}

/// `dev replay` with what it does not take is a wrong line, and nothing is replayed: the fix names the command.
///
/// Scenario: the program is given `dev replay` with a word after it, with `--database` twice, and with a flag that it does not take.
///
/// Expected behavior:
/// - each is refused `usage`, exit 2, and its fix names `dev replay`;
/// - the part is never asked to replay.
#[test]
fn dev_replay_with_what_it_does_not_take_is_a_wrong_line() {
    let replay = Finds::new(Some(Vec::new()));
    let lines = [
        "dev replay cards".to_owned(),
        format!("dev replay --database {ADDRESS} --database {ADDRESS}"),
        "dev replay --policy policy".to_owned(),
    ];

    for line in &lines {
        let (exit, said) = answered(line, Some(ADDRESS), AddressRead::Address, &replay);

        assert_eq!(
            (exit, &said["error"]["code"]),
            (2, &json!("usage")),
            "{line}"
        );
        let fix = said["fix"].as_str().unwrap();
        assert!(fix.contains("`dev replay`"), "{line}: {fix}");
    }
    assert!(replay.asked.borrow().is_empty());
}

/// The replay is run by the words `dev replay` alone: a line of `doctor` names no command, is told of `dev replay` as data where it says `--replay`, and runs nothing.
///
/// Scenario: the program is given `doctor --replay`, alone, with `--database` and an address, and with `--help`; then `doctor` alone; then no word, which lists the program's groups; then the group `dev`.
///
/// Expected behavior:
/// - each is refused `usage`, exit 2, for no command: its message says that it names none, and its fix points at the listing;
/// - its details give `dev replay` alone under `closest` where the line says `--replay`, and nothing for `doctor` alone;
/// - it offers `firstorder` and then `firstorder describe`, and never the guess;
/// - no line printed holds the address, and the part is never asked to replay;
/// - `firstorder` lists the group `dev`, and `dev` lists `dev replay`.
#[test]
fn a_line_of_doctor_is_told_of_dev_replay_and_replays_nothing() {
    let replay = Finds::new(Some(Vec::new()));
    let lines = [
        ("doctor --replay".to_owned(), json!(["dev replay"])),
        (
            format!("doctor --replay --database {ADDRESS}"),
            json!(["dev replay"]),
        ),
        ("doctor --replay --help".to_owned(), json!(["dev replay"])),
        ("doctor".to_owned(), json!([])),
    ];

    for (line, closest) in lines {
        let (exit, said) = answered(&line, Some(ADDRESS), AddressRead::Address, &replay);

        let refused = json!({
            "ok": false,
            "command": "firstorder",
            "error": {
                "code": "usage",
                "class": "usage",
                "message": "This line names no command and no group of commands, or gives a command more than it takes.",
                "retryable": false,
                "details": {"closest": closest},
            },
            "fix": "Give the words of a command, as `firstorder` lists them group by group, and what it takes.",
            "next_actions": [
                {
                    "command": "firstorder",
                    "description": "List the program's groups and commands, the lowest level first.",
                },
                describe_action(),
            ],
        });
        assert_eq!((exit, said), (2, refused), "{line}");
    }
    assert!(replay.asked.borrow().is_empty());
    for (line, words) in [("", "dev"), ("dev", "dev replay")] {
        let (_, listed) = answered(line, None, AddressRead::Address, &replay);
        let entries = listed["result"]["listed"].as_array().unwrap();
        assert!(
            entries.iter().any(|entry| entry["words"] == words),
            "{listed}"
        );
    }
}

/// A database that the line does not name, or names by an argument that holds a password, is refused before anything connects, and no line holds the password.
///
/// Scenario: `dev replay` is run with no `--database` and `FIRSTORDER_DATABASE` not set; then with `--database` and an address in which the reader finds a password.
///
/// Expected behavior:
/// - each is refused `usage`, exit 2, whose fix names `FIRSTORDER_DATABASE`;
/// - the first says that no database is named, and the second that the address holds a password, which the line printed does not hold;
/// - the part is never asked to replay.
#[test]
fn a_database_named_by_none_or_by_a_password_is_refused_before_the_replay() {
    let replay = Finds::new(Some(Vec::new()));

    let (unnamed_exit, unnamed) = answered("dev replay", None, AddressRead::Address, &replay);
    let (shown_exit, shown) = answered(
        "dev replay --database postgresql://keeper:s3cret@db.example/firstorder",
        None,
        AddressRead::Password,
        &replay,
    );

    for (exit, said) in [(unnamed_exit, &unnamed), (shown_exit, &shown)] {
        assert_eq!((exit, &said["error"]["code"]), (2, &json!("usage")));
        let fix = said["fix"].as_str().unwrap();
        assert!(fix.contains("`FIRSTORDER_DATABASE`"), "{fix}");
    }
    let message = |said: &Value| said["error"]["message"].as_str().unwrap().to_owned();
    assert!(message(&unnamed).starts_with("No database is named"));
    assert!(message(&shown).contains("holds a password"));
    assert!(!shown.to_string().contains("s3cret"), "{shown}");
    assert!(replay.asked.borrow().is_empty());
}

/// A replay that found no card that drifted answers its counts, on the database that the line or the variable names.
///
/// Scenario: the part finds no card that drifted, beside 3 cards of 12 lines, 1 of them left unfolded; `dev replay` is run with `FIRSTORDER_DATABASE` set, and then with `--database` and no variable.
///
/// Expected behavior:
/// - each answers exit 0, `ok`, and the counts under their names, `cards` 3, `lines` 12 and `newer` 1;
/// - the part was asked to replay on the variable's address, and then on the argument's.
#[test]
fn a_replay_that_found_no_drift_answers_its_counts() {
    let replay = Finds::new(Some(Vec::new()));
    let given = "postgresql://keeper@db.example/given";

    let from_variable = answered("dev replay", Some(ADDRESS), AddressRead::Address, &replay);
    let from_argument = answered(
        &format!("dev replay --database {given}"),
        None,
        AddressRead::Address,
        &replay,
    );

    for (exit, said) in [from_variable, from_argument] {
        assert_eq!((exit, &said["ok"]), (0, &json!(true)));
        assert_eq!(said["command"], "firstorder dev replay");
        assert_eq!(said["result"], json!({"cards": 3, "lines": 12, "newer": 1}));
    }
    assert_eq!(*replay.asked.borrow(), [ADDRESS, given]);
}

/// A replay that found a card that drifted is refused `drifted`, exit 6, naming each card by its id, and its fix says what to do first and names no mend.
///
/// Scenario: the part finds two cards that drifted, beside 3 cards of 12 lines, 1 of them left unfolded.
///
/// Expected behavior:
/// - the refusal is `drifted`, of the class `invalid`, exit 6, not to be tried again;
/// - its `details` are the three counts and both cards' ids;
/// - its fix says to stop acting on the cards named and to report the refusal whole, and names no command to mend them: the one next action is `describe`.
#[test]
fn a_replay_that_found_a_drift_is_refused_naming_each_card() {
    let replay = Finds::new(Some(vec![card(1), card(2)]));

    let (exit, said) = answered("dev replay", Some(ADDRESS), AddressRead::Address, &replay);

    assert_eq!(exit, 6);
    assert_eq!(
        (
            &said["error"]["code"],
            &said["error"]["class"],
            &said["error"]["retryable"]
        ),
        (&json!("drifted"), &json!("invalid"), &json!(false))
    );
    assert_eq!(
        said["error"]["details"],
        json!({
            "cards": 3,
            "lines": 12,
            "newer": 1,
            "drifted": [
                "00000000-0000-0000-0000-000000000001",
                "00000000-0000-0000-0000-000000000002"
            ],
        })
    );
    let fix = said["fix"].as_str().unwrap();
    assert!(fix.starts_with("Stop acting on the cards"), "{fix}");
    assert!(fix.contains("report this refusal whole"), "{fix}");
    assert_eq!(said["next_actions"], json!([describe_action()]));
}

/// A replay that the part could not run now is passed on as the part refused it, with `dev replay` to run again first, its database a placeholder where the line gave one.
///
/// Scenario: the part refuses `away`; `dev replay` is run with `FIRSTORDER_DATABASE` set, and then with `--database`.
///
/// Expected behavior:
/// - each is refused `away`, exit 7, with the part's fix;
/// - the first offers `firstorder dev replay` again, and the second `firstorder dev replay --database <database>`, whose placeholder has no value, so that no line holds the address; `describe` follows each.
#[test]
fn a_database_that_cannot_be_reached_is_away_and_offered_again() {
    let replay = Finds::new(None);

    let (variable_exit, from_variable) =
        answered("dev replay", Some(ADDRESS), AddressRead::Address, &replay);
    let (argument_exit, from_argument) = answered(
        &format!("dev replay --database {ADDRESS}"),
        None,
        AddressRead::Address,
        &replay,
    );

    for (exit, said) in [
        (variable_exit, &from_variable),
        (argument_exit, &from_argument),
    ] {
        assert_eq!((exit, &said["error"]["code"]), (7, &json!("away")));
        assert_eq!(said["fix"], "Start the database.");
        assert_eq!(said["next_actions"][1]["command"], "firstorder describe");
    }
    assert_eq!(
        from_variable["next_actions"][0]["command"],
        "firstorder dev replay"
    );
    assert_eq!(
        from_argument["next_actions"][0]["command"],
        "firstorder dev replay --database <database>"
    );
    assert!(
        from_argument["next_actions"][0]["params"]["database"]
            .get("value")
            .is_none()
    );
    assert!(
        !from_argument.to_string().contains("keeper"),
        "{from_argument}"
    );
}

/// `dev replay` declares that it reads: it writes nothing to the database that it replays.
///
/// Scenario: the command whose words are `dev replay` is found among every command.
///
/// Expected behavior:
/// - its effect is `Reads`.
#[test]
fn dev_replay_declares_that_it_reads() {
    let replay = COMMANDS
        .iter()
        .find(|command| command.words == "dev replay");

    assert_eq!(replay.map(|command| command.effect), Some(Effect::Reads));
}
