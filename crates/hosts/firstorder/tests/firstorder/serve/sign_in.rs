// SPDX-License-Identifier: Apache-2.0
//! The issuer that people sign in at from a browser, by the built program: what each of its three flags takes, refused before the program listens or its database is asked anything; and what the flag of the issuers of pools takes, by the same rules. A person signed in over HTTP is in `whole`, and whoever is not, with what they are told and what the program's log says of it, in `refused`; what a person who is signed in then does from a page is in `acts`, what they are told of who they are in `caller`, and of an agent's words that are held in `held`, who passes those on in `passed_on`, which of the organisation's tokens they list and end in `tokens`, and what every endpoint of the table answers them in `every`. All eight use the program, the stand-in for an issuer and the browser of `browsers`.

mod acts;
mod browsers;
mod caller;
mod every;
mod held;
mod passed_on;
mod refused;
mod tokens;
mod whole;

use std::net::TcpListener;

use serde_json::json;

use super::{LOOPBACK, SCHEMA, VARIABLE, front};
use crate::running::ended;
use crate::schema::admitted;
use crate::unreached::NOWHERE;

/// The three flags of an issuer, in their order.
const FLAGS: [&str; 3] = ["--issuer", "--client", "--public-address"];

/// What the three give of an issuer that the program takes, though none is asked.
const GIVEN: [&str; 3] = [
    "https://id.example/made-up",
    "made-up-client",
    "https://cards.example",
];

/// Whatever one of an issuer's three flags gives that the program does not take is refused by that flag, as the program starts, and never said back: an issuer that could not be asked would be found away at each sign-in, and a wrong public address would send each person elsewhere.
///
/// Scenario: the program's front is run with the three flags, one of which gives, in turn: as the issuer, an address of `http` that is no loopback's, a word that is no address, one with a query, one with a fragment, and nothing; as the client, nothing; and as the public address, one of `http` at a name, one with a path, one with a query, one with a fragment, one with a user, and a word; each on a database that cannot be reached, and at an address that the test holds.
///
/// Expected behavior:
/// - each exits 2 with one line, which the committed schema admits: the refusal `usage`, which names the flag under `argument`, and neither `address_taken` nor `away`;
/// - its fix opens with that flag;
/// - the line holds `planted`, a part of what each but the empty ones gave, nowhere.
#[test]
fn what_an_issuers_flag_gives_wrong_is_refused_by_that_flag_as_the_program_starts() {
    let held = TcpListener::bind(LOOPBACK).unwrap();
    let listen = held.local_addr().unwrap().to_string();

    for (nth, wrong) in [
        (0, "http://id.example/planted"),
        (0, "planted"),
        (0, "https://id.example/one?planted=two"),
        (0, "https://id.example/one#planted"),
        (0, ""),
        (1, ""),
        (2, "http://planted.localhost:7171"),
        (2, "https://cards.example/planted"),
        (2, "https://cards.example/?planted"),
        (2, "https://cards.example#planted"),
        (2, "https://planted@cards.example"),
        (2, "planted"),
    ] {
        let mut given = GIVEN;
        given[nth] = wrong;
        let mut command = front(&["--listen", &listen]);
        for (flag, value) in FLAGS.iter().zip(given) {
            command.args([flag, value]);
        }
        let (exit, answer) = ended(command.env(VARIABLE, NOWHERE));

        let flag = FLAGS[nth];
        assert_eq!(exit, Some(2), "{wrong}: {answer}");
        assert!(admitted(SCHEMA, &answer), "{answer}");
        assert_eq!(answer["error"]["code"], "usage", "{answer}");
        assert_eq!(answer["error"]["details"], json!({"argument": flag}));
        let fix = answer["fix"].as_str().unwrap();
        assert!(fix.starts_with(&format!("Give `{flag}` ")), "{fix}");
        assert!(!answer.to_string().contains("planted"), "{answer}");
    }
}

/// What the flag of the issuers of pools gives that names no issuer is refused by that flag, as the program starts, and never said back: a pool kept with an issuer that could not be asked would be refused at each call.
///
/// Scenario: the program's front is run with two issuers of pools, of which the first is one that it takes and the second is, in turn, an address of `http` that is no loopback's, a word that is no address, an address with a query, one with a fragment, and nothing; and then with one issuer given twice, and one of `http` at the loopback; each on a database that cannot be reached, and at an address that the test holds.
///
/// Expected behavior:
/// - each of the first five exits 2 with one line, which the committed schema admits: the refusal `usage`, which names `--pool-issuer` under `argument`, and neither `address_taken` nor `away`;
/// - its fix opens with that flag, and the line holds `planted`, a part of what each but the empty one gave, nowhere;
/// - the last two are refused `address_taken`, and for no issuer.
#[test]
fn what_names_no_issuer_of_pools_is_refused_as_the_program_starts() {
    let held = TcpListener::bind(LOOPBACK).unwrap();
    let listen = held.local_addr().unwrap().to_string();
    let told_of = |issuers: [&str; 2]| {
        let mut command = front(&["--listen", &listen]);
        for issuer in issuers {
            command.args(["--pool-issuer", issuer]);
        }
        ended(command.env(VARIABLE, NOWHERE))
    };
    let taken = "https://cluster.example/made-up";

    for wrong in [
        "http://cluster.example/planted",
        "planted",
        "https://cluster.example/one?planted=two",
        "https://cluster.example/one#planted",
        "",
    ] {
        let (exit, answer) = told_of([taken, wrong]);

        assert_eq!(exit, Some(2), "{wrong}: {answer}");
        assert!(admitted(SCHEMA, &answer), "{answer}");
        assert_eq!(answer["error"]["code"], "usage", "{answer}");
        let argument = json!({"argument": "--pool-issuer"});
        assert_eq!(answer["error"]["details"], argument);
        let fix = answer["fix"].as_str().unwrap();
        assert!(fix.starts_with("Give `--pool-issuer` "), "{fix}");
        assert!(!answer.to_string().contains("planted"), "{answer}");
    }
    for issuers in [[taken, taken], [taken, "http://127.0.0.1:7272"]] {
        let (exit, answer) = told_of(issuers);
        assert_eq!(exit, Some(4), "{answer}");
        assert_eq!(answer["error"]["code"], "address_taken", "{answer}");
    }
}

/// The three flags of an issuer that the program takes are read before it listens, and nothing is asked of the issuer then, so that a front starts though its issuer is away.
///
/// Scenario: the program's front is run with an issuer at an address that nobody answers, a client's id and a public address, at an address that the test holds, on a database that cannot be reached.
///
/// Expected behavior:
/// - it is refused `address_taken`, and for none of the three.
#[test]
fn an_issuer_that_is_taken_is_not_asked_as_the_program_starts() {
    let held = TcpListener::bind(LOOPBACK).unwrap();
    let listen = held.local_addr().unwrap().to_string();
    let mut command = front(&["--listen", &listen]);
    for (flag, value) in FLAGS.iter().zip(GIVEN) {
        command.args([flag, value]);
    }

    let (exit, answer) = ended(command.env(VARIABLE, NOWHERE));

    assert_eq!(exit, Some(4), "{answer}");
    assert_eq!(answer["error"]["code"], "address_taken", "{answer}");
}
