// SPDX-License-Identifier: Apache-2.0
//! An agent's words that are held: what a turn writes, while its kind may read private data, is kept private for the card's engineer, and refused where it has no private form to be kept in. The card's own rules judge a command first, as they judge any other turn's.

use wire::access::{Caller, Classification, Kind};
use wire::board::{
    Addressee, AskId, AskKind, AskPut, AskWithdrawn, Assignment, CardAssigned, Command,
    CommentAdded, CommentId, HeldFor, LinkKind, Need, Role,
};
use wire::log::Event;
use wire::{Code, Open};

use super::who::{Refused, refuse, turn};
use crate::card::{Ask, Card};
use crate::given::{Given, MayRead};
use crate::round_robin::pick;

/// How the words of a command, or of a turn that runs, are kept.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Keeping {
    /// As they were sent.
    AsSent,
    /// Held: private, for the card's engineer.
    Held,
}

impl Keeping {
    /// Returns how the words of `caller` are kept, who sends a command to `card`, or to none where it creates one: of a turn, as [`Keeping::of_a_turn`] says, by what its kind's turns on its own card began under; and of anyone else, as they were sent.
    pub(super) fn of(card: Option<&Card>, caller: &Caller, given: &Given) -> Self {
        let Some(turn) = turn(caller) else {
            return Self::AsSent;
        };
        let began_under = card
            .map(|card| card.began_under)
            .or_else(|| given.turns_card.map(|own| own.began_under))
            .unwrap_or(MayRead::OF_NO_TURN);
        Self::of_a_turn(turn.kind, given.may_read, began_under)
    }

    /// Returns how the words of a turn of `kind` are kept: held, where its kind may read private data. It may where the policy in force lets it, `may_read`, and where the policy let any turn of its kind on its own card as that one began, `began_under`: so a policy that is lowered opens nothing on a card where a turn of the kind began while it might read private data.
    #[must_use]
    pub fn of_a_turn(kind: Kind, may_read: MayRead, began_under: MayRead) -> Self {
        match may_read.of(kind).max(began_under.of(kind)) {
            Classification::Public | Classification::Internal => Self::AsSent,
            Classification::Confidential | Classification::Restricted => Self::Held,
        }
    }
}

/// What a held comment was sent as, which says whether its card waits on it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum SentAs {
    /// As a comment, which holds up nothing but itself.
    AComment,
    /// As the answer to the card's consult, which the build that asked it waits for.
    AnAnswer,
}

/// Returns what a held comment that was sent as `sent` writes: `added`, kept private for the card's engineer, with whom it was meant for; the engineer, by the round robin, where the card has none; and the ask of the kind `held` that waits for them. The ask holds the comment's words, and takes its id, since the command brings no other.
///
/// # Errors
///
/// Returns `duplicate` where the card has an ask of the comment's id.
pub(super) fn comment(
    card: &Card,
    added: CommentAdded,
    sent: SentAs,
    given: &Given,
) -> Result<Vec<Event>, Refused> {
    let ask = holding(added.comment);
    if card.asks.contains_key(&ask) {
        return Err(refuse(
            Code::Duplicate,
            "The card has an ask of this id already, and a held comment waits as an ask of its own id: give the comment another.",
        ));
    }
    let held_for = HeldFor {
        to: added.to,
        private: added.private,
    };
    let put = AskPut {
        ask,
        kind: Open::Known(AskKind::Held),
        to: Open::Known(Addressee::Engineer),
        private: true,
        held_for: Some(held_for.clone()),
        question: added.body.clone(),
        options: Vec::new(),
        recommend: None,
        default: None,
        reversible: false,
        blocking: match sent {
            SentAs::AComment => false,
            SentAs::AnAnswer => true,
        },
        need: Open::Known(Need::Governance),
    };
    let added = Event::CommentAdded(CommentAdded {
        to: Open::Known(Addressee::Engineer),
        private: true,
        held_for: Some(held_for),
        ..added
    });
    Ok([added]
        .into_iter()
        .chain(engineer(card, given))
        .chain([Event::AskPut(put)])
        .collect())
}

/// Returns what a held ask writes: the engineer, by the round robin, where the card has none; and `put`, kept private for them, with whom it was meant for. It waits for them itself, so nothing else does.
pub(super) fn ask(card: &Card, put: AskPut, given: &Given) -> Vec<Event> {
    let held = Event::AskPut(AskPut {
        to: Open::Known(Addressee::Engineer),
        private: true,
        held_for: Some(HeldFor {
            to: put.to,
            private: put.private,
        }),
        ..put
    });
    engineer(card, given).into_iter().chain([held]).collect()
}

