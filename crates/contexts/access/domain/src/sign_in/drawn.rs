// SPDX-License-Identifier: Apache-2.0
//! What a request to sign in draws at random, 32 bytes at a time, written as 43 characters of the URL-safe alphabet; and the digest that is kept in place of a text that only its holder should have.

use std::fmt::{self, Debug, Formatter};

use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use sha2::{Digest as _, Sha256};

/// How many characters 32 bytes are in the URL-safe alphabet, unpadded.
const CHARACTERS: usize = 43;

/// 32 bytes that a caller drew at random, written as 43 characters of the URL-safe alphabet, `A` to `Z`, `a` to `z`, `0` to `9`, `-` and `_`. Its `Debug` writes none of them, so that no type that holds one has to hide it again.
#[derive(Clone, PartialEq, Eq)]
pub(super) struct Drawn(String);

impl Drawn {
    /// Returns `random` as it is written.
    pub(super) fn made(random: &[u8; 32]) -> Self {
        Self(URL_SAFE_NO_PAD.encode(random))
    }

    /// Reads `text`, and refuses any but 43 characters of the URL-safe alphabet.
    pub(super) fn read(text: &str) -> Result<Self, NotDrawn> {
        let alphabet = text
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-' || byte == b'_');
        if text.len() == CHARACTERS && alphabet {
            Ok(Self(text.to_owned()))
        } else {
            Err(NotDrawn)
        }
    }

    /// Returns its 43 characters.
    pub(super) fn written(&self) -> &str {
        &self.0
    }
}

impl Debug for Drawn {
    /// Writes that there is something, and never what.
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        formatter.write_str("…")
    }
}

/// The digest of a text: its sha256, kept in its place, so that what a store holds is of no use to whoever reads it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Digest([u8; 32]);

impl Digest {
    /// Returns the digest whose bytes a store kept.
    #[must_use]
    pub const fn kept(bytes: [u8; 32]) -> Self {
        Self(bytes)
    }

    /// Returns the digest of `text`.
    pub(super) fn of(text: &str) -> Self {
        Self(Sha256::digest(text.as_bytes()).into())
    }

    /// Returns its 32 bytes.
    #[must_use]
    pub const fn bytes(&self) -> &[u8; 32] {
        &self.0
    }
}

/// Why a text is not read as a state, a secret, a nonce or a verifier: it is not of the form that a request to sign in writes one in. It holds nothing of the text.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NotDrawn;
