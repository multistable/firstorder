// SPDX-License-Identifier: Apache-2.0
//! Landing's rules in `dev cases`: pulls as read and changes made by hand, each with the answer that landing's page gives.

use serde_json::{Value, json};

use super::{SCHEMA, cases};

/// The latest commit of each open pull that [`open_pull`] writes.
const COMMIT: &str = "4b825dc642cb6eb9a060e54bf8d69288fbee4904";

/// Returns pull `number` of `repository` as read, open at [`COMMIT`], by the program on the main branch, in step with it and with nothing reported, changed by `changes`, in landing's words.
pub(super) fn open_pull(repository: &str, number: u32, changes: &Value) -> Value {
    let mut pull = json!({
        "pull": {"repository": repository, "number": number}, "state": "open",
        "author": {"bot": "firstorder"}, "draft": false, "fork": false, "base": "main", "main": "main",
        "behind": 0, "conflict": false, "latest": COMMIT, "statuses": [], "threads": [], "reviews": [],
    });
    for (key, value) in changes.as_object().unwrap() {
        pull[key] = value.clone();
    }
    pull
}

/// The policy's table in the cases of `landing.flaws`: `multistable/firstorder`, through a queue, and then `multistable/site`, directly.
pub(super) fn table() -> Value {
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
                    {"pull": at("elsewhere/tool", 1), "state": "merged", "statuses": []},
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
                    {"pull": at("multistable/firstorder", 1), "state": "merged", "statuses": []},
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

/// The cards that a pull is for answer a case made by hand, in the card lines of a pull's text, as landing's page says.
///
/// Scenario: `landing.cards` of a text that names `FO-12`, then `OPS-3`, then `FO-12` again on card lines, beside a line that holds a card's key among words; then of a text with no card line.
///
/// Expected behavior:
/// - the exit is 0;
/// - the first is answered `FO-12` and `OPS-3`, in that order, each once, and the second nothing;
/// - the committed schema admits the answer.
#[test]
fn the_cards_of_a_pull_answer_a_case_made_by_hand() {
    let lines = [
        json!({"rule": "landing.cards", "args": {"text": "Card: FO-12\nCard: OPS-3\nSee FO-4.\nCard: FO-12"}}),
        json!({"rule": "landing.cards", "args": {"text": "Mends the reminder."}}),
    ]
    .map(|line| line.to_string());

    let (exit, said) = cases(&(lines.join("\n") + "\n"));

    assert_eq!(exit, Some(0), "{said}");
    assert_eq!(
        said["result"],
        json!([
            {"rule": "landing.cards", "ok": ["FO-12", "OPS-3"]},
            {"rule": "landing.cards", "ok": []},
        ])
    );
    let schema: Value = serde_json::from_str(SCHEMA).unwrap();
    assert!(jsonschema::validator_for(&schema).unwrap().is_valid(&said));
}

/// When the landing of each change of `landing.verdict`'s cases began.
const BEGAN: &str = "2026-12-24T09:00:00Z";

/// An hour after [`BEGAN`].
pub(super) const AN_HOUR_IN: &str = "2026-12-24T10:00:00Z";

/// Returns the arguments of `landing.verdict` for the change whose pulls are `reads`, under a table that names `multistable/infrastructure`, applied by the statuses that begin `apply/`, then `multistable/firstorder`, each requiring `ci-ok`, where a tag requires `design` of `multistable/firstorder`; with the checks `checks`, its landing begun at [`BEGAN`], judged at `now`.
pub(super) fn judged(reads: &Value, checks: &Value, now: &str) -> Value {
    json!({
        "reads": reads,
        "unread": [],
        "repositories": [
            {"name": "multistable/infrastructure", "required": ["ci-ok"], "merge": "direct", "applied_by": "apply/"},
            {"name": "multistable/firstorder", "required": ["ci-ok"], "merge": "queue"},
        ],
        "program": "firstorder",
        "require": [{"status": "design", "repository": "multistable/firstorder", "before": "merge"}],
        "checks": checks,
        "began": BEGAN,
        "now": now,
    })
}

/// Returns pull `number` of `repository`, as its name is written.
fn at(repository: &str, number: u32) -> Value {
    json!({"repository": repository, "number": number})
}

/// Returns a run of `name` in `state`, finished before the landing began.
fn run(name: &str, state: &str) -> Value {
    json!({"name": name, "state": state, "at": "2026-12-24T08:00:00Z"})
}

/// Returns pull 2 of `multistable/firstorder`, open, whose `ci-ok` and `design` passed, with `more` runs after them, and whose files the forge listed whole: `src/lib.rs`, modified, which touches nothing.
fn core(more: &[Value]) -> Value {
    core_changing(more, "src/lib.rs")
}

/// Returns pull 2 of `multistable/firstorder` as [`core`] does, but changing the file at `path`.
fn core_changing(more: &[Value], path: &str) -> Value {
    let runs: Vec<Value> = [run("ci-ok", "passed"), run("design", "passed")]
        .into_iter()
        .chain(more.iter().cloned())
        .collect();
    let files = json!({"listed": [{"path": path, "edit": "modified", "patch": ""}], "whole": true});
    open_pull(
        "multistable/firstorder",
        2,
        &json!({"statuses": runs, "files": files}),
    )
}

/// Returns pull 7 of `multistable/infrastructure`, merged, with `runs` on its merge's commit.
fn infra(runs: &Value) -> Value {
    json!({"pull": at("multistable/infrastructure", 7), "state": "merged", "statuses": runs})
}

/// Returns hand-made cases of `landing.verdict` where the first repository not landed holds an open pull, each with its answer: a pull that may merge beside a status that failed and that nothing requires; a person's pull, whose files were not read, kept by a status that a tag requires, a person's merge, the sign-off that its unread files owe, and a check; a pull that changes a lockfile, kept by its sign-off; and a card with no pull. No case gives a sign-off, or a touch that a repository's file lifts: the case says neither.
fn open_cases() -> [(Value, Value); 4] {
    let pull = at("multistable/firstorder", 2);
    let applied = infra(&json!([run("apply/production", "passed")]));
    let ada = json!({"author": {"person": "ada"}, "statuses": [run("ci-ok", "passed")]});
    [
        (
            judged(
                &json!([core(&[run("lint", "failed")]), applied]),
                &json!([]),
                AN_HOUR_IN,
            ),
            json!({
                "verdict": "may_merge", "pull": pull, "latest": COMMIT,
                "unrequired": [{"pull": pull, "name": "lint"}],
            }),
        ),
        (
            judged(
                &json!([applied, open_pull("multistable/firstorder", 2, &ada)]),
                &json!(["signoff"]),
                AN_HOUR_IN,
            ),
            json!({
                "verdict": "waits",
                "kept": [
                    {"status": "waiting", "name": "design", "acts": "nobody", "pull": pull},
                    {"merges": "person", "pull": pull, "acts": "person"},
                    {"sign_off": [{"pull": pull, "files": "unlisted"}]},
                    {"check": "signoff"},
                ],
                "unrequired": [],
            }),
        ),
        (
            judged(
                &json!([applied, core_changing(&[], "Cargo.lock")]),
                &json!([]),
                AN_HOUR_IN,
            ),
            json!({
                "verdict": "waits",
                "kept": [{"sign_off": [{"pull": pull, "touch": "dependencies", "path": "Cargo.lock"}]}],
                "unrequired": [],
            }),
        ),
        (
            judged(&json!([]), &json!([]), AN_HOUR_IN),
            json!({"verdict": "waits", "kept": [{"flaw": "no_pull", "acts": "person"}], "unrequired": []}),
        ),
    ]
}

/// Returns hand-made cases of `landing.verdict` where each pull of the first repository not landed has merged, each with its answer: a merge whose apply failed in one status and runs in another; one whose apply never reported, three days in; and a change that ended merged.
fn applied_cases() -> [(Value, Value); 3] {
    let pull = at("multistable/infrastructure", 7);
    let failed =
        json!([run("apply/production", "failed"), {"name": "apply/staging", "state": "pending"}]);
    let merged =
        json!({"pull": at("multistable/firstorder", 2), "state": "merged", "statuses": []});
    [
        (
            judged(
                &json!([infra(&failed), core(&[])]),
                &json!(["signoff"]),
                AN_HOUR_IN,
            ),
            json!({
                "verdict": "waits",
                "kept": [
                    {"apply": "failed", "pull": pull, "name": "apply/production", "acts": "person"},
                    {"apply": "waiting", "pull": pull, "name": "apply/staging", "acts": "nobody"},
                    {"check": "signoff"},
                ],
                "unrequired": [],
            }),
        ),
        (
            judged(
                &json!([infra(&json!([run("ci-ok", "passed")])), core(&[])]),
                &json!([]),
                "2026-12-27T09:00:00Z",
            ),
            json!({
                "verdict": "ended", "how": "out_of_time",
                "kept": [{"apply": "unreported", "pull": pull, "beginning": "apply/", "acts": "nobody"}],
                "unrequired": [],
            }),
        ),
        (
            judged(
                &json!([infra(&json!([run("apply/production", "passed")])), merged]),
                &json!(["signoff"]),
                AN_HOUR_IN,
            ),
            json!({"verdict": "ended", "how": "merged", "unrequired": []}),
        ),
    ]
}

/// The verdict on a change answers a case made by hand, in landing's own words, as its page says.
///
/// Scenario: seven cases of `landing.verdict` go in on one input, as [`open_cases`] and then [`applied_cases`] write them, which between them give each verdict and each sort of thing that keeps a change, a sign-off among them.
///
/// Expected behavior:
/// - the exit is 0, and each case is answered, in its order, with the answer written beside it;
/// - the committed schema admits the answer.
#[test]
fn the_verdict_answers_a_case_made_by_hand() {
    let made: Vec<(Value, Value)> = open_cases().into_iter().chain(applied_cases()).collect();
    let lines: Vec<String> = made
        .iter()
        .map(|(args, _)| json!({"rule": "landing.verdict", "args": args}).to_string())
        .collect();
    let expected: Vec<Value> = made
        .iter()
        .map(|(_, answer)| json!({"rule": "landing.verdict", "ok": answer}))
        .collect();

    let (exit, said) = cases(&(lines.join("\n") + "\n"));

    assert_eq!(exit, Some(0), "{said}");
    assert_eq!(said["result"], json!(expected));
    let schema: Value = serde_json::from_str(SCHEMA).unwrap();
    assert!(jsonschema::validator_for(&schema).unwrap().is_valid(&said));
}
