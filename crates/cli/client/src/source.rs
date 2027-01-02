// SPDX-License-Identifier: Apache-2.0
//! Where the address and the token of a server were found, and what follows from it: the words by which a refusal names that place, and whether the server is the one that `up` brings up on this machine.

use crate::credentials::{Server, URL_VARIABLE};

/// The id of the organisation that `up` makes, whose token it leaves in the credentials file: access's `LOCAL`, which this row does not read, and to which a test of the built program holds it.
const OF_UP: &str = "local";

/// Where the server's address and the token were found.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Source {
    /// In [`URL_VARIABLE`], and in [`TOKEN_VARIABLE`](crate::TOKEN_VARIABLE) or, of a turn's attempt, in the file that [`TOKEN_FILE_VARIABLE`](crate::TOKEN_FILE_VARIABLE) names.
    Variables,
    /// In the credentials file at this path.
    File(String),
    /// In neither: the caller gave both, and names here the place that it had the address from, as a refusal says it after "that" or "Give".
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

    /// Returns whether it is the server that `up` brings up on this machine, and so brings back: the one that the credentials file holds first, at an address of this machine, with a token of the organisation that `up` makes, as `up` leaves it there. It is no other: `up` listens where that file says, whatever a variable names.
    #[must_use]
    pub fn is_of_up(&self) -> bool {
        let filed = match self.source() {
            Source::File(_) => true,
            Source::Variables | Source::Given(_) => false,
        };
        filed && !self.over_tls() && self.organisation().as_str() == OF_UP
    }
}
