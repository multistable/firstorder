// SPDX-License-Identifier: Apache-2.0
//! The issuers of pools, as a line of `serve` names them: by one flag, given once for each, for the front alone, and never said back. What such an issuer may be is the host's to read, and its tests hold it, in `crates/hosts/firstorder/tests/firstorder/serve/sign_in.rs`.

use std::cell::RefCell;

use firstorder_cli::testing::{Named, answered_json, describe_action, program, words};
use firstorder_cli::{AddressRead, Part, Program, Refused, Serve, Serving};
use serde_json::{Value, json};
use wire::{Code, Saying, Served};

use super::FRONT;

/// A server that notes the issuers of pools of each front that it is asked to run, and refuses `away`, so that the line that ran it is offered again.
#[derive(Default)]
struct Noting(RefCell<Vec<Vec<String>>>);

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
                pool_issuers,
            } => self.0.borrow_mut().push(pool_issuers),
            Part::Engine {
                order_signing_key: _,
                app: _,
            } => {}
        }
        Err(Refused::new(Code::Away, "It is away.", "Start it."))
    }
}

/// Runs `line` on a database that `FIRSTORDER_DATABASE` names, and returns the exit status, the answer, and the issuers of pools of each front that was run.
fn said(line: &str) -> (u8, Value, Vec<Vec<String>>) {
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

/// The front is told of each issuer of pools that its line names, in their order, and no line that the program writes says one back, since each may be a database's address with its password, given to the wrong flag.
///
/// Scenario: `serve` runs its front with no `--pool-issuer`, with one, and with two of them apart from each other, on a server that refuses each as away.
///
/// Expected behavior:
/// - the front is told of none, of the one, and of the two in the order in which they were given;
/// - each answer's arguments are its part and the address to listen on, and no more;
/// - the line to run again gives the flag once for each, with a placeholder in the place of each value, numbered in their order;
/// - no answer holds a value.
#[test]
fn each_issuer_of_pools_is_given_once_and_never_said_back() {
    let one = "--pool-issuer https://one.example";
    let two = "--pool-issuer https://two.example";
    let lines = [
        FRONT.to_owned(),
        format!("{FRONT} {one}"),
        format!("serve {two} --part front {one} --signing-key key.pem"),
    ];

    let said = lines.map(|line| said(&line));

    let told: Vec<_> = said.iter().map(|(_, _, told)| told.clone()).collect();
    let [first, second] = ["https://one.example", "https://two.example"].map(str::to_owned);
    assert_eq!(
        told,
        [
            vec![vec![]],
            vec![vec![first.clone()]],
            vec![vec![second, first]]
        ]
    );
    let again = [
        "",
        " --pool-issuer <pool_issuer_1>",
        " --pool-issuer <pool_issuer_1> --pool-issuer <pool_issuer_2>",
    ];
    for ((exit, answer, _), again) in said.iter().zip(again) {
        assert_eq!((*exit, &answer["error"]["code"]), (7, &json!("away")));
        let args = json!({"part": "front", "listen": "127.0.0.1:7171"});
        assert_eq!(answer["args"], args);
        let next = &answer["next_actions"][0];
        assert_eq!(
            next["command"],
            format!("firstorder serve --part front --signing-key <signing_key>{again}")
        );
        let named = next["params"].as_object().unwrap().len();
        assert_eq!(named, 1 + again.matches("--pool-issuer").count());
        assert!(!answer.to_string().contains(".example"), "{answer}");
    }
}

/// The issuers of pools beside `--part engine` are refused, since no pool calls the engine.
///
/// Scenario: `serve` is given `--part engine` with its key and one `--pool-issuer`.
///
/// Expected behavior:
/// - it is refused `usage`, exit 2, before the server is asked to serve: the answer, whole, names `--pool-issuer` and `--part`, has no `args`, offers `describe` alone, and holds no value of the line's.
#[test]
fn an_issuer_of_pools_beside_the_engine_is_refused() {
    let line = "serve --part engine --order-signing-key key.pem --pool-issuer https://one.example";

    let refused = json!({
        "ok": false,
        "command": "firstorder serve",
        "error": {
            "code": "usage",
            "class": "usage",
            "message": "This line gives `serve` `--pool-issuer` beside `--part engine`, and it takes no `--pool-issuer` then.",
            "retryable": false,
            "details": {"flags": ["--pool-issuer", "--part"]},
        },
        "fix": "Give `serve` `--part engine` with no `--pool-issuer`, or `--pool-issuer` with no `--part engine`.",
        "next_actions": [describe_action()],
    });
    assert_eq!(said(line), (2, refused, vec![]));
}
