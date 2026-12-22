// SPDX-License-Identifier: Apache-2.0
//! One call of the server, what answered it, and the transport that carries it.

use wire::Refusal;
use wire::board::{Command, CommandKey, Create};

/// One call of the server: an endpoint, with what it carries. The caller's token is the transport's, never the call's.
#[derive(Clone, Copy, Debug)]
pub enum Call<'a> {
    /// Creates the card that `create` names, under `key`.
    Create {
        /// The card to create.
        create: &'a Create,
        /// The command's key.
        key: &'a CommandKey,
    },
    /// Sends `command`, any but `create`, to the card that `card` names, by its id or its key, under `key`.
    Send {
        /// The card, by its id or its key.
        card: &'a str,
        /// The command.
        command: &'a Command,
        /// The command's key.
        key: &'a CommandKey,
    },
    /// Reads the card that `card` names, by its id or its key.
    Read {
        /// The card, by its id or its key.
        card: &'a str,
    },
}

/// Why the command line did not get what it asked: a refusal and what to do about it, as the server wrote them, or as the client says them where the server wrote none.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Stop {
    /// The refusal.
    pub refusal: Box<Refusal>,
    /// What to do about it, as instructions; absent where the server that refused wrote none.
    pub fix: Option<String>,
}

/// What answered a call: its body, and what the client says where that body is no envelope, which the transport alone can word, since it knows its door.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Response {
    /// The body of the answer, as it came.
    pub body: Vec<u8>,
    /// What the client says where the body is no envelope: `away` where trying again may help, as where a gateway answered for the server, and `usage` where it cannot.
    pub unread: Stop,
}

/// What carries a call to the server, and brings back what answered it.
pub trait Transport {
    /// Carries `call` to the server once, and returns what answered it. It never tries a second time, and follows no answer elsewhere.
    ///
    /// # Errors
    ///
    /// Where nothing answered the call, `away`: no connection, a connection that ended before an answer, or no answer within its time. Where the call could not be made, as where no server is named, the refusal that says why.
    fn call(&self, call: &Call<'_>) -> Result<Response, Box<Stop>>;
}
