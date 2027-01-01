// SPDX-License-Identifier: Apache-2.0
//! What a decision reads beside the card, the command and the caller: the policy as the board judges it, the board's channels, who may own a card, the people whom a new card takes from another, the number to give, today's count for each capped tag, the engineers in their order, what the turns of each kind of session may read, and an attached file's facts.
//!
//! The store and the policy's reader build it in the transaction that decides, and speak ids throughout: a name that a person wrote in a policy file is translated at the policy's edge, never here.

use std::collections::{BTreeMap, BTreeSet};
use std::num::NonZeroU32;

use wire::Open;
use wire::access::{Classification, Kind, Role as PersonRole};
use wire::board::{ActorId, Bytes, CardType, ChannelId, CheckName, FileId, Stage, TagId};
use wire::flow::TurnStarted;
use wire::policy::{Board, GroupName, Hold, Runner};

/// The given facts, as the page names them: what a decision reads beside the card, the command and the caller.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Given {
    /// The card's board, as the policy states it.
    pub board: Board,
    /// The board's channels, `direct` among them.
    pub channels: Vec<Channel>,
    /// Who may own a card on the board, as [`may_own`] judges it.
    pub may_own: BTreeSet<ActorId>,
    /// The declared tags, each with the effects that the board judges, and those that it keeps as written for the contexts that judge them.
    pub tags: BTreeMap<TagId, Declared>,
    /// The reporter of the card that a new card grows out of, which passes to it. Absent where the command names no such card.
    pub from_reporter: Option<ActorId>,
    /// The own card of the turn that creates a card, whose people pass to it, whatever card it grows out of. Absent where no turn creates one.
    pub turns_card: Option<TurnsCard>,
    /// The number to give the first card that the command makes; a split's pieces take the numbers after it, in their order.
    pub number: NonZeroU32,
    /// How many cards each capped tag has brought to the card's board today.
    pub today: BTreeMap<TagId, u32>,
    /// The engineers, in the round robin's order.
    pub engineers: Vec<Engineer>,
    /// What the policy in force lets the turns of each kind of session read, by which a turn's words are held or not, with what the turns of its own card began under.
    pub may_read: MayRead,
    /// The file that an `attach` names, as the store holds it. Absent from any other command.
    pub file: Option<Stored>,
}

/// What a create of a turn's reads of the turn's own card: its people, who pass to the card that the turn creates, so that whoever is asked about that one is who is asked about the work that it came from, and never an agent; and what its turns began under, by which the turn's words are held or not.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TurnsCard {
    /// Who asked for it.
    pub reporter: ActorId,
    /// Who owns it.
    pub owner: ActorId,
    /// What its turns of each kind began under, as [`Card::began_under`](crate::Card::began_under) says.
    pub began_under: MayRead,
}

/// A channel of a board, as the board judges a create by it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Channel {
    /// Its id, by which a create and a card name it.
    pub id: ChannelId,
    /// Its owner. Absent where no one can be named.
    pub owner: Option<ActorId>,
    /// Who owns the cards that come through it.
    pub owned_by: OwnedBy,
}

impl Channel {
    /// Returns the channel `direct` of a board, whose owner is `owner`: its rule gives each card to its reporter.
    #[must_use]
    pub fn direct(owner: Option<ActorId>) -> Self {
        Self {
            id: ChannelId::direct(),
            owner,
            owned_by: OwnedBy::Reporter,
        }
    }
}

/// Returns who of `people`, each with their role (of a person), may own a card on a board: whoever has a role but a guest's, on every board, until grants say who may on each.
#[must_use]
pub fn may_own(people: &BTreeMap<ActorId, PersonRole>) -> BTreeSet<ActorId> {
    people
        .iter()
        .filter(|(_, role)| match role {
            PersonRole::Owner | PersonRole::Engineer | PersonRole::Reporter => true,
            PersonRole::Guest => false,
        })
        .map(|(actor, _)| *actor)
        .collect()
}

/// Who owns the cards that come through a channel, as the channel's rule says.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OwnedBy {
    /// Each card's reporter, where they may own a card on the board, and else the channel's owner.
    Reporter,
    /// The channel's owner, always.
    Channel,
}

/// An engineer of the round robin.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Engineer {
    /// The engineer.
    pub actor: ActorId,
    /// Whether they are present now, and so in the round robin's pick.
    pub presence: Presence,
}

/// Whether an engineer is present now.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Presence {
    /// Present: the round robin gives them cards.
    Present,
    /// Not present: the round robin passes them, unless no engineer is present.
    Absent,
}

