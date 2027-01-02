// SPDX-License-Identifier: Apache-2.0
//! What a line of `pool run` names, and what the environment gives it, judged before anybody is asked.

use std::ffi::OsStr;
use std::fs::{self, Permissions};
use std::os::unix::fs::PermissionsExt as _;

use cli::Running;
use serde_json::json;
use wire::flow::PoolSessions;
use wire::{Code, Sample as _};

use super::super::Ready;
use super::{Line, TOKEN};
use crate::refused::parts;

/// Returns the message and the fix by which what `running` says is refused before anybody is asked, with the program at `url`.
fn unready(url: Option<&str>, running: Running) -> (String, String) {
    let refused = Ready::read(url.map(OsStr::new), running).err().unwrap();
    let (code, message, fix, _) = parts(&refused);
    assert_eq!(code, Code::Usage, "{message}");
    for token in [TOKEN, "fo_pool_beta_one"] {
        assert!(!format!("{message} {fix}").contains(token), "{message}");
    }
    (message, fix)
}

/// What the environment and the files of a line get wrong is refused before anybody is asked, each in words that name its variable or its flag and that hold nothing of a secret's file.
///
/// Scenario: what a good line says is read with no address of the program's, and with one that is none; then with a token's file that is not there, that others may read, that is empty and that holds another organisation's; with a key's file that holds the private half; and with a file of the sessions' values that is not there, that holds a list, and one of whose kinds holds a field that the program does not know.
///
/// Expected behavior:
/// - each is refused `usage`, in the words that stand here beside it, and with a fix that holds the words beside them;
/// - the good line itself is not refused.
#[test]
fn what_a_line_names_is_judged_before_anybody_is_asked() {
    let line = Line::new("pool-judged", TOKEN);
    let url = Some("https://cells.example");
    let running = |change: &dyn Fn(&mut Running)| {
        let mut running = line.running("acme");
        change(&mut running);
        running
    };
    let given =
        |flag: &str, name: &str| format!("What `{flag}` names, `{}`, ", line.at(name).display());
    let gone = |flag: &str| {
        format!("What `{flag}` names cannot be read: No such file or directory (os error 2).")
    };
    assert!(Ready::read(url.map(OsStr::new), line.running("acme")).is_ok());

    line.writes("open", TOKEN);
    let secret = |name: &str, text: &str| {
        line.writes(name, text);
        fs::set_permissions(line.at(name), Permissions::from_mode(0o600)).unwrap();
    };
    secret("empty", "");
    secret("another", "fo_pool_beta_one");
    line.writes("list.json", "[]");
    let mut unknown = json!(PoolSessions::sample());
    unknown["kinds"]["build"]["writable_rot"] = json!(true);
    line.writes("unknown.json", &unknown.to_string());
    let token = |name: &'static str| running(&|one| one.pool_token = line.at(name));
    let sessions = |name: &'static str| running(&|one| one.sessions = line.at(name));
    let private = running(&|one| one.order_key.clone_from(&line.engine));
    let cases = [
        (unready(None, line.running("acme")), "`FIRSTORDER_URL` is not set, and the runner has no server to call.".to_owned(), "Set `FIRSTORDER_URL`"),
        (unready(Some("cells.example"), line.running("acme")), "The address that `FIRSTORDER_URL` holds is neither `https://<host>`, with a port or without, nor `http://<loopback address>:<port>`.".to_owned(), "Give `FIRSTORDER_URL` the server's address"),
        (unready(url, token("nowhere")), gone("--pool-token"), "never the token's own text"),
        (unready(url, token("open")), given("--pool-token", "open") + "may be read or written by others than its owner.", "chmod 600"),
        (unready(url, token("empty")), "The token that `--pool-token`'s file holds is no token of ours: its text names no organisation.".to_owned(), "Give `--pool-token`'s file a token of the server's"),
        (unready(url, token("another")), "The token that `--pool-token` names is not one of the organisation `acme`, which `--organisation` names.".to_owned(), "`--pool`"),
        (unready(url, private), given("--order-key", "engine.key") + "holds no public key of P-256 in PEM.", "openssl pkey -in order-signing-key.pem -pubout > order-key.pem"),
        (unready(url, sessions("nowhere")), gone("--sessions"), "never a session's own text"),
        (unready(url, sessions("list.json")), given("--sessions", "list.json") + "holds no JSON object.", "`firstorder-pool`"),
    ];
    for ((message, fix), expected, mends) in cases {
        assert_eq!(message, expected);
        assert!(fix.contains(mends), "{fix}");
    }
    let (message, _) = unready(url, sessions("unknown.json"));
    assert!(
        message.starts_with(&given("--sessions", "unknown.json")),
        "{message}"
    );
    assert!(
        message.contains("unknown field `writable_rot`"),
        "{message}"
    );
}

/// Each start of a runner is another runner to its pool, by an id of its own, though its line is the same: the program tells by the id which one is active, so that one which started after another takes its place, and the one before is told so.
///
/// Scenario: what one line says is read twice, as two starts of it do.
///
/// Expected behavior:
/// - the two runners have two ids.
#[test]
fn two_starts_by_one_line_give_two_ids() {
    let line = Line::new("pool-ids", TOKEN);

    let [one, other] = [(); 2].map(|()| {
        let url = Some(OsStr::new("https://cells.example"));
        let ready = Ready::read(url, line.running("acme"));
        ready.ok().unwrap().runner.id
    });

    assert_ne!(one, other);
}
