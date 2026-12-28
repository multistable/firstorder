// SPDX-License-Identifier: Apache-2.0
//! A command committed under its key: what its caller asked, decided and kept in one unit of the store with its receipt, or answered as the key's receipt says.

use std::num::NonZeroU32;

use board_domain::Card;
use board_ports::{Failure, Read, Store};
use wire::access::Caller;
use wire::board::{ActorId, BoardId, CardId, Command, CommandKey, Committed, Receipt};
use wire::log::Entry;
use wire::{Code, Open, Refusal};

use crate::act::{Acting, body};
use crate::failed::{at_finish, before_finish};
use crate::in_force::still_in_force;
use crate::judging::Judging;
use crate::named::{self, Makes};

/// Why an attempt at a command stopped short of its receipt.
enum Stop {
    /// It is answered so: a refusal, as the key's receipt holds it or as nothing kept it.
    Answer(Box<Refusal>),
    /// Another unit kept a card of the same id first, on another board, or kept the card that a split splits after the split read it and before its lock, and the command runs once more.
    Raced,
}

impl From<Failure> for Stop {
    /// Reads a failure of the store before `finish`: a race, which runs the command once more, or the refusal that it answers.
    fn from(failure: Failure) -> Self {
        match failure {
            Failure::Raced => Self::Raced,
            Failure::Busy(_) | Failure::Lost | Failure::Misused(_) | Failure::Corrupt(_) => {
                Self::Answer(Box::new(before_finish(failure)))
            }
        }
    }
}

/// Who sends a command.
#[derive(Clone, Copy, Debug)]
pub struct Sender<'a> {
    /// The caller, whose key the command's is, and by whom its lines are.
    pub caller: &'a Caller,
}

/// A command as its caller sent it.
#[derive(Clone, Copy, Debug)]
pub struct Sent<'a> {
    /// The card that it is sent to: for a create, the card that it creates.
    pub card: CardId,
    /// The command.
    pub command: &'a Command,
    /// Its key, the caller's own.
    pub key: &'a CommandKey,
    /// The card's revision that its caller expects, where they expect one.
    pub expect: Option<NonZeroU32>,
}

/// Commits what `sender` sent, and answers what it committed: the card, its revision after the command, and the `seq` of each line that it wrote. It is the one way in for a command that a caller sends.
///
/// It locks the caller's key first, and where the key holds a receipt it answers it, for the same command to the same card, and writes nothing. Else, where `judging` is not of the policy that the unit reads as the last kept, since another was kept after it was read, it writes nothing and refuses the command `busy`. Else it locks the card's board where the command makes cards, then each card that it writes on, in ascending id; reads the time once; refuses the command `stale` where its caller expects a revision and the card is at another; reads the given facts, decides, and appends what it writes; keeps the receipt last; and finishes. A refused command writes no line, and its refusal is its receipt, but for one that is worth trying again and for a bug. A unit that another unit beat to a card of the same id runs once more, as does a split whose card another unit kept after the split read it.
///
/// `judging` is the policy that judges it.
///
/// # Errors
///
/// The command's refusal: the domain's, as its receipt holds it; `stale`; `key_reused`, where the key holds a receipt of another command, one that this program does not know among them, since the command sent is never that one, or of another card; `bad_ref`, where a create is sent to another card than the one that it creates, or names a board that the policy does not state, or none of several; `busy`, where the store did not answer in time or its connection went, or a policy was kept after `judging` was read, after which the same command sent again under its key may pass, and is kept once at most; and `bug`, where the program broke a bound of its own.
pub async fn commit<S: Store>(
    store: &S,
    judging: &Judging,
    sender: &Sender<'_>,
    sent: &Sent<'_>,
) -> Result<Committed, Box<Refusal>> {
    if let Command::Create(create) = sent.command
        && create.id != sent.card
    {
        return Err(Box::new(Refusal::new(
            Code::BadRef,
            "A create is sent to the card that it creates, and this one is sent to another.",
        )));
    }
    let answered = match attempt(store, judging, sender, sent).await {
        Err(Stop::Raced) => attempt(store, judging, sender, sent).await,
        first @ (Ok(_) | Err(Stop::Answer(_))) => first,
    };
    answered.map_err(|stop| match stop {
        Stop::Answer(refusal) => refusal,
        Stop::Raced => Box::new(before_finish(Failure::Raced)),
    })
}