/// Returns the line that gives `card` its engineer by the round robin, where it has none, so that what is held for its engineer waits for somebody.
fn engineer(card: &Card, given: &Given) -> Option<Event> {
    if card.engineer.is_some() {
        return None;
    }
    pick(&given.engineers, card.number).map(|engineer| {
        Event::CardAssigned(CardAssigned {
            engineer,
            how: Open::Known(Assignment::RoundRobin),
        })
    })
}

/// Returns the withdrawal of the ask by which the comment `id` of `card` is held, where one still waits: nobody is asked to pass on a comment that its author withdrew.
pub(super) fn withdrawn(card: &Card, id: CommentId) -> Option<Event> {
    let ask = card.asks.get(&holding(id))?;
    ask.holds_a_comment().then(|| {
        Event::AskWithdrawn(AskWithdrawn {
            ask: ask.put.ask,
            reason: "The comment was withdrawn.".to_owned(),
        })
    })
}

/// Refuses `caller`, where they are a turn, the move of `card` into `to` where that is done and a comment on it is held: a card whose answer waits for its engineer is not done, and the list of the asks, by which they find it, holds open cards alone. It is asked once the card takes the move, as [`formed`] is. Nobody else is refused for it: an engineer could read the comment all the while.
///
/// # Errors
///
/// Returns `no_such_move`, which says where the engineer finds the comment.
pub(super) fn unfinished(card: &Card, to: Role, caller: &Caller) -> Result<(), Refused> {
    if to == Role::Done && turn(caller).is_some() && card.asks.values().any(Ask::holds_a_comment) {
        return Err(refuse(
            Code::NoSuchMove,
            "A comment on the card is held for its engineer, who has still to decide on it, so no agent moves the card into done: move it into needs a person, or leave it there, where its engineer finds the comment.",
        ));
    }
    Ok(())
}

/// Returns the id of the ask by which the comment `id` is held.
pub(crate) const fn holding(id: CommentId) -> AskId {
    AskId::from_uuid(id.as_uuid())
}

/// Refuses `command`, which `caller` sends to `card`, where their words are held and it holds words that have no private form. It is asked once the card takes the command, so that whatever else refuses it is said first.
///
/// # Errors
///
/// Returns `bad_request`, which says where to write them.
pub(super) fn formed(
    card: Option<&Card>,
    command: &Command,
    caller: &Caller,
    given: &Given,
) -> Result<(), Refused> {
    match Keeping::of(card, caller, given) {
        Keeping::AsSent => return Ok(()),
        Keeping::Held => {}
    }
    formless(card, command, given).map_or(Ok(()), |what| {
        Err(refuse(
            Code::BadRequest,
            &format!(
                "This turn's words are held for the card's engineer, and {what} has no private form to hold them in: write it in a comment, which is held."
            ),
        ))
    })
}

/// Returns what `command` would write in words of its caller's that have no private form; none where it holds no such words, or keeps them private. Each command is named, so that a new one is not taken from a turn whose words are held until it is said here what becomes of its words.
fn formless(card: Option<&Card>, command: &Command, given: &Given) -> Option<&'static str> {
    match command {
        Command::Comment(_)
        | Command::Handover(_)
        | Command::Ask(_)
        | Command::Note(_)
        | Command::WithdrawComment(_)
        | Command::Move(_)
        | Command::Accept(_)
        | Command::Untag(_)
        | Command::Take(_)
        | Command::HandBack(_)
        | Command::Assign(_)
        | Command::SetOwner(_)
        | Command::ConfirmShown(_) => None,
        Command::Tag(tag) => {
            let declared = given.tags.contains_key(&tag.tag);
            (!declared).then_some("a tag that the policy does not declare")
        }
        Command::Link(link) => {
            let duplicate = link.kind == LinkKind::duplicate();
            (!duplicate).then_some("a link of any kind but `duplicate`")
        }
        Command::WithdrawAsk(withdraw) => {
            let ask = card.and_then(|card| card.asks.get(&withdraw.ask));
            let engineers = ask.is_some_and(|ask| {
                ask.put.private && ask.put.to == Open::Known(Addressee::Engineer)
            });
            (!engineers)
                .then_some("why an ask that is not private for the card's engineer is withdrawn")
        }
        Command::Create(_) => Some("a new card"),
        Command::Split(_) => Some("a piece"),
        Command::Edit(_) => Some("a card's title or body"),
        Command::EditComment(_) => Some("a comment's new writing"),
        Command::Pass(_) => Some("a comment that passes held words on"),
        Command::Unlink(_) => Some("why a link is taken away"),
        Command::Attach(_) => Some("a file"),
        Command::Answer(_) => Some("an answer"),
        Command::Decline(_)
        | Command::Close(_)
        | Command::Reopen(_)
        | Command::Waive(_)
        | Command::Pause(_)
        | Command::Resume(_) => Some("why it is done"),
        Command::Check(_) => Some("a check"),
        Command::Proof(_) => Some("a proof"),
        Command::Consult(_) => Some("a question to an investigation"),
    }
}
