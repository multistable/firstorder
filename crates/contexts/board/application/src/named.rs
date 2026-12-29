// SPDX-License-Identifier: Apache-2.0
//! What a command names that its unit locks or reads before it is decided: the cards that it makes, the cards that it writes on, its board, and the given facts that it wants.

use std::collections::BTreeSet;

use wire::board::{BoardId, CardId, Command, CommentId, Create, Split};
use wire::policy::Board;
use wire::{Code, Refusal};

use crate::judging::Judging;

/// What cards a command makes, which its board's lock comes before.
pub(crate) enum Makes<'a> {
    /// None.
    Nothing,
    /// The card that a create makes, on the board that it names or the policy's one board.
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
        | Command::Link(_)
        | Command::Unlink(_)
        | Command::Attach(_)
        | Command::Ask(_)
        | Command::Answer(_)
        | Command::WithdrawAsk(_)
        | Command::ConfirmShown(_)
        | Command::Check(_)
        | Command::Waive(_) => Makes::Nothing,
    }
}

/// Returns the cards that `command`, sent to `card`, writes lines on, in ascending id, as the unit locks them: its own, and a split's pieces.
pub(crate) fn cards(card: CardId, command: &Command) -> BTreeSet<CardId> {
    let mut cards = BTreeSet::from([card]);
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
        | Command::Link(_)
        | Command::Unlink(_)
        | Command::Attach(_)
        | Command::Ask(_)
        | Command::Answer(_)
        | Command::WithdrawAsk(_)
        | Command::ConfirmShown(_)
        | Command::Check(_) => None,
    }
}

/// Returns the board that `create` puts its card on: the board that it names, or the policy's one board where it names none.
///
/// # Errors
///
/// `bad_ref` where the policy states no board of the id that it names, or where it names none and the policy states more than one.
pub(crate) fn board<'a>(create: &Create, judging: &'a Judging) -> Result<&'a Board, Box<Refusal>> {
    let Some(id) = &create.board else {
        return match judging.boards.as_slice() {
            [one] => Ok(one),
            boards => Err(Box::new(Refusal::new(
                Code::BadRef,
                &format!(
                    "The create names no board, and the policy states {}: name one.",
                    boards.len()
                ),
            ))),
        };
    };
    judging.board(id).ok_or_else(|| Box::new(unknown(id)))
}

/// Refuses a board that the policy does not state, by its id, and in the same words one that is hidden from whoever names it.
pub(crate) fn unknown(id: &BoardId) -> Refusal {
    Refusal::new(Code::BadRef, &format!("The policy states no board `{id}`."))
}

/// Returns the capped tags among `create`'s, those whose route the policy caps a day, whose counts for today a create's decision reads.
pub(crate) fn capped(create: &Create, judging: &Judging) -> Vec<wire::board::TagName> {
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
