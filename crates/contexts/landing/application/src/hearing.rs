// SPDX-License-Identifier: Apache-2.0
//! What a delivery (of the forge) tells of a pull, heard and not asked.

use landing_domain::Said;
use landing_ports::Unreadable;
use wire::landing::PullRef;

/// What a delivery (of the forge) tells of a pull, as [`Landing::hear`](crate::Landing::hear) answers: that something was done to it, and never what, since who must know that reads the forge.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Heard {
    /// Something was done to this pull: to it, to a review or a thread of it, or in a comment on it.
    Pull(PullRef),
    /// The delivery names no pull, as a push's, or is of an event that the program does not read.
    NoPull,
    /// The delivery's body could not be read.
    Unreadable {
        /// The path of the field at fault, which holds nothing of the body; none where the body is no JSON object.
        field: Option<&'static str>,
    },
}

impl Heard {
    /// Returns how the delivery is heard whose body was read as `said`, what it says or why it could not be read. The delivery that is taken in is heard by it, and the one that was kept, so that nothing is kept that would then be heard as no pull.
    pub(crate) fn of(said: Result<Said, Unreadable>) -> Self {
        match said {
            Ok(said) => said.pull().cloned().map_or(Self::NoPull, Self::Pull),
            Err(unread) => Self::Unreadable {
                field: unread.field(),
            },
        }
    }
}
