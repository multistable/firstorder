// SPDX-License-Identifier: Apache-2.0
//! Asks: a question put to a person, which its addressee or an engineer answers, and who asked or an engineer withdraws; and the ask by which a comment is held, which the board puts, and nobody answers.
//!
//! Where an ask leaves `reversible` or `blocking` unsaid, the board takes the reading that defaults nothing and holds nothing up: not reversible, and not blocking.

use wire::access::Caller;
use wire::board::{
    Answer, Ask, AskAnswered, AskId, AskKind, AskPut, AskShown, AskWithdrawn, ConfirmShown,
    OptionKey, WithdrawAsk,
};
use wire::log::Event;
use wire::{Code, Open};

use super::held::{self, Keeping};
use super::who::{Refused, Who, actor, may, private, refuse, words};
use crate::card::{Ask as Put, Card};
use crate::given::Given;

/// Decides an ask. Where its words are [held](Keeping), it writes what [`held::ask`] says. None is of the kind `held`, which the board alone puts.
pub(super) fn ask(
    card: &Card,
    command: &Ask,
    caller: &Caller,
    given: &Given,
) -> Result<Vec<Event>, Refused> {
    may(
        Who::of(caller),
        &[Who::Engineer, Who::Laptop, Who::Build, Who::Investigation],
        "ask a person",
    )?;
    if card.asks.contains_key(&command.ask) {
        return Err(refuse(
            Code::Duplicate,
            "The card has an ask of this id already.",
        ));
    }
    if command.kind == AskKind::Held {
        return Err(refuse(
            Code::BadRequest,
            "No caller puts an ask of the kind `held`: the board puts it, with the comment whose words it holds. Ask of another kind, or write a comment.",
        ));
    }
    words(&command.question, "question")?;
    let offered = |key: &OptionKey| command.options.iter().any(|option| option.key == *key);
    let recommends_none = command.recommend.as_ref().is_some_and(|key| !offered(key));
    let defaults_none = command
        .default
        .as_ref()
        .is_some_and(|default| !offered(&default.option));
    if recommends_none || defaults_none {
        return Err(refuse(
            Code::BadRef,
            "The ask recommends or defaults to an option that it does not offer.",
        ));
    }
    let put = AskPut {
        ask: command.ask,
        kind: Open::Known(command.kind),
        to: Open::Known(command.to),
        private: private(command.private, command.to)?,
        held_for: None,
        question: command.question.clone(),
        options: command.options.clone(),
        recommend: command.recommend.clone(),
        default: command.default.clone(),
        reversible: command.reversible.unwrap_or(false),
        blocking: command.blocking.unwrap_or(false),
        need: Open::Known(command.need),
    };
    Ok(match Keeping::of(Some(card), caller, given) {
        Keeping::AsSent => vec![Event::AskPut(put)],
        Keeping::Held => held::ask(card, put, given),
    })
}

/// Returns who may answer an ask of `kind`, before it is said whom the ask is for: a question, a person or their laptop's session, and an ask of the kind `held` like one, so that whoever it is not for is told that alone; an acceptance, a sign-off and a trial, each a person's own act, and an ask of a kind that this program does not know, which may be one, a person alone.
const fn answerers(kind: &Open<AskKind>) -> &'static [Who] {
    match kind {
        Open::Known(AskKind::Question | AskKind::Held) => &[
            Who::Engineer,
            Who::Reporter,
            Who::Laptop,
            Who::ReportersLaptop,
        ],
        Open::Known(AskKind::Acceptance | AskKind::Signoff | AskKind::Trial) | Open::Unknown(_) => {
            &[Who::Engineer, Who::Reporter]
        }
    }
}

/// Decides an answer, by the ask's addressee or an engineer, each a person, or, to a question, their laptop's session. Held words take none.
pub(super) fn answer(
    card: &Card,
    command: &Answer,
    caller: &Caller,
) -> Result<Vec<Event>, Refused> {
    let put = for_their_answer(card, command.ask, caller)?;
    if let Some(key) = &command.option
        && !put.put.options.iter().any(|option| option.key == *key)
    {
        return Err(refuse(
            Code::BadRef,
            &format!("The ask offers no option `{key}`."),
        ));
    }
    match &command.words {
        Some(said) => words(said, "answer's words")?,
        None if command.option.is_none() => {
            return Err(refuse(
                Code::EmptyWords,
                "The answer gives neither an option nor words: give one of them.",
            ));
        }
        None => {}
    }
    Ok(vec![Event::AskAnswered(AskAnswered {
        ask: command.ask,
        option: command.option.clone(),
        words: command.words.clone(),
    })])
}

