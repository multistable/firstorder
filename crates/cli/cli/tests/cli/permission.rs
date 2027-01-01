// SPDX-License-Identifier: Apache-2.0
//! `permission list`: the published permissions, whole and cut, as a caller meets them. The stand-ins that run it refuse every call to a server, so each answer here is made without one.

use serde_json::{Value, json};

use firstorder_cli::testing::{answered_json, describe_action, next_lines, program, words};

/// The published list of the permissions, with what is said of each, as the repository holds it.
const PUBLISHED: &str = include_str!("../../../../../contracts/permissions.json");

/// Runs the words of `line`, parted by a space, and returns the exit status and the one line printed, parsed.
fn answered(line: &str) -> (u8, Value) {
    answered_json(&program(), &words(line), std::io::empty()).unwrap()
}

/// Returns each permission of the published list, in its order, as `permission list` lists it: its name, and then what the list says of it. How many there are is read from it too, so that a permission that comes or goes changes no number here.
fn published() -> Vec<Value> {
    let contract: Value = serde_json::from_str(PUBLISHED).unwrap();
    contract["x-permissions"]
        .as_object()
        .unwrap()
        .iter()
        .map(|(name, facts)| {
            json!({
                "permission": name,
                "personal": facts["personal"],
                "configuration": facts["configuration"],
                "by_relation": facts["by_relation"],
            })
        })
        .collect()
}

/// `permission list` lists every permission that the program publishes, in the published order, each with its three facts, and asks no server.
///
/// Scenario: `permission list` is run with nothing after it, by a program whose server refuses every call.
///
/// Expected behavior:
/// - it exits 0 as `firstorder permission list`, with no argument and nothing to run next;
/// - it lists the permissions of the committed list, `card.accept` among them, in its order, each with whether it is personal, of the configuration and given by a relation, as the committed list says, and nothing else;
/// - it says that it lists as many as there are, of as many, and was not cut, and holds no sentence on the rest.
#[test]
fn it_lists_every_published_permission_with_its_three_facts() {
    let all = published();
    let (exit, said) = answered("permission list");

    assert_eq!(exit, 0, "{said}");
    assert!(
        all.iter().any(|one| one["permission"] == "card.accept"),
        "{all:?}"
    );
    assert_eq!(
        said,
        json!({
            "ok": true,
            "command": "firstorder permission list",
            "result": {
                "items": all,
                "count": all.len(),
                "total": all.len(),
                "truncated": false,
            },
            "next_actions": [],
        })
    );
}

/// A list that `--limit` cuts holds as many permissions as it says, the first of them, and says how to see them all, by a line that lists them.
///
/// Scenario: `permission list` is run with `--limit` of 1, of one less than the number of the published permissions, and of that number; and the line that the first offers is run.
///
/// Expected behavior:
/// - with 1 and with one less than all, it lists that many, the first of the published list, says so of all, says that it was cut, says which `--limit` lists all and how many they are, and offers `permission list` with that limit alone;
/// - with the number of them all, it lists all, was not cut, says no sentence and offers nothing, and so does the line that the first offers;
/// - each prints the limit that its line gave.
#[test]
fn a_cut_list_holds_its_limit_and_says_how_to_see_the_rest() {
    let all = published();
    let total = all.len();

    for limit in [1, total - 1] {
        let (exit, said) = answered(&format!("permission list --limit {limit}"));

        assert_eq!(exit, 0, "{said}");
        assert_eq!(said["args"], json!({"limit": limit.to_string()}));
        assert_eq!(
            said["result"],
            json!({
                "items": all.iter().take(limit).collect::<Vec<_>>(),
                "count": limit,
                "total": total,
                "truncated": true,
                "guidance": format!("`--limit {total}` lists all {total}."),
            })
        );
        assert_eq!(
            next_lines(&said),
            [format!("firstorder permission list --limit {total}")],
            "{limit}"
        );
    }
    let (exit, whole) = answered(&format!("permission list --limit {total}"));

    assert_eq!(exit, 0, "{whole}");
    assert_eq!(whole["args"], json!({"limit": total.to_string()}));
    assert_eq!(
        whole["result"],
        json!({"items": all, "count": total, "total": total, "truncated": false})
    );
    assert_eq!(whole["next_actions"], json!([]));
}

/// `--limit` takes a whole number from 1 to 100, and any other value is refused before anything is listed.
///
/// Scenario: `permission list` is run with `--limit` of 100; then of 0, of 101, of `+5`, of `ten` and of a number past every whole number that the program holds.
///
/// Expected behavior:
/// - with 100 it exits 0;
/// - each other is refused `usage`, exit 2, with the flag and how its value is written in the details; the answer has no `args`, says how to write it, and offers `describe` alone.
#[test]
fn a_limit_is_a_whole_number_from_1_to_100() {
    let (exit, said) = answered("permission list --limit 100");
    assert_eq!(exit, 0, "{said}");

    for limit in ["0", "101", "+5", "ten", "99999999999999999999999"] {
        let (exit, said) = answered(&format!("permission list --limit {limit}"));

        assert_eq!(
            (exit, said),
            (
                2,
                json!({
                    "ok": false,
                    "command": "firstorder permission list",
                    "error": {
                        "code": "usage",
                        "class": "usage",
                        "message": "This line gives `--limit` a value that is not written `a whole number from 1 to 100`.",
                        "retryable": false,
                        "details": {
                            "argument": "--limit",
                            "written": "a whole number from 1 to 100",
                        },
                    },
                    "fix": "Give `permission list` each `--limit` written `a whole number from 1 to 100`.",
                    "next_actions": [describe_action()],
                })
            ),
            "{limit}"
        );
    }
}

/// What the command says of itself says that it lists what is published, and not what its caller holds.
///
/// Scenario: `permission list --help` is answered.
///
/// Expected behavior:
/// - its sentence says that it lists the permissions that the program publishes, and that it does not say which of them its caller holds;
/// - it reads, is met first by those of level 3, and takes `--limit` alone, which a line may leave out.
#[test]
fn it_says_that_it_lists_what_is_published_and_not_what_its_caller_holds() {
    let (exit, said) = answered("permission list --help");
    let command = &said["result"]["command"];
    let says = command["says"].as_str().unwrap();

    assert_eq!(exit, 0, "{said}");
    assert!(
        says.starts_with("List the permissions that the program publishes"),
        "{says}"
    );
    assert!(
        says.ends_with("it does not say which of them you hold."),
        "{says}"
    );
    assert_eq!(command["effect"], "reads");
    assert_eq!(command["level"], 3);
    let flags = command["flags"].as_array().unwrap();
    assert_eq!(flags.len(), 1, "{said}");
    assert_eq!(flags[0]["name"], "--limit");
    assert_eq!(flags[0]["required"], false);
    assert_eq!(flags[0]["written"], "a whole number from 1 to 100");
}
