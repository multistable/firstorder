// SPDX-License-Identifier: Apache-2.0
//! The rights (of a forge token), by the kind of the session that the token is for.

use wire::Open;
use wire::access::Kind;

/// What a forge token may do in the repositories that it opens. A closed set of two: what each opens, by the forge's own names, is the adapter's to say.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ForgeRights {
    /// To write files and pull requests, and to read named statuses and the runs (of a workflow).
    Writing,
    /// To read files, pull requests and named statuses, and to write nothing.
    Reading,
}

/// Whether the tags of a card let what is at work on it write.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CardWrites {
    /// None of its tags stops its writes.
    Let,
    /// One of its tags stops its writes.
    Stopped,
}

impl ForgeRights {
    /// Returns the rights of a token for a session of the kind `kind`, on a card whose tags say `writes` of its writes, as law 30 says: a build writes unless a tag stops it, and everything else reads, a kind that the program does not know among it.
    #[must_use]
    pub const fn of(kind: &Open<Kind>, writes: CardWrites) -> Self {
        match writes {
            CardWrites::Stopped => Self::Reading,
            CardWrites::Let => match kind {
                Open::Known(Kind::Build) => Self::Writing,
                Open::Known(Kind::Investigate) | Open::Unknown(_) => Self::Reading,
            },
        }
    }
}
