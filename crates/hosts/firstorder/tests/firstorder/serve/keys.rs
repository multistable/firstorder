// SPDX-License-Identifier: Apache-2.0
//! The keys of the built program's two parts, as a line names their files: the one that every test's front signs with, with the secret of the forge's app that it is given beside, and that of every test's engine; and a part that is given none, one whose file is not there, or a key's own text in its file's place. And an engine whose line names a client secret's file of the app that is not there.

use std::fs::{self, OpenOptions};
use std::io::{ErrorKind, Write as _};
use std::net::TcpListener;
use std::os::unix::fs::OpenOptionsExt;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::Once;

use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use ring::rand::SystemRandom;
use ring::signature::{ECDSA_P256_SHA256_FIXED_SIGNING, EcdsaKeyPair};
use serde_json::json;

use super::{SCHEMA, VARIABLE, serve};
use crate::running::ended;
use crate::schema::admitted;
use crate::signed::SHARED;
use crate::unreached::NOWHERE;

/// The file of the key that every test's front signs with, in the folder that cargo keeps for the tests.
const SIGNING_KEY: &str = concat!(env!("CARGO_TARGET_TMPDIR"), "/signing-key.pem");

/// The file of the key that every test's engine signs its work orders with, beside the front's.
const ORDER_SIGNING_KEY: &str = concat!(env!("CARGO_TARGET_TMPDIR"), "/order-signing-key.pem");

/// A file that is not there.
const NO_FILE: &str = "/firstorder-no-such-folder/key.pem";

/// The file of the secret of the forge's app that every test's front is given, beside that of the key: it holds [`SHARED`], and the end of a line after it, as an editor writes one.
const DELIVERY_SECRET: &str = concat!(env!("CARGO_TARGET_TMPDIR"), "/delivery-secret.txt");

/// The one making of the two keys' files, and of the secret's, in this process.
static MADE: Once = Once::new();

/// Returns `serve` of the built program for its front, which signs with the key in [`SIGNING_KEY`] and takes the deliveries that the secret in [`DELIVERY_SECRET`] signs, with `words` after that and no `FIRSTORDER_DATABASE`.
pub(crate) fn front(words: &[&str]) -> Command {
    let mut command = with_no_secret();
    command.args(["--delivery-secret", DELIVERY_SECRET]);
    command.args(words);
    command
}

/// Returns `serve` of the built program for its front as [`front`] does, but that it is given no secret of the forge's app.
pub(super) fn with_no_secret() -> Command {
    MADE.call_once(made);
    serve(&["--part", "front", "--signing-key", SIGNING_KEY])
}

/// Returns `serve` of the built program for its engine, which signs with the key in [`ORDER_SIGNING_KEY`], with no `FIRSTORDER_DATABASE`.
pub(crate) fn engine() -> Command {
    MADE.call_once(made);
    serve(&["--part", "engine", "--order-signing-key", ORDER_SIGNING_KEY])
}

/// Returns the key in [`SIGNING_KEY`], the front's, so that a test signs what every test's front takes as signed by itself. No engine signs by it, and no front knows the engine's.
pub(crate) fn signing_key() -> EcdsaKeyPair {
    key_in(SIGNING_KEY)
}

/// Returns the key in [`ORDER_SIGNING_KEY`], the engine's, so that a test checks by it what every test's engine signs.
pub(crate) fn order_signing_key() -> EcdsaKeyPair {
    key_in(ORDER_SIGNING_KEY)
}

/// Returns the key in the file `named`, one of the two parts'.
fn key_in(named: &str) -> EcdsaKeyPair {
    MADE.call_once(made);
    let text = fs::read_to_string(named).unwrap();
    let body: String = text.lines().filter(|line| !line.starts_with('-')).collect();
    let der = STANDARD.decode(body).unwrap();
    let method = &ECDSA_P256_SHA256_FIXED_SIGNING;
    EcdsaKeyPair::from_pkcs8(method, &der, &SystemRandom::new()).unwrap()
}

/// Draws a key for a test, and returns it as PKCS#8 in base64, on one line.
fn drawn() -> String {
    let method = &ECDSA_P256_SHA256_FIXED_SIGNING;
    let key = EcdsaKeyPair::generate_pkcs8(method, &SystemRandom::new()).unwrap();
    STANDARD.encode(key.as_ref())
}

