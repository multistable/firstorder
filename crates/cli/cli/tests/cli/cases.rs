// SPDX-License-Identifier: Apache-2.0
//! `dev cases`: the answers to recorded cases, with rules that stand in for the program's.

use firstorder_cli::{Judgements, Ruled, Rules, run};
use serde_json::{Value, json};
use wire::policy::{Policy, Problem};
use wire::{Outcome, Raised};

/// Rules that stand in for the program's: `echo` answers its case's `value`, `refuses` raises, and no other rule exists.
struct StandIn;

impl Rules for StandIn {
    fn answer(&self, rule: &str, case: &Value) -> Ruled {
        match rule {
            "echo" => case.get("value").map_or_else(
                || Ruled::Unreadable("gives no value.".to_owned()),
                |value| Ruled::Outcome(Outcome::Ok(value.clone())),
            ),
            "refuses" => Ruled::Outcome(Outcome::Raised(Raised {
                error: "Refused".to_owned(),
                message: "no".to_owned(),
            })),
            _ => Ruled::NoSuchRule,
        }
    }
}

/// Judgements that `dev cases` never asks.
struct NoJudgements;

impl Judgements for NoJudgements {
    fn judge(&self, _: &Policy) -> Vec<Problem> {
        Vec::new()
    }
}

/// Runs `dev cases` with `input`, and returns its exit status and the one line that it printed, parsed.
fn answered(input: &str) -> (u8, Value) {
    let mut output = Vec::new();
    let words = ["dev".into(), "cases".into()];
    let exit = run(
        &words,
        "1.2.3",
        &StandIn,
        &NoJudgements,
        input.as_bytes(),
        &mut output,
    )
    .unwrap();
    let text = String::from_utf8(output).unwrap();
    assert_eq!(text.lines().count(), 1, "{text}");
    (exit, serde_json::from_str(&text).unwrap())
}

/// Every case is answered in its own keys, in the order of the lines.
///
/// Scenario: one case that a rule answers, and one that a rule raises on.
///
/// Expected behavior:
/// - the result holds the rule and `ok` with the answer, then the rule and `raised` with the error and its sentence;
/// - the exit is 0, and what can be run next is `describe`.
#[test]
fn each_case_is_answered_in_its_own_keys_and_order() {
    let (exit, said) =
        answered("{\"rule\":\"echo\",\"value\":[1,\"a\"]}\n{\"rule\":\"refuses\"}\n");

    assert_eq!(exit, 0);
    assert_eq!(said["ok"], json!(true));
    assert_eq!(said["command"], json!("firstorder dev cases"));
    assert_eq!(
        said["result"],
        json!([
            {"rule": "echo", "ok": [1, "a"]},
            {"rule": "refuses", "raised": {"error": "Refused", "message": "no"}},
        ])
    );
    assert_eq!(
        said["next_actions"][0]["command"],
        json!("firstorder describe")
    );
}

/// No input is answered with no answers.
///
/// Scenario: no line is given.
///
/// Expected behavior:
/// - the result is an empty list, and the exit is 0.
#[test]
fn no_input_is_answered_with_no_answers() {
    let (exit, said) = answered("");

    assert_eq!(exit, 0);
    assert_eq!(said["result"], json!([]));
}

/// A line that cannot be answered refuses the whole input.
///
/// Scenario: an answered case, then each of four lines that cannot be answered, then another case.
///
/// Expected behavior:
/// - the answer is a refusal with no result, its code, the line's number in its sentence, and `describe` to run next;
/// - the exit is 6.
#[test]
fn a_line_that_cannot_be_answered_refuses_the_whole_input() {
    let refused = [
        ("not json", "not_a_case", "Line 2 is no JSON."),
        ("{\"value\":1}", "not_a_case", "Line 2 names no rule."),
        (
            "{\"rule\":\"echo\"}",
            "not_a_case",
            "Line 2 gives no value.",
        ),
        (
            "{\"rule\":\"other\"}",
            "unknown_rule",
            "Line 2 names the rule `other`, which this program does not know.",
        ),
    ];
    for (line, code, message) in refused {
        let input = format!(
            "{{\"rule\":\"echo\",\"value\":1}}\n{line}\n{{\"rule\":\"echo\",\"value\":2}}\n"
        );

        let (exit, said) = answered(&input);

        assert_eq!(exit, 6, "{line}");
        assert_eq!(said["ok"], json!(false), "{line}");
        assert_eq!(said.get("result"), None, "{line}");
        assert_eq!(said["error"]["code"], json!(code), "{line}");
        assert_eq!(said["error"]["message"], json!(message), "{line}");
        assert_eq!(
            said["next_actions"][0]["command"],
            json!("firstorder describe"),
            "{line}"
        );
    }
}
