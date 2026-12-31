// SPDX-License-Identifier: Apache-2.0
//! `dev replay` as the command line reads its words and its database's address, and answers what the replay found or refuses it. The replay itself is held by the built program's tests, in `crates/hosts/firstorder/`, which reach a database.

use std::cell::RefCell;
use std::ffi::OsString;

use firstorder_cli::{AddressRead, COMMANDS, DatabaseGiven, DevReplay, Program, Refused};
use serde_json::{Value, json};
use wire::board::{ReplayFound, Replayed};
use wire::{Code, Effect, Sample as _};

use firstorder_cli::testing::{Named, answered_json, describe_action, program, words};

/// The address that every test names its database by.
const ADDRESS: &str = "postgresql://keeper@db.example/firstorder";

/// A replay that hands back what it is given to find, or refuses `away`, and keeps each address that it was asked to replay on.
struct Finds {
    /// What it found; none where it refuses `away`.
    found: Option<ReplayFound>,
    /// Each address that it was asked to replay on, in order.
    asked: RefCell<Vec<String>>,
}

impl Finds {
    /// Returns a replay that hands back `found`, or refuses `away` where it is none.
    fn new(found: Option<ReplayFound>) -> Self {
        Self {
            found,
            asked: RefCell::new(Vec::new()),
        }
    }

    /// Returns a replay that finds nothing amiss, of 2 organisations and of 3 cards of 12 lines, 1 of them left unfolded.
    fn nothing() -> Self {
        Self::new(Some(ReplayFound {
            replayed: Replayed::new(2, 3, 12, 1).unwrap(),
            drifted: Vec::new(),
            broken: Vec::new(),
            unread: Vec::new(),
        }))
    }
}

impl DevReplay for Finds {
    fn replay(&self, database: &DatabaseGiven) -> Result<ReplayFound, Box<Refused>> {
        self.asked.borrow_mut().push(database.address.clone());
        self.found.clone().ok_or_else(|| {
            Refused::new(
                Code::Away,
                "The database cannot be reached.",
                "Start the database.",
            )
        })
    }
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
    let replay = Finds::nothing();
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
    let replay = Finds::nothing();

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
/// Scenario: the part finds no card that drifted, in 2 organisations, beside 3 cards of 12 lines, 1 of them left unfolded; `dev replay` is run with `FIRSTORDER_DATABASE` set, and then with `--database` and no variable.
///
/// Expected behavior:
/// - each answers exit 0, `ok`, and the counts under their names, `organisations` 2, `cards` 3, `lines` 12 and `newer` 1;
/// - the part was asked to replay on the variable's address, and then on the argument's.
#[test]
fn a_replay_that_found_no_drift_answers_its_counts() {
    let replay = Finds::nothing();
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
        assert_eq!(
            said["result"],
            json!({"organisations": 2, "cards": 3, "lines": 12, "newer": 1})
        );
    }
    assert_eq!(*replay.asked.borrow(), [ADDRESS, given]);
}

/// A replay that found a card that drifted or a log whose chain is broken is refused `drifted`, exit 6, and one that met a line that does not read `bug`, exit 1, whatever it found beside it, each with what the part found as its details; and its fix says what to do first and names no mend.
///
/// Scenario: the part finds, in turn, each sample of what a replay finds: two cards that drifted; two lines that do not read; both; two logs whose chains are broken; and all three.
///
/// Expected behavior:
/// - the first and the fourth are `drifted`, of the class `invalid`, exit 6, and the others are `bug`, of the class `bug`, exit 1, none to be tried again;
/// - the `details` of each are the four counts, and the cards, the logs and the lines that the part found, each with its organisation;
/// - the fix of each says to stop acting on the cards named, and on every card of an organisation whose log is named, and to report the refusal whole, and names no command to mend them: the one next action is `describe`.
#[test]
fn a_replay_that_found_a_drift_is_refused_naming_each_card() {
    let mut met = Vec::new();

    for found in ReplayFound::samples() {
        let replay = Finds::new(Some(found));
        met.push(answered(
            "dev replay",
            Some(ADDRESS),
            AddressRead::Address,
            &replay,
        ));
    }

    let whole = json!({
        "organisations": 2,
        "cards": 3,
        "lines": 12,
        "newer": 1,
        "drifted": [
            {"organisation": "acme", "card": "00000000-0000-0000-0000-000000000001"},
            {"organisation": "acme", "card": "00000000-0000-0000-0000-000000000002"},
        ],
        "broken": [
            {"organisation": "acme", "seq": 7, "how": "digest"},
            {"organisation": "beta", "seq": 12, "how": "head"},
        ],
        "unread": [
            {"organisation": "acme", "kind": "org.created"},
            {
                "organisation": "acme",
                "seq": 3,
                "card": "00000000-0000-0000-0000-000000000003",
                "kind": "card.created",
            },
        ],
    });
    let refused = [
        (6, "drifted", "invalid", &["broken", "unread"][..]),
        (1, "bug", "bug", &["drifted", "broken"]),
        (1, "bug", "bug", &["broken"]),
        (6, "drifted", "invalid", &["drifted", "unread"]),
        (1, "bug", "bug", &[]),
    ];
    assert_eq!(met.len(), refused.len());
    for ((exit, said), (status, code, class, absent)) in met.iter().zip(refused) {
        assert_eq!(*exit, status, "{said}");
        assert_eq!(
            (
                &said["error"]["code"],
                &said["error"]["class"],
                &said["error"]["retryable"]
            ),
            (&json!(code), &json!(class), &json!(false))
        );
        let mut details = whole.clone();
        for absent in absent {
            details.as_object_mut().unwrap().remove(*absent);
        }
        assert_eq!(said["error"]["details"], details);
        let fix = said["fix"].as_str().unwrap();
        assert!(fix.starts_with("Stop acting on the cards"), "{fix}");
        let whole_log = "every card of each organisation that it names under `broken`";
        assert!(fix.contains(whole_log), "{fix}");
        assert!(fix.contains("report this refusal whole"), "{fix}");
        assert_eq!(said["next_actions"], json!([describe_action()]));
    }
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
