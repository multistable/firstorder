// SPDX-License-Identifier: Apache-2.0
//! The file that the secret of the app's deliveries is read from: what of it is the secret, each file that is refused, with how it is mended and with nothing of what it holds, and what a front that was given none says.

use std::ffi::OsString;
use std::fs::{self, Permissions};
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};

use access_infrastructure::PostgresRoutes;
use axum::http::{HeaderMap, HeaderValue};
use landing_infrastructure::deliveries::verify;
use serde_json::{Value, json};
use wire::{Code, Open};

use super::super::signing::tests::Folder;
use super::super::tests::fresh;
use super::super::{binding, stores};
use super::{SECRET, receiving, secret};
use crate::captured::Captured;
use crate::logged::logged;
use crate::logging::{filter, subscriber};
use crate::machine::private::Unfit;
use crate::refused::parts;

/// The key of the second test case of RFC 4231, as the app's secret.
const PUBLISHED: &str = "Jefe";

/// The data of that test case, as a delivery's body.
const BODY: &[u8] = b"what do ya want for nothing?";

/// The HMAC-SHA256 that it publishes of the two, as GitHub writes a signature.
const SIGNATURE: &str = "sha256=5bdcc146bf60754e6a042426089575c75a003f089d2739839dec58b964ec3843";

/// What a file that holds no secret is said to be.
const NONE: &str = "holds no secret: it is empty or white space alone, holds a NUL character, or is no text of UTF-8";

/// Writes `held` to the file `secret` of `folder`, with the rights `mode`, and returns its path.
fn written(folder: &Folder, held: &[u8], mode: u32) -> PathBuf {
    let path = folder.path().join("secret");
    fs::write(&path, held).unwrap();
    fs::set_permissions(&path, Permissions::from_mode(mode)).unwrap();
    path
}

/// Returns the refusal `usage` of the file `path`, which was opened, for `why` and with `fix`, as [`parts`] takes one apart.
fn refusal(path: &Path, why: &str, fix: &str) -> (Open<Code>, String, String, Value) {
    let shown = path.display().to_string();
    (
        Open::Known(Code::Usage),
        format!("What `--delivery-secret` names, `{shown}`, {why}."),
        fix.to_owned(),
        json!({ "path": shown }),
    )
}

/// The secret is what its file holds, character by character, but for one end of a line after it, which an editor writes and nobody sees; so a program whose file ends in a line takes what the app signs, and none whose file holds anything else does.
///
/// Scenario: the file holds the key of the second test case of RFC 4231 alone; with a line feed after it, and with a carriage return and a line feed; and then with two line feeds after it, a space, a space and a line feed, a carriage return alone, and a space before it. A delivery whose signature that test case publishes is judged by each secret that was read.
///
/// Expected behavior:
/// - by each of the first three it is the forge's;
/// - by none of the others is it.
#[test]
fn one_end_of_a_line_is_taken_off_the_secret_and_no_more() {
    let folder = Folder::new("line");
    let lines = [
        ("x-hub-signature-256", SIGNATURE),
        ("x-github-delivery", "a"),
        ("x-github-event", "push"),
    ];
    let named = lines.map(|(name, value)| (name.parse().unwrap(), HeaderValue::from_static(value)));
    let headers = HeaderMap::from_iter(named);

    let ends = ["", "\n", "\r\n", "\n\n", " ", " \n", "\r"];
    let mut held = ends.map(|end| format!("{PUBLISHED}{end}")).to_vec();
    held.push(format!(" {PUBLISHED}"));
    let forges: Vec<bool> = held
        .iter()
        .map(|held| {
            let read = secret(&written(&folder, held.as_bytes(), 0o600));
            verify(&headers, BODY, &read.ok().unwrap()).is_ok()
        })
        .collect();

    assert_eq!(
        forges,
        [true, true, true, false, false, false, false, false]
    );
}

/// A file that holds no secret is refused by its path, with what to write to it and with nothing of what it holds, since a program that took one would take what anyone signs.
///
/// Scenario: the file is empty; holds one line feed; holds a space and a line feed; holds two words with a NUL character between them; and holds a word with a byte after it that is no text.
///
/// Expected behavior:
/// - each is refused `usage`, in one sentence, with one fix.
#[test]
fn a_file_that_holds_no_secret_is_refused_with_none_of_it() {
    let folder = Folder::new("secretless");
    let held: [&[u8]; 5] = [b"", b"\n", b" \n", b"tapir\0okapi", b"tapir\xFF"];

    let fix = "Write to the file the secret that the forge's app signs its deliveries with, and nothing else: it is taken as it stands there, but for one end of a line after it.";
    for held in held {
        let path = written(&folder, held, 0o600);
        let refused = secret(&path).unwrap_err();
        assert_eq!(parts(&refused), refusal(&path, NONE, fix), "{held:?}");
    }
}

