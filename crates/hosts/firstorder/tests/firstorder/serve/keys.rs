// SPDX-License-Identifier: Apache-2.0
//! The key that the built program's front signs with, as a line names its file: the one that every test's front is given, and a front that is given none, or one that cannot be read.

use std::fs::{self, OpenOptions};
use std::io::Write as _;
use std::os::unix::fs::OpenOptionsExt;
use std::path::Path;
use std::process::Command;
use std::sync::Once;

use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use ring::rand::SystemRandom;
use ring::signature::{ECDSA_P256_SHA256_FIXED_SIGNING, EcdsaKeyPair};
use serde_json::json;

use super::{LOOPBACK, SCHEMA, VARIABLE, serve};
use crate::running::ended;
use crate::schema::admitted;
use crate::unreached::NOWHERE;

/// The file of the key that every test's front signs with, in the folder that cargo keeps for the tests.
pub(crate) const SIGNING_KEY: &str = concat!(env!("CARGO_TARGET_TMPDIR"), "/signing-key.pem");

/// The one making of the key's file in this process.
static MADE: Once = Once::new();

/// Returns `serve` of the built program for its front, which signs with the key in [`SIGNING_KEY`], with `words` after that and no `FIRSTORDER_DATABASE`.
pub(crate) fn front(words: &[&str]) -> Command {
    MADE.call_once(made);
    let mut command = serve(&["--part", "front", "--signing-key", SIGNING_KEY]);
    command.args(words);
    command
}

/// Draws a key for the tests and writes it to [`SIGNING_KEY`], its owner's alone. Each process that runs a test writes a file of its own and then gives it that name, so a program reads one key or another, and never a part of one.
fn made() {
    let method = &ECDSA_P256_SHA256_FIXED_SIGNING;
    let key = EcdsaKeyPair::generate_pkcs8(method, &SystemRandom::new()).unwrap();
    let body = STANDARD.encode(key.as_ref());
    let own = Path::new(SIGNING_KEY).with_extension(std::process::id().to_string());
    let mut file = OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(true)
        .mode(0o600)
        .open(&own)
        .unwrap();
    writeln!(
        file,
        "-----BEGIN PRIVATE KEY-----\n{body}\n-----END PRIVATE KEY-----"
    )
    .unwrap();
    fs::rename(own, SIGNING_KEY).unwrap();
}

/// A front that has no key to sign with does not start: it draws none, since no other front would take what it signed. It is told so before it listens, and before its database is asked anything.
///
/// Scenario: the program's front is run with no `--signing-key`, and then with one that names a file that is not there, each on a database that cannot be reached and at an address of the loopback that the system chooses.
///
/// Expected behavior:
/// - each exits 2 with one line, which the committed schema admits: the refusal `usage`, and not `away`, and no line that says where it listens;
/// - the first names the flag `--signing-key`, and the second the file's path.
#[test]
fn a_front_with_no_key_to_sign_by_is_refused_before_its_database_is_asked() {
    let front = |words: &[&str]| {
        let mut command = serve(&["--part", "front", "--listen", LOOPBACK]);
        command.args(words).env(VARIABLE, NOWHERE);
        ended(&mut command)
    };
    let nowhere = "/firstorder-no-such-folder/signing-key.pem";

    let runs = [
        (front(&[]), json!({"argument": "--signing-key"})),
        (front(&["--signing-key", nowhere]), json!({"path": nowhere})),
    ];

    for ((exit, answer), details) in runs {
        assert_eq!(exit, Some(2), "{answer}");
        assert!(admitted(SCHEMA, &answer), "{answer}");
        assert_eq!(answer["error"]["code"], "usage", "{answer}");
        assert_eq!(answer["error"]["details"], details, "{answer}");
    }
}
