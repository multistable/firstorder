// SPDX-License-Identifier: Apache-2.0
//! What a command to a card writes, or why it is refused: the card as the log folds it, the command, the caller, the given facts and the time go in, and events or one refusal come out.
//!
//! A command that names a thing already on the card under the same id is refused `duplicate`, so that a retry writes nothing twice.

mod asks;
mod card;
mod channels;
mod checks;
mod consulting;
mod create;
mod decision;
mod held;
mod marks;
mod moving;
mod pausing;
mod proving;
mod who;
mod words;

use wire::access::Caller;
use wire::board::{CardId, Command, PlatformCommand};
use wire::log::Event;
use wire::{Code, Refusal, Time};

use crate::card::Card;
use crate::given::Given;
use who::Refused;

pub(crate) use held::holding;
pub(crate) use marks::{judged_as, may_set_by, names, new_tags};
pub(crate) use who::{Who, actor, turn};

pub use asks::answerable;
pub use checks::NEVER_WAIVED;
pub use held::Keeping;
pub use moving::{gate, platform_moves_open};

/// An event that a command writes, with the card that it is about: its own card, or a piece that a split makes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Written {
    /// The card that the event is about.
    pub card: CardId,
    /// The event.
    pub event: Event,
}

/// Decides `command`, sent by `caller` at `now` to `card`, which is absent where the log holds no card of that id.
///
/// # Errors
///
/// Returns the first refusal that holds, with its sentence.
pub fn decide(
    card: Option<&Card>,
    command: &Command,
    caller: &Caller,
    given: &Given,
    now: Time,
) -> Result<Vec<Written>, Box<Refusal>> {
    decided(card, command, caller, given, now).map_err(|refused| Box::new(refused.into()))
}

/// Refuses a turn what it is refused whatever it may do, as [`decide`] does before any other reason, so that whoever checks what a caller may do asks this first: a command to `card` that is not its own, or that it no longer works on; and, where there is no card, the create of a turn whose attempt has ended. Every other caller passes.
///
/// # Errors
///
/// Returns, to a card, `not_yours`, `not_live` or `taken`, the first that holds; and for a create, `not_yours` where the turn's kind creates none, and else `not_live`.
pub fn guard(card: Option<&Card>, caller: &Caller) -> Result<(), Box<Refusal>> {
    card.map_or_else(
        || create::by_an_ended_turn(caller),
        |card| who::turn_guard(caller, card),
    )
    .map_err(|refused| Box::new(refused.into()))
}

/// Decides a command, as [`decide`] says.
fn decided(
    card: Option<&Card>,
    command: &Command,
    caller: &Caller,
    given: &Given,
    now: Time,
) -> Result<Vec<Written>, Refused> {
    let Some(card) = card else {
        return match command {
            Command::Create(create) => {
                let written = create::create(create, caller, given)?;
                held::formed(None, command, caller, given)?;
                Ok(written)
            }
            Command::Edit(_)
            | Command::Move(_)
            | Command::Accept(_)
            | Command::Decline(_)
            | Command::Close(_)
            | Command::Reopen(_)
            | Command::Split(_)
            | Command::Take(_)
            | Command::HandBack(_)
            | Command::Assign(_)
            | Command::SetOwner(_)
            | Command::Comment(_)
            | Command::EditComment(_)
            | Command::WithdrawComment(_)
            | Command::Pass(_)
            | Command::Note(_)
            | Command::Tag(_)
            | Command::Untag(_)
            | Command::Pause(_)
            | Command::Resume(_)
            | Command::Link(_)
            | Command::Unlink(_)
            | Command::Attach(_)
            | Command::Ask(_)
            | Command::Answer(_)
            | Command::WithdrawAsk(_)
            | Command::ConfirmShown(_)
            | Command::Check(_)
            | Command::Waive(_)
            | Command::Proof(_)
            | Command::Consult(_)
            | Command::Handover(_) => Err(who::refuse(Code::NoCard, "No card has this id.")),
        };
    };
    who::turn_guard(caller, card)?;
    who::tabled(caller)?;
    let events = on_card(card, command, caller, given, now)?;
    held::formed(Some(card), command, caller, given)?;
    Ok(events
        .into_iter()
        .map(|event| Written {
            card: card.id,
            event,
        })
        .chain(pieces(card, command, given))
        .collect())
}

