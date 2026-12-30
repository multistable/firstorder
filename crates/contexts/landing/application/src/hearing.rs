// SPDX-License-Identifier: Apache-2.0
//! What a delivery (of the forge) tells of a pull, heard and not asked.

use wire::landing::PullRef;

/// What a delivery (of the forge) tells of a pull, as [`Landing::hear`](crate::Landing::hear) answers: that something was done to it, and never what, since who must know that reads the forge.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Heard {
    /// Something was done to this pull: to it, to a review or a thread of it, or in a comment on it.
    Pull(PullRef),
    /// The delivery names no pull, as a push's, or is of an event that the program does not read.
    NoPull,
    /// The delivery's body could not be read.
    Unreadable,
}
