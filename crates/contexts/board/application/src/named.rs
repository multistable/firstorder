// SPDX-License-Identifier: Apache-2.0
//! What a command names that its unit locks or reads before it is decided: the cards that it makes, the cards that it writes on, its board, and the given facts that it wants.

use std::collections::BTreeSet;

use wire::access::Caller;
use wire::board::{BoardId, CardId, Command, CommentId, Create, Split};
use wire::policy::Board;
use wire::{Code, Refusal};

use crate::judging::Judging;

/// What cards a command makes, which its board's lock comes before.
pub(crate) enum Makes<'a> {
    /// None.
    Nothing,
    /// The card that a create makes, on the board that it names or the one board that its caller sees.
    Card(&'a Create),
    /// The pieces that a split makes, on its card's board.
    Pieces(&'a Split),
}

/// Returns what cards `command` makes.
pub(crate) const fn makes(command: &Command) -> Makes<'_> {
    match command {
        Command::Create(create) => Makes::Card(create),
        Command::Split(split) => Makes::Pieces(split),
        Command::Edit(_)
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
        | Command::Proof(_) => Makes::Nothing,
    }
}

/// Returns the card that `command` acts on where whoever sends it works on `card`, as a turn does: that one, or, of a create, the one that it makes.
#[must_use]
pub const fn acted_on(card: CardId, command: &Command) -> CardId {
    match makes(command) {
        Makes::Card(create) => create.id,
        Makes::Nothing | Makes::Pieces(_) => card,
    }
}

/// Returns the card of the turn that `caller` is, where it is one.
pub(crate) const fn of_turn(caller: &Caller) -> Option<CardId> {
    match caller {
        Caller::Turn(turn) => Some(turn.card),
        Caller::Person {
            actor: _,
            role: _,
            surface: _,
        }
        | Caller::Laptop { actor: _, role: _ }
        | Caller::Connector {
            connector: _,
            actor: _,
            role: _,
        }
        | Caller::Extension { actor: _ }
        | Caller::Automation { actor: _ }
        | Caller::Platform { actor: _ } => None,
    }
}

/// Returns the own card of the turn that `caller` is, where `command` is a create, which is sent to no card: the one that is asked whether the turn may act still, as it is of any other command of the turn's, and whose people pass to the card that the turn makes. None for any other command, and for any other caller.
pub(crate) const fn creators_card(caller: &Caller, command: &Command) -> Option<CardId> {
    match makes(command) {
        Makes::Card(_) => of_turn(caller),
        Makes::Nothing | Makes::Pieces(_) => None,
    }
}

/// Returns the cards that the unit of `command`, sent to `card` by `caller`, locks, in ascending id: those that it writes lines on, its own and a split's pieces; and the own card of a turn that creates one, as [`creators_card`] says.
pub(crate) fn cards(caller: &Caller, card: CardId, command: &Command) -> BTreeSet<CardId> {
    let mut cards = BTreeSet::from([card]);
    cards.extend(creators_card(caller, command));
    if let Makes::Pieces(split) = makes(command) {
        cards.extend(split.pieces.iter().map(|piece| piece.card));
    }
    cards
}

/// Returns the comment that `command` cites, by the name that its arguments give it: a move's, an acceptance's, a decline's or a waiver's.
pub(crate) const fn cites(command: &Command) -> Option<CommentId> {
    match command {
        Command::Move(moved) => moved.cites,
        Command::Accept(accept) => accept.cites,
        Command::Decline(decline) => decline.cites,
        Command::Waive(waive) => waive.cites,
        Command::Create(_)
        | Command::Edit(_)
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
        | Command::Proof(_) => None,
    }
}

/// Returns the card that `command` says its card grows out of, where it is a create that says one.
pub(crate) const fn from(command: &Command) -> Option<CardId> {
    match makes(command) {
        Makes::Card(create) => create.from,
        Makes::Nothing | Makes::Pieces(_) => None,
    }
}

/// Returns the board that `create` puts its card on, which it names: one that its caller left out was put in before this is asked.
///
/// # Errors
///
/// `bad_ref` where the policy states no board of the id that it names, and `bug` where it names none.
pub(crate) fn board<'a>(create: &Create, judging: &'a Judging) -> Result<&'a Board, Box<Refusal>> {
    let Some(id) = &create.board else {
        return Err(Box::new(Refusal::new(
            Code::Bug,
            "The create names no board, and none was found for it before it was judged.",
        )));
    };
    judging.board(id).ok_or_else(|| Box::new(unknown(id)))
}

/// Refuses a create that names no board where its caller sees `seen` boards, which are not one. It names none of them, and says nothing of a board that is hidden from the caller.
pub(crate) fn unplaced(seen: usize) -> Refusal {
    let sentence = match seen {
        0 => "The create names no board, and this caller sees none.".to_owned(),
        seen => {
            format!("The create names no board, and this caller sees {seen}: name one.")
        }
    };
    Refusal::new(Code::BadRef, &sentence)
}

/// Refuses a board that the policy does not state, by its id, and in the same words one that is hidden from whoever names it.
pub(crate) fn unknown(id: &BoardId) -> Refusal {
    Refusal::new(Code::BadRef, &format!("The policy states no board `{id}`."))
}

/// Returns the capped tags among `create`'s, those whose route the policy caps a day, whose counts for today a create's decision reads.
pub(crate) fn capped(create: &Create, judging: &Judging) -> Vec<wire::board::TagId> {
    create
        .tags
        .iter()
        .filter(|name| {
            judging
                .tags
                .get(*name)
                .and_then(|declared| declared.route.as_ref())
                .is_some_and(|route| route.cap_per_day.is_some())
        })
        .cloned()
        .collect()
}
