// SPDX-License-Identifier: Apache-2.0
//! The forge's app, as a line of `serve` names it: by its two flags together, for the engine alone, and never said back. What the secret's file and the client id may be is the host's to read, and its tests hold it, in `crates/hosts/firstorder/src/serve/engine/app/tests.rs`.

use std::cell::RefCell;
use std::path::PathBuf;

use firstorder_cli::testing::{Named, answered_json, describe_action, program, words};
use firstorder_cli::{AddressRead, Part, Program, Refused, Serve, Serving};
use serde_json::{Value, json};
use wire::{Code, Saying, Served};

use super::FRONT;

/// A line that runs the engine with no app.
const ENGINE: &str = "serve --part engine --order-signing-key order.pem";

/// The flag of the client secret, with its file.
const SECRET: &str = "--client-secret shared.txt";

/// The flag of the client id, with one.
const CLIENT: &str = "--app-client made-up-client";

/// A server that notes the app of each engine that it is asked to run, by its client id and its secret's file, and refuses `away`, so that the line that ran it is offered again.
#[derive(Default)]
struct Noting(RefCell<Vec<Option<(String, PathBuf)>>>);

impl Serve for Noting {
    fn serve(
        &self,
        serving: Serving,
        _: &mut dyn FnMut(&Saying) -> bool,
    ) -> Result<Served, Box<Refused>> {
        match serving.part {
            Part::Front {
                listen: _,
                metrics: _,
                signing_key: _,
                checking_key: _,
                delivery_secret: _,
                issuer: _,
                pool_issuers: _,
            } => {}
            Part::Engine {
                order_signing_key: _,
                app,
            } => {
                let told = app.map(|app| (app.client, app.secret));
                self.0.borrow_mut().push(told);
            }
        }
        Err(Refused::new(Code::Away, "It is away.", "Start it."))
    }
}

/// Runs `line` on a database that `FIRSTORDER_DATABASE` names, and returns the exit status, the answer, and the app of each engine that was run.
fn said(line: &str) -> (u8, Value, Vec<Option<(String, PathBuf)>>) {
    let serve = Noting::default();
    let program = Program {
        serve: &serve,
        database: &Named {
            variable: Some("postgresql://keeper@db.example/firstorder".into()),
            reading: AddressRead::Address,
        },
        ..program()
    };
    let (exit, answer) = answered_json(&program, &words(line), std::io::empty()).unwrap();
    (exit, answer, serve.0.into_inner())
}

/// The two flags of the forge's app are given together, or neither is, since an engine that is told one of them could ask the forge nothing by it.
///
/// Scenario: `serve` is told to run its engine with each of the two flags alone.
///
/// Expected behavior:
/// - each is refused `usage`, exit 2, and no engine is run: the answer, whole, names the flag that was given and the one that was not, says to give both or neither, has no `args`, offers `describe` alone, and holds no value anywhere.
#[test]
fn a_line_that_gives_one_of_the_apps_two_flags_alone_is_refused() {
    for (given, one, other) in [
        (SECRET, "--client-secret", "--app-client"),
        (CLIENT, "--app-client", "--client-secret"),
    ] {
        let line = format!("{ENGINE} {given}");

        let refused = json!({
            "ok": false,
            "command": "firstorder serve",
            "error": {
                "code": "usage",
                "class": "usage",
                "message": format!("This line gives `serve` `{one}` and no `{other}`, and it takes the two together or neither."),
                "retryable": false,
                "details": {"flags": [one, other]},
            },
            "fix": format!("Give `serve` both `{one}` and `{other}`, each with its value, or neither."),
            "next_actions": [describe_action()],
        });
        assert_eq!(said(&line), (2, refused, vec![]), "{line}");
    }
}

/// The two flags of the forge's app beside `--part front` are refused, so that what answers whoever calls never holds the client secret.
///
/// Scenario: `serve` is given `--part front` with its key and then the two, in each order.
///
/// Expected behavior:
/// - each is refused `usage`, exit 2, and no part is run: the answer, whole, names `--client-secret`, which the other stands together with, and `--part`, has no `args`, offers `describe` alone, and holds no value anywhere.
#[test]
fn the_forges_app_beside_the_front_is_refused() {
    let refused = json!({
        "ok": false,
        "command": "firstorder serve",
        "error": {
            "code": "usage",
            "class": "usage",
            "message": "This line gives `serve` `--client-secret` beside `--part front`, and it takes no `--client-secret` then.",
            "retryable": false,
            "details": {"flags": ["--client-secret", "--part"]},
        },
        "fix": "Give `serve` `--part front` with no `--client-secret`, or `--client-secret` with no `--part front`.",
        "next_actions": [describe_action()],
    });

    for line in [
        format!("{FRONT} {SECRET} {CLIENT}"),
        format!("{FRONT} {CLIENT} {SECRET}"),
    ] {
        assert_eq!(said(&line), (2, refused.clone(), vec![]), "{line}");
    }
}

/// The engine is told of the forge's app that its line names, and no line that the program writes says either value back: a secret may be given to the wrong flag, or in its file's place.
///
/// Scenario: `serve` runs its engine with neither flag, and with both, on a server that refuses each as away.
///
/// Expected behavior:
/// - the engine is told of no app, and then of the one, by its client id and the file of its secret;
/// - each answer's arguments are its part alone;
/// - the line to run again gives each flag that was given, with a placeholder in the place of its value;
/// - no answer holds either value.
#[test]
fn the_engine_is_told_of_the_forges_app_and_neither_value_is_said_back() {
    let lines = [ENGINE.to_owned(), format!("{ENGINE} {CLIENT} {SECRET}")];

    let said = lines.map(|line| said(&line));

    let told: Vec<_> = said.iter().map(|(_, _, told)| told.clone()).collect();
    let app = ("made-up-client".to_owned(), PathBuf::from("shared.txt"));
    assert_eq!(told, [vec![None], vec![Some(app)]]);
    let again = [
        "",
        " --client-secret <client_secret> --app-client <app_client>",
    ];
    for ((exit, answer, _), again) in said.iter().zip(again) {
        assert_eq!((*exit, &answer["error"]["code"]), (7, &json!("away")));
        assert_eq!(answer["args"], json!({"part": "engine"}));
        assert_eq!(
            answer["next_actions"][0]["command"],
            format!(
                "firstorder serve --part engine --order-signing-key <order_signing_key>{again}"
            )
        );
        for given in ["made-up-client", "shared.txt"] {
            assert!(!answer.to_string().contains(given), "{answer}");
        }
    }
}
