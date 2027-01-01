// SPDX-License-Identifier: Apache-2.0
//! The signatures by which a program knows again what it said itself, or what another program of its cell said, as a port in two halves: [`KnownKeys`], the check of a signature by a key that the program knows, which a public half is enough for; and [`Signatures`], which signs beside it, by the key whose private half the program holds. How a key signs, and where it is kept, are the implementation's, which the program gives.
//!
//! There is one method: ECDSA over the curve P-256 with SHA-256. So no message names a method, and no check asks a message for one.

use std::fmt::{self, Debug, Formatter};
use std::future::Future;

use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;

/// How many characters a key's id has.
const CHARACTERS: usize = 43;

/// The keys whose signatures a program takes. Whoever gives a program its keys knows them from elsewhere than from the message whose signature is asked.
pub trait KnownKeys: Send + Sync {
    /// Returns whether `signature` is one of `message`, byte for byte, by the key `key`: never where the program knows no key of that id. It asks nothing outside the program.
    fn holds(&self, key: &KeyId, message: &[u8], signature: &Signature) -> bool;
}

/// The keys of a program that signs: the one that signs, and each whose signatures it takes, that one among them.
pub trait Signatures: KnownKeys {
    /// Returns the id of the key that signs, so that a message may name it before it is signed, and its signature covers the id too.
    fn signing_key(&self) -> &KeyId;

    /// Signs `message` by the key that signs.
    ///
    /// # Errors
    ///
    /// [`Unsigned`] where no signature was made; the same message may be signed again.
    fn sign(&self, message: &[u8]) -> impl Future<Output = Result<Signature, Unsigned>> + Send;
}

/// A key's id: 43 characters of the URL-safe alphabet, `A` to `Z`, `a` to `z`, `0` to `9`, `-` and `_`, which write the SHA-256 of its public half as RFC 7638 has it. It is no secret: whoever holds the public half finds it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KeyId(String);

impl KeyId {
    /// Reads a key's id; none where `text` is not 43 characters of the URL-safe alphabet.
    #[must_use]
    pub fn read(text: &str) -> Option<Self> {
        let safe = |byte: u8| byte.is_ascii_alphanumeric() || b"-_".contains(&byte);
        (text.len() == CHARACTERS && text.bytes().all(safe)).then(|| Self(text.to_owned()))
    }

    /// Returns the id as it is written.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// A signature of a message, as its 64 bytes: its r and its s, 32 bytes each, the larger byte first.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Signature([u8; 64]);

impl Signature {
    /// Returns the signature whose bytes are `bytes`, of which nothing is asked: a check finds whether it is one.
    #[must_use]
    pub const fn new(bytes: [u8; 64]) -> Self {
        Self(bytes)
    }

    /// Reads a signature as it is written in a text; none where `text` is not 64 bytes in the URL-safe alphabet, unpadded.
    #[must_use]
    pub fn read(text: &str) -> Option<Self> {
        let bytes = URL_SAFE_NO_PAD.decode(text).ok()?;
        bytes.try_into().ok().map(Self)
    }

    /// Returns its bytes.
    #[must_use]
    pub const fn bytes(&self) -> &[u8; 64] {
        &self.0
    }

    /// Returns the signature as a text writes it: 86 characters of the URL-safe alphabet, unpadded.
    #[must_use]
    pub fn written(&self) -> String {
        URL_SAFE_NO_PAD.encode(self.0)
    }
}

impl Debug for Signature {
    /// Writes that it is a signature, and never its bytes, since what is signed is a token that whoever holds both may show.
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        formatter.write_str("Signature(…)")
    }
}

/// No signature was made. It says nothing of why, which is the implementation's to tell.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Unsigned;
