// SPDX-License-Identifier: Apache-2.0
//! What a command is judged by that its caller holds: the policy's number, what the policy states of the boards, the tags and the engineers, what the turns of each kind of session may read, and each person's role and name, as ids, with the first owner, who may be the first admin; and, not by id, the policy's people as it lists them.

use std::collections::BTreeMap;
use std::num::NonZeroU32;

use board_domain::{Author, Card, Channel, Declared, Engineer, Gate, Given, MayRead, may_own};
use board_ports::Facts;
use wire::Open;
use wire::access::Role as PersonRole;
use wire::board::{ActorId, BoardId, PolicyNumber, TagId, Via};
use wire::policy::{Board, People};

/// What a command is judged by besides its card, its caller and the given facts that the store reads: the policy that judges it, as its caller holds it, with ids throughout but in [`Judging::people`], which holds the people's addresses. Each line that the command writes carries the policy's number.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Judging {
    /// The number of the policy.
    pub policy: PolicyNumber,
    /// The policy's people as it lists them, by which a write of the policy's objects tells whether [`Judging::listed`] is still of the policy in force.
    pub people: People,
    /// The name of each person of the policy who has an actor, as the policy writes it, by that actor.
    pub names: BTreeMap<ActorId, String>,
    /// The policy's boards, in its order.
    pub boards: Vec<Board>,
    /// The declared tags, each with the effects that the board judges.
    pub tags: BTreeMap<TagId, Declared>,
    /// The round robin's engineers, in its order, each with whether present now: the policy's, or the first owner alone where no engineer of the policy has an actor.
    pub engineers: Vec<Engineer>,
    /// What the turns of each kind of session may read.
    pub may_read: MayRead,
    /// The role (of a person) of each person of the policy, and of nobody else: what the check (of a permission) of a command reads of the policy, beside the grants that the command's unit reads. Whoever holds `admin` by a grant alone is not here, but in [`Judging::roles`], as the grants stood before that unit.
    pub listed: BTreeMap<ActorId, PersonRole>,
    /// The role (of a person) of each person of the policy, and of whoever holds `admin` at the organisation, an owner's.
    pub roles: BTreeMap<ActorId, PersonRole>,
    /// The first owner, who owns the channel `direct` of each board: law 49 of `docs/spec/board.md` says who that is, and how access's first owner differs. Absent where no owner of the policy has an actor and nobody holds `admin` at the organisation.
    pub first_owner: Option<ActorId>,
}

impl Judging {
    /// Returns the board of the id `id`, where the policy states one.
    pub(crate) fn board(&self, id: &BoardId) -> Option<&Board> {
        self.boards.iter().find(|board| &board.id == id)
    }

    /// Returns the given facts of a decision on `board`: the policy's, the board's one channel, `direct`, whose rule gives a card to its reporter, the people who may own a card, the store's `facts`, the number that the board's next card takes, and the author of the cited words. The people of a turn's card, which are the command's own to say, are none of it.
    pub(crate) fn given(
        &self,
        board: &Board,
        number: NonZeroU32,
        facts: Facts,
        cited: Option<Author>,
    ) -> Given {
        Given {
            board: board.clone(),
            channels: vec![Channel::direct(self.first_owner)],
            may_own: may_own(&self.roles),
            tags: self.tags.clone(),
            from_reporter: facts.from_reporter,
            turns_card: None,
            number,
            today: facts.today,
            engineers: self.engineers.clone(),
            may_read: self.may_read,
            cited,
            file: None,
        }
    }

    /// Returns who wrote words on a card by the sort of actor that their door says: a person, through the page, the command line or a connector, with their role, and a guest where they have none; an agent, through a laptop, a turn or an automation, or through a door that this program does not know; an extension; or the platform, through its engine.
    #[must_use]
    pub fn author(&self, actor: &ActorId, via: &Open<Via>) -> Author {
        match via {
            Open::Known(Via::Page | Via::Cli | Via::Linear | Via::Slack) => {
                Author::Person(self.roles.get(actor).copied().unwrap_or(PersonRole::Guest))
            }
            Open::Known(Via::Laptop | Via::Turn | Via::Automation) | Open::Unknown(_) => {
                Author::Agent
            }
            Open::Known(Via::Extension) => Author::Extension,
            Open::Known(Via::Engine) => Author::Platform,
        }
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
