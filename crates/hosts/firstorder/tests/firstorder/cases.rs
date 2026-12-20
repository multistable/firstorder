// SPDX-License-Identifier: Apache-2.0
//! `dev cases`, run as a feeder runs it: recorded cases on standard input, one envelope back.

use std::io::Write;
use std::process::{Command, Stdio};

use serde_json::{Value, json};

/// The schema of `dev cases`, as the repository holds it.
const SCHEMA: &str = include_str!("../../../../../contracts/dev-cases.json");

/// A diff of one text file. git 2.50 printed its ids, which [`each_case_is_answered_by_its_rule`] names, when the test was written.
const DIFF: &str = "diff --git a/greet.txt b/greet.txt\nindex 1111111..2222222 100644\n--- a/greet.txt\n+++ b/greet.txt\n@@ -1,3 +1,3 @@\n hello\n-world\n+there\n bye\n";

/// Runs `dev cases` with `input`, and returns its exit status and the one line that it printed, parsed.
fn cases(input: &str) -> (Option<i32>, Value) {
    let mut child = Command::new(env!("CARGO_BIN_EXE_firstorder"))
        .args(["dev", "cases"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(input.as_bytes())
        .unwrap();
    let output = child.wait_with_output().unwrap();
    let text = String::from_utf8(output.stdout).unwrap();
    assert_eq!(text.lines().count(), 1, "{text}");
    (output.status.code(), serde_json::from_str(&text).unwrap())
}

/// Each case is answered by the rule that it names, its values read as a case writes them.
///
/// Scenario: three cases of the patch ids: a diff as text, the same diff as base64, and a text with no diff.
///
/// Expected behavior:
/// - the first two are answered with the ids that git prints, under the type's name;
/// - the third with null;
/// - the exit is 0, and the committed schema admits the answer.
#[test]
fn each_case_is_answered_by_its_rule() {
    let as_text = json!({"rule": "diffs.patch_ids", "args": {"diff": DIFF}, "defaults": {}});
    let as_bytes =
        json!({"rule": "diffs.patch_ids", "args": {"diff": {"$base64": base64(DIFF.as_bytes())}}});
    let no_diff = json!({"rule": "diffs.patch_ids", "args": {"diff": "no diff\n"}});
    let ids = json!({
        "$type": "PatchIds",
        "stable": "2117090503f10a5ecb34d5d7096c40ae08ff187c",
        "verbatim": "fa3c5b615283e662c0ca597578540a133b891da1",
    });

    let (exit, said) = cases(&format!("{as_text}\n{as_bytes}\n{no_diff}\n"));

    assert_eq!(exit, Some(0));
    assert_eq!(
        said["result"],
        json!([
            {"rule": "diffs.patch_ids", "ok": ids},
            {"rule": "diffs.patch_ids", "ok": ids},
            {"rule": "diffs.patch_ids", "ok": null},
        ])
    );
    let schema: Value = serde_json::from_str(SCHEMA).unwrap();
    assert!(jsonschema::validator_for(&schema).unwrap().is_valid(&said));
}

/// A value kept apart is refused, since a line carries its values in place.
///
/// Scenario: a case of the patch ids whose diff is a reference to a stored value.
///
/// Expected behavior:
/// - the answer is the refusal `not_a_case`, which names the line, and the exit is 6.
#[test]
fn a_value_by_reference_is_refused() {
    let case = json!({"rule": "diffs.patch_ids", "args": {"diff": {"$value": "0a"}}});

    let (exit, said) = cases(&format!("{case}\n"));

    assert_eq!(exit, Some(6));
    assert_eq!(said["error"]["code"], json!("not_a_case"));
    assert_eq!(
        said["error"]["message"],
        json!("Line 1 holds `diff` by reference, where a line carries every value in place.")
    );
}

/// Bytes that are no UTF-8 reach the rule whole, through `$base64`.
///
/// Scenario: a diff whose added line holds the byte 0xE9 alone, which is no UTF-8, sent as base64. git 2.50 printed its ids when the test was written.
///
/// Expected behavior:
/// - it is answered with those ids, and the exit is 0.
#[test]
fn bytes_that_are_no_text_are_read_through_base64() {
    let diff = DIFF.replace("+there", "+th\u{0}re");
    let mut bytes = diff.into_bytes();
    let at = bytes.iter().position(|byte| *byte == 0).unwrap();
    bytes[at] = 0xE9;
    let case = json!({"rule": "diffs.patch_ids", "args": {"diff": {"$base64": base64(&bytes)}}});

    let (exit, said) = cases(&format!("{case}\n"));

    assert_eq!(exit, Some(0));
    assert_eq!(
        said["result"][0]["ok"],
        json!({
            "$type": "PatchIds",
            "stable": "9d5e20b227ea0b0f65b08a4e701a6941ac5febfb",
            "verbatim": "f601ced05240fbb84fc33eecd4819c8e3e855962",
        })
    );
}

/// A case whose values cannot be read is refused with what is wrong.
///
/// Scenario: a case whose base64 does not decode, and one whose `args` is no object.
///
/// Expected behavior:
/// - each is the refusal `not_a_case`, whose sentence names the line and what is wrong, and the exit is 6.
#[test]
fn values_that_cannot_be_read_are_refused() {
    let refused = [
        (
            json!({"rule": "diffs.patch_ids", "args": {"diff": {"$base64": "not base64!"}}}),
            "Line 1 gives `diff` as base64 that does not decode.",
        ),
        (
            json!({"rule": "diffs.patch_ids", "args": ["diff"]}),
            "Line 1 gives `args` as no object.",
        ),
    ];
    for (case, message) in refused {
        let (exit, said) = cases(&format!("{case}\n"));

        assert_eq!(exit, Some(6), "{case}");
        assert_eq!(said["error"]["code"], json!("not_a_case"), "{case}");
        assert_eq!(said["error"]["message"], json!(message), "{case}");
    }
}

/// Returns the actor or comment id `n`, as the published language writes it.
fn id(n: u64) -> String {
    format!("00000000-0000-0000-0000-{n:012}")
}

/// Returns what the agent's table reads of a gated card that the program holds, in a live turn, with its brief at `brief`, no sign-off, no close and no citation, reported by actor 3.
fn facts(brief: Option<u32>) -> Value {
    json!({
        "gate": "gated", "attempt": "live", "holder": {"who": "program"}, "brief": brief,
        "change_signoff": null, "closed_at": null, "cited": null, "reporter": id(3),
        "reopen_within_days": 14,
    })
}

/// Returns hand-made cases of the agent's table, each with its answer: a move that a row opens, a move that an owner's cited words allow, and every move out of intake of a gated card with no brief.
fn move_cases() -> [(Value, Value); 3] {
    let now = "2026-12-19T12:00:00Z";
    let mut cited = facts(Some(1));
    cited["cited"] = json!({"comment": id(30), "author": id(5), "by": "owner"});
    let refused = |code: &str| json!({"refused": code});
    [
        (
            json!({"from": "waiting_to_start", "to": "working", "now": now, "facts": facts(Some(1))}),
            json!({"allowed": {}}),
        ),
        (
            json!({"from": "waiting_for_yes", "to": "waiting_to_start", "now": now, "facts": cited}),
            json!({"allowed": {"cites": id(30)}}),
        ),
        (
            json!({"from": "intake", "now": now, "facts": facts(None)}),
            json!([
                ["waiting_for_yes", refused("no_brief")],
                ["waiting_to_start", refused("person_acceptance")],
                ["working", refused("before_acceptance")],
                ["needs_person", refused("before_acceptance")],
                ["awaiting_signoff", refused("platform_column")],
                ["landing", refused("before_acceptance")],
                ["done", refused("platform_column")],
                ["dropped", refused("person_column")],
            ]),
        ),
    ]
}

/// Returns hand-made cases of citations and of the round robin, each with its answer: a move into dropped takes a citation; the reporter's words accept nothing; a gated card entering waiting for a yes goes to the one engineer present; card 6, reassigned from the first of three, goes to the second, the first of the two others.
fn people_cases() -> [(Value, Value); 4] {
    let present = |n| json!({"actor": id(n), "presence": "present"});
    [
        (json!({"to": "dropped"}), json!(true)),
        (
            json!({
                "to": "waiting_to_start", "reporter": id(3), "brief_at": "2026-12-19T10:00:00Z",
                "cited": {"author": id(3), "by": "reporter", "at": "2026-12-19T11:00:00Z"},
            }),
            json!({"refused": "not_an_engineer"}),
        ),
        (
            json!({
                "entering": {"from": "intake", "to": "waiting_for_yes", "gate": "gated", "mover": null},
                "number": 7, "current": null,
                "engineers": [present(1), {"actor": id(2), "presence": "absent"}],
            }),
            json!({"engineer": id(1), "how": "round_robin"}),
        ),
        (
            json!({"engineers": [present(1), present(2), present(5)], "number": 6, "current": id(1)}),
            json!(id(2)),
        ),
    ]
}

/// Each of the board's six rules answers a case made by hand, in the program's own words, as the board's page says.
///
/// Scenario: seven cases go in on one input: `board.agent_move` twice, then `board.agent_moves`, `board.citable`, `board.citation`, `board.engineer_for` and `board.reassignee`, each as [`move_cases`] and [`people_cases`] write them.
///
/// Expected behavior:
/// - the exit is 0, and each case is answered, in its order, with the answer written beside it;
/// - the committed schema admits the answer.
#[test]
fn each_board_rule_answers_a_case_made_by_hand() {
    let rules = [
        "board.agent_move",
        "board.agent_move",
        "board.agent_moves",
        "board.citable",
        "board.citation",
        "board.engineer_for",
        "board.reassignee",
    ];
    let made: Vec<(Value, Value)> = move_cases().into_iter().chain(people_cases()).collect();
    let lines: Vec<String> = rules
        .iter()
        .zip(&made)
        .map(|(rule, (args, _))| json!({"rule": rule, "args": args}).to_string())
        .collect();
    let input = lines.join("\n") + "\n";
    let expected: Vec<Value> = rules
        .iter()
        .zip(&made)
        .map(|(rule, (_, answer))| json!({"rule": rule, "ok": answer}))
        .collect();

    let (exit, said) = cases(&input);

    assert_eq!(exit, Some(0));
    assert_eq!(said["result"], json!(expected));
    let schema: Value = serde_json::from_str(SCHEMA).unwrap();
    assert!(jsonschema::validator_for(&schema).unwrap().is_valid(&said));
}

/// Returns pull `number` of `repository` as read, open, by the program on the main branch, in step with it and with nothing reported, changed by `changes`, in landing's words.
fn open_pull(repository: &str, number: u32, changes: &Value) -> Value {
    let mut pull = json!({
        "pull": {"repository": repository, "number": number}, "state": "open",
        "author": {"bot": "firstorder"}, "draft": false, "fork": false, "base": "main", "main": "main",
        "behind": 0, "conflict": false, "statuses": [], "threads": [], "reviews": [],
    });
    for (key, value) in changes.as_object().unwrap() {
        pull[key] = value.clone();
    }
    pull
}

/// The policy's table in the cases of `landing.flaws`: `multistable/firstorder`, through a queue, and then `multistable/site`, directly.
fn table() -> Value {
    json!([
        {"name": "multistable/firstorder", "required": ["ci-ok"], "merge": "queue"},
        {"name": "multistable/site", "required": [], "merge": "direct"},
    ])
}

/// Returns hand-made cases of landing's two rules, each with its answer: a pull kept by each sort of status, in their order; a change with an unread pull, a draft and two pulls open in one repository; one with a pull in an unnamed repository and one with another base, a fork and another bot as its author; one with a pull closed beside a merged one; and a card with no pull. Every sort of flaw is written once.
fn landing_cases() -> [(&'static str, Value, Value); 5] {
    let site = |number: u32, changes: Value| open_pull("multistable/site", number, &changes);
    let at = |repository: &str, number: u32| json!({"repository": repository, "number": number});
    let ada = json!({"person": "ada"});
    let grace = json!({"person": "grace"});
    [
        (
            "landing.statuses",
            json!({
                "read": open_pull("multistable/firstorder", 3, &json!({
                    "behind": 25, "conflict": true,
                    "statuses": [{"name": "ci-ok", "state": "failed", "at": "2026-12-19T10:00:00Z"}, {"name": "lint", "state": "pending"}],
                    "threads": [{"by": grace}],
                    "reviews": [{"by": ada, "said": "changes_asked"}],
                })),
                "repository": {"name": "multistable/firstorder", "required": ["lint", "ci-ok"], "merge": "direct"},
            }),
            json!([
                {"status": "waiting", "name": "lint", "acts": "nobody"},
                {"status": "failed", "name": "ci-ok", "acts": "author"},
                {"status": "conflict", "acts": "author"},
                {"status": "behind", "by": 25, "acts": "author"},
                {"status": "thread", "by": grace, "acts": "opener"},
                {"status": "changes_asked", "by": ada, "acts": "author"},
            ]),
        ),
        (
            "landing.flaws",
            json!({
                "reads": [
                    site(5, json!({"draft": true})),
                    site(2, json!({})),
                    {"pull": at("elsewhere/tool", 1), "state": "merged"},
                ],
                "unread": [at("multistable/firstorder", 8)],
                "repositories": table(),
                "program": "firstorder",
            }),
            json!([
                {"flaw": "unread", "pull": at("multistable/firstorder", 8), "acts": "nobody"},
                {"flaw": "draft", "pull": at("multistable/site", 5), "acts": "person"},
                {"flaw": "several", "repository": "multistable/site", "pulls": [2, 5], "acts": "author"},
            ]),
        ),
        (
            "landing.flaws",
            json!({
                "reads": [
                    open_pull("elsewhere/tool", 1, &json!({})),
                    site(4, json!({"base": "next", "fork": true, "author": {"bot": "helper"}})),
                ],
                "unread": [],
                "repositories": table(),
                "program": "firstorder",
            }),
            json!([
                {"flaw": "unnamed", "pull": at("elsewhere/tool", 1), "acts": "person"},
                {"flaw": "other_base", "pull": at("multistable/site", 4), "acts": "person"},
                {"flaw": "fork", "pull": at("multistable/site", 4), "acts": "person"},
                {"flaw": "other_bot", "pull": at("multistable/site", 4), "acts": "person"},
            ]),
        ),
        (
            "landing.flaws",
            json!({
                "reads": [
                    {"pull": at("multistable/firstorder", 1), "state": "merged"},
                    {"pull": at("multistable/site", 2), "state": "closed"},
                ],
                "unread": [],
                "repositories": table(),
                "program": "firstorder",
            }),
            json!([{"flaw": "closed", "pull": at("multistable/site", 2), "acts": "person"}]),
        ),
        (
            "landing.flaws",
            json!({"reads": [], "unread": [], "repositories": [], "program": "firstorder"}),
            json!([{"flaw": "no_pull", "acts": "person"}]),
        ),
    ]
}

/// Each of landing's two rules answers a case made by hand, in landing's own words, as its page says.
///
/// Scenario: five cases go in on one input, as [`landing_cases`] writes them: `landing.statuses` of a pull kept by each sort of status, and `landing.flaws` four times, which between them give every sort of flaw.
///
/// Expected behavior:
/// - the exit is 0, and each case is answered, in its order, with the answer written beside it;
/// - the committed schema admits the answer.
#[test]
fn each_landing_rule_answers_a_case_made_by_hand() {
    let made = landing_cases();
    let lines: Vec<String> = made
        .iter()
        .map(|(rule, args, _)| json!({"rule": rule, "args": args}).to_string())
        .collect();
    let expected: Vec<Value> = made
        .iter()
        .map(|(rule, _, answer)| json!({"rule": rule, "ok": answer}))
        .collect();

    let (exit, said) = cases(&(lines.join("\n") + "\n"));

    assert_eq!(exit, Some(0), "{said}");
    assert_eq!(said["result"], json!(expected));
    let schema: Value = serde_json::from_str(SCHEMA).unwrap();
    assert!(jsonschema::validator_for(&schema).unwrap().is_valid(&said));
}

/// A case of either context whose arguments its rule cannot read is refused, and so is a case of landing's whose pull is not open, or that names one pull twice; each refusal names the line and what is wrong.
///
/// Scenario: `board.citable` with a key that it does not know; `landing.flaws` with a review that says `commented`; `landing.statuses` with a run whose time is written as `finished_at`; `landing.statuses` of a merged pull; `landing.flaws` with pull 3 read twice; and `landing.flaws` with pull 3 read and unread.
///
/// Expected behavior:
/// - each is the refusal `not_a_case`, and the exit is 6;
/// - the first three say that the rule cannot read the arguments, naming the value or the key;
/// - the fourth says that the pull is not open, and the last two that the change names pull 3 twice.
#[test]
fn a_case_that_a_rule_cannot_read_is_refused() {
    let three = || open_pull("multistable/site", 3, &json!({}));
    let flaws = |reads: Value, unread: Value| {
        json!({"rule": "landing.flaws", "args": {
            "reads": reads, "unread": unread, "repositories": table(), "program": "firstorder",
        }})
    };
    let repository = json!({"name": "multistable/site", "required": ["ci-ok"], "merge": "direct"});
    let cannot = "Line 1 gives `args` that the rule cannot read: ";
    let twice =
        "Line 1 names the pull multistable/site#3 twice, and a change's pulls are distinct.";
    let refused = [
        (
            json!({"rule": "board.citable", "args": {"to": "dropped", "planted": true}}),
            "`planted`",
        ),
        (
            flaws(
                json!([open_pull(
                    "multistable/site",
                    3,
                    &json!({"reviews": [{"by": {"person": "ada"}, "said": "commented"}]})
                )]),
                json!([]),
            ),
            "`commented`",
        ),
        (
            json!({"rule": "landing.statuses", "args": {
                "read": open_pull("multistable/site", 3, &json!({"statuses": [{"name": "ci-ok", "state": "failed", "finished_at": "2026-12-19T10:00:00Z"}]})),
                "repository": repository,
            }}),
            "`finished_at`",
        ),
    ];
    let whole = [
        (
            json!({"rule": "landing.statuses", "args": {
                "read": {"pull": {"repository": "multistable/site", "number": 3}, "state": "merged"},
                "repository": repository,
            }}),
            "Line 1 gives a pull, multistable/site#3, that is not open, and only an open pull is kept from merging.",
        ),
        (flaws(json!([three(), three()]), json!([])), twice),
        (
            flaws(
                json!([three()]),
                json!([{"repository": "multistable/site", "number": 3}]),
            ),
            twice,
        ),
    ];

    for (case, naming) in refused {
        let (exit, said) = cases(&format!("{case}\n"));

        let message = said["error"]["message"].as_str().unwrap();
        assert_eq!(exit, Some(6), "{case}");
        assert_eq!(said["error"]["code"], json!("not_a_case"), "{case}");
        assert!(
            message.starts_with(cannot) && message.contains(naming),
            "{message}"
        );
    }
    for (case, message) in whole {
        let (exit, said) = cases(&format!("{case}\n"));

        assert_eq!(exit, Some(6), "{case}");
        assert_eq!(said["error"]["code"], json!("not_a_case"), "{case}");
        assert_eq!(said["error"]["message"], json!(message), "{case}");
    }
}

/// Returns `text` in standard base64, with its padding: three bytes to four letters.
fn base64(text: &[u8]) -> String {
    const LETTERS: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::new();
    for chunk in text.chunks(3) {
        let bits = chunk.iter().enumerate().fold(0_u32, |bits, (at, byte)| {
            bits | u32::from(*byte) << (16 - 8 * at)
        });
        for at in 0..4 {
            let letter = if at <= chunk.len() {
                char::from(LETTERS[usize::try_from(bits >> (18 - 6 * at) & 63).unwrap()])
            } else {
                '='
            };
            out.push(letter);
        }
    }
    out
}
