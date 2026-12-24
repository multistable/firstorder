// SPDX-License-Identifier: Apache-2.0
//! The credentials file: where the server is, and the token that a laptop calls it with.

use std::fmt::{self, Debug, Formatter};

use serde::{Deserialize, Serialize};

/// The credentials file, as TOML: where the server is, and the token that a laptop calls it with. `serve --first-token` writes one, readable by the user that it belongs to alone; the command line will read it. It is never written whole anywhere else, so its `Debug` writes the server's address alone.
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
