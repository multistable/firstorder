// SPDX-License-Identifier: Apache-2.0
//! What a question came to: an answer, or why there is none, in words of this crate and never in a library's.

use std::fmt::{self, Debug, Formatter};

use bytes::Bytes;
use http::{HeaderMap, StatusCode};

/// An answer that came whole: any status is one, and what it means is its caller's to say.
///
/// Its `Debug` writes the status and the length of the body, and nothing of the headers or the body.
#[derive(Clone, PartialEq, Eq)]
pub struct Answer {
    /// The status.
    pub status: StatusCode,
    /// The headers.
    pub headers: HeaderMap,
    /// The body, whole, and no longer than the question's `greatest`.
    pub body: Bytes,
}

impl Debug for Answer {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("Answer")
            .field("status", &self.status.as_u16())
            .field("bytes", &self.body.len())
            .finish_non_exhaustive()
    }
}

/// Why a question has no answer, each case for what its caller does next. It holds nothing that a library said.
///
/// Its `Debug` writes the case and the status, and nothing of the headers.
#[derive(Clone, PartialEq, Eq)]
pub enum Unanswered {
    /// The address is none that a question may go to, as [`may_be_asked`](crate::may_be_asked) says, or the question is by `CONNECT`, which asks no address for an answer: nothing was sent, and the same question would meet the same.
    Address,
    /// The whole answer did not come within the question's `longest`. What was asked may have been heard.
    Late,
    /// No connection was made: the name led nowhere, nobody took the connection, or no TLS was agreed on over it. Nothing of the question was sent there, though a first address that led it on has heard it.
    Unconnected,
    /// A connection was made, and the whole answer never came by it: what was reached spoke no HTTP that this crate reads, sent a head past the library's own bounds, or broke the connection first. What was asked may have been heard.
    Unreachable,
    /// What answered over TLS showed a certificate that this machine does not believe for the name that was asked: nothing was sent to it, though a first address that led the question on to it has heard the question, and the same question meets the same until a person mends it.
    Unbelieved,
    /// The answer's body is longer than the question's `greatest`, as its head said or as its bytes were counted, and was not read further.
    TooLong {
        /// The status that it came with.
        status: StatusCode,
        /// The headers that it came with.
        headers: HeaderMap,
    },
}

impl Debug for Unanswered {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        match self {
            Self::Address => formatter.write_str("Address"),
            Self::Late => formatter.write_str("Late"),
            Self::Unconnected => formatter.write_str("Unconnected"),
            Self::Unreachable => formatter.write_str("Unreachable"),
            Self::Unbelieved => formatter.write_str("Unbelieved"),
            Self::TooLong { status, headers: _ } => formatter
                .debug_struct("TooLong")
                .field("status", &status.as_u16())
                .finish_non_exhaustive(),
        }
    }
}
