// SPDX-License-Identifier: Apache-2.0
//! The typed client of the server: each call carried once, and its answer read as the envelope of the published language, whatever its status.
//!
//! A card is created, a command sent or a card read, and each call of a pool's runner made, each by one call that a [`Transport`] carries. A refusal that the server wrote is handed on whole, its sentence and its fix the server's. What answers no envelope, or nothing at all, is the transport's to say, since it alone knows its door. [`Http`] is the one transport; where the server is and who calls it, [`found`] says, from what the host read, or [`Server::given`], from a caller that has both, and [`address`] reads a server's address wherever one is given. Under the feature `testing`, `testing` holds the one server that stands in for the real one where a test makes calls, answers them and keeps them, for this crate's tests and the command line's. [`quoted`] writes a word of a line to run, for each fix and next action of this row and of the host.

mod call;
mod client;
mod credentials;
mod http;
mod ids;
mod shell;
#[cfg(feature = "testing")]
pub mod testing;

pub use call::{Call, REPORT, Response, Stop, Transport};
pub use client::{Client, Read};
pub use credentials::{Filed, Reach, Server, Source, TOKEN_VARIABLE, URL_VARIABLE, address, found};
pub use http::{CALL, Http};
pub use ids::{ask, card, comment, link};
pub use shell::quoted;
