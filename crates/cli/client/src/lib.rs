// SPDX-License-Identifier: Apache-2.0
//! The typed client of the server: each call carried once, and its answer read as the envelope of the published language, but a page of the feed, which is lines, and the server's readiness.
//!
//! A card is created, a command sent, a card, a page of the list of cards or of the asks, a page of the feed, the whole policy or how the organisation stands read, a page of the repositories or one of them, a page of the tokens, a token ended, the server asked whether it is ready and whom it takes its caller for, and each call of a pool's runner and of a scripted turn made, each by one call that a [`Transport`] carries. A refusal that the server wrote is handed on whole, its sentence and its fix the server's. What answers neither an envelope nor a page of the feed, or nothing at all, is the transport's to say, since it alone knows its door. [`Http`] is the one transport: over TLS, to a server whose certificate is checked, or over plain HTTP to a loopback address alone. Where the server is and who calls it, [`found`] says, from what the host read, [`found_for_a_turn`], for a turn, whose commands go to that turn's own address, or [`Server::given`], from a caller that has both, and [`address`] reads a server's address wherever one is given. Under the feature `testing`, `testing` holds the one server that stands in for the real one where a test makes calls, answers them and keeps them, for the tests of this crate and its callers. [`quoted`] writes a word of a line to run, for each fix and next action of this row and of the host. [`Unbelieved`] says why what answered over TLS is not believed to be the server, for a caller that speaks TLS by another library's client too.

mod call;
mod client;
mod credentials;
mod feed;
mod http;
mod ids;
mod lookup;
mod ready;
mod shell;
mod source;
#[cfg(feature = "testing")]
pub mod testing;
mod tls;
mod turn;

pub use call::{Call, LATE, NO_CONNECTION, REPORT, Response, Stop, Transport};
pub use client::{Client, Read};
pub use credentials::{Filed, Reach, Server, TOKEN_VARIABLE, URL_VARIABLE, address, found};
pub use http::{CALL, Http};
pub use ids::{ask, card, comment, consult, link, pieces};
pub use ready::Ready;
pub use shell::quoted;
pub use source::Source;
pub use tls::Unbelieved;
pub use turn::{TOKEN_FILE_VARIABLE, found_for_a_turn};
