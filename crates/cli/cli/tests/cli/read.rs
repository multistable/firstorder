// SPDX-License-Identifier: Apache-2.0
//! `dev read` as the command line reads its pulls and writes what a stand-in forge answers. The forge on GitHub is held by its adapter's tests, in `crates/contexts/landing/infrastructure/`.

use std::cell::RefCell;

use firstorder_cli::{COMMANDS, DevRead, FORGE_TOKEN_VARIABLE, Program, Reading, Unasked, run};
use serde_json::{Value, json};
use wire::landing::{Account, ForgeFailure, PullFound, PullRef, PullState};
use wire::{Code, Refusal, Time};

use crate::stand_ins::{NoCalls, NoJudgements, NoReplay, NoRules, NoServer, OneKey};

/// A forge that answers what it was given, and keeps the pulls that it was asked.
struct Answering {
    /// What it answers, or why it cannot be asked.
    answers: Result<Vec<Result<PullFound, ForgeFailure>>, (Code, &'static str)>,
    /// The pulls that it was asked, each call's in a list.
    asked: RefCell<Vec<Vec<String>>>,
}

impl DevRead for Answering {
    fn read(
        &self,
        pulls: &[PullRef],
    ) -> Result<Vec<Result<PullFound, ForgeFailure>>, Box<Unasked>> {
        self.asked
            .borrow_mut()
            .push(pulls.iter().map(ToString::to_string).collect());
        self.answers.clone().map_err(|(code, message)| {
            Box::new(Unasked {
                refusal: Refusal::new(code, message),
                fix: "Mend the forge.".to_owned(),
            })
        })
    }
}

/// Runs `dev read` and the words of `after`, parted by a space, against `forge`, and returns the exit status and the line printed, read as JSON.
fn answered(after: &str, forge: &Answering) -> (u8, Value) {
    let words: Vec<_> = format!("dev read {after}")
        .split_whitespace()
        .map(Into::into)
        .collect();
    let mut output = Vec::new();
    let exit = run(
        &Program {
            version: "1.2.3",
            rules: &NoRules,
            judgements: &NoJudgements,
            serve: &NoServer {
                variable: None,
                reading: Reading::Address,
            },
            transport: &NoCalls,
            keys: &OneKey,
            dev_read: forge,
            doctor_replay: &NoReplay,
        },
        &words,
        std::io::empty(),
        &mut output,
    )
    .unwrap();
    (exit, serde_json::from_slice(&output).unwrap())
}

/// Returns the pull `n` of `multistable/firstorder`.
fn pull(n: u32) -> PullRef {
    format!("multistable/firstorder#{n}").parse().unwrap()
}

/// `dev read` gives each pull named, as found or with why it was not found, in the order named, and offers to ask again for those that asking again may mend.
///
/// Scenario: a stand-in forge answers six pulls: the first found open, a person's; the second missing; the third limited until 19 December 2026, 08:00 UTC; the fourth unreachable; the fifth unreadable; the sixth missing.
///
/// Expected behavior:
/// - exit 0, the forge asked once for the six in their order, and `args` lists them;
/// - the result is the first as found, then each other as not found with its failure, in their order;
/// - three next actions, in the order of the first pull of each: `dev read` of the second and the sixth, missing; of the third, after the limit's time; and of the fourth, later; none for the fifth.
#[test]
fn each_pull_is_found_or_not_in_the_order_named() {
    let open = PullFound {
        pull: pull(1),
        state: PullState::Open,
        draft: false,
        latest: "4b825dc642cb6eb9a060e54bf8d69288fbee4904".parse().unwrap(),
        branch: "reminder".parse().unwrap(),
        fork: false,
        author: Account::Person("ada".parse().unwrap()),
        text: "Card: FO-12".to_owned(),
    };
    let until: Time = serde_json::from_value(json!("2026-12-19T08:00:00Z")).unwrap();
    let forge = Answering {
        answers: Ok(vec![
            Ok(open),
            Err(ForgeFailure::Missing),
            Err(ForgeFailure::Limited { until }),
            Err(ForgeFailure::Unreachable),
            Err(ForgeFailure::Unreadable),
            Err(ForgeFailure::Missing),
        ]),
        asked: RefCell::default(),
    };
    let named: Vec<String> = (1..=6).map(|n| pull(n).to_string()).collect();
    let not_found = |n: u32, failure: Value| json!({"not_found": {"pull": {"repository": "multistable/firstorder", "number": n}, "failure": failure}});
    let again = |pulls: &str, description: &str| json!({"command": format!("firstorder dev read {pulls}"), "description": description});

    let (exit, said) = answered(&named.join(" "), &forge);

    assert_eq!(exit, 0);
    assert_eq!(*forge.asked.borrow(), std::slice::from_ref(&named));
    assert_eq!(said["args"], json!({"pulls": named}));
    assert_eq!(
        said["result"],
        json!([
            {"found": {
                "pull": {"repository": "multistable/firstorder", "number": 1}, "state": "open",
                "draft": false, "latest": "4b825dc642cb6eb9a060e54bf8d69288fbee4904",
                "branch": "reminder", "fork": false, "author": {"person": "ada"}, "text": "Card: FO-12",
            }},
            not_found(2, json!({"why": "missing"})),
            not_found(3, json!({"why": "limited", "until": "2026-12-19T08:00:00Z"})),
            not_found(4, json!({"why": "unreachable"})),
            not_found(5, json!({"why": "unreadable"})),
            not_found(6, json!({"why": "missing"})),
        ])
    );
    assert_eq!(
        said["next_actions"],
        json!([
            again(
                "multistable/firstorder#2 multistable/firstorder#6",
                "Ask again for the pulls that the forge did not show, once each is named right and the token in `FIRSTORDER_FORGE_TOKEN` may see it."
            ),
            again(
                "multistable/firstorder#3",
                "Ask again for the pulls that the forge's limit kept, after 2026-12-19T08:00:00Z."
            ),
            again(
                "multistable/firstorder#4",
                "Ask again later for the pulls that the forge did not answer."
            ),
        ])
    );
}

/// The offers to ask again come in the order of the first pull that each holds, and not in the order of their sentences.
///
/// Scenario: a stand-in forge answers three pulls: the first unreachable, the second limited until 19 December 2026, 08:00 UTC, and the third missing, so that their sentences, sorted, would come the other way round.
///
/// Expected behavior:
/// - three next actions: `dev read` of the first, later; of the second, after the limit's time; and of the third, missing.
#[test]
fn the_offers_to_ask_again_follow_the_first_pull_that_each_holds() {
    let until: Time = serde_json::from_value(json!("2026-12-19T08:00:00Z")).unwrap();
    let forge = Answering {
        answers: Ok(vec![
            Err(ForgeFailure::Unreachable),
            Err(ForgeFailure::Limited { until }),
            Err(ForgeFailure::Missing),
        ]),
        asked: RefCell::default(),
    };
    let named: Vec<String> = (1..=3).map(|n| pull(n).to_string()).collect();

    let (_, said) = answered(&named.join(" "), &forge);

    let commands: Vec<&Value> = said["next_actions"]
        .as_array()
        .unwrap()
        .iter()
        .map(|action| &action["command"])
        .collect();
    assert_eq!(
        commands,
        [
            "firstorder dev read multistable/firstorder#1",
            "firstorder dev read multistable/firstorder#2",
            "firstorder dev read multistable/firstorder#3",
        ]
    );
}

/// A line that names no pull is refused before the forge is asked, and a forge that cannot be asked is refused with its own refusal.
///
/// Scenario: `dev read` is given no pull, a pull numbered 0, a repository with no owner, a repository with no number, a number with a sign, and two pulls of which one has no `#`; then one pull, of a forge that cannot be asked, which refuses `bug`.
///
/// Expected behavior:
/// - each wrong line is refused `usage`, exit 2, with a fix that shows the form `owner/name#number`, and the forge was not asked;
/// - the forge that cannot be asked was asked once, and its refusal is the answer, `bug`, with the pull under `args`.
#[test]
fn a_line_that_names_no_pull_is_refused_before_the_forge_is_asked() {
    let forge = Answering {
        answers: Err((Code::Bug, "The forge cannot be asked.")),
        asked: RefCell::default(),
    };

    for line in [
        "",
        "multistable/firstorder#0",
        "firstorder#1",
        "multistable/firstorder",
        "multistable/firstorder#+1",
        "multistable/firstorder#1 multistable/firstorder",
    ] {
        let (exit, said) = answered(line, &forge);
        assert_eq!(
            (exit, &said["error"]["code"]),
            (2, &json!("usage")),
            "{line}"
        );
        assert!(said["fix"].as_str().unwrap().contains("owner/name#number"));
    }
    assert!(forge.asked.borrow().is_empty());

    let (exit, said) = answered("multistable/firstorder#1", &forge);

    assert_eq!(said["error"]["code"], "bug");
    assert_eq!(exit, Code::Bug.exit());
    assert_eq!(said["args"], json!({"pulls": ["multistable/firstorder#1"]}));
    assert_eq!(forge.asked.borrow().len(), 1);
}

/// A pull asked again is written as one word of a shell, so that the next action runs as it is written: a plain pull as it is, and any other between single quotes.
///
/// Scenario: a stand-in forge answers missing for five pulls, given as words and never run through a shell: one whose repository holds a `;`, one whose repository holds a `'`, one whose owner begins with `#`, one whose repository holds a `$`, and `multistable/firstorder#5`; a space cannot stand in a pull, since a repository's name refuses it.
///
/// Expected behavior:
/// - one next action asks again for the five, in their order;
/// - the first between single quotes; the second between single quotes, its own quote closed, escaped and opened again; the third and the fourth between single quotes; the fifth as it is.
#[test]
fn a_pull_asked_again_is_one_word_of_a_shell() {
    let forge = Answering {
        answers: Ok(vec![Err(ForgeFailure::Missing); 5]),
        asked: RefCell::default(),
    };

    let (exit, said) = answered(
        "o/n;x#1 o/it's#2 #o/n#3 o/re$po#4 multistable/firstorder#5",
        &forge,
    );

    assert_eq!(exit, 0);
    assert_eq!(
        said["next_actions"][0]["command"],
        r"firstorder dev read 'o/n;x#1' 'o/it'\''s#2' '#o/n#3' 'o/re$po#4' multistable/firstorder#5"
    );
    assert_eq!(said["next_actions"].as_array().unwrap().len(), 1);
}

/// `dev read`'s published sentence names the variable that the program reads the token from, by its one constant, so that a caller who does as it says is read.
///
/// Scenario: the sentence of `dev read`, as the list of commands publishes it.
///
/// Expected behavior:
/// - it names `FORGE_TOKEN_VARIABLE`'s value, between backticks.
#[test]
fn dev_reads_sentence_names_the_variable_that_the_program_reads() {
    let says = COMMANDS
        .iter()
        .find(|command| command.words == "dev read")
        .unwrap()
        .says;

    assert!(
        says.contains(&format!("`{FORGE_TOKEN_VARIABLE}`")),
        "{says}"
    );
}
