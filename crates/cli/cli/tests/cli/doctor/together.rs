// SPDX-License-Identifier: Apache-2.0
//! The checks of `doctor` together: each is made and told whatever another found, and a line may ask for one alone.

use client::Stop;
use client::testing::Answering;
use firstorder_cli::testing::next_lines;
use serde_json::{Value, json};
use wire::access::CallerView;
use wire::{Code, Sample};

use super::asked::{Answer, HERE, answered, late, readiness, refuses, silence, takes_for};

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
/// Scenario: `doctor` runs against a server that is ready and knows its caller; one that is ready and takes the credential for nobody's; where nothing takes a call; where no answer comes in time; and against a server that does not reach its database.
///
/// Expected behavior:
/// - each but the last asks both, the server's readiness and then who the caller is, and the last asks its readiness alone;
/// - each tells both checks, in that order, each at its own level;
/// - the first exits 0, and each other 6 `not_well`, whose message names the checks at fault alone.
#[test]
fn a_fault_of_one_check_hides_no_line_of_another() {
    let ada = || takes_for(&CallerView::sample());
    let of_the_server = || json!("A fault was found in `server`.");
    let cases: [(Vec<Answer>, [&str; 2], Value); 5] = [
        (
            vec![Ok(readiness(200)), Ok(ada())],
            ["ok", "ok"],
            Value::Null,
        ),
        (
            vec![Ok(readiness(200)), Ok(refuses(Code::NotSignedIn))],
            ["ok", "fail"],
            json!("A fault was found in `credential`."),
        ),
        (
            vec![silence(), silence()],
            ["fail", "not_known"],
            of_the_server(),
        ),
        (vec![late(), late()], ["fail", "not_known"], of_the_server()),
        (
            vec![Ok(readiness(503))],
            ["fail", "not_known"],
            of_the_server(),
        ),
    ];

    for (answers, [server, credential], message) in cases {
        let calls = &[json!("ready"), json!("caller")][..answers.len()];
        let transport = Answering::new(answers).at(HERE);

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
        assert_eq!(transport.calls(), calls);
    }
}

/// Where the server does not reach its database, the credential is not asked about, since the server would look it up there, and the line says so.
///
/// Scenario: `doctor` runs against a server that answers 503 with its build.
///
/// Expected behavior:
/// - the credential's one line stands at `not_known`, and says that it was not asked about, why, and that this is no sign that all is well;
/// - the fix is the server's alone.
#[test]
fn a_credential_is_not_asked_about_where_the_server_lacks_its_database() {
    let server = Answering::new(vec![Ok(readiness(503))]).at(HERE);

    let (_, said) = answered("doctor", &server);

    assert_eq!(
        said["error"]["details"]["checks"][1]["lines"],
        json!([{
            "level": "not_known",
            "about": "credential",
            "says": "Credential was not asked about, since the server looks it up in the database that it does not reach. That is no sign that all is well.",
        }])
    );
    assert_eq!(
        said["fix"],
        json!("Ask whoever runs the server to look at its database.")
    );
}

/// Where no check found a fault and more than one read nothing, the line is `away` where one of them may be read later, and else is refused as the first was.
///
/// Scenario: `doctor` runs where what answers of the server's readiness is refused `usage` by the transport, and its caller `busy`; and where the first is, and its caller `invalid`.
///
/// Expected behavior:
/// - the first exits 7 `away`, which names both checks;
/// - the second exits 2 `usage`, in the sentence of the first check's refusal and then the one that names both.
#[test]
fn what_fails_again_each_time_is_refused_as_the_first_check_was() {
    let unread = "No fault was found, and nothing could be read of `server`, `credential`.";
    let cases = [
        (Code::Busy, 7, "away", unread.to_owned()),
        (Code::Invalid, 2, "usage", format!("No envelope. {unread}")),
    ];

    for (code, status, named, message) in cases {
        let unmade = Stop::new(Code::Usage, "No envelope.", "Mend the address.");
        let answers = vec![Err(Box::new(unmade)), Ok(refuses(code))];
        let server = Answering::new(answers).at(HERE);

        let (exit, said) = answered("doctor", &server);

        assert_eq!(
            told(&said),
            [
                json!(["server", ["not_known"]]),
                json!(["credential", ["not_known"]])
            ]
        );
        assert_eq!(
            (exit, &said["error"]["code"], &said["error"]["message"]),
            (status, &json!(named), &json!(message))
        );
    }
}

/// What to do about each line is said once, in the order of the checks, and a command that mends one is offered before `describe`.
///
/// Scenario: `doctor` runs where nothing answers, at the address that a credentials file holds as `up` leaves it.
///
/// Expected behavior:
/// - its fix is that of the server's line and then that of the credential's;
/// - it offers `up`, and then `describe`, as every refusal does last.
#[test]
fn a_refusal_says_what_to_do_about_each_line() {
    let server = Answering::new(vec![silence(), silence()]).filed(HERE, "local");

    let (_, said) = answered("doctor", &server);

    assert_eq!(
        said["fix"],
        json!(
            "Run `firstorder up` in a git repository on this machine, and leave it running. Ask again once it answers."
        )
    );
    assert_eq!(next_lines(&said), ["firstorder up", "firstorder describe"]);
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
