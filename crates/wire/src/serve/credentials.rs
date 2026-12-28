// SPDX-License-Identifier: Apache-2.0
//! The credentials file: where each server is, and the token that a laptop calls it with; and the organisation that a token's text names.

use std::fmt::{self, Debug, Formatter};

use serde::{Deserialize, Serialize};

use crate::access::OrganisationId;

/// The credentials file, as TOML: where the server is, and the token that a laptop calls it with. `serve --first-token` writes one, readable by the user that it belongs to alone; the command line reads it, and of a [`CredentialsFile`] the first. It is never written whole anywhere else, so its `Debug` writes the server's address alone.
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Credentials {
    /// The server's address, as a URL: `http://`, and the host and the port that it listens on.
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

/// The credentials file of a user who calls more than one server, as `up` writes it: the credentials in use, whose two keys stand at the top as those of a file of one server do, so that a reader of [`Credentials`] reads them, and then those of the other servers.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CredentialsFile {
    /// The credentials that the command line calls with.
    #[serde(flatten)]
    pub first: Credentials,
    /// The credentials of the other servers, kept until their own is in use again. Absent where there are none.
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
