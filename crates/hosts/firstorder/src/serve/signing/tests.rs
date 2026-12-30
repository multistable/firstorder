// SPDX-License-Identifier: Apache-2.0
//! The keys that a front signs with and checks by: the values that RFC 6979 publishes, a key replaced by another, the files that a key is read from and those that it is not, and what is said of a key. What flow's check makes of a token that they signed is in `attempts`.

mod attempts;

use std::ffi::OsString;
use std::fs::{self, Permissions};
use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;

use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use ring::rand::SystemRandom;
use ring::signature::{ECDSA_P256_SHA256_FIXED_SIGNING, EcdsaKeyPair, KeyPair};
use serde_json::{Value, json};
use wire::access::{KeyId, Signature, Signatures};
use wire::{Code, Open};

use super::{Half, Keys, PUBLIC_HALF};
use crate::captured::Captured;
use crate::logged::logged;
use crate::logging::{filter, subscriber};
use crate::refused::parts;

/// The point of the key of P-256 that RFC 6979 publishes in its appendix A.2.5: its x, then its y.
const PUBLISHED: [&str; 2] = [
    "60fed4ba255a9d31c961eb74c6356d68c049b8923b61fa6ce669622e60f29fb6",
    "7903fe1008b8bc99a41ae9e95628bc64f2f1b20c2d7e9f5177a3c294d4462299",
];

/// The signature with SHA-256 of `sample` that the same appendix publishes: its r, then its s.
const OF_SAMPLE: [&str; 2] = [
    "efd48b2aacb6a8fd1140dd9cd45e81d69d2c877b56aaf991c34d0ea84eaf3716",
    "f7cb1c942d657c41d436c7a1b6e29f65f3e900dbb9aff4064dc4ab2f843acda8",
];

/// The signature with SHA-256 of `test` that it publishes.
const OF_TEST: [&str; 2] = [
    "f1abb023518351cd71d881567b1ea663ed3efcf6c5132b354f28d3b0b7d38367",
    "019f4113742a2b14bd25926b49c649155f267e60d3814b4c0cc84250e46f0083",
];

/// The id of the published key, the SHA-256 of its members as RFC 7638 writes them, which a program other than this one computed, once it had computed the one that RFC 7638 publishes for its own example.
const PUBLISHED_ID: &str = "DOvxvJiAdIqVWIkFt5hDtCunXLF0BV4-JGv4f-ALSm0";

/// A folder of a test's own under the system's folder of temporary files, which is removed with all that it holds once the test drops it.
pub(in crate::serve) struct Folder(PathBuf);

impl Folder {
    /// Makes the empty folder of the test `test`.
    pub(in crate::serve) fn new(test: &str) -> Self {
        let name = format!("firstorder-signing-{test}-{}", std::process::id());
        let folder = std::env::temp_dir().join(name);
        fs::create_dir(&folder).unwrap();
        Self(folder)
    }

    /// Writes a key drawn for the test, its private half to `<name>.key`, its owner's alone, and its public half to `<name>.pub`, which everybody reads, and returns the two paths.
    pub(in crate::serve) fn key(&self, name: &str) -> [PathBuf; 2] {
        let [private, public] = drawn();
        let [private_file, public_file] = [format!("{name}.key"), format!("{name}.pub")];
        [
            self.written(&private_file, "PRIVATE KEY", &private, 0o600),
            self.written(&public_file, "PUBLIC KEY", &public, 0o644),
        ]
    }

    /// Writes `der` in PEM as a `what` to the new file `name`, with the rights `mode`, and returns its path.
    fn written(&self, name: &str, what: &str, der: &[u8], mode: u32) -> PathBuf {
        let path = self.0.join(name);
        let body = STANDARD.encode(der);
        let text = format!("-----BEGIN {what}-----\n{body}\n-----END {what}-----\n");
        fs::write(&path, text).unwrap();
        fs::set_permissions(&path, Permissions::from_mode(mode)).unwrap();
        path
    }
}