/// Runs `sent` in one unit of `store`, as [`commit`] says, once. What it locks before its cards is read before the unit begins, so that the unit never asks the store for a second connection while it holds its first.
async fn attempt<S: Store>(
    store: &S,
    judging: &Judging,
    sender: &Sender<'_>,
    sent: &Sent<'_>,
) -> Result<Committed, Stop> {
    let first = first(store, judging, sent).await?;
    let actor = *sender.caller.actor();
    let unit = store.begin().await?;
    let (unit, earlier) = store.receipt(unit, actor, sent.key).await?;
    if let Some(kept) = earlier {
        // The unit wrote nothing, and is dropped.
        return if kept.card == sent.card && kept.command == Open::Known(sent.command.clone()) {
            kept.receipt.answer().map_err(Stop::Answer)
        } else {
            Err(Stop::Answer(Box::new(Refusal::new(
                Code::KeyReused,
                "The key was given before with another command, or to another card, and a key names one command: send this one under a new key.",
            ))))
        };
    }
    let (unit, in_force) = still_in_force(store, unit, judging).await?;
    if !in_force {
        // The unit wrote nothing, and is dropped.
        return Err(Stop::Answer(Box::new(Refusal::new(
            Code::Busy,
            "A policy was kept after the command was judged and before it was decided, and nothing of the command was kept. Send the same command again under its key: the policy kept last judges it.",
        ))));
    }
    let (mut unit, number) = match first {
        First::Board(board) => {
            let (unit, number) = store.lock_board(unit, &board).await?;
            (unit, Some(number))
        }
        First::Cards => (unit, None),
        First::Refused(refusal) => {
            // The receipt keeps the unit's time, which is read before it.
            let (unit, _) = store.now(unit).await?;
            return kept(store, unit, actor, sent, None, Err(refusal)).await;
        }
    };
    let mut read = None;
    let mut taken = None;
    for id in named::cards(sent.card, sent.command) {
        let (locked, found) = store.lock(unit, id).await?;
        unit = locked;
        if id == sent.card {
            read = found;
        } else if found.is_some() {
            taken = Some(id);
        }
    }
    let card = folded(read)?;
    if made_since_read(sent.command, number, card.as_deref()) {
        // The unit wrote nothing, and is dropped.
        return Err(Stop::Raced);
    }
    let (unit, _) = store.now(unit).await?;
    let acting = Acting::Sent {
        card: card.as_deref(),
        command: sent.command,
        caller: sender.caller,
    };
    let (unit, answer) = match refused_first(sent, card.as_deref(), taken) {
        Some(refusal) => (unit, Err(refusal)),
        None => body(store, unit, judging, acting, number).await?,
    };
    kept(store, unit, actor, sent, card.as_deref(), answer).await
}

/// Keeps `answer`, what `sent` was decided on `read`, as the receipt of its key, which is `actor`'s, last in `unit`, which has read its time; finishes the unit; and answers it. A refusal that is worth trying again is not kept, nor a bug, which is the program's and never the command's: the unit is dropped, and the command sent again under its key is judged anew.
async fn kept<S: Store>(
    store: &S,
    unit: S::Unit,
    actor: ActorId,
    sent: &Sent<'_>,
    read: Option<&Card>,
    answer: Result<Vec<Entry>, Box<Refusal>>,
) -> Result<Committed, Stop> {
    let receipt = match answer {
        Ok(entries) => Receipt::committed(committed(sent.card, read, &entries)),
        Err(refusal) if refusal.code() == Code::Bug => return Err(Stop::Answer(refusal)),
        Err(refusal) => match Receipt::refused((*refusal).clone()) {
            Some(receipt) => receipt,
            None => return Err(Stop::Answer(refusal)),
        },
    };
    let unit = store
        .keep_receipt(unit, actor, sent.key, sent.card, sent.command, &receipt)
        .await?;
    store
        .finish(unit)
        .await
        .map_err(|failure| Stop::Answer(Box::new(at_finish(failure))))?;
    receipt.answer().map_err(Stop::Answer)
}