/// Returns the text of the file of the key whose base64 is `body`, in PEM, in lines of 64 characters, as `openssl` writes one.
fn pem(body: &str) -> String {
    let (lines, last) = body.as_bytes().as_chunks::<64>();
    let lines = lines.iter().map(<[u8; 64]>::as_slice).chain([last]);
    let lines: Vec<_> = lines.map(|line| str::from_utf8(line).unwrap()).collect();
    format!(
        "-----BEGIN PRIVATE KEY-----\n{}\n-----END PRIVATE KEY-----\n",
        lines.join("\n")
    )
}

/// Writes the secret to [`DELIVERY_SECRET`], which every process that runs a test does alike; and draws a key for the tests' front, and another for their engine, and gives their files the names [`SIGNING_KEY`] and [`ORDER_SIGNING_KEY`], each its owner's alone, where no file has that name yet. Each process that finds none writes a file of its own and links it there, which the first alone does: so a program reads a whole key, never a part of one, and every test and every front that a test runs hold the same one, and so does every engine.
fn made() {
    let secret = owned(DELIVERY_SECRET, &format!("{SHARED}\n"));
    fs::rename(secret, DELIVERY_SECRET).unwrap();
    for named in [SIGNING_KEY, ORDER_SIGNING_KEY] {
        if !Path::new(named).exists() {
            linked(named);
        }
    }
}

/// Draws a key and gives its file the name `named`, where another process has not meanwhile.
fn linked(named: &str) {
    let own = owned(named, &pem(&drawn()));
    if let Err(error) = fs::hard_link(&own, named) {
        assert_eq!(error.kind(), ErrorKind::AlreadyExists, "{error}");
    }
    fs::remove_file(own).unwrap();
}

/// Writes `text` to a file of this process's own beside `path`, its owner's alone, and returns where it is, so that it is given the name `path` once it is whole.
fn owned(path: &str, text: &str) -> PathBuf {
    let own = Path::new(path).with_extension(std::process::id().to_string());
    let mut file = OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(true)
        .mode(0o600)
        .open(&own)
        .unwrap();
    file.write_all(text.as_bytes()).unwrap();
    own
}

/// A front that has no key to sign with does not start: it draws none, since no other front would take what it signed. It is told so before it listens, and before its database is asked anything.
///
/// Scenario: the program's front is run with no `--signing-key`, and then with one that names a file that is not there, each on a database that cannot be reached and at an address of the loopback that the test holds.
///
/// Expected behavior:
/// - each exits 2 with one line, which the committed schema admits: the refusal `usage`, which names the flag `--signing-key` under `argument`, and neither `address_taken` nor `away`.
#[test]
fn a_front_with_no_key_to_sign_by_is_refused_before_it_listens_or_asks_its_database() {
    let held = TcpListener::bind("127.0.0.1:0").unwrap();
    let listen = held.local_addr().unwrap().to_string();

    for named in [&[][..], &["--signing-key", NO_FILE]] {
        let mut command = serve(&["--part", "front", "--listen", &listen]);
        let (exit, answer) = ended(command.args(named).env(VARIABLE, NOWHERE));

        assert_eq!(exit, Some(2), "{answer}");
        assert!(admitted(SCHEMA, &answer), "{answer}");
        assert_eq!(answer["error"]["code"], "usage", "{answer}");
        let details = &answer["error"]["details"];
        assert_eq!(*details, json!({"argument": "--signing-key"}), "{answer}");
    }
}

/// An engine that has no key to sign its work orders with does not start: it draws none, since no runner (of a pool) would know it. It is told so before its database is asked anything.
///
/// Scenario: the program's engine is run with no `--order-signing-key`, and then with one that names a file that is not there, each on a database that cannot be reached.
///
/// Expected behavior:
/// - each exits 2 with one line, which the committed schema admits: the refusal `usage`, which names the flag `--order-signing-key` under `argument`, and not `away`.
#[test]
fn an_engine_with_no_key_to_sign_by_is_refused_before_it_asks_its_database() {
    for named in [&[][..], &["--order-signing-key", NO_FILE]] {
        let mut command = serve(&["--part", "engine"]);
        let (exit, answer) = ended(command.args(named).env(VARIABLE, NOWHERE));

        assert_eq!(exit, Some(2), "{answer}");
        assert!(admitted(SCHEMA, &answer), "{answer}");
        assert_eq!(answer["error"]["code"], "usage", "{answer}");
        let details = &answer["error"]["details"];
        assert_eq!(
            *details,
            json!({"argument": "--order-signing-key"}),
            "{answer}"
        );
    }
}

