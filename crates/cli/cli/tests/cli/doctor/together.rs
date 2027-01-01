// SPDX-License-Identifier: Apache-2.0
//! The checks of `doctor` together: each is made and told whatever another found, and a line may ask for one alone.

use client::testing::Answering;
use firstorder_cli::testing::next_lines;
use serde_json::{Value, json};
use wire::access::CallerView;
use wire::{Code, Sample};

use super::asked::{Answer, HERE, answered, readiness, refuses, silence, takes_for};

/// Returns each check that `said` tells, by its name and by the level of each of its lines.
fn told(said: &Value) -> Vec<Value> {
    let found = said
        .get("result")
        .unwrap_or_else(|| &said["error"]["details"]);
    let checks = found["checks"].as_array().unwrap();
    checks
        .iter()
        .map(|check| {
            let lines = check["lines"].as_array().unwrap().iter();
            let levels: Vec<&Value> = lines.map(|line| &line["level"]).collect();
            json!([check["name"], levels])
        })
        .collect()
}

/// Each check is made and told, whatever another found: a fault of one hides no line of the other, and none is taken for the other's.
///
/// Scenario: `doctor` runs against a server that is ready and knows its caller; one that does not reach its database and refuses `busy`; one that is ready and takes the credential for nobody's; one that lacks its database and still knows its caller; and where nothing answers.
///
/// Expected behavior:
/// - each asks both, the server's readiness and then who the caller is, and tells both checks, in that order, each at its own level;
/// - the first exits 0, and each other 6 `not_well`, whose message names the checks at fault alone.
#[test]
fn a_fault_of_one_check_hides_no_line_of_another() {
    let ada = || takes_for(&CallerView::sample());
    let cases: [(Answer, Answer, [&str; 2], Value); 5] = [
        (Ok(readiness(200)), Ok(ada()), ["ok", "ok"], Value::Null),
        (
            Ok(readiness(503)),
            Ok(refuses(Code::Busy)),
            ["fail", "not_known"],
            json!("A fault was found in `server`."),
        ),
        (
            Ok(readiness(200)),
            Ok(refuses(Code::NotSignedIn)),
            ["ok", "fail"],
            json!("A fault was found in `credential`."),
        ),
        (
            Ok(readiness(503)),
            Ok(ada()),
            ["fail", "ok"],
            json!("A fault was found in `server`."),
        ),
        (
            silence(),
            silence(),
            ["fail", "not_known"],
            json!("A fault was found in `server`."),
        ),
    ];

    for (ready, caller, [server, credential], message) in cases {
        let transport = Answering::new(vec![ready, caller]).at(HERE);

        let (exit, said) = answered("doctor", &transport);

        assert_eq!(
            told(&said),
            [
                json!(["server", [server]]),
                json!(["credential", [credential]])
            ],
            "{said}"
        );
        let expected = if message.is_null() { 0 } else { 6 };
        assert_eq!((exit, &said["error"]["message"]), (expected, &message));
        assert_eq!(transport.calls(), [json!("ready"), json!("caller")]);
    }
}

/// What to do about each line is said once, in the order of the checks, and a command that mends one is offered alone.
///
/// Scenario: `doctor` runs where nothing answers, at an address of this machine.
///
/// Expected behavior:
/// - its fix is that of the server's line and then that of the credential's;
/// - it offers `up`, and nothing else.
#[test]
fn a_refusal_says_what_to_do_about_each_line() {
    let server = Answering::new(vec![silence(), silence()]).at(HERE);

    let (_, said) = answered("doctor", &server);

    assert_eq!(
        said["fix"],
        json!(
            "Run `firstorder up` in a git repository on this machine, and leave it running. Ask again once it answers."
        )
    );
    assert_eq!(next_lines(&said), ["firstorder up"]);
}

/// Where no server is named, `doctor` answers as any command does, by the client's own refusal: it tells no line, and does not say to try again what would be refused again.
///
/// Scenario: `doctor`, and then `doctor --check credential`, runs where the client finds no server to call, and refuses `not_signed_in` itself.
///
/// Expected behavior:
/// - each exits 5 by that refusal, whole, with its sentence and its fix, and no details;
/// - each offers `describe` alone, and makes no call.
#[test]
fn where_no_server_is_named_the_clients_refusal_is_the_answer() {
    for line in ["doctor", "doctor --check credential"] {
        let server = Answering::new(Vec::new());

        let (exit, said) = answered(line, &server);

        assert_eq!(exit, 5, "{said}");
        assert_eq!(
            said["error"],
            json!({
                "code": "not_signed_in",
                "class": "unauthenticated",
                "message": "No server is named.",
                "retryable": false,
            })
        );
        assert_eq!(said["fix"], json!("Name a server."));
        assert_eq!(next_lines(&said), ["firstorder describe"]);
        assert_eq!(server.calls(), Vec::<Value>::new());
    }
}

/// A check that `doctor` does not make is refused before anything is asked, with the names of those that it does.
///
/// Scenario: `doctor --check weather` runs; and `doctor --help` is answered.
///
/// Expected behavior:
/// - the first exits 2 `usage`, whose details list the names of the checks, and no server is called;
/// - the second says that it reads, is met by everyone, and takes one flag, of those names.
#[test]
fn a_check_that_it_does_not_make_is_refused() {
    let server = Answering::new(Vec::new()).at(HERE);
    let names = json!(["server", "credential"]);

    let (exit, refused) = answered("doctor --check weather", &server);
    let (_, helped) = answered("doctor --help", &server);

    assert_eq!((exit, &refused["error"]["code"]), (2, &json!("usage")));
    assert_eq!(refused["error"]["details"]["valid"], names);
    let command = &helped["result"]["command"];
    assert_eq!(
        (&command["effect"], &command["level"]),
        (&json!("reads"), &json!(0))
    );
    assert_eq!(
        command["flags"],
        json!([{"name": "--check", "takes_value": true, "required": false, "valid": names}])
    );
    assert_eq!(server.calls(), Vec::<Value>::new());
}