/// What a command locks before its cards.
enum First {
    /// The board of the cards that it makes, whose next number it takes.
    Board(BoardId),
    /// Nothing: it makes no card, or splits one that the store does not hold.
    Cards,
    /// Nothing, since the board refuses it: a create that names a board that the policy does not state, or none of several.
    Refused(Box<Refusal>),
}

/// Returns what `sent` locks before its cards: the board of a create, and of the card that a split splits, read before its unit begins, since a card never leaves its board.
///
/// # Errors
///
/// `bug` where the card that a split splits holds a line that a newer program wrote; the store's failure where it read the card.
async fn first<S: Store>(store: &S, judging: &Judging, sent: &Sent<'_>) -> Result<First, Stop> {
    match named::makes(sent.command) {
        Makes::Nothing => Ok(First::Cards),
        Makes::Card(create) => Ok(match named::board(create, judging) {
            Ok(board) => First::Board(board.id.clone()),
            Err(refusal) => First::Refused(refusal),
        }),
        Makes::Pieces(_) => {
            let read = store.read_card(sent.card).await?;
            Ok(folded(read)?.map_or(First::Cards, |card| First::Board(card.board)))
        }
    }
}

/// Returns whether `command` is a split whose card its lock found, `card`, where its read before the unit found none, so that it locked no board and took no `number`: another unit kept the card in between, and the split runs once more, to lock its board.
fn made_since_read(command: &Command, number: Option<NonZeroU32>, card: Option<&Card>) -> bool {
    match named::makes(command) {
        Makes::Pieces(_) => number.is_none() && card.is_some(),
        Makes::Card(_) | Makes::Nothing => false,
    }
}

/// Returns the card that `read` folded, none where the store holds no such card.
///
/// # Errors
///
/// `newer_card` where the card holds a line that a newer program wrote, on which this program decides nothing, and which the key does not keep, since a newer program may decide it.
fn folded(read: Option<Read>) -> Result<Option<Box<Card>>, Stop> {
    match read {
        Some(Read::Card(card)) => Ok(Some(card)),
        None => Ok(None),
        Some(Read::Newer { kind, v }) => Err(Stop::Answer(Box::new(Refusal::new(
            Code::NewerCard,
            &format!(
                "The card holds a line of the kind `{kind}` in its shape {v}, which a newer program wrote: this program decides nothing on it."
            ),
        )))),
    }
}

/// Returns the refusal that `sent` meets before it is decided, where it meets one: `stale` where its caller expects another revision of the card than the card's, and `duplicate` where a split names a piece whose id a card has, `taken`.
fn refused_first(
    sent: &Sent<'_>,
    card: Option<&Card>,
    taken: Option<CardId>,
) -> Option<Box<Refusal>> {
    if let (Some(expected), Some(card)) = (sent.expect, card)
        && card.revision != expected
    {
        return Some(Box::new(Refusal::new(
            Code::Stale,
            &format!(
                "The card is at revision {}, and the command expected {expected}. Read the card again, and send what is still wanted under a new key.",
                card.revision
            ),
        )));
    }
    taken.map(|piece| {
        Box::new(Refusal::new(
            Code::Duplicate,
            &format!("A card of the id `{piece}`, which a piece names, exists already."),
        ))
    })
}

/// Returns what a command to `card` committed with `entries`, the lines that it wrote: the card's revision after them, or before them where none is the card's, `read`'s.
fn committed(card: CardId, read: Option<&Card>, entries: &[Entry]) -> Committed {
    let revision = entries
        .iter()
        .rev()
        .find_map(|entry| {
            entry
                .spot
                .filter(|spot| spot.card == card)
                .map(|spot| spot.revision)
        })
        .or(read.map(|read| read.revision))
        .unwrap_or(NonZeroU32::MIN);
    Committed {
        card,
        revision,
        seqs: entries.iter().map(|entry| entry.seq).collect(),
    }
}
