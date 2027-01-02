// SPDX-License-Identifier: Apache-2.0
//! The card as the log folds it: its fields, and the comments, tags, links, files, asks, consults and checks on it.
//!
//! One field is set by no event yet, and replay leaves it empty until its event is declared: [`Card::brief`]. The board's page names it.

use std::collections::BTreeMap;
use std::num::NonZeroU32;

use wire::access::Caller;
use wire::board::{
    ActorId, Addressee, AskId, AskKind, AskPut, BoardId, CardId, CardType, ChannelId, CheckSet,
    CheckState, Closing, CommentId, ConsultId, FileAttached, FileId, HeldFor, Holder, LinkAdded,
    LinkId, OptionKey, Priority, ProofGiven, Role, SIGNOFF, Seq, Subject, TagAdded, TagId,
    UnansweredWhy, Via,
};
use wire::flow::TurnNumber;
use wire::{Open, Time};

use crate::decide::{holding, turn};
use crate::given::MayRead;
use crate::moves::settled;
use crate::withdrawers::Withdrawers;

/// A card, as the log folds it.
#[derive(Clone, Debug, PartialEq)]
pub struct Card {
    /// Its id.
    pub id: CardId,
    /// Its board.
    pub board: BoardId,
    /// Its number on the board.
    pub number: NonZeroU32,
    /// Its title.
    pub title: String,
    /// Its body.
    pub body: String,
    /// Its type. Absent until someone gives it one.
    pub card_type: Option<CardType>,
    /// How urgent it is.
    pub priority: Priority,
    /// Who asked for it.
    pub reporter: ActorId,
    /// The actor that created it.
    pub creator: ActorId,
    /// The channel that it came through: `direct` where its first line, which an earlier program wrote, names none.
    pub channel: ChannelId,
    /// Who answers for what it asks, and for whether the outcome is right: its reporter where its first line, which an earlier program wrote, names no one.
    pub owner: ActorId,
    /// Who answers for its work. Absent until someone is given it.
    pub engineer: Option<ActorId>,
    /// Who may act on it.
    pub holder: Open<Holder>,
    /// The take of the person who holds it, by the line that gave them the card: its `card.taken`, or the line that created it in their hands. Absent where no person holds it.
    pub taken: Option<Stop>,
    /// The role of its column.
    pub role: Open<Role>,
    /// The card that it grew out of.
    pub from: Option<CardId>,
    /// How many lines of the log are about it.
    pub revision: NonZeroU32,
    /// What a person, or a rule a person set, decided of it.
    pub decision: Decision,
    /// Who closed it, when it last entered done or dropped, and how. Absent while it is open.
    pub closed: Option<Closed>,
    /// The pieces that it was split into, in their order.
    pub pieces: Vec<CardId>,
    /// Its tags, by id.
    pub tags: BTreeMap<TagId, TagAdded>,
    /// The pauses that stand on it, each person's once and the program's once, in the order that they were made: one at the least where it carries the tag [`PAUSED`](wire::policy::PAUSED) in effect, whose line is the first's, and else none.
    pub pauses: Vec<Stop>,
    /// Its links, by id.
    pub links: BTreeMap<LinkId, LinkAdded>,
    /// Its comments, by id.
    pub comments: BTreeMap<CommentId, Comment>,
    /// Its files, by id.
    pub files: BTreeMap<FileId, FileAttached>,
    /// Its asks, by id.
    pub asks: BTreeMap<AskId, Ask>,
    /// Its consults, by id, of which one at the most stands.
    pub consults: BTreeMap<ConsultId, Consult>,
    /// Its checks, each named by its subject and its name.
    pub checks: Vec<Check>,
    /// Its proof, as it was last given, whole. Absent until one is given.
    pub proof: Option<ProofGiven>,
    /// Its latest brief. No event sets it until `brief.given`, which arrives with the command `brief`.
    pub brief: Option<Brief>,
    /// The line (of the log) that each of its turns began by, its `turn.started`, by the turn's number.
    pub turns: BTreeMap<TurnNumber, Seq>,
    /// For each kind of session, the most restricted data that the policy let it read as any of the card's turns of that kind began.
    pub began_under: MayRead,
}

/// What a person, or a rule a person set, decided of a card.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Decision {
    /// Nothing yet.
    Awaited,
    /// Accepted, after the brief of this revision where there was one.
    Accepted {
        /// The revision of the brief that was accepted.
        brief_revision: Option<NonZeroU32>,
    },
    /// Declined.
    Declined,
}

