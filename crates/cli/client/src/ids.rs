// SPDX-License-Identifier: Apache-2.0
//! The ids that a run of the command line makes, each made from the run's key, so that the same line sent again under its key is the same command.

use sha2::{Digest, Sha256};
use wire::board::{AskId, CardId, CommandKey, CommentId, ConsultId, LinkId};

/// The namespace that each id is made in: the one of URLs, as RFC 9562 names it.
const NAMESPACE: [u8; 16] = [
    0x6b, 0xa7, 0xb8, 0x11, 0x9d, 0xad, 0x11, 0xd1, 0x80, 0xb4, 0x00, 0xc0, 0x4f, 0xd4, 0x30, 0xc8,
];

/// Returns the id of the card that a `create` under `key` makes.
#[must_use]
pub fn card(key: &CommandKey) -> CardId {
    CardId::of_bytes(made("card", key))
}

/// Returns the id of the card of each piece that a `split` under `key` makes, in the order of the pieces, without end: the first is made of the name `piece 1 <key>`, the next of `piece 2 <key>`.
pub fn pieces(key: &CommandKey) -> impl Iterator<Item = CardId> {
    (1_u64..).map(move |n| CardId::of_bytes(made(&format!("piece {n}"), key)))
}

/// Returns the id of the comment that a `comment` under `key` makes.
#[must_use]
pub fn comment(key: &CommandKey) -> CommentId {
    CommentId::of_bytes(made("comment", key))
}

/// Returns the id of the link that a `link` under `key` makes.
#[must_use]
pub fn link(key: &CommandKey) -> LinkId {
    LinkId::of_bytes(made("link", key))
}

/// Returns the id of the ask that an `ask` under `key` makes.
#[must_use]
pub fn ask(key: &CommandKey) -> AskId {
    AskId::of_bytes(made("ask", key))
}

/// Returns the id of the consult that a `consult` under `key` makes.
#[must_use]
pub fn consult(key: &CommandKey) -> ConsultId {
    ConsultId::of_bytes(made("consult", key))
}

/// Returns the bytes of a UUID of version 8, in the name-based form over SHA-256 that RFC 9562 shows (its appendix B.2): the first 16 bytes of the SHA-256 of [`NAMESPACE`] and the name `<of> <key>`, with the version and the variant set. `of` says what the id is of, so that the ids of one key differ.
fn made(of: &str, key: &CommandKey) -> [u8; 16] {
    let mut hash = Sha256::new();
    hash.update(NAMESPACE);
    hash.update(format!("{of} {key}").as_bytes());
    let digest = hash.finalize();
    let mut bytes = [0_u8; 16];
    for (byte, made) in bytes.iter_mut().zip(digest.iter()) {
        *byte = *made;
    }
    let [_, _, _, _, _, _, six, _, eight, ..] = &mut bytes;
    *six = (*six & 0x0f) | 0x80;
    *eight = (*eight & 0x3f) | 0x80;
    bytes
}