/// A file that others than its owner may read is refused with the rights to give it, and what is no file, or cannot be opened, in words that never say back a name that may be the secret's own text.
///
/// Scenario: the file of a secret is read with each of four rights; then the folder that holds it is read as one, and a path where no file is.
///
/// Expected behavior:
/// - it is read with 600 and 400, and refused `usage` with 640 and 604, with its path, the rights to give it and what to do where others may have read it;
/// - the folder is refused as no file, by its path;
/// - the path where none is is refused with the flag under `argument`, and is nowhere in the refusal.
#[test]
fn a_secrets_file_that_others_may_read_is_refused_with_how_to_mend_it() {
    let folder = Folder::new("rights of a secret");
    let read = [0o600, 0o400, 0o640, 0o604].map(|mode| {
        let path = written(&folder, b"tapir okapi", mode);
        let refused = secret(&path).err().map(|why| parts(&why));
        fs::remove_file(&path).unwrap();
        refused
    });
    let no_file = secret(folder.path()).unwrap_err();
    let nowhere = secret(&folder.path().join("tapirwords")).unwrap_err();

    let path = folder.path().join("secret");
    let shared = Some(refusal(
        &path,
        "may be read or written by others than its owner",
        &format!(
            "Let its owner alone read it, as `chmod 600 '{}'`; then, where others may have read it, give the app another secret, and write that one to the file.",
            path.display()
        ),
    ));
    assert_eq!(read, [None, None, shared.clone(), shared]);
    assert_eq!(
        parts(&no_file),
        refusal(
            folder.path(),
            "is a folder, a pipe or a device, and no file",
            "Give `--delivery-secret` the path of the secret's own file.",
        )
    );
    assert_eq!(
        parts(&nowhere),
        (
            Open::Known(Code::Usage),
            "What `--delivery-secret` names cannot be read: No such file or directory (os error 2).".to_owned(),
            "Give `--delivery-secret` the path of a file, and never the secret's own text: a file that the user who runs this program owns, or root, and that this user may read.".to_owned(),
            json!({ "argument": "--delivery-secret" }),
        )
    );
}

/// A file that the program's user cannot mend is refused in words that say who has to.
///
/// Scenario: the refusal of a file of another user's, and of one of root's that everybody may read, is each asked for by its reason, since a test's user can give no file to another.
///
/// Expected behavior:
/// - of another user's, it says that the program's user has to own it, or root, and that the app is given another secret;
/// - of root's, it says that root gives it to one group that the program's user is in, by `chmod 440`.
#[test]
fn a_secrets_file_that_another_user_has_to_mend_is_refused_in_words_that_say_who() {
    let path = Path::new("/secrets/one");

    let [anothers, roots] =
        [Unfit::Anothers, Unfit::SharedByRoot].map(|why| parts(&SECRET.barred(path, why)));

    assert_eq!(
        anothers,
        refusal(
            path,
            "is another user's: neither the user who runs this program nor root owns it",
            "The user who runs this program has to own the file, or root, since whoever owns it has its secret. Give the app another secret, and write that one to a new file as the user who runs this program; or, where the file is mounted, have it mounted as root's.",
        )
    );
    assert_eq!(
        roots,
        refusal(
            path,
            "may be read or written by others than root and a group that reads it",
            "As root, let one group alone read it, as `chmod 440 /secrets/one`, with the user who runs this program in that group, or have it mounted so; then, where others may have read it, give the app another secret, and write that one to the file.",
        )
    );
}

/// A front that was given no secret takes no app's deliveries, and says so once as it starts; one that was given one says nothing of it.
///
/// Scenario: what takes deliveries in is made with no secret, and then with one, while the program's log lines are kept at every level.
///
/// Expected behavior:
/// - with none there is nothing that takes them in, and one log line at `info`, which says that no secret was given;
/// - with one there is, and no line.
#[tokio::test]
async fn a_front_with_no_secret_takes_no_delivery_and_says_so() {
    let test = fresh().await;
    let folder = Folder::new("told");
    let given = secret(&written(&folder, b"tapir okapi", 0o600)).ok();
    let captured = Captured::by(|kept| subscriber(filter(Some(OsString::from("trace"))).0, kept));

    let taken = [None, given].map(|secret| {
        let routes = PostgresRoutes::new(test.database().clone());
        let made = stores(binding(test.database().clone()));
        receiving(secret, routes, move |of| made(of).board).is_some()
    });
    let lines: Vec<Value> = captured.lines().iter().map(|line| logged(line)).collect();
    drop(captured);
    test.remove().await.unwrap();

    assert_eq!(taken, [false, true]);
    assert_eq!(
        lines,
        [json!({
            "level": "INFO",
            "event": "serve.delivery_secret",
            "outcome": "none",
            "target": "firstorder::serve::deliveries",
        })]
    );
}
