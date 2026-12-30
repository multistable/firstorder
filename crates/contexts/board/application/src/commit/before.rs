// SPDX-License-Identifier: Apache-2.0
//! What an attempt at a command reads before its unit begins, so that the unit never asks the store for a second connection while it holds its first: the board of a create that names none, what the unit locks first, and the cards that the check reads beside the command's own.

use std::borrow::Cow;

use access_application::Grants;
use board_ports::{Failure, Read, Store};
use wire::Refusal;
use wire::access::Caller;
use wire::board::{BoardId, Command, Create};

use super::{Addressed, Sender, Sent};
use crate::act::permitted::asking::Asking;
use crate::act::permitted::{card, no_card, on_board};
use crate::in_force::access_failed;
use crate::judging::Judging;
use crate::named::{self, Makes};

/// What is read before a command's unit begins.
pub(super) struct Before<'a> {
    /// The command as it is judged and decided: as its caller sent it, but a create that names no board, with the board that it goes to.
    pub(super) command: Cow<'a, Command>,
    /// What its unit locks before its cards.
    pub(super) first: First,
    /// A turn's own card, where the turn sent the command to another, or creates one.
    pub(super) own: Option<Read>,
    /// The card that a create says it grows out of.
    pub(super) from: Option<Read>,
}

/// What a command locks before its cards.
pub(super) enum First {
    /// The board of the cards that it makes, whose next number it takes.
    Board(BoardId),
    /// Nothing: it makes no card, or splits one that the store does not hold, or that holds a line that a newer program wrote, which its lock reads again.
    Cards,
    /// Nothing, since it is refused whatever a lock would read: a command to a card named by a key that no card has, or a create that names a board that the policy does not state, or none where its caller sees none or several.
    Refused(Box<Refusal>),
}

/// Reads what the unit of `sent`, which `sender` sends, needs before it begins.
///
/// # Errors
///
/// The store's failure, or access's, as its reads say.
pub(super) async fn before<'a, S: Store, A: Grants<S::Unit>>(
    store: &S,
    access: &A,
    judging: &Judging,
    sender: &Sender<'_>,
    sent: &Sent<'a>,
) -> Result<Before<'a>, Failure> {
    let own = own_card(store, sender.caller, sent).await?;
    let from = match named::from(sent.command) {
        Some(from) => store.read_card(from).await?,
        None => None,
    };
    let asking = Asking {
        judging,
        sender: *sender,
        own: own.as_ref().map(|own| on_board(own).clone()),
    };
    let (command, first) = match placed(store, access, &asking, sent.command).await? {
        Ok(command) => {
            let first = first(store, judging, sent.card, &command).await?;
            (command, first)
        }
        Err(refusal) => (Cow::Borrowed(sent.command), First::Refused(refusal)),
    };
    Ok(Before {
        command,
        first,
        own,
        from,
    })
}

/// Returns `command`, and where it is a create that names no board, with the one board that its caller sees: a unit of its own, which takes no lock, writes nothing and is dropped, asks the check of each board that the policy states.
///
/// The command's unit begins after it, and judges the create on that board as on one that its caller named. A board that a policy closes or opens in between has that unit refuse the create `busy`, since another policy is in force by then; a grant given in between moves it to no other board; and one revoked in between, which hides the board from the caller, has the command run once more, as [`hides`](super::hides) says.
///
/// # Errors
///
/// The store's failure, or access's; and inside, `bad_ref` where the caller sees no board, or several, whose sentence counts those that they see and names none.
async fn placed<'a, S: Store, A: Grants<S::Unit>>(
    store: &S,
    access: &A,
    asking: &Asking<'_>,
    command: &'a Command,
) -> Result<Result<Cow<'a, Command>, Box<Refusal>>, Failure> {
    let create = match named::makes(command) {
        Makes::Card(create) if create.board.is_none() => create,
        Makes::Card(_) | Makes::Pieces(_) | Makes::Nothing => {
            return Ok(Ok(Cow::Borrowed(command)));
        }
    };
    let unit = store.begin().await?;
    let (_, seen) = asking.boards(access, unit).await.map_err(access_failed)?;
    Ok(match seen.as_slice() {
        [one] => Ok(Cow::Owned(Command::Create(Create {
            board: Some(one.id.clone()),
            ..create.clone()
        }))),
        seen => Err(Box::new(named::unplaced(seen.len()))),
    })
}

/// Returns what `command`, sent to `to`, locks before its cards: the board of a create, and of the card that a split splits, read here, since a card never leaves its board.
///
/// # Errors
///
/// The store's failure where it read the card that a split splits.
async fn first<S: Store>(
    store: &S,
    judging: &Judging,
    to: &Addressed,
    command: &Command,
) -> Result<First, Failure> {
    if let Addressed::Key { key: _, card: None } = to {
        return Ok(First::Refused(no_card()));
    }
    match named::makes(command) {
        Makes::Nothing => Ok(First::Cards),
        Makes::Card(create) => Ok(match named::board(create, judging) {
            Ok(board) => First::Board(board.id.clone()),
            Err(refusal) => First::Refused(refusal),
        }),
        Makes::Pieces(_) => {
            let read = store.read_card(to.id()).await?;
            let board = card(read.as_ref()).map(|card| card.board.clone());
            Ok(board.map_or(First::Cards, First::Board))
        }
    }
}

/// Returns what the store reads of the card of the turn that `caller` is, where `sent` creates a card or is sent to another: the check lets a turn create on its own card's board alone, and what a turn is told of another card hangs on whether it is on that board. None for a command to the turn's own card, and for any other caller.
///
/// # Errors
///
/// The store's failure where it read the card.
async fn own_card<S: Store>(
    store: &S,
    caller: &Caller,
    sent: &Sent<'_>,
) -> Result<Option<Read>, Failure> {
    let creates = match named::makes(sent.command) {
        Makes::Card(_) => true,
        Makes::Pieces(_) | Makes::Nothing => false,
    };
    match caller {
        Caller::Turn(turn) if creates || turn.card != sent.card.id() => {
            store.read_card(turn.card).await
        }
        Caller::Turn(_)
        | Caller::Person {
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
        | Caller::Platform { actor: _ } => Ok(None),
    }
}
