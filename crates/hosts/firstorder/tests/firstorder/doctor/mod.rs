// SPDX-License-Identifier: Apache-2.0
//! `doctor` of the built program: what it sends over HTTP, and that it prints no byte of the token, against a listener of the test's own; and what it finds of a served program, of its database that is gone and of a token that it does not keep; and where it offers `up`. What it finds of one whose Postgres was stopped, of one that never answers, and of one whose name is not found, is in `away`.

mod away;

use std::fs::{self, OpenOptions};
use std::io::Write;
use std::os::unix::fs::OpenOptionsExt;

use serde_json::{Value, json};
use wire::access::CallerView;
use wire::{Envelope, Sample};

use crate::calls::{made_up, place, served};
use crate::cards::http::{Canned, answer, nowhere};
use crate::cards::served::commanding;
use crate::policy::folder;
use crate::running::{Running, ended, line, program};
use crate::schema::admitted;
use crate::serve::{LOCAL, fresh};

/// The schema of `doctor`, as the repository holds it.
const SCHEMA: &str = include_str!("../../../../../../contracts/doctor.json");

/// The token that the tests against a listener hand the program, which no byte of what it prints may hold.
const TOKEN: &str = "fo_laptop_acme_d0ct0rsecretxxxx";

/// Returns the level of each line that `answer` tells, after the name of its check.
fn levels(answer: &Value) -> Vec<(&str, &str)> {
    let found = answer
        .get("result")
        .unwrap_or_else(|| &answer["error"]["details"]);
    let checks = found["checks"].as_array().unwrap().iter();
    checks
        .flat_map(|check| {
            let name = check["name"].as_str().unwrap();
            let lines = check["lines"].as_array().unwrap().iter();
            lines.map(move |line| (name, line["level"].as_str().unwrap()))
        })
        .collect()
}

/// Each check makes its one call over HTTP with the token, and nothing that is printed holds a byte of the token, whatever answers.
///
/// Scenario: the program is run with the token in its environment: `doctor --check server` against a listener that answers 200 with a build, and one that answers 503 with it; `doctor --check credential` against one that answers a caller of the samples, and one that refuses `not_signed_in`; and `doctor` at an address where nothing listens.
///
/// Expected behavior:
/// - the first two send `GET /readyz`, and the next two `GET /v1/caller`, each with the token;
/// - they exit 0, 6, 0 and 6, and the last exits 6, each with one line, which the committed schema of `doctor` admits;
/// - neither stream of any holds the part of the token that is secret.
#[test]
fn each_check_makes_its_call_and_prints_no_byte_of_the_token() {
    let build = r#"{"version":"1.2.4","build":"unreleased"}"#;
    let caller = Envelope::answered("caller", CallerView::sample(), Vec::new());
    let caller = serde_json::to_string(&caller).unwrap();
    let refused = r#"{"ok":false,"command":"caller","error":{"code":"not_signed_in","class":"unauthenticated","message":"No live token of ours.","retryable":false},"fix":"Sign in.","next_actions":[]}"#;
    let server = ["doctor", "--check", "server"];
    let credential = ["doctor", "--check", "credential"];
    let (ready, asks) = ("get /readyz http/1.1\r\n", "get /v1/caller http/1.1\r\n");
    let cases = [
        (server, answer("200 OK", build), ready, 0),
        (server, answer("503 Service Unavailable", build), ready, 6),
        (credential, answer("200 OK", &caller), asks, 0),
        (credential, answer("401 Unauthorized", refused), asks, 6),
    ];
    let run = |words: &[&str], address: &str, exit: i32| {
        let mut command = program(words);
        command
            .env("FIRSTORDER_URL", address)
            .env("FIRSTORDER_TOKEN", TOKEN)
            .env("HOME", env!("CARGO_TARGET_TMPDIR"));
        let output = Running::spawn(&mut command).output();
        let both = [output.stdout.as_slice(), output.stderr.as_slice()].concat();
        let both = String::from_utf8(both).unwrap();
        assert!(!both.contains("d0ct0rsecret"), "{both}");
        assert_eq!(output.status.code(), Some(exit), "{both}");
        assert!(admitted(SCHEMA, &line(&output).unwrap()), "{both}");
    };

    for (words, canned, opening, exit) in cases {
        let listener = Canned::answering(canned);

        run(&words, &listener.address, exit);

        let asked = listener.asked();
        assert!(asked.starts_with(opening), "{asked}");
        assert!(
            asked.contains(&format!("\r\nauthorization: bearer {TOKEN}\r\n")),
            "{asked}"
        );
    }
    run(&["doctor"], &nowhere(), 6);
}