/// Decides a command to a card that exists, but for the pieces that a split makes.
fn on_card(
    card: &Card,
    command: &Command,
    caller: &Caller,
    given: &Given,
    now: Time,
) -> Result<Vec<Event>, Refused> {
    match command {
        Command::Create(_) => Err(who::refuse(
            Code::Duplicate,
            "A card of this id exists already.",
        )),
        Command::Edit(edit) => card::edit(card, edit, caller),
        Command::Move(command) => {
            let moved = moving::move_card(card, command, caller, given, now)?;
            held::unfinished(card, command.to, caller)?;
            Ok(moved)
        }
        Command::Accept(accept) => decision::accept(card, accept, caller, given),
        Command::Decline(decline) => decision::decline(card, decline, caller),
        Command::Close(close) => card::close(card, close, caller),
        Command::Reopen(reopen) => card::reopen(card, reopen, caller),
        Command::Split(split) => create::split(card, split, caller),
        Command::Take(_) => card::take(card, caller),
        Command::HandBack(_) => card::hand_back(card, caller),
        Command::Assign(assign) => card::assign(card, assign, caller, given),
        Command::SetOwner(set) => card::set_owner(card, set, caller, given),
        Command::Comment(comment) => words::comment(card, comment, caller, given),
        Command::EditComment(edit) => words::edit(card, edit, caller),
        Command::WithdrawComment(withdraw) => words::withdraw(card, withdraw, caller),
        Command::Pass(pass) => words::pass(card, pass, caller),
        Command::Note(note) => words::note(card, note, caller, given),
        Command::Tag(tag) => marks::tag(card, tag, caller, given),
        Command::Untag(untag) => marks::untag(card, untag, caller, given),
        Command::Pause(pause) => pausing::pause(card, pause, caller, given),
        Command::Resume(resume) => pausing::resume(card, resume, caller),
        Command::Link(link) => marks::link(card, link, caller),
        Command::Unlink(unlink) => marks::unlink(card, unlink, caller),
        Command::Attach(attach) => marks::attach(card, attach, caller, given),
        Command::Ask(ask) => asks::ask(card, ask, caller, given),
        Command::Answer(answer) => asks::answer(card, answer, caller),
        Command::WithdrawAsk(withdraw) => asks::withdraw(card, withdraw, caller),
        Command::ConfirmShown(shown) => asks::shown(card, shown, caller),
        Command::Check(check) => checks::check(card, check, caller, given),
        Command::Waive(waive) => checks::waive(card, waive, caller),
        Command::Proof(proof) => proving::proof(proof, caller),
        Command::Consult(consult) => consulting::consult(card, consult, caller),
        Command::Handover(handover) => consulting::handover(card, handover, caller, given),
    }
}

/// Returns the events of the pieces that a split makes, each about its own card. Any other command makes none.
fn pieces(card: &Card, command: &Command, given: &Given) -> Vec<Written> {
    match command {
        Command::Split(split) => create::pieces(card, split, given),
        Command::Create(_)
        | Command::Edit(_)
        | Command::Move(_)
        | Command::Accept(_)
        | Command::Decline(_)
        | Command::Close(_)
        | Command::Reopen(_)
        | Command::Take(_)
        | Command::HandBack(_)
        | Command::Assign(_)
        | Command::SetOwner(_)
        | Command::Comment(_)
        | Command::EditComment(_)
        | Command::WithdrawComment(_)
        | Command::Pass(_)
        | Command::Note(_)
        | Command::Tag(_)
        | Command::Untag(_)
        | Command::Pause(_)
        | Command::Resume(_)
        | Command::Link(_)
        | Command::Unlink(_)
        | Command::Attach(_)
        | Command::Ask(_)
        | Command::Answer(_)
        | Command::WithdrawAsk(_)
        | Command::ConfirmShown(_)
        | Command::Check(_)
        | Command::Waive(_)
        | Command::Proof(_)
        | Command::Consult(_)
        | Command::Handover(_) => Vec::new(),
    }
}

/// Decides one of the platform's own commands to `card`.
///
/// # Errors
///
/// Returns `no_such_move` where the platform's table opens no such move, or where it would follow a decline that no engineer made; `before_acceptance` where it would follow a yes that no one gave, or carry the card past one; `person_signoff` the same of a sign-off; `no_link` for a duplicate with no link of that kind; and `taken` where only a card that the program holds may make it and a person holds this one.
pub fn decide_platform(
    card: &Card,
    command: &PlatformCommand,
    given: &Given,
) -> Result<Vec<Written>, Box<Refusal>> {
    let events = match command {
        PlatformCommand::Move { to, why } => moving::platform_move(card, *to, *why, given)
            .map_err(|refused| Box::new(refused.into()))?,
    };
    Ok(events
        .into_iter()
        .map(|event| Written {
            card: card.id,
            event,
        })
        .collect())
}
