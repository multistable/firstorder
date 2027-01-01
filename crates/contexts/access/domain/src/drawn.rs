// SPDX-License-Identifier: Apache-2.0
//! What a caller draws at random, 32 bytes at a time, written as 43 characters of the URL-safe alphabet: the characters of a token, each value of a request to sign in, an invitation's code, an opening's, and the secret of a browser's sign-in; and the digest that is kept in place of a text that only its holder should have.

use std::fmt::{self, Debug, Formatter};

use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use sha2::{Digest as _, Sha256};
use wire::access::OrganisationId;

/// How many characters 32 bytes are in the URL-safe alphabet, unpadded.
pub(crate) const CHARACTERS: usize = 43;

/// Returns `bytes` in the URL-safe alphabet, `A` to `Z`, `a` to `z`, `0` to `9`, `-` and `_`, unpadded.
pub(crate) fn url_safe(bytes: &[u8]) -> String {
    URL_SAFE_NO_PAD.encode(bytes)
}

/// 32 bytes that a caller drew at random, written as 43 characters of the URL-safe alphabet. Its `Debug` writes none of them, so that no type that holds one has to hide it again.
#[derive(Clone, PartialEq, Eq)]
pub(crate) struct Drawn(String);

impl Drawn {
    /// Returns `random` as it is written.
    pub(crate) fn made(random: &[u8; 32]) -> Self {
        Self(url_safe(random))
    }

    /// Reads `text`, and refuses any but 43 characters of the URL-safe alphabet.
    pub(crate) fn read(text: &str) -> Result<Self, NotDrawn> {
        let alphabet = text
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-' || byte == b'_');
        if text.len() == CHARACTERS && alphabet {
            Ok(Self(text.to_owned()))
        } else {
            Err(NotDrawn)
        }
    }

    /// Reads `text` as an organisation's id, `_` and 43 characters, as a text is written that says which organisation's store keeps what the characters are of. No organisation's id holds an underscore, so the first one sets the parts off.
    pub(crate) fn read_beside_its_organisation(
        text: &str,
    ) -> Result<(OrganisationId, Self), NotDrawn> {
        let (organisation, characters) = text.split_once('_').ok_or(NotDrawn)?;
        let drawn = Self::read(characters)?;
        Ok((organisation.parse().map_err(|_| NotDrawn)?, drawn))
    }

    /// Returns its 43 characters, after the id of `organisation` and `_`, as [`read_beside_its_organisation`](Self::read_beside_its_organisation) reads them.
    pub(crate) fn written_beside(&self, organisation: &OrganisationId) -> String {
        format!("{organisation}_{}", self.0)
    }

    /// Returns its 43 characters.
    pub(crate) fn written(&self) -> &str {
        &self.0
    }
}

impl Debug for Drawn {
    /// Writes that there is something, and never what.
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        formatter.write_str("…")
    }
}

/// Declares a value that is 43 characters drawn at random and nothing else: read back from its text, with no `Display` and a `Debug` that writes the type alone.
macro_rules! value {
    ($(#[$doc:meta])* $name:ident) => {
        $(#[$doc])*
        #[derive(Clone, Debug, PartialEq, Eq)]
        pub struct $name($crate::drawn::Drawn);

        impl $name {
            /// Reads it from `text`, as it was written.
            ///
            /// # Errors
            ///
            /// [`NotDrawn`](crate::sign_in::NotDrawn) where `text` is not 43 characters of the URL-safe alphabet.
            pub fn read(text: &str) -> Result<Self, $crate::drawn::NotDrawn> {
                $crate::drawn::Drawn::read(text).map(Self)
            }

            /// Returns it as it is written, for the one place that it goes to.
            #[must_use]
            pub fn written(&self) -> &str {
                self.0.written()
            }
        }
    };
}

pub(crate) use value;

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
    pub(crate) fn of(text: &str) -> Self {
        Self(Sha256::digest(text.as_bytes()).into())
    }

    /// Returns its 32 bytes.
    #[must_use]
    pub const fn bytes(&self) -> &[u8; 32] {
        &self.0
    }
}

/// Why a text is not read as a state, a secret, a nonce, a verifier, an invitation's code, an opening's or a sign-in's secret: it is not of the form that each is written in. It holds nothing of the text.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NotDrawn;