/// `up` is offered where nothing answers at the address that the credentials file holds with a token of the organisation that `up` makes, and not where the variables name that same address and token, since `up` listens where the file says.
///
/// Scenario: a credentials file of its owner alone holds an address of this machine where nothing listens, and a token of `local`; `doctor --check server` runs with neither variable, and then with both, which name the same two.
///
/// Expected behavior:
/// - each exits 6 `not_well`, in an answer that the committed schema of `doctor` admits;
/// - the line of the first names `firstorder up`, and that of the second no command;
/// - the fix of the second names `FIRSTORDER_URL`.
#[test]
fn up_is_offered_for_the_server_that_the_file_of_up_names() {
    let home = place("doctor of up");
    let folder = home.join(".config").join("firstorder");
    fs::create_dir_all(&folder).unwrap();
    let mut file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .open(folder.join("credentials.toml"))
        .unwrap();
    let (url, token) = (nowhere(), made_up(LOCAL));
    let held = format!("url = \"{url}\"\ntoken = \"{token}\"\n");
    file.write_all(held.as_bytes()).unwrap();
    let words = ["doctor", "--check", "server"];

    let filed = ended(program(&words).env("HOME", &home));
    let mut named = program(&words);
    named
        .env("FIRSTORDER_URL", &url)
        .env("FIRSTORDER_TOKEN", &token)
        .env("HOME", &home);
    let named = ended(&mut named);
    fs::remove_dir_all(&home).unwrap();

    for (exit, said) in [&filed, &named] {
        assert!(admitted(SCHEMA, said), "{said}");
        assert_eq!(
            (*exit, &said["error"]["code"]),
            (Some(6), &json!("not_well"))
        );
    }
    let next = |said: &Value| {
        let line = &said["error"]["details"]["checks"][0]["lines"][0];
        line.pointer("/next/command").cloned()
    };
    assert_eq!(next(&filed.1), Some(json!("firstorder up")), "{}", filed.1);
    assert_eq!(next(&named.1), None, "{}", named.1);
    let fix = named.1["fix"].as_str().unwrap();
    assert!(fix.contains("`FIRSTORDER_URL`"), "{fix}");
}

/// `doctor` tells a served program that is well from one whose token is nobody's, and from one whose database is gone.
///
/// Scenario: the front serves the organisation `local`, made on an empty test database with a first token; `doctor` is run with that token, then with one that the program does not keep, and then with the first again once the database is gone.
///
/// Expected behavior:
/// - each answers one line, which the committed schema of `doctor` admits;
/// - the first exits 0, both checks at `ok`, the server's line about the address that was called, and says that the caller is in `local`, by a laptop's token;
/// - the second exits 6 `not_well`, the server at `ok` and the credential at `fail`;
/// - the third exits 6 `not_well`, the server at `fail` and the credential at `not_known`.
#[tokio::test]
async fn doctor_tells_what_is_wrong_of_a_served_program() {
    let test = fresh().await;
    let policy = folder("doctor", "OPS", "grace@example.com");
    let server = served(&test, &policy, "doctor", &[]);
    let words = ["doctor"];

    let well = ended(&mut commanding(&server, &words));
    let mut nobody = commanding(&server, &words);
    let nobody = ended(nobody.env("FIRSTORDER_TOKEN", made_up(LOCAL)));
    test.remove().await.unwrap();
    let gone = ended(&mut commanding(&server, &words));
    let called = json!(format!("http://{}", server.listen));
    drop(server);

    for (_, answer) in [&well, &nobody, &gone] {
        assert!(admitted(SCHEMA, answer), "{answer}");
    }
    assert_eq!(well.0, Some(0), "{}", well.1);
    assert_eq!(levels(&well.1), [("server", "ok"), ("credential", "ok")]);
    let about = well.1.pointer("/result/checks/0/lines/0/about");
    assert_eq!(about, Some(&called));
    let says = well.1.pointer("/result/checks/1/lines/0/says").unwrap();
    let says = says.as_str().unwrap();
    assert!(says.contains(", by a laptop's token, in `"), "{says}");
    assert!(says.contains("`local`"), "{says}");
    for (ended, expected) in [
        (&nobody, [("server", "ok"), ("credential", "fail")]),
        (&gone, [("server", "fail"), ("credential", "not_known")]),
    ] {
        assert_eq!(
            (ended.0, &ended.1["error"]["code"]),
            (Some(6), &json!("not_well")),
            "{}",
            ended.1
        );
        assert_eq!(levels(&ended.1), expected, "{}", ended.1);
    }
}
