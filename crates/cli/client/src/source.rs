// SPDX-License-Identifier: Apache-2.0
//! Where the address and the token of a server were found, and the words by which a refusal names that place.

use crate::credentials::{Server, URL_VARIABLE};

/// Where the server's address and the token were found.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Source {
    /// In [`URL_VARIABLE`], and in [`TOKEN_VARIABLE`](crate::TOKEN_VARIABLE) or, of a turn's attempt, in the file that [`TOKEN_FILE_VARIABLE`](crate::TOKEN_FILE_VARIABLE) names.
    Variables,
    /// In the credentials file at this path.
    File(String),
    /// In neither: the caller gave both, and names here the place that it had them from, as a refusal says it after "that" or "Give".
    Given(String),
}

impl Server {
    /// Returns where the address came from, as a refusal names it.
    #[must_use]
    pub fn whence(&self) -> String {
        match self.source() {
            Source::Variables => format!("`{URL_VARIABLE}`"),
            Source::File(path) => format!("the credentials file at `{path}`"),
            Source::Given(place) => place.clone(),
        }
    }
}
