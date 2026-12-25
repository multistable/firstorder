// SPDX-License-Identifier: Apache-2.0
//! A session's lines in segments, and its seal: the rules that redact a line, and a seal's transcript, index and manifest, which nothing overwrites.

mod digest;
mod line;
mod rules;
mod segment;

pub use digest::Digest;
pub use line::{Line, NotALine, Why};
pub use rules::{Rule, Rules, Unreadable};
pub use segment::{Segment, Unread};
