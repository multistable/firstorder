// SPDX-License-Identifier: Apache-2.0
//! Who may withdraw a card: the one home of the answer, which the judgement of a move, that of a citation and the fold all ask.

use wire::board::ActorId;

/// The people whose no to a card is a withdrawal, and no decline: its reporter, and whoever owns it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Withdrawers {
    /// Who asked for the card.
    pub reporter: ActorId,
    /// Who owns the card now.
    pub owner: ActorId,
}

impl Withdrawers {
    /// Returns whether `actor` is one of them.
    #[must_use]
    pub fn include(&self, actor: &ActorId) -> bool {
        *actor == self.reporter || *actor == self.owner
    }
}
