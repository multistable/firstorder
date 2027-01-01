// SPDX-License-Identifier: Apache-2.0
//! `pool run` as the command line reads its words, and hands on what its part says and answers. What that part runs is held by the program's own tests, in `crates/hosts/firstorder/`.

use std::cell::RefCell;
use std::path::Path;

use firstorder_cli::testing::{self, answered_json, describe_action, program, words};
use firstorder_cli::{Program, Refused, RunPool, Running};
use serde_json::{Value, json};
use wire::{Code, PoolRan, RunnerEnd, Sample, Saying};

/// A line of `pool run` that gives each of its flags.
const LINE: &str = "pool run --organisation acme --pool large --namespace acme-sessions --pool-token pool-token --order-key order-key.pem --sessions sessions.json";

/// A cluster that says the line that its runner registered and answers that it retired, or refuses with a code, and keeps what it was asked to run, each part as a text.
#[derive(Default)]
struct Notes {
    /// The code that it refuses with, where it refuses.
    refuses: Option<Code>,
    /// What it was asked to run, in order: the organisation, the pool, the namespace, and the files of the token, of the key and of the sessions' values.
    asked: RefCell<Vec<[String; 6]>>,
}

impl RunPool for Notes {
    fn run(
        &self,
        running: Running,
        saying: &mut dyn FnMut(&Saying) -> bool,
    ) -> Result<PoolRan, Box<Refused>> {
        let path = |path: &Path| path.to_str().unwrap().to_owned();
        self.asked.borrow_mut().push([
            running.organisation.to_string(),
            running.pool.to_string(),
            running.namespace.clone(),
            path(&running.pool_token),
            path(&running.order_key),
            path(&running.sessions),
        ]);
        if let Some(code) = self.refuses {
            return Err(Refused::new(code, "Another took it.", "Look."));
        }
        assert!(saying(Saying::samples().last().unwrap()));
        Ok(PoolRan {
            ended: RunnerEnd::Retired,
        })
    }
}

/// Runs the words of `line`, parted by a space, with `notes` as the cluster, and returns the exit status and the lines printed.
fn answered(line: &str, notes: &Notes) -> (u8, Vec<Value>) {
    let program = Program {
        pool: notes,
        ..program()
    };
    let (exit, printed) = testing::answered(&program, line, std::io::empty()).unwrap();
    let lines = printed.lines().map(serde_json::from_str);
    (exit, lines.collect::<Result<_, _>>().unwrap())
}

/// `pool run` hands its part what the line says, writes the line that the part says and then its answer, and says neither the file of the token nor that of the key back.
///
/// Scenario: a line that gives each of the six flags is run on a cluster whose runner registers and then retires.
///
/// Expected behavior:
/// - the part is asked once, for the organisation, the pool, the namespace and the three files that the line gives;
/// - it exits 0, with the line that the runner registered, and then the answer, which says that it `retired`;
/// - the answer's arguments are the organisation, the pool, the namespace and the file of the sessions' values, and no other.
#[test]
fn pool_run_says_that_it_registered_and_then_answers_how_it_ended() {
    let notes = Notes::default();

    let (exit, lines) = answered(LINE, &notes);

    let asked = [
        "acme",
        "large",
        "acme-sessions",
        "pool-token",
        "order-key.pem",
        "sessions.json",
    ];
    assert_eq!(*notes.asked.borrow(), [asked.map(str::to_owned)]);
    assert_eq!(exit, 0, "{lines:?}");
    assert_eq!(
        lines,
        [
            json!({
                "said": "registered",
                "organisation": "acme",
                "pool": "default",
                "namespace": "acme-default-sessions",
                "runner": "7f9c2b1e-4a53-4d0e-9c1b-2f6a8d3e5b70",
            }),
            json!({
                "ok": true,
                "command": "firstorder pool run",
                "args": {
                    "organisation": "acme",
                    "pool": "large",
                    "namespace": "acme-sessions",
                    "sessions": "sessions.json",
                },
                "result": {"ended": "retired"},
                "next_actions": [],
            }),
        ]
    );
}

