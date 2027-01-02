// SPDX-License-Identifier: Apache-2.0
//! `pool run`, run by the built program, for what ends it before it asks a cluster: each thing that its line and its environment get wrong, and that it runs in no cluster. What it does in one is in the program's own tests, over a cluster in memory, since no check has a cluster to run it in.

use std::fs::{self, Permissions};
use std::os::unix::fs::PermissionsExt as _;
use std::path::PathBuf;

use access_application::TokenType;
use serde_json::{Value, json};
use wire::Sample as _;
use wire::flow::PoolSessions;

use crate::calls::{made_up_of, place};
use crate::running::{ended, program};
use crate::schema::admitted;

/// The contract of what `pool run` answers, as the repository holds it.
const SCHEMA: &str = include_str!("../../../../../../contracts/pool-run.json");

/// What a line of `pool run` gets wrong, and nothing else of it.
enum Wrong {
    /// Nothing.
    Nothing,
    /// The environment names no server.
    NoServer,
    /// The flag is left out, and its value.
    Without(&'static str),
    /// The flag has this value in the place of its own.
    As(&'static str, String),
    /// The flag stands in the place of the other, with its value.
    InPlaceOf(&'static str, &'static str),
}

/// Writes what a whole line of `pool run` names to the files of the test's own folder, and returns the line's flags, each with its value: the pool's token, its owner's alone, the public half of a key, and the values of a pool's sessions.
fn whole() -> Vec<(&'static str, String)> {
    let folder = place("commanded");
    let written = |name: &str, text: &str, mode| {
        let path: PathBuf = folder.join(name);
        fs::write(&path, text).unwrap();
        fs::set_permissions(&path, Permissions::from_mode(mode)).unwrap();
        path.to_str().unwrap().to_owned()
    };
    // The key that RFC 6979 publishes in its appendix A.2.5.
    let key = "-----BEGIN PUBLIC KEY-----\nMFkwEwYHKoZIzj0CAQYIKoZIzj0DAQcDQgAEYP7UuiVanTHJYet0xjVtaMBJuJI7\nYfps5mliLmDyn7Z5A/4QCLi8maQa6elWKLxk8vGyDC1+n1F3o8KU1EYimQ==\n-----END PUBLIC KEY-----\n";
    let token = made_up_of(TokenType::Pool, "acme");
    let sessions = json!(PoolSessions::sample()).to_string();
    vec![
        ("--organisation", "acme".to_owned()),
        ("--pool", "large".to_owned()),
        ("--namespace", "acme-sessions".to_owned()),
        ("--pool-token", written("token", &token, 0o600)),
        ("--order-key", written("order-key.pem", key, 0o644)),
        ("--sessions", written("sessions.json", &sessions, 0o644)),
    ]
}

/// Runs the built `pool run` with `flags`, but for what `wrong` says, with a server's address at which nobody listens and with a person's token in the environment, which the command does not read; and returns its one line, once it is held to have exited 2 with the refusal `usage`, as the contract admits it.
fn refused(mut flags: Vec<(&'static str, String)>, wrong: Wrong) -> Value {
    let mut server = Some("http://127.0.0.1:9");
    let at = |flags: &[(&str, String)], flag| flags.iter().position(|(name, _)| *name == flag);
    match wrong {
        Wrong::Nothing => {}
        Wrong::NoServer => server = None,
        Wrong::Without(flag) => {
            let at = at(&flags, flag).unwrap();
            flags.remove(at);
        }
        Wrong::As(flag, value) => {
            let at = at(&flags, flag).unwrap();
            flags[at].1 = value;
        }
        Wrong::InPlaceOf(flag, other) => {
            let at = at(&flags, other).unwrap();
            flags[at].0 = flag;
        }
    }
    let mut command = program(&["pool", "run"]);
    command.env("FIRSTORDER_TOKEN", made_up_of(TokenType::Pool, "acme"));
    if let Some(server) = server {
        command.env("FIRSTORDER_URL", server);
    }
    for (flag, value) in &flags {
        command.args([*flag, value]);
    }
    let (exit, answer) = ended(&mut command);
    assert_eq!(exit, Some(2), "{answer}");
    assert!(admitted(SCHEMA, &answer), "{answer}");
    assert_eq!(answer["error"]["code"], "usage", "{answer}");
    answer
}

/// The built `pool run` refuses what its line or its environment gets wrong, by the name of the flag or of the variable, before it asks anybody; and refuses a line that gets nothing wrong where it runs in no cluster, with where to run it.
///
/// Scenario: the built program runs `pool run` outside a cluster, each time with a token in `FIRSTORDER_TOKEN`: with a whole line; with no `FIRSTORDER_URL`; with each of its six flags left out; with an organisation's id, a pool's and a namespace that are not written as one; with a file that is not there for the token, for the key and for the sessions' values; and with `--identity-token` in the place of `--pool-token`.
///
/// Expected behavior:
/// - each exits 2 with one line, which the contract admits, and nothing on standard error: the refusal `usage`;
/// - the whole line is refused since the process has no cluster to ask, with a fix that says to run it in a pod;
/// - each other refusal names its flag, or its variable, and the message says what is wrong of it; a file that is not there is refused though the environment holds a token.
#[test]
fn what_keeps_a_pools_runner_from_starting_is_refused_before_anybody_is_asked() {
    let flags = whole();
    let outside = refused(flags.clone(), Wrong::Nothing);
    let nowhere = || "/firstorder-no-such-folder/file".to_owned();
    let gone = "cannot be read: No such file or directory (os error 2).";
    let cases = [
        (Wrong::NoServer, "FIRSTORDER_URL", "is not set"),
        (Wrong::Without("--organisation"), "--organisation", ""),
        (Wrong::Without("--pool"), "--pool", ""),
        (Wrong::Without("--namespace"), "--namespace", ""),
        (Wrong::Without("--pool-token"), "--pool-token", ""),
        (Wrong::Without("--order-key"), "--order-key", ""),
        (Wrong::Without("--sessions"), "--sessions", ""),
        (
            Wrong::As("--organisation", "Acme".to_owned()),
            "--organisation",
            "",
        ),
        (Wrong::As("--pool", "large-".to_owned()), "--pool", ""),
        (
            Wrong::As("--namespace", "a.b".to_owned()),
            "--namespace",
            "",
        ),
        (Wrong::As("--pool-token", nowhere()), "--pool-token", gone),
        (Wrong::As("--order-key", nowhere()), "--order-key", gone),
        (Wrong::As("--sessions", nowhere()), "--sessions", gone),
        (
            Wrong::InPlaceOf("--identity-token", "--pool-token"),
            "--identity-token",
            "takes no token that a cluster issues yet",
        ),
    ];
    let told = cases.map(|(wrong, name, says)| (refused(flags.clone(), wrong), name, says));

    let error = &outside["error"];
    let message = error["message"].as_str().unwrap();
    assert!(
        message.starts_with("This process has no cluster to ask, by what a cluster gives a pod: "),
        "{outside}"
    );
    let fix = outside["fix"].as_str().unwrap();
    assert!(
        fix.starts_with("Run it in a pod of the cluster"),
        "{outside}"
    );
    for (answer, name, says) in told {
        let error = &answer["error"];
        let message = error["message"].as_str().unwrap();
        let named = message.contains(name) || error["details"]["argument"] == name;
        assert!(named && message.contains(says), "{name}: {answer}");
    }
}