impl Drop for Folder {
    /// Removes the folder, and leaves what cannot be removed.
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

/// Returns a private key drawn for the test, as PKCS#8, and its public half as a file holds one, both in DER.
fn drawn() -> [Vec<u8>; 2] {
    let (method, random) = (&ECDSA_P256_SHA256_FIXED_SIGNING, SystemRandom::new());
    let private = EcdsaKeyPair::generate_pkcs8(method, &random).unwrap();
    let pair = EcdsaKeyPair::from_pkcs8(method, private.as_ref(), &random).unwrap();
    let public = [&PUBLIC_HALF[..], pair.public_key().as_ref()].concat();
    [private.as_ref().to_vec(), public]
}

/// Returns the signature whose r and s are `halves`, in hexadecimal.
fn signature(halves: [&str; 2]) -> Signature {
    Signature::new(hex::decode(halves.concat()).unwrap().try_into().unwrap())
}

/// A signature that a standard publishes is known by its key, for its message alone, and by no other key; so what is checked is ECDSA over P-256 with SHA-256, its r and its s one after the other.
///
/// Scenario: the public half of the key of RFC 6979's appendix A.2.5 is in the file that signs nothing, beside a key drawn for the test, which signs. The appendix's signatures of `sample` and of `test` are checked, each for both messages; then the first with its last bit turned, and by the key that signs.
///
/// Expected behavior:
/// - each signature is held for its own message and not for the other;
/// - a signature with one bit turned is not held, and nor is one that is asked of another key;
/// - the published key's id is its thumbprint, as RFC 7638 says.
#[test]
fn a_published_signature_is_known_by_its_key_for_its_message_alone() {
    let folder = Folder::new("published");
    let [private, _] = folder.key("own");
    let point = hex::decode(PUBLISHED.concat()).unwrap();
    let public = [&PUBLIC_HALF[..], &[4], &point].concat();
    let public = folder.written("published.pub", "PUBLIC KEY", &public, 0o644);

    let keys = Keys::read(&private, Some(&public)).unwrap();
    let id = KeyId::read(PUBLISHED_ID).unwrap();
    let held = [OF_SAMPLE, OF_TEST].map(|halves| {
        [&b"sample"[..], b"test"].map(|message| keys.holds(&id, message, &signature(halves)))
    });
    let mut turned = *signature(OF_SAMPLE).bytes();
    turned[63] ^= 1;
    let turned = keys.holds(&id, b"sample", &Signature::new(turned));
    let by_another = keys.holds(keys.signing_key(), b"sample", &signature(OF_SAMPLE));

    assert_eq!(held, [[true, false], [false, true]]);
    assert_eq!([turned, by_another], [false, false]);
}

/// A key is replaced with nothing that it signed lost: a front that signs by the next key, and is given the last one's public half, takes what either signed, and signs by the next alone.
///
/// Scenario: a front signs a message by a first key. A second front signs by a second key and is given the first one's public half; a third signs by the second key, and is given no other.
///
/// Expected behavior:
/// - the second front holds the first one's signature and its own, and each names the key that made it: the two ids differ;
/// - the third holds the second's, by the second key's id, and not the first's.
#[tokio::test]
async fn a_key_that_was_replaced_signs_nothing_and_is_still_checked_by() {
    let folder = Folder::new("replaced");
    let [first, first_public] = folder.key("first");
    let [second, _] = folder.key("second");
    let fronts = [
        Keys::read(&first, None).unwrap(),
        Keys::read(&second, Some(&first_public)).unwrap(),
        Keys::read(&second, None).unwrap(),
    ];
    let [before, during, after] = &fronts;

    let old = before.sign(b"said").await.unwrap();
    let new = during.sign(b"said").await.unwrap();
    let held = |front: &Keys| {
        [(before, &old), (during, &new)]
            .map(|(by, signature)| front.holds(by.signing_key(), b"said", signature))
    };

    assert_eq!([held(during), held(after)], [[true, true], [false, true]]);
    assert_ne!(before.signing_key(), during.signing_key());
    assert_eq!(during.signing_key(), after.signing_key());
}

/// The file of a private half is read only where its owner alone may read and write it, or, where root owns it, its group may read it too; and that of a public half only where its owner alone may write it.
///
/// Scenario: a table of rights, of a file of a person's and of one of root's, is judged for each half, since a test's user cannot give a file to root. Then a key's private half is written with each of the rights that a person's file may have, and its public half beside it, and both are read.
///
/// Expected behavior:
/// - a private half is kept with 600 and 400 whoever owns it, and with 640 and 440 where root does; never with a right of everybody else, or one of the group to write or to run;
/// - a public half is kept with 644 and 444, and not with 664 or 646;
/// - the file that others may read is refused `usage`, with its path and the way to mend it, and one that its owner alone may read is read.
#[test]
fn a_keys_file_is_read_only_where_it_is_its_owners_alone() {
    let kept = |half: Half, owner: u32| {
        let rights = [
            0o600, 0o400, 0o640, 0o440, 0o660, 0o650, 0o604, 0o602, 0o601,
        ];
        let kept = rights.map(|mode| half.is_owners(0o100_000 | mode, owner));
        let kept = rights.into_iter().zip(kept).filter(|(_, kept)| *kept);
        kept.map(|(mode, _)| mode).collect::<Vec<u32>>()
    };
    let public = [0o644, 0o444, 0o664, 0o646].map(|mode| Half::Public.is_owners(mode, 501));
    assert_eq!(kept(Half::Private, 501), [0o600, 0o400]);
    assert_eq!(kept(Half::Private, 0), [0o600, 0o400, 0o640, 0o440]);
    assert_eq!(public, [true, true, false, false]);

    let folder = Folder::new("rights");
    let [private, public] = folder.key("key");
    let refused = [0o600, 0o400, 0o640, 0o644].map(|mode| {
        fs::set_permissions(&private, Permissions::from_mode(mode)).unwrap();
        Keys::read(&private, None).err().map(|why| parts(&why))
    });
    fs::set_permissions(&private, Permissions::from_mode(0o600)).unwrap();
    fs::set_permissions(&public, Permissions::from_mode(0o666)).unwrap();
    let written_by_others = Keys::read(&private, Some(&public)).unwrap_err();

    let [private, public] = [private, public].map(|path| path.display().to_string());
    let open = Some((
        Open::Known(Code::Usage),
        format!(
            "The file that `--signing-key` names, `{private}`, may be read or written by others than its owner."
        ),
        format!(
            "Let its owner alone read it, as `chmod 600 {private}`, or its group too where root owns it, as `chmod 440 {private}`; and make another key where others may have read this one."
        ),
        json!({ "path": private }),
    ));
    assert_eq!(refused, [None, None, open.clone(), open]);
    assert_eq!(
        parts(&written_by_others),
        (
            Open::Known(Code::Usage),
            format!(
                "The file that `--checking-key` names, `{public}`, may be written by others than its owner."
            ),
            format!("Let its owner alone write it, as `chmod 644 {public}`."),
            json!({ "path": public }),
        )
    );
}

/// A file that holds no such key is refused, by its path, with how to make one and with nothing of what it holds.
///
/// Scenario: as the key that signs are given a path where no file is, a key's public half, the key in the form that opens `BEGIN EC PRIVATE KEY`, and a text of no PEM; and as the key that signs nothing, a key's private half, which its owner alone may write.
///
/// Expected behavior:
/// - each is refused `usage`: the first since it cannot be read, and each other since it holds no such key of P-256, with the command that makes one, whose curve is asked for by its name;
/// - no refusal holds a line of the file.
#[test]
fn a_file_that_holds_no_such_key_is_refused_with_none_of_it() {
    let folder = Folder::new("keyless");
    let [private, public] = folder.key("key");
    let other_form = folder.written(
        "other.key",
        "EC PRIVATE KEY",
        &[0x30, 0x03, 0x02, 0x01, 0x01],
        0o600,
    );
    let text = folder.0.join("text.key");
    fs::write(&text, "Okapiwords\n").unwrap();
    for path in [&public, &text] {
        fs::set_permissions(path, Permissions::from_mode(0o600)).unwrap();
    }
    let signing = [&folder.0.join("nowhere.key"), &public, &other_form, &text];
    let mut held = vec!["Okapiwords".to_owned()];
    for path in [&private, &public, &other_form] {
        let text = fs::read_to_string(path).unwrap();
        held.push(text.lines().nth(1).unwrap().to_owned());
    }

    let read = |private, public| parts(&Keys::read(private, public).unwrap_err());
    let mut refused: Vec<_> = signing.iter().map(|path| read(path, None)).collect();
    refused.push(read(&private, Some(&private)));

    let messages: Vec<_> = refused.iter().map(|(_, message, _, _)| message).collect();
    let is_none = "holds no private key of P-256 in PEM, as PKCS#8 with its public half.";
    let ends = [
        "cannot be read: No such file or directory (os error 2).",
        is_none,
        is_none,
        is_none,
        "holds no public key of P-256 in PEM.",
    ];
    for (message, end) in messages.iter().zip(ends) {
        assert!(message.ends_with(end), "{message}");
    }
    assert!(messages[4].starts_with("The file that `--checking-key` names, `"));
    assert_eq!(
        refused[1].2,
        "Make one with `openssl genpkey -algorithm EC -pkeyopt ec_paramgen_curve:P-256 -pkeyopt ec_param_enc:named_curve`."
    );
    for (code, message, fix, details) in &refused {
        assert_eq!(*code, Open::Known(Code::Usage));
        let said = format!("{message}{fix}{details}");
        assert!(!held.iter().any(|line| said.contains(line)), "{said}");
    }
}

/// What is printed of the keys is their ids, which are no secret, and nothing else.
///
/// Scenario: the keys of a front that signs by a key and is given the public half of another are printed for a person who debugs.
///
/// Expected behavior:
/// - the text is the two ids, each under what its key does, and no more.
#[test]
fn keys_are_printed_by_their_ids_alone() {
    let folder = Folder::new("printed");
    let [private, _] = folder.key("own");
    let [other, public] = folder.key("other");
    let keys = Keys::read(&private, Some(&public)).unwrap();
    let other = Keys::read(&other, None).unwrap();

    let [own, other] = [&keys, &other].map(|keys| keys.signing_key().as_str().to_owned());
    assert_eq!(
        format!("{keys:?}"),
        format!("Keys {{ signing: \"{own}\", checking: Some(\"{other}\") }}")
    );
}

/// A front that no line names a key for signs by one that it draws, another each time, and says on its log that it did, with nothing of the key.
///
/// Scenario: the keys are drawn twice, while the program's log lines are kept at every level.
///
/// Expected behavior:
/// - each draw is one log line at `info`, which says that a key was drawn, and nothing else;
/// - what the first signs, the first holds and the second does not.
#[tokio::test]
async fn a_key_is_drawn_anew_each_time_and_told_by_one_log_line() {
    let captured = Captured::by(|kept| subscriber(filter(Some(OsString::from("trace"))).0, kept));

    let [first, second] = [Keys::drawn(), Keys::drawn()].map(Result::unwrap);
    let signature = first.sign(b"said").await.unwrap();
    let held = [&first, &second].map(|keys| keys.holds(first.signing_key(), b"said", &signature));
    let lines: Vec<Value> = captured.lines().iter().map(|line| logged(line)).collect();

    let drawn = json!({
        "level": "INFO",
        "event": "serve.signing_key",
        "outcome": "drawn",
        "target": "firstorder::serve::signing",
    });
    assert_eq!(lines, [drawn.clone(), drawn]);
    assert_eq!(held, [true, false]);
}
