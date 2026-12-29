// SPDX-License-Identifier: Apache-2.0
//! The resource of a check: what a permission is asked on, with what the check reads of it.

use wire::access::OrganisationId;
use wire::board::{ActorId, BoardId, CardId};

use crate::Relation;

/// What a permission is asked on: a target, in an organisation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Resource {
    /// The organisation that holds the target.
    pub organisation: OrganisationId,
    /// The target.
    pub target: Target,
}

/// What in an organisation a permission is asked on.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Target {
    /// The organisation itself, or an object of it that no board holds.
    Organisation,
    /// The organisation's first pool, while it has none: the one object of its configuration that a laptop's token may make.
    FirstPool,
    /// A board, or an object of it that no card holds.
    Board(Board),
    /// A card, or an ask on it.
    Card(Card),
}

/// A board, as the check reads it: its id, and whether every member of the organisation may read it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Board {
    /// The board's id.
    pub id: BoardId,
    /// Whether the board is open to the organisation: on a closed one the role `member`, and a guest's given at the organisation, give nothing, and every other grant gives what it gives on an open one.
    pub open: bool,
}

/// A card, as the check reads it: its board, its id, and who each person is to it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Card {
    /// The card's board.
    pub board: Board,
    /// The card's id.
    pub id: CardId,
    /// Who each person is to the card; an addressee is one of the ask that the permission is asked of.
    pub relations: Vec<(ActorId, Relation)>,
}

impl Resource {
    /// Returns the board that holds the target, or none for the organisation's own.
    #[must_use]
    pub const fn board(&self) -> Option<&Board> {
        match &self.target {
            Target::Organisation | Target::FirstPool => None,
            Target::Board(board) => Some(board),
            Target::Card(card) => Some(&card.board),
        }
    }

    /// Returns the resource of the target's board, or none for the organisation's own.
    pub(crate) fn of_board(&self) -> Option<Self> {
        self.board().map(|board| Self {
            organisation: self.organisation.clone(),
            target: Target::Board(board.clone()),
        })
    }

    /// Returns the relations that `person` holds to the target: none but on a card.
    pub(crate) fn relations_of(&self, person: ActorId) -> impl Iterator<Item = Relation> + '_ {
        let relations: &[(ActorId, Relation)] = match &self.target {
            Target::Card(card) => &card.relations,
            Target::Organisation | Target::FirstPool | Target::Board(_) => &[],
        };
        relations
            .iter()
            .filter(move |(actor, _)| *actor == person)
            .map(|(_, relation)| *relation)
    }
}