/// A line that lacks a flag, or whose id or namespace is not written as one, is refused before the part is asked, and the refusal names the flag and never says its value.
///
/// Scenario: a whole line is run without each of its six flags in turn, and the word after it; then with an organisation's id in capitals, a pool's id that ends in a hyphen, and a namespace of 64 letters, one that opens with a hyphen and one that holds a dot.
///
/// Expected behavior:
/// - each is refused `usage`, exit 2, in one line whose message names the flag;
/// - no answer holds a value that was not written as its flag's;
/// - the part is never asked.
#[test]
fn a_line_that_pool_run_does_not_take_names_what_is_wrong_before_anything_runs() {
    let notes = Notes::default();
    let long = "n".repeat(64);
    let flags = [
        "--organisation",
        "--pool",
        "--namespace",
        "--pool-token",
        "--order-key",
        "--sessions",
    ];
    let mut runs: Vec<(String, &str, &str)> = Vec::new();
    for flag in flags {
        let (before, after) = LINE.split_once(&format!(" {flag} ")).unwrap();
        let rest = after.split_once(' ').map_or("", |(_, rest)| rest);
        runs.push((format!("{before} {rest}").trim().to_owned(), flag, ""));
    }
    for (flag, good, bad) in [
        ("--organisation", "acme", "ACME"),
        ("--pool", "large", "large-"),
        ("--namespace", "acme-sessions", long.as_str()),
        ("--namespace", "acme-sessions", "-acme"),
        ("--namespace", "acme-sessions", "acme.sessions"),
    ] {
        let line = LINE.replace(&format!("{flag} {good}"), &format!("{flag} {bad}"));
        runs.push((line, flag, bad));
    }

    for (line, flag, bad) in &runs {
        let (exit, lines) = answered(line, &notes);

        let [said] = lines.as_slice() else {
            panic!("one line: {lines:?}");
        };
        assert_eq!(
            (exit, &said["error"]["code"]),
            (2, &json!("usage")),
            "{line}"
        );
        let told = said["error"]["message"].as_str().unwrap();
        assert!(told.contains(&format!("`{flag}`")), "{line}: {told}");
        assert!(bad.is_empty() || !said.to_string().contains(bad), "{said}");
    }
    assert_eq!(*notes.asked.borrow(), Vec::<[String; 6]>::new());
}

/// A line that proves its pool by a token of its cluster's is refused for that, in words that say what to give in its place, and not for the pool's token that it lacks.
///
/// Scenario: a whole line gives `--identity-token` in the place of `--pool-token`; and then both.
///
/// Expected behavior:
/// - each is refused `usage`, exit 2, and its details name `--identity-token`;
/// - the message says that the program takes no token that a cluster issues yet, and the fix names `--pool-token` and the two values of the chart;
/// - no answer says the file's name back, and the part is never asked.
#[test]
fn a_token_that_a_cluster_issues_is_refused_with_what_to_give_in_its_place() {
    let notes = Notes::default();
    let identity = LINE.replace("--pool-token pool-token", "--identity-token cluster-token");
    let both = format!("{LINE} --identity-token cluster-token");

    for line in [identity, both] {
        let program = Program {
            pool: &notes,
            ..program()
        };
        let (exit, said) = answered_json(&program, &words(&line), std::io::empty()).unwrap();

        assert_eq!(
            (exit, &said["error"]["code"]),
            (2, &json!("usage")),
            "{said}"
        );
        let argument = &said["error"]["details"]["argument"];
        assert_eq!(argument, &json!("--identity-token"), "{said}");
        assert_eq!(
            said["error"]["message"],
            json!("This program takes no token that a cluster issues yet.")
        );
        let fix = said["fix"].as_str().unwrap();
        for named in ["`--pool-token`", "`identity.token`", "`identity.workload`"] {
            assert!(fix.contains(named), "{fix}");
        }
        assert!(!said.to_string().contains("cluster-token"), "{said}");
    }
    assert_eq!(*notes.asked.borrow(), Vec::<[String; 6]>::new());
}

/// What the part refuses is answered as it came, and the line that is offered to run again leaves the two files of secrets for the caller to fill.
///
/// Scenario: a whole line is run on a cluster whose runner another took the place of.
///
/// Expected behavior:
/// - it is refused `replaced`, exit 4, with the part's fix, and offers `describe` and not the same line again, which would take the place back;
/// - on a server that is away, it is refused `away`, exit 7, and offers the same line first, with `<pool_token>` and `<order_key>` in the places of the two files.
#[test]
fn a_refusal_of_pool_run_offers_its_line_again_where_that_may_mend_it() {
    let refused = |code| {
        let notes = Notes {
            refuses: Some(code),
            ..Notes::default()
        };
        let (exit, mut lines) = answered(LINE, &notes);
        (exit, lines.pop().unwrap())
    };

    let (exit, said) = refused(Code::Replaced);

    assert_eq!((exit, &said["error"]["code"]), (4, &json!("replaced")));
    assert_eq!(said["fix"], json!("Look."));
    assert_eq!(said["next_actions"], json!([describe_action()]));

    let (exit, said) = refused(Code::Away);

    assert_eq!((exit, &said["error"]["code"]), (7, &json!("away")));
    assert_eq!(
        said["next_actions"][0]["command"],
        json!(
            "firstorder pool run --organisation acme --pool large --namespace acme-sessions --pool-token <pool_token> --order-key <order_key> --sessions sessions.json"
        )
    );
    assert_eq!(said["next_actions"][1], describe_action());
}
