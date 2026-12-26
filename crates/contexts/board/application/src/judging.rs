// SPDX-License-Identifier: Apache-2.0
//! What a command is judged by that its caller holds: the policy's number, and what the policy states of the boards, the tags, the engineers and the people, as ids, the first owner among them.

use std::collections::BTreeMap;
use std::num::NonZeroU32;

use board_domain::{Author, Card, Channel, Declared, Engineer, Gate, Given, OwnedBy};
use board_ports::Facts;
use wire::Open;
use wire::access::Role as PersonRole;
use wire::board::{ActorId, BoardId, ChannelId, PolicyNumber, TagName, Via};
use wire::policy::Board;

/// What a command is judged by besides its card, its caller and the given facts that the store reads: the policy that judges it, as its caller holds it, with ids throughout. Each line that the command writes carries the policy's number.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Judging {
    /// The number of the policy.
    pub policy: PolicyNumber,
    /// The policy's boards, in its order.
    pub boards: Vec<Board>,
    /// The declared tags, each with the effects that the board judges.
    pub tags: BTreeMap<TagName, Declared>,
    /// The engineers, in the round robin's order, each with whether present now.
    pub engineers: Vec<Engineer>,
    /// The role (of a person) of each person of the policy.
    pub roles: BTreeMap<ActorId, PersonRole>,
    /// The first person whom the policy lists as an owner, access's role, and who has an actor: until a board records a channel of its own, they own the channel `direct` of each. Absent where no owner has an actor.
    pub first_owner: Option<ActorId>,
}

impl Judging {
    /// Returns the board of the id `id`, where the policy states one.
    pub(crate) fn board(&self, id: &BoardId) -> Option<&Board> {
        self.boards.iter().find(|board| &board.id == id)
    }

    /// Returns the given facts of a decision on `board`: the policy's, the board's one channel, `direct`, whose rule gives a card to its reporter, the people who may own a card, the store's `facts`, the number that the board's next card takes, and the author of the cited words.
    pub(crate) fn given(
        &self,
        board: &Board,
        number: NonZeroU32,
        facts: Facts,
        cited: Option<Author>,
    ) -> Given {
        Given {
            board: board.clone(),
            channels: vec![Channel {
                id: ChannelId::direct(),
                owner: self.first_owner,
                owned_by: OwnedBy::Reporter,
            }],
            may_own: self
                .roles
                .iter()
                .filter(|(_, role)| may_own(**role))
                .map(|(actor, _)| *actor)
                .collect(),
            tags: self.tags.clone(),
            from_reporter: facts.from_reporter,
            number,
            today: facts.today,
            engineers: self.engineers.clone(),
            cited,
            file: None,
        }
    }

    /// Returns who wrote words on a card by the sort of actor that their door says: a person, through the page, the command line or a connector, with their role in the policy, and a guest where the policy gives them none; an agent, through a laptop or a turn, or through a door that this program does not know; an extension; or the platform, through its engine.
    #[must_use]
    pub fn author(&self, actor: &ActorId, via: &Open<Via>) -> Author {
        match via {
            Open::Known(Via::Page | Via::Cli | Via::Linear | Via::Slack) => {
                Author::Person(self.roles.get(actor).copied().unwrap_or(PersonRole::Guest))
            }
            Open::Known(Via::Laptop | Via::Turn) | Open::Unknown(_) => Author::Agent,
            Open::Known(Via::Extension) => Author::Extension,
            Open::Known(Via::Engine) => Author::Platform,
        }
    }
}

/// Returns whether a person of `role` may own a card on a board: whoever has a role but a guest's, on every board, until grants say who may on each.
const fn may_own(role: PersonRole) -> bool {
    match role {
        PersonRole::Owner | PersonRole::Engineer | PersonRole::Reporter => true,
        PersonRole::Guest => false,
    }
}

/// Returns whether `card`'s work waits for a person's yes, as the board judges it under `judging`. None where the policy states no board of the card's.
#[must_use]
pub fn gate(card: &Card, judging: &Judging) -> Option<Gate> {
    let board = judging.board(&card.board)?;
    let read = Facts {
        today: BTreeMap::new(),
        from_reporter: None,
        cause: None,
    };
    // The gate reads the board and the declared tags alone, of the given facts.
    Some(board_domain::gate(
        card,
        &judging.given(board, NonZeroU32::MIN, read, None),
    ))
}
