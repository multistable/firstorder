// SPDX-License-Identifier: Apache-2.0
//! `dev guards` as the command line reads its repositories and writes what is told of each, over a stand-in of the part that asks: which lines are told of what was read is landing's own, and is held by its domain's tests, and what the forge shows by its adapter's.

use std::cell::RefCell;

use firstorder_cli::{COMMANDS, DevGuards, FORGE_TOKEN_VARIABLE, Program, Refused};
use serde_json::{Value, json};
use wire::landing::{ForgeFailure, GuardLine, RepositoryName};
use wire::{Code, LineLevel, Time};

use firstorder_cli::testing::{answered_json, next_lines, program, words};

/// What is told of one repository.
type Told = Result<Vec<GuardLine>, ForgeFailure>;

/// A part that answers what it was given, and keeps the repositories that it was asked.
struct Answering {
    /// What it answers, or why it cannot ask.
    answers: Result<Vec<Told>, (Code, &'static str)>,
    /// The repositories that it was asked, each call's in a list.
    asked: RefCell<Vec<Vec<String>>>,
}

impl DevGuards for Answering {
    fn guards(&self, repositories: &[RepositoryName]) -> Result<Vec<Told>, Box<Refused>> {
        let asked = repositories.iter().map(ToString::to_string).collect();
        self.asked.borrow_mut().push(asked);
        self.answers
            .clone()
            .map_err(|(code, message)| Refused::new(code, message, "Mend the forge."))
    }
}

/// Runs `dev guards` and the words of `after`, parted by a space, against `part`, at 1 January 2027, 09:00 UTC, and returns the exit status and the line printed, read as JSON.
fn answered(after: &str, part: &Answering) -> (u8, Value) {
    let program = Program {
        dev_guards: part,
        now: || time("2027-01-01T09:00:00Z"),
        ..program()
    };
    let line = format!("dev guards {after}");
    answered_json(&program, &words(&line), std::io::empty()).unwrap()
}

/// Returns a part that answers `told`.
fn telling(told: Vec<Told>) -> Answering {
    Answering {
        answers: Ok(told),
        asked: RefCell::default(),
    }
}

/// Returns the time that `text` writes.
fn time(text: &str) -> Time {
    serde_json::from_value(json!(text)).unwrap()
}

/// Returns the lines of a repository of which something was read, one that warns and one that is well.
fn read() -> Vec<GuardLine> {
    let line = |level, says: &str, mend: Option<&str>| GuardLine {
        level,
        says: says.to_owned(),
        mend: mend.map(str::to_owned),
    };
    vec![
        line(LineLevel::Warn, "Anybody may push.", Some("Ask for more.")),
        line(LineLevel::Ok, "No workflow.", None),
    ]
}

/// Returns the one line, as it is written, of the repository `name`, of which nothing was read for `why`, mended by `mend`.
fn not_known(name: &str, why: &str, mend: &str) -> Value {
    json!({
        "repository": name,
        "lines": [{
            "level": "not_known",
            "says": format!("What guards `{name}` is not known: {why}. This is no sign that all is well."),
            "mend": mend,
        }]
    })
}

/// `dev guards` gives each repository named, in the order named, by its lines, and one of which nothing was read by one that says so and why: a failure hides no other repository's lines, and is never left out.
///
/// Scenario: six repositories are named; of the first and the last something was read, the second is missing, the third is of a forge that refused the token, the fourth of one that limits the account until 1 January 2027, 10:00 UTC, the fifth of one that did not answer; and then one whose answer could not be read, beside one of which something was.
///
/// Expected behavior:
/// - exit 0, the part asked once for the six in their order, and `args` lists them;
/// - the result says when it was asked, and each repository's lines are as the part gave them, or the one below, at `not_known`, with its own mend, of which the first three name the variable of the token;
/// - one next action: `dev guards` of those of which nothing was read, in their order.
#[test]
fn each_repository_is_told_in_the_order_named_and_none_is_left_out() {
    let until = time("2027-01-01T10:00:00Z");
    let part = telling(vec![
        Ok(read()),
        Err(ForgeFailure::Missing),
        Err(ForgeFailure::Refused),
        Err(ForgeFailure::Limited { until }),
        Err(ForgeFailure::Unreachable),
        Ok(read()),
    ]);
    let named: Vec<String> = (1..=6).map(|n| format!("acme/r{n}")).collect();
    let told = |name: &str| {
        json!({"repository": name, "lines": [
            {"level": "warn", "says": "Anybody may push.", "mend": "Ask for more."},
            {"level": "ok", "says": "No workflow."},
        ]})
    };

    let (exit, said) = answered(&named.join(" "), &part);

    assert_eq!(exit, 0);
    assert_eq!(*part.asked.borrow(), std::slice::from_ref(&named));
    assert_eq!(said["args"], json!({"repositories": named}));
    assert_eq!(said["result"]["at"], "2027-01-01T09:00:00Z");
    assert_eq!(
        said["result"]["repositories"],
        json!([
            told("acme/r1"),
            not_known(
                "acme/r2",
                "GitHub does not show it to this command, or it holds no commit yet",
                "Name each repository as GitHub does, and set `FIRSTORDER_FORGE_TOKEN` to a token that may read its contents."
            ),
            not_known(
                "acme/r3",
                "GitHub refused the token",
                "Set `FIRSTORDER_FORGE_TOKEN` to a token that GitHub takes."
            ),
            not_known(
                "acme/r4",
                "GitHub takes no more questions from this command until 2027-01-01T10:00:00Z",
                "Ask again after 2027-01-01T10:00:00Z. Where `FIRSTORDER_FORGE_TOKEN` is not set, set it: GitHub takes far fewer questions with no token."
            ),
            not_known("acme/r5", "GitHub did not answer", "Ask again later."),
            told("acme/r6"),
        ])
    );
    assert_eq!(
        said["next_actions"],
        json!([{
            "command": "firstorder dev guards acme/r2 acme/r3 acme/r4 acme/r5",
            "description": "Ask again of the repositories of which nothing was read, once what their lines say is done.",
        }])
    );

    let odd = telling(vec![Err(ForgeFailure::Unreadable), Ok(read())]);
    let (exit, said) = answered("acme/r1 acme/r2", &odd);
    assert_eq!(exit, 0);
    assert_eq!(
        said["result"]["repositories"],
        json!([
            not_known(
                "acme/r1",
                "GitHub answered in a form that this program does not read",
                "Look at the repository's rulesets and at its workflows by hand."
            ),
            told("acme/r2"),
        ])
    );
}

/// Where something was read of each repository, there is nothing to run again, whatever its lines warn of: a warning is the team's own, and refuses nothing.
///
/// Scenario: one repository is named, whose lines warn.
///
/// Expected behavior:
/// - exit 0, with no error and no next action.
#[test]
fn a_warning_refuses_nothing_and_offers_nothing() {
    let (exit, said) = answered("acme/core", &telling(vec![Ok(read())]));

    assert_eq!((exit, &said["ok"]), (0, &json!(true)));
    assert!(next_lines(&said).is_empty(), "{said}");
}

/// Where nothing was read of any repository the line is refused, so that a caller that reads the exit status alone does not take it for an answer, and its details hold what the answer would have.
///
/// Scenario: two repositories are named, and of each nothing was read: missing and a forge that did not answer; missing and a refused token; missing twice; an unreadable answer and a missing one; and two unreadable answers.
///
/// Expected behavior:
/// - the first is refused `away`, with the reason `unread`, and offers the same line again; the three after it `usage`; and the last `bug`, none of which offers it;
/// - the fix of each is the mends of its lines, each said once, in their order;
/// - the details of each hold the time and each repository's line.
#[test]
fn a_line_of_which_nothing_was_read_is_refused() {
    use ForgeFailure::{Missing, Refused, Unreachable, Unreadable};

    let name_it = "Name each repository as GitHub does, and set `FIRSTORDER_FORGE_TOKEN` to a token that may read its contents.";
    let set_it = "Set `FIRSTORDER_FORGE_TOKEN` to a token that GitHub takes.";
    let look = "Look at the repository's rulesets and at its workflows by hand.";
    let again = Some("firstorder dev guards acme/one acme/two");
    for (failures, code, exit, fix, first) in [
        (
            [Missing, Unreachable],
            "away",
            7,
            format!("{name_it} Ask again later."),
            again,
        ),
        (
            [Missing, Refused],
            "usage",
            2,
            format!("{name_it} {set_it}"),
            None,
        ),
        ([Missing, Missing], "usage", 2, name_it.to_owned(), None),
        (
            [Unreadable, Missing],
            "usage",
            2,
            format!("{look} {name_it}"),
            None,
        ),
        ([Unreadable, Unreadable], "bug", 1, look.to_owned(), None),
    ] {
        let part = telling(failures.iter().cloned().map(Err).collect());

        let (status, said) = answered("acme/one acme/two", &part);

        let error = &said["error"];
        assert_eq!((status, &error["code"]), (exit, &json!(code)), "{said}");
        assert_eq!(said["fix"], json!(fix));
        let mut offers = next_lines(&said).into_iter();
        assert_eq!(offers.find(|line| line.contains("guards acme")), first);
        let details = &error["details"];
        assert_eq!(details["at"], "2027-01-01T09:00:00Z");
        let told = details["repositories"].as_array().unwrap();
        let named: Vec<_> = told.iter().map(|told| &told["repository"]).collect();
        assert_eq!(named, ["acme/one", "acme/two"]);
        let reason = (code == "away").then_some("unread");
        assert_eq!(error.get("reason").and_then(Value::as_str), reason);
    }
}

/// A line that names no repository is refused before the forge is asked, and a forge that cannot be asked is refused with its own refusal.
///
/// Scenario: `dev guards` is given no repository, one with no owner, one of three parts, and two of which one has no owner; then one repository, of a forge that cannot be asked, which refuses `bug`.
///
/// Expected behavior:
/// - each wrong line is refused `usage`, exit 2, with a fix that shows the form `owner/name`, and the forge was not asked;
/// - the forge that cannot be asked was asked once, and its refusal is the answer, `bug`, with the repository under `args`.
#[test]
fn a_line_that_names_no_repository_is_refused_before_the_forge_is_asked() {
    let part = Answering {
        answers: Err((Code::Bug, "The forge cannot be asked.")),
        asked: RefCell::default(),
    };

    for line in ["", "core", "acme/core/pulls", "acme/core core"] {
        let (exit, said) = answered(line, &part);
        assert_eq!(
            (exit, &said["error"]["code"]),
            (2, &json!("usage")),
            "{line}"
        );
        assert!(said["fix"].as_str().unwrap().contains("`owner/name`"));
    }
    assert!(part.asked.borrow().is_empty());

    let (exit, said) = answered("acme/core", &part);

    assert_eq!(said["error"]["code"], "bug");
    assert_eq!(exit, Code::Bug.exit());
    assert_eq!(said["args"], json!({"repositories": ["acme/core"]}));
    assert_eq!(part.asked.borrow().len(), 1);
}

/// The sentence of `dev guards` names the variable that the program reads, and says for whom the command is, whom a workflow may serve and what it means that a thing is not known.
///
/// Scenario: the list's entry of `dev guards` is read.
///
/// Expected behavior:
/// - it holds `FORGE_TOKEN_VARIABLE`, as code;
/// - it says that it is a tool of whoever sets firstorder up;
/// - it says that a workflow may hand something to an agent's branch, or to people who may not write to the repository;
/// - it says that what is not known could not be read, or was not judged, which is no sign that all is well.
#[test]
fn dev_guards_sentence_names_the_variable_that_the_program_reads() {
    let entry = COMMANDS.iter().find(|entry| entry.words == "dev guards");
    let says = entry.unwrap().says;

    assert!(says.contains(&format!("`{FORGE_TOKEN_VARIABLE}`")));
    assert!(says.contains("It is a tool of whoever sets firstorder up"));
    assert!(says.contains("It tells what each workflow would hand to an agent's branch, or to people who may not write to the repository."));
    assert!(says.contains("`not_known`: what decides it could not be read, or was not judged, which is no sign that all is well."));
}
