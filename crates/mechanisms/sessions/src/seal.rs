// SPDX-License-Identifier: Apache-2.0
//! A seal (of a session): a session's segments, redacted, as a transcript, an index and a manifest, under its caller's name and its rules' digest, the transcript and the index each named by its own digest, which the manifest holds; and the sealing of a session, what to write for its seal.

mod index;
mod manifest;
mod names;
mod sealing;
mod session;

pub use manifest::{Extent, Input, Manifest, NotAManifest};
pub use names::Names;
pub use sealing::{Found, Sealed, Sealing, sealing};