/// Returns whether the board's own rule lets `caller` answer `ask`, an ask on `card`, whatever they would answer: whether it is open, takes an answer, and is for them, or they are an engineer. Whether the check gives them what such an answer asks is not said here.
#[must_use]
pub fn answerable(card: &Card, ask: AskId, caller: &Caller) -> bool {
    for_their_answer(card, ask, caller).is_ok()
}

/// Returns the ask of this id on `card`, where `caller` may answer it, or the refusal that they meet whatever they answer.
fn for_their_answer<'a>(card: &'a Card, ask: AskId, caller: &Caller) -> Result<&'a Put, Refused> {
    let put = open(card, ask)?;
    let who = Who::of(caller);
    may(who, answerers(&put.put.kind), "answer this ask")?;
    if !who.engineer() && !addressed(card, put, caller) {
        return Err(refuse(
            Code::NotYours,
            "The ask is for another person, and only they or an engineer answer it.",
        ));
    }
    if put.put.kind == Open::Known(AskKind::Held) {
        return Err(refuse(
            Code::BadRequest,
            "The ask holds an agent's words for the card's engineer, and no answer settles it: an engineer passes the words on as themselves, by a comment that names the held one, or the ask is withdrawn, with the reason that they are not passed on.",
        ));
    }
    Ok(put)
}

/// Returns whether the ask is addressed to `caller`, as [`Card::addresses`] reads its addressee.
fn addressed(card: &Card, put: &Put, caller: &Caller) -> bool {
    card.addresses(&put.put.to, actor(caller))
}

/// Decides an ask's withdrawal, by who asked or an engineer.
pub(super) fn withdraw(
    card: &Card,
    command: &WithdrawAsk,
    caller: &Caller,
) -> Result<Vec<Event>, Refused> {
    let put = open(card, command.ask)?;
    if put.asker != actor(caller) && !Who::of(caller).engineer() {
        return Err(refuse(
            Code::NotYours,
            "Another asked this, and only they or an engineer withdraw it.",
        ));
    }
    words(&command.reason, "reason")?;
    Ok(vec![Event::AskWithdrawn(AskWithdrawn {
        ask: command.ask,
        reason: command.reason.clone(),
    })])
}

/// Decides that an ask reached its addressee: a connector says so once its place took the post, and the platform once the addressee read the card.
pub(super) fn shown(
    card: &Card,
    command: &ConfirmShown,
    caller: &Caller,
) -> Result<Vec<Event>, Refused> {
    let reaches = match caller {
        Caller::Connector {
            connector: _,
            actor: _,
            role: _,
        }
        | Caller::Platform { actor: _ } => true,
        Caller::Person {
            actor: _,
            role: _,
            surface: _,
        }
        | Caller::Laptop { actor: _, role: _ }
        | Caller::Turn(_)
        | Caller::Extension { actor: _ }
        | Caller::Automation { actor: _ } => false,
    };
    if !reaches {
        return Err(refuse(
            Code::NotYours,
            "Only a connector, or the platform, says that an ask reached its addressee.",
        ));
    }
    let Some(put) = card.asks.get(&command.ask) else {
        return Err(refuse(Code::NoAsk, "The card has no ask of this id."));
    };
    if put.shown.is_some() {
        return Err(refuse(
            Code::Duplicate,
            "The ask reached its addressee already.",
        ));
    }
    Ok(vec![Event::AskShown(AskShown {
        ask: command.ask,
        r#where: Open::Known(command.r#where),
    })])
}

/// Returns the ask of this id while it is open.
fn open(card: &Card, ask: AskId) -> Result<&Put, Refused> {
    let Some(put) = card.asks.get(&ask) else {
        return Err(refuse(Code::NoAsk, "The card has no ask of this id."));
    };
    if put.settled.is_some() {
        return Err(refuse(
            Code::AlreadySettled,
            "The ask is settled already: it was answered or withdrawn.",
        ));
    }
    Ok(put)
}
