// SPDX-License-Identifier: Apache-2.0
//! A call to an outside system over HTTP: one question and its answer, within a longest wait and a greatest answer that every caller gives.
//!
//! A caller fills in a [`Question`], which has no default, so that one that leaves out a bound does not compile, and [`Outward::ask`] gives its [`Answer`] or says why there is none, as [`Unanswered`]. It asks once: whether to ask again is the caller's.

mod address;
mod answer;
mod called;
mod client;
mod question;
#[cfg(feature = "test-server")]
mod test_server;

pub use address::may_be_asked;
pub use answer::{Answer, Unanswered};
pub use called::Called;
pub use client::{NoRoots, Outward};
pub use question::{Question, Redirects};
#[cfg(feature = "test-server")]
pub use test_server::{Does, Proof, TestServer};

// What `called!` writes into its caller's code names these two through this crate, so that a caller need not name them itself.
#[doc(hidden)]
pub use {http, tracing};