/// What keeps a card's work from going on until it is ended, its pause, its take or its close, as the line that made it says it: who made it, through which door, when and why.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Stop {
    /// Who made it: a person, where an agent on their laptop did.
    pub by: ActorId,
    /// Through which door: the engine's where the program made it by itself.
    pub via: Open<Via>,
    /// When.
    pub at: Time,
    /// Why, in words. Absent where the line says nothing of it, as no line of a take does.
    pub reason: Option<String>,
}

impl Stop {
    /// Returns whose the stop is.
    pub(crate) const fn whose(&self) -> StoppedBy {
        StoppedBy::of(self.by, &self.via)
    }
}

/// Whose a stop of a card's work is, as the line that made it says.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum StoppedBy {
    /// The program's, by itself.
    Program,
    /// Any other actor's: a person's, by an act of their own or by an agent on their laptop, or whoever else's could.
    Actor(ActorId),
}

impl StoppedBy {
    /// Returns who wrote a line by `actor` that came through `via`.
    pub(crate) const fn of(actor: ActorId, via: &Open<Via>) -> Self {
        match via {
            Open::Known(Via::Engine) => Self::Program,
            Open::Known(
                Via::Page
                | Via::Cli
                | Via::Laptop
                | Via::Turn
                | Via::Linear
                | Via::Slack
                | Via::Extension
                | Via::Automation,
            )
            | Open::Unknown(_) => Self::Actor(actor),
        }
    }
}

/// How a card was closed, and the stop that its close is.
#[derive(Clone, Debug, PartialEq)]
pub struct Closed {
    /// Who closed it, through which door, when it entered done or dropped, and the closing's words, if it gave any.
    pub stop: Stop,
    /// How it was closed. Absent where a move closed it.
    pub how: Option<Open<Closing>>,
}

/// A comment on a card.
#[derive(Clone, Debug, PartialEq)]
pub struct Comment {
    /// The line (of the log) that wrote it, which causes that of each comment that passes it on.
    pub line: Seq,
    /// Who wrote it.
    pub author: ActorId,
    /// Through which door.
    pub via: Open<Via>,
    /// When it was first written.
    pub at: Time,
    /// The comment that it answers.
    pub reply_to: Option<CommentId>,
    /// Whom it is for.
    pub to: Open<Addressee>,
    /// Whether it is private: its words are shown to whom it is for, to whoever wrote them and to whoever holds `private.read` on the card's board, and to nobody else.
    pub private: bool,
    /// Whom its words were meant for, where they are held for the card's engineer. Absent where they are not held.
    pub held_for: Option<HeldFor>,
    /// The held comment whose words it passes on. Absent where it passes none on.
    pub passes: Option<CommentId>,
    /// Its words, as last written.
    pub body: String,
    /// How many times it was written, from 1.
    pub revision: NonZeroU32,
    /// Whether it stands or was withdrawn.
    pub standing: Standing,
}

/// Whether a comment or an ask still stands.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Standing {
    /// It stands.
    Stands,
    /// Its author withdrew it.
    Withdrawn,
}

/// An ask on a card.
#[derive(Clone, Debug, PartialEq)]
pub struct Ask {
    /// The ask, as it was put.
    pub put: AskPut,
    /// Who asked.
    pub asker: ActorId,
    /// When it reached its addressee. Absent until then.
    pub shown: Option<Time>,
    /// How it was settled, by whom and when. Absent while it is open.
    pub settled: Option<Settled>,
}

impl Ask {
    /// Returns whether the ask is one by which a comment is held, and still waits for the card's engineer.
    #[must_use]
    pub fn holds_a_comment(&self) -> bool {
        self.settled.is_none() && self.put.kind == Open::Known(AskKind::Held)
    }
}

/// How an ask was settled, by whom and when.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Settled {
    /// Who settled it: the actor of the line that did, the ask's answer, its withdrawal or the act that it asked for.
    pub by: ActorId,
    /// When: the time of that line.
    pub at: Time,
    /// How, with what was said.
    pub how: Settling,
}

/// How an ask was settled, with what was said.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Settling {
    /// Answered, by an option, words or both, or, of an ask of an acceptance or of a sign-off, by the act that it asked for, which gives neither.
    Answered {
        /// The option chosen. Absent where words alone, or the act that it asked for, answered it.
        option: Option<OptionKey>,
        /// The words of the answer. Absent where an option alone, or the act that it asked for, answered it.
        words: Option<String>,
    },
    /// Withdrawn, by who asked or by an engineer.
    Withdrawn {
        /// Why, in words.
        reason: String,
    },
}

/// A consult on a card: a question that one of its builds put to an investigation of it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Consult {
    /// Who asked it: the actor of the organisation's builds.
    pub asker: ActorId,
    /// When.
    pub at: Time,
    /// What it asks, in the build's words.
    pub question: String,
    /// How it was settled, and when. Absent while it stands.
    pub settled: Option<ConsultSettled>,
}

