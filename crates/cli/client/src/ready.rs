// SPDX-License-Identifier: Apache-2.0
//! The read of the server's readiness, which is no envelope: whether it reaches its database, by the status of its answer, and which build it is, by its body.

use wire::Readiness;

use crate::call::{Call, Response, Stop};
use crate::client::Client;

/// What answered where a server says whether it is ready.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Ready {
    /// The server, of this build, which reaches its database.
    Yes(Readiness<String>),
    /// The server, of this build, which does not reach its database.
    No(Readiness<String>),
    /// Something that does not answer as the server does, as a gateway or another program: what the transport says of it.
    Another(Box<Stop>),
}

impl Client<'_> {
    /// Returns what answered where the server says whether it is ready.
    ///
    /// # Errors
    ///
    /// What the transport says of a call that nothing answered, `away`, or that could not be made.
    pub fn ready(&self) -> Result<Ready, Box<Stop>> {
        let Response {
            status,
            body,
            unread,
        } = self.transport.call(&Call::Ready)?;
        Ok(match (status, serde_json::from_slice(&body)) {
            (200, Ok(build)) => Ready::Yes(build),
            (503, Ok(build)) => Ready::No(build),
            (_, Ok(_) | Err(_)) => Ready::Another(Box::new(unread)),
        })
    }
}
