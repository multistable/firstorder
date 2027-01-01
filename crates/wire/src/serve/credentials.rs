// SPDX-License-Identifier: Apache-2.0
//! The credentials file: where each server is, and the token that a laptop, or an automation, calls it with; the organisation that a token's text names; and the text of an attempt's token, read and written here alone.

use std::fmt::{self, Debug, Formatter};

use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use serde::{Deserialize, Serialize};

use crate::access::{KeyId, OrganisationId, Signature};

/// The credentials file, as TOML: where the server is, and the token that it is called with: a laptop's, or an automation's. `up`, `org create --first-token` and `automation create` each write one, readable by the user that it belongs to alone; the command line reads it, and of a [`CredentialsFile`] the first. It is never written whole anywhere else, so its `Debug` writes the server's address alone.
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Credentials {
    /// The server's address, as a URL: `https://` and its host, with a port where it is not 443; or, for one on the same machine, `http://`, a loopback address and the port that it listens on.
    pub url: String,
    /// The token, as it is written: `fo_`, its type, `_`, its organisation, `_`, 43 characters and a checksum of 6.
    pub token: String,
}

impl Debug for Credentials {
    /// Writes the server's address, and never the token.
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("Credentials")
            .field("url", &self.url)
            .finish_non_exhaustive()
    }
}

/// The credentials file of a user who calls more than one server, as `up` writes it: the credentials in use, whose two keys stand at the top as those of a file of one server do, so that a reader of [`Credentials`] reads them, and then the others, each by its address and its token alone: a key that this version does not know, or a comment, is not kept as the file is written again.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CredentialsFile {
    /// The credentials that the command line calls with.
    #[serde(flatten)]
    pub first: Credentials,
    /// The other credentials, of another server or with another token of the same one, in the file's order. Absent where there are none.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub others: Vec<Credentials>,
}

/// Returns the organisation that the text of `token` names, so that whoever holds a token knows which organisation's endpoints to call with it. None where the text is not `fo_`, a type's word, `_`, an organisation's id, `_` and something after it. It judges nothing: whether the word is a type's, whether the checksum is right and whether the token is kept are the server's to say.
#[must_use]
pub fn organisation_of(token: &str) -> Option<OrganisationId> {
    let (word, rest) = token.strip_prefix("fo_")?.split_once('_')?;
    let (organisation, characters) = rest.split_once('_')?;
    if word.is_empty() || characters.is_empty() {
        return None;
    }
    organisation.parse().ok()
}

/// What every attempt's token opens with, which says its type: no two types of token open alike.
const ATTEMPT: &str = "fo_attempt_";

/// How many characters the signature of an attempt's token has, as [`Signature::written`] writes it.
const SIGNATURE: usize = 86;

/// An attempt's token as its text says it, without its signature: the one reader of that text and its one writer. The text is `fo_attempt_`, the organisation's id, `_`, the key's id, `.`, what the token says, `.` and the signature, the last two in the URL-safe alphabet, unpadded. An organisation's id holds no underscore and a key's no `.`, so the parts are set off, and each is written in one way alone. Nothing of it is believed by reading it: whether the signature holds is the server's to say. It holds no signature, so its `Debug` writes no token.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AttemptText {
    /// The organisation that it names.
    pub organisation: OrganisationId,
    /// The key that it says signed it.
    pub key: KeyId,
    /// What it says of its attempt: the text of one JSON object.
    pub says: Vec<u8>,
}

impl AttemptText {
    /// Reads `token`, the whole text of an attempt's token, and its signature; none where it is none.
    #[must_use]
    pub fn read(token: &str) -> Option<(Self, Signature)> {
        let (text, signature, length) = Self::at_the_start(token)?;
        (length == token.len()).then_some((text, signature))
    }

    /// Reads the attempt's token that `text` begins with, whatever follows it, its signature, and how many bytes of `text` it is, each an ASCII character; none where `text` begins with none.
    #[must_use]
    pub fn at_the_start(text: &str) -> Option<(Self, Signature, usize)> {
        let (named, after) = text.strip_prefix(ATTEMPT)?.split_once('.')?;
        let (organisation, key) = named.split_once('_')?;
        let (says, after) = after.split_once('.')?;
        let signature = Signature::read(after.get(..SIGNATURE)?)?;
        let read = Self {
            organisation: organisation.parse().ok()?,
            key: KeyId::read(key)?,
            says: URL_SAFE_NO_PAD.decode(says).ok()?,
        };
        Some((read, signature, text.len() - after.len() + SIGNATURE))
    }

    /// Returns what the token's signature covers: all of its text before the last `.`.
    #[must_use]
    pub fn covered(&self) -> String {
        let (organisation, key) = (&self.organisation, self.key.as_str());
        let says = URL_SAFE_NO_PAD.encode(&self.says);
        format!("{ATTEMPT}{organisation}_{key}.{says}")
    }

    /// Returns the whole text of the token, whose signature is `signature`.
    #[must_use]
    pub fn signed(&self, signature: &Signature) -> String {
        format!("{}.{}", self.covered(), signature.written())
    }
}
