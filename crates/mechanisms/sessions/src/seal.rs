// SPDX-License-Identifier: Apache-2.0
//! A seal: a record's segments, redacted, as a transcript, an index and a manifest, named from its caller's name and its rules' digest; and the sealing of a record, what to write for its seal.

mod index;
mod manifest;
mod names;
mod record;
mod sealing;

pub use manifest::{Extent, Input, Manifest, NotAManifest};
pub use names::Names;
pub use sealing::{Found, Sealed, Sealing, sealing};