/// The most restricted data that the turns of each kind of session may read: as a policy lets them, or as those of one card began.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MayRead {
    /// What a build's turns may read.
    pub build: Classification,
    /// What an investigation's turns may read.
    pub investigate: Classification,
}

impl MayRead {
    /// What every policy let each kind read before one could say it, by which a turn's start that says nothing of it is read: a build internal data, and an investigation restricted data.
    pub const OF_THE_PROGRAM: Self = Self {
        build: Classification::Internal,
        investigate: Classification::Restricted,
    };

    /// What the turns of a card that had none began under: the least that there is, so that it raises nothing.
    pub const OF_NO_TURN: Self = Self {
        build: Classification::Public,
        investigate: Classification::Public,
    };

    /// Returns what the turns of `kind` may read.
    #[must_use]
    pub const fn of(self, kind: Kind) -> Classification {
        match kind {
            Kind::Build => self.build,
            Kind::Investigate => self.investigate,
        }
    }

    /// Returns this with what the turn that `started` says began under, where that is more restricted than what this has for the turn's kind. A start of a kind that this program does not know changes nothing, and one of a classification that it does not know is taken as restricted, since nothing says that it is less.
    pub(crate) fn with(self, started: &TurnStarted) -> Self {
        let kind = match started.kind {
            Open::Known(kind) => kind,
            Open::Unknown(_) => return self,
        };
        let under = match &started.may_read {
            None => Self::OF_THE_PROGRAM.of(kind),
            Some(Open::Known(under)) => *under,
            Some(Open::Unknown(_)) => Classification::Restricted,
        };
        let most = self.of(kind).max(under);
        match kind {
            Kind::Build => Self {
                build: most,
                ..self
            },
            Kind::Investigate => Self {
                investigate: most,
                ..self
            },
        }
    }
}

/// Returns whether a person of `role` counts as an engineer, wherever the board judges a role: an engineer or an owner. The round robin's engineers are the policy's list, apart from this.
#[must_use]
pub(crate) const fn counts_as_engineer(role: PersonRole) -> bool {
    match role {
        PersonRole::Owner | PersonRole::Engineer => true,
        PersonRole::Reporter | PersonRole::Guest => false,
    }
}

/// A declared tag, with the effects that the board judges, and its hold as written, which flow judges. The others belong to the contexts that judge them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Declared {
    /// The group of tags that it is one of, of which a card carries one at most.
    pub group: Option<GroupName>,
    /// Who besides an engineer may add it or remove it.
    pub setters: Vec<Setter>,
    /// Whom the cards that it brings go to, and how many it may bring a day.
    pub route: Option<Route>,
    /// The type of card that it gives.
    pub card_type: Option<TagType>,
    /// Who may accept a card that carries it.
    pub acceptance: Option<Acceptance>,
    /// What it stops on a card that carries it, kept as the policy writes it: the board judges none of it, and flow reads what it stops. Absent from a tag that stops nothing.
    pub hold: Option<Hold>,
    /// How the turns of a card that carries it run, kept as the policy writes it: the board judges only that a card takes one, and flow judges each part.
    pub runner: Option<Runner>,
    /// The checks that it requires to pass, each before a stage. A status that it requires is landing's.
    pub requires: Vec<Required>,
}

/// A check that a tag requires to pass before a stage.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Required {
    /// The check.
    pub check: CheckName,
    /// The stage that it holds up.
    pub before: Stage,
}

/// Who besides an engineer may set a declared tag.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Setter {
    /// The turns of one kind of session.
    Kind(Kind),
    /// One actor.
    Actor(ActorId),
}

/// A tag's route: whom its cards go to, and how many it may bring a day.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Route {
    /// The lead, whom the cards go to.
    pub lead: ActorId,
    /// How many cards the tag may bring a day. Absent where there is no limit.
    pub cap_per_day: Option<NonZeroU32>,
}

/// The type of card that a tag gives.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TagType {
    /// The type.
    pub is: CardType,
    /// Whether a card of it waits for a person's yes. Absent where the board's word for the type holds.
    pub gated: Option<bool>,
}

/// Who may accept a card that carries a tag.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Acceptance {
    /// An engineer or an owner, as anywhere the board judges a role. Whom the ask for a yes is put to is not the board's to judge.
    Engineer,
    /// Creating the card accepts it, where its creator is one of these actors.
    Creator(Vec<ActorId>),
    /// No one, until the card is handed over.
    Nobody,
}

/// A file as the store holds it, once its bytes are in.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Stored {
    /// The file's id.
    pub file: FileId,
    /// The file's name.
    pub name: String,
    /// Its media type.
    pub media_type: String,
    /// Its size.
    pub bytes: Bytes,
    /// The SHA-256 of its bytes, in hex.
    pub sha256: String,
}