/// How a consult was settled, and when.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ConsultSettled {
    /// When: the time of the line that settled it.
    pub at: Time,
    /// How.
    pub how: ConsultSettling,
}

/// How a consult was settled.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ConsultSettling {
    /// It went unanswered, as the program said.
    Unanswered {
        /// Why nothing answers it.
        why: Open<UnansweredWhy>,
    },
    /// The card was closed while it stood.
    CardClosed,
    /// An investigation's turn answered it.
    Answered {
        /// The comment that holds the answer.
        comment: CommentId,
    },
}

/// A check on a card: its latest state, and its setter.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Check {
    /// The actor that first set it on the card, who runs it: its setter, who alone sets its state after, but for the check `signoff`, which whoever may sign off sets.
    pub setter: ActorId,
    /// Its latest state, with its stages, as the last `check.set` or `check.waived` left it.
    pub set: CheckSet,
}

/// A card's brief, as `brief.given` will fold it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Brief {
    /// The comment that holds it.
    pub comment: CommentId,
    /// Its revision.
    pub revision: NonZeroU32,
    /// When it was handed in.
    pub at: Time,
}

impl Card {
    /// Returns the line (of the log) that `caller` began by, where it is a turn of this card's and the card holds that line.
    #[must_use]
    pub fn began(&self, caller: &Caller) -> Option<Seq> {
        let turn = turn(caller).filter(|turn| turn.card == self.id)?;
        self.turns.get(&turn.number).copied()
    }

    /// Returns the role of the card's column, where the program knows it.
    #[must_use]
    pub const fn known_role(&self) -> Option<Role> {
        match &self.role {
            Open::Known(role) => Some(*role),
            Open::Unknown(_) => None,
        }
    }

    /// Returns the consult that stands on the card, if one does.
    #[must_use]
    pub fn standing_consult(&self) -> Option<ConsultId> {
        self.consults
            .iter()
            .find(|(_, consult)| consult.settled.is_none())
            .map(|(id, _)| *id)
    }

    /// Returns whether the card's sign-off is open: it has the check [`SIGNOFF`], in a state that settles none, so that no move takes the card into landing or done.
    #[must_use]
    pub fn signoff_open(&self) -> bool {
        self.signoff().is_some_and(|state| !settled(state))
    }

    /// Returns the state of the card's check [`SIGNOFF`], which is its sign-off's one home. None where the card has no such check.
    pub(crate) fn signoff(&self) -> Option<&Open<CheckState>> {
        let signoff = self.checks.iter().find(|on| {
            on.set.check.as_str() == SIGNOFF && on.set.subject == Open::Known(Subject::Card)
        });
        signoff.map(|on| &on.set.state)
    }

    /// Returns the consults of the card whose answer is held: each that a hand-over answered, and whose comment an ask still holds. They come in the order of their ids.
    #[must_use]
    pub fn held_answers(&self) -> Vec<ConsultId> {
        let held = |consult: &Consult| match consult.settled.as_ref().map(|settled| &settled.how) {
            Some(ConsultSettling::Answered { comment }) => {
                let ask = self.asks.get(&holding(*comment));
                ask.is_some_and(Ask::holds_a_comment)
            }
            Some(ConsultSettling::Unanswered { why: _ } | ConsultSettling::CardClosed) | None => {
                false
            }
        };
        let answers = self.consults.iter().filter(|(_, consult)| held(consult));
        answers.map(|(id, _)| *id).collect()
    }

    /// Returns whether a person holds the card.
    #[must_use]
    pub const fn held_by_a_person(&self) -> bool {
        crate::moves::person_holds(&self.holder)
    }

    /// Returns who may withdraw the card as it stands.
    #[must_use]
    pub const fn withdrawers(&self) -> Withdrawers {
        Withdrawers {
            reporter: self.reporter,
            owner: self.owner,
        }
    }

    /// Returns whether words or an ask addressed `to` are for `actor` on this card: words for everyone are for every actor, and those for the card's reporter or its engineer for that actor alone; no actor is named by the reporters of the cards closed as its duplicates, whom the card alone does not name, or by an addressee that this program does not know.
    #[must_use]
    pub fn addresses(&self, to: &Open<Addressee>, actor: ActorId) -> bool {
        match to {
            Open::Known(Addressee::Everyone) => true,
            Open::Known(Addressee::Reporter) => self.reporter == actor,
            Open::Known(Addressee::Engineer) => self.engineer == Some(actor),
            Open::Known(Addressee::DuplicateReporters) | Open::Unknown(_) => false,
        }
    }
}
