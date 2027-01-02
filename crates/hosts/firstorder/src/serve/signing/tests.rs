// SPDX-License-Identifier: Apache-2.0
//! The keys that a front signs with and checks by, and that an engine signs with: the values that RFC 6979 publishes, a key replaced by another, and what is said of a key. What flow's check makes of a token that they signed is in `attempts`; the files that a key is read from, and those that it is not, are in the tests of `files`.

mod attempts;

use std::ffi::OsString;
use std::fs::{self, Permissions};
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};

use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use ring::rand::SystemRandom;
use ring::signature::{ECDSA_P256_SHA256_FIXED_SIGNING, EcdsaKeyPair, KeyPair};
use serde_json::{Value, json};
use tokio::runtime::Builder;
use wire::access::{KeyId, KnownKeys as _, Signature, Signatures as _};
use wire::flow::SignedOrder;

use super::{Keys, PUBLIC_HALF, Signer, order_key};
use crate::captured::Captured;
use crate::logged::logged;
use crate::logging::{filter, subscriber};
use crate::machine::runtime;

/// The point of the key of P-256 that RFC 6979 publishes in its appendix A.2.5: its x, then its y.
pub(super) const PUBLISHED: [&str; 2] = [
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
pub(crate) struct Folder(PathBuf);

impl Folder {
    /// Makes the empty folder of the test `test`.
    pub(crate) fn new(test: &str) -> Self {
        let name = format!("firstorder-signing-{test}-{}", std::process::id());
        let folder = std::env::temp_dir().join(name);
        fs::create_dir(&folder).unwrap();
        Self(folder)
    }

    /// Returns the folder's path.
    pub(crate) fn path(&self) -> &Path {
        &self.0
    }

    /// Writes a key drawn for the test, its private half to `<name>.key`, its owner's alone, and its public half to `<name>.pub`, which everybody reads, and returns the two paths.
    pub(crate) fn key(&self, name: &str) -> [PathBuf; 2] {
        let [private, public] = drawn();
        let [private_file, public_file] = [format!("{name}.key"), format!("{name}.pub")];
        [
            self.written(&private_file, "PRIVATE KEY", &private, 0o600),
            self.written(&public_file, "PUBLIC KEY", &public, 0o644),
        ]
    }

    /// Writes `der` in PEM as a `what` to the new file `name`, with the rights `mode`, and returns its path.
    pub(in crate::serve) fn written(
        &self,
        name: &str,
        what: &str,
        der: &[u8],
        mode: u32,
    ) -> PathBuf {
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
pub(super) fn drawn() -> [Vec<u8>; 2] {
    let (method, random) = (&ECDSA_P256_SHA256_FIXED_SIGNING, SystemRandom::new());
    let private = EcdsaKeyPair::generate_pkcs8(method, &random).unwrap();
    let pair = EcdsaKeyPair::from_pkcs8(method, private.as_ref(), &random).unwrap();
    let public = [&PUBLIC_HALF[..], pair.public_key().as_ref()].concat();
    [private.as_ref().to_vec(), public]
}

/// Returns `text` as the engine signs it whose private key the file `private` holds.
pub(crate) fn signed(private: &Path, text: String) -> SignedOrder {
    let keys = Keys::read_engines(private).unwrap();
    let signing = keys.sign(text.as_bytes());
    let runtime = runtime(Builder::new_current_thread()).unwrap();
    let signature = runtime.block_on(signing).unwrap();
    SignedOrder::new(text, keys.signing_key(), &signature)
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

/// A part that no line names a key for signs by one that it draws, another each time, and says on its log that it did, with nothing of the key.
///
/// Scenario: the keys of a front are drawn twice, and those of an engine once, while the program's log lines are kept at every level.
///
/// Expected behavior:
/// - each draw is one log line at `info`, which says that a key was drawn and for which part, and nothing else;
/// - what the first signs, the first holds, and neither the second of the same part nor the other part's does.
#[tokio::test]
async fn a_key_is_drawn_anew_each_time_and_told_by_one_log_line() {
    let captured = Captured::by(|kept| subscriber(filter(Some(OsString::from("trace"))).0, kept));

    let drawn = [Signer::Front, Signer::Front, Signer::Engine];
    let drawn = drawn.map(|of| Keys::drawn(of).unwrap());
    let [first, ..] = &drawn;
    let signature = first.sign(b"said").await.unwrap();
    let holds = |keys: &Keys| keys.holds(first.signing_key(), b"said", &signature);
    let held = drawn.each_ref().map(holds);
    let lines: Vec<Value> = captured.lines().iter().map(|line| logged(line)).collect();

    let told = ["front", "front", "engine"].map(|part| {
        json!({
            "level": "INFO",
            "event": "serve.signing_key",
            "outcome": "drawn",
            "part": part,
            "target": "firstorder::serve::signing",
        })
    });
    assert_eq!(lines, told);
    assert_eq!(held, [true, false, false]);
}

/// What a runner (of a pool) is given to check its engine's work orders by is the public half of the file that its line names, and what it hands each session is that half alone, whatever else the file holds.
///
/// Scenario: one file holds an engine's private half and then its public one; it is read as the key that work orders are checked by.
///
/// Expected behavior:
/// - the key that is read holds what the engine signed, and not what another engine did;
/// - the text is the public half in PEM, in lines of 64 characters as `openssl` writes them, and holds nothing of the private one.
#[test]
fn a_session_is_given_the_public_half_of_the_engines_key_alone() {
    let folder = Folder::new("orders");
    let [engine, public] = folder.key("engine");
    let [another, _] = folder.key("another");
    let [private, half] = [&engine, &public].map(|path| fs::read_to_string(path).unwrap());
    let both = folder.path().join("both.pem");
    fs::write(&both, format!("{private}{half}")).unwrap();
    fs::set_permissions(&both, Permissions::from_mode(0o644)).unwrap();

    let (known, text) = order_key(&both).unwrap();

    let held = [&engine, &another].map(|key| {
        let signed = signed(key, "an order".to_owned());
        let (by, signature) = signed.signed_by().unwrap();
        known.holds(&by, signed.text.as_bytes(), &signature)
    });
    assert_eq!(held, [true, false]);
    let body = half.lines().nth(1).unwrap();
    let (first, second) = body.split_at(64);
    assert_eq!(
        text,
        format!("-----BEGIN PUBLIC KEY-----\n{first}\n{second}\n-----END PUBLIC KEY-----\n")
    );
}