/// An engine whose line names the forge's app does not start without the app's client secret, and is told so before its database is asked anything.
///
/// Scenario: the program's engine is run with a made-up client id and a `--client-secret` that names a file that is not there, on a database that cannot be reached.
///
/// Expected behavior:
/// - it exits 2 with one line, which the committed schema admits: the refusal `usage`, which names the flag `--client-secret` under `argument`, and not `away`.
#[test]
fn an_engine_whose_client_secret_cannot_be_read_is_refused_before_it_asks_its_database() {
    let app = ["--client-secret", NO_FILE, "--app-client", "made-up-id"];
    let (exit, answer) = ended(engine().args(app).env(VARIABLE, NOWHERE));

    assert_eq!(exit, Some(2), "{answer}");
    assert!(admitted(SCHEMA, &answer), "{answer}");
    assert_eq!(answer["error"]["code"], "usage", "{answer}");
    let details = &answer["error"]["details"];
    assert_eq!(*details, json!({"argument": "--client-secret"}), "{answer}");
}

/// A front that is given the public half of one more key to check by takes it: it starts by none that it cannot read.
///
/// Scenario: the program's front is run with a key to sign with and a `--checking-key` that names a file that is not there, on a database that cannot be reached.
///
/// Expected behavior:
/// - it exits 2 with one line, which the committed schema admits: the refusal `usage`, which names the flag `--checking-key` under `argument`, and not `away`.
#[test]
fn a_front_whose_key_to_check_by_cannot_be_read_is_refused() {
    let mut command = front(&["--checking-key", NO_FILE, "--listen", "127.0.0.1:0"]);
    let (exit, answer) = ended(command.env(VARIABLE, NOWHERE));

    assert_eq!(exit, Some(2), "{answer}");
    assert!(admitted(SCHEMA, &answer), "{answer}");
    assert_eq!(answer["error"]["code"], "usage", "{answer}");
    let details = &answer["error"]["details"];
    assert_eq!(*details, json!({"argument": "--checking-key"}), "{answer}");
}

/// A key's own text, given in the place of its file's name, is nowhere in what the program prints, which a cluster keeps as a log and an agent as its transcript.
///
/// Scenario: a private key drawn for the test is written in PEM, and as its base64 on one line; the program's front is given each as `--signing-key`, and as `--checking-key` beside a key that signs, and its engine as `--order-signing-key`; each on a database that cannot be reached, and with none named.
///
/// Expected behavior:
/// - each exits 2 with one line, which the committed schema admits, and nothing on standard error: the refusal `usage`; where a database is named, it names the flag under `argument`;
/// - no eight characters of the key's base64 that follow each other are in the line, which the test does not print where they are.
#[test]
fn a_keys_text_given_in_its_files_place_is_never_said_back() {
    let body = drawn();
    for text in [pem(&body), body.clone()] {
        for flag in ["--signing-key", "--checking-key", "--order-signing-key"] {
            for named in [true, false] {
                let mut command = match flag {
                    "--signing-key" => serve(&["--part", "front"]),
                    "--order-signing-key" => serve(&["--part", "engine"]),
                    _ => front(&[]),
                };
                command.args([flag, &text]);
                if named {
                    command.env(VARIABLE, NOWHERE);
                }
                let (exit, answer) = ended(&mut command);

                let said = answer.to_string();
                let parts = body.as_bytes().windows(8);
                let mut parts = parts.map(|part| str::from_utf8(part).unwrap());
                let case = format!("{flag}, with a database named: {named}");
                assert!(
                    !parts.any(|part| said.contains(part)),
                    "the key's text is said back: {case}"
                );
                assert_eq!(exit, Some(2), "{case}: {answer}");
                assert!(admitted(SCHEMA, &answer), "{case}: {answer}");
                assert_eq!(answer["error"]["code"], "usage", "{case}: {answer}");
                if named {
                    let details = &answer["error"]["details"];
                    assert_eq!(*details, json!({ "argument": flag }), "{case}: {answer}");
                }
            }
        }
    }
}
