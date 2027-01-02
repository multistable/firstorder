// SPDX-License-Identifier: Apache-2.0
//! What a line gives the engine of the forge's app, read: a client secret's file is judged as the file of the deliveries' secret is, and refused in its own flag's words, and a client id that is none is refused; neither is ever said back.

use std::fs::{self, Permissions};
use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;

use cli::AppGiven;
use serde_json::{Value, json};
use wire::{Code, Open};

use super::super::super::signing::tests::Folder;
use super::read;
use crate::refused::parts;

/// A refusal, as [`parts`] takes one apart.
type Parts = (Open<Code>, String, String, Value);

/// Returns a made-up app as a line gives it, whose client secret's file is `secret`.
fn given(secret: PathBuf) -> AppGiven {
    AppGiven {
        client: "made-up-client-id".to_owned(),
        secret,
    }
}

/// Writes `held` to a file of `folder` with the rights `mode`, reads the app whose client secret's file it is, and returns the file's path and the refusal; none where the app is read.
fn outcome(folder: &Folder, held: &[u8], mode: u32) -> (String, Option<Parts>) {
    let path = folder.path().join("client-secret");
    fs::write(&path, held).unwrap();
    fs::set_permissions(&path, Permissions::from_mode(mode)).unwrap();
    let refused = read(&given(path.clone())).err().map(|why| parts(&why));
    fs::remove_file(&path).unwrap();
    (path.display().to_string(), refused)
}

/// A client secret's file that others than its owner may read is refused with the rights to give it, and what is no file, or cannot be opened, in words that never say back a name that may be the secret's own text.
///
/// Scenario: the file of a client secret is read with each of four rights; then the folder that holds it is read as one, and a path where no file is.
///
/// Expected behavior:
/// - it is read with 600 and 400, and refused `usage` with 640 and 604, with its path, the rights to give it and what to do where others may have read it;
/// - the folder is refused as no file, by its path;
/// - the path where none is is refused with the flag under `argument`, and is nowhere in the refusal.
#[test]
fn a_client_secrets_file_that_others_may_read_is_refused_with_how_to_mend_it() {
    let folder = Folder::new("rights of a client secret");
    let read_with = |mode| outcome(&folder, b"tapir-okapi", mode);
    let [owners, kept, groups, everybodys] = [0o600, 0o400, 0o640, 0o604].map(read_with);
    let refused = |path: PathBuf| parts(&read(&given(path)).err().unwrap());
    let no_file = refused(folder.path().to_owned());
    let nowhere = refused(folder.path().join("tapirwords"));

    let path = owners.0.clone();
    let shared = (
        Open::Known(Code::Usage),
        format!(
            "What `--client-secret` names, `{path}`, may be read or written by others than its owner."
        ),
        format!(
            "Let its owner alone read it, as `chmod 600 '{path}'`; then, where others may have read it, give the app another client secret, and write that one to the file."
        ),
        json!({ "path": path }),
    );
    assert_eq!((owners.1, kept.1), (None, None));
    assert_eq!(
        (groups.1, everybodys.1),
        (Some(shared.clone()), Some(shared))
    );
    let itself = folder.path().display().to_string();
    assert_eq!(
        no_file,
        (
            Open::Known(Code::Usage),
            format!(
                "What `--client-secret` names, `{itself}`, is a folder, a pipe or a device, and no file."
            ),
            "Give `--client-secret` the path of the client secret's own file.".to_owned(),
            json!({ "path": itself }),
        )
    );
    assert_eq!(
        nowhere,
        (
            Open::Known(Code::Usage),
            "What `--client-secret` names cannot be read: No such file or directory (os error 2).".to_owned(),
            "Give `--client-secret` the path of a file, and never the client secret's own text: a file that the user who runs this program owns, or root, and that this user may read.".to_owned(),
            json!({ "argument": "--client-secret" }),
        )
    );
}

/// A file that holds no client secret is refused by its path, with what to write to it and with nothing of what it holds, so that an engine never starts with one that the forge would refuse at each consent.
///
/// Scenario: the file is empty; holds one line feed; holds two words with a space between them; holds two lines; and holds a word with a byte after it that is no text.
///
/// Expected behavior:
/// - each is refused `usage`, in one sentence, with one fix.
#[test]
fn a_file_that_holds_no_client_secret_is_refused_with_none_of_it() {
    let folder = Folder::new("no client secret");
    let held: [&[u8]; 5] = [b"", b"\n", b"tapir okapi", b"tapir\nokapi\n", b"tapir\xFF"];

    for held in held {
        let (path, refused) = outcome(&folder, held, 0o600);

        let expected = (
            Open::Known(Code::Usage),
            format!(
                "What `--client-secret` names, `{path}`, holds no client secret: it is empty, or holds what is no visible character of ASCII, as a space."
            ),
            "Write to the file the client secret that the forge gave its app, and nothing else: it is taken as it stands there, but for one end of a line after it.".to_owned(),
            json!({ "path": path }),
        );
        assert_eq!(refused, Some(expected), "{held:?}");
    }
}

/// A text that is no client id is refused by its flag, before the secret's file is read, and is never said back, since it may be the secret, given to the wrong flag.
///
/// Scenario: the line gives as the client id nothing at all, two words, and a word with a line's end after it, each beside a secret's file that is not there.
///
/// Expected behavior:
/// - each is refused `usage`, with the flag under `argument` and what a client id is, and with nothing of what was given.
#[test]
fn a_text_that_is_no_client_id_is_refused_and_never_said_back() {
    for client in ["", "tapir okapi", "tapir\n"] {
        let app = AppGiven {
            client: client.to_owned(),
            ..given("/firstorder-no-such-folder/client-secret".into())
        };

        let refused = parts(&read(&app).err().unwrap());

        let expected = (
            Open::Known(Code::Usage),
            "What `--app-client` gives is not a client id, which has one character at least, and none but the visible ones of ASCII.".to_owned(),
            "Give `--app-client` the client id of the forge's app, as the app's own page at the forge says it.".to_owned(),
            json!({ "argument": "--app-client" }),
        );
        assert_eq!(refused, expected, "{client:?}");
    }
}
