// SPDX-License-Identifier: Apache-2.0
//! A command committed under its key: what its caller asked, permitted by access's check, decided and kept in one unit of the store with its receipt, or answered as the key's receipt says.

use std::num::NonZeroU32;

use access_application::Grants;
use board_domain::Card;
use board_ports::{Failure, KeptReceipt, Read, Store};
use sha2::{Digest as _, Sha256};
use wire::access::{Caller, OrganisationId};
use wire::board::{ActorId, BoardId, CardId, CardKey, Command, CommandKey, Committed, Receipt};
use wire::log::Entry;
use wire::{Code, Open, Refusal};

use crate::act::permitted::{Checking, card, no_card, permitted};
use crate::act::{Acting, body};
use crate::failed::{at_finish, before_finish};
use crate::in_force::{access_failed, still_in_force};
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

/// Who sends a command: all that a door knows of them, to which the board adds, for access's check, what it alone reads: whom the policy lists, the person whose words a turn cites and the board of a turn's card.
#[derive(Clone, Copy, Debug)]
pub struct Sender<'a> {
    /// The organisation that the caller's credential names.
    pub organisation: &'a OrganisationId,
    /// The caller, whose key the command's is, and by whom its lines are.
    pub caller: &'a Caller,
}

/// The card that a command is sent to, as its caller names it.
#[derive(Clone, Debug)]
pub enum Addressed {
    /// By its id: for a create, the card that it creates.
    Id(CardId),
    /// By its key.
    Key {
        /// The key.
        key: CardKey,
        /// The card that has it, as a read outside any unit found it; none where no card has it.
        card: Option<CardId>,
    },
}

impl Addressed {
    /// Returns the card's id: where it is named by a key that no card has, the key's own.
    fn id(&self) -> CardId {
        match self {
            Self::Id(id)
            | Self::Key {
                key: _,
                card: Some(id),
            } => *id,
            Self::Key { key, card: None } => own(key),
        }
    }

    /// Returns the id of the card under which the command's key holds `answer`: a `no_card` of a card named by its key is held under that key's own id, so that a key whose card is hidden from the caller and a key that no card has leave the same behind.
    fn holding(&self, answer: &Result<Committed, Box<Refusal>>) -> CardId {
        match (self, answer) {
            (Self::Key { key, card: _ }, Err(refusal)) if refusal.code() == Code::NoCard => {
                own(key)
            }
            (Self::Id(_) | Self::Key { key: _, card: _ }, Ok(_) | Err(_)) => self.id(),
        }
    }

    /// Returns whether a receipt of `answer` that the command's key holds, kept of the card `kept`, is one of this card. Of a key that no card has, only a `no_card` is: a command to it is never committed, and any other receipt under its own id is of a card that someone made under that id.
    fn holds(&self, kept: CardId, answer: &Result<Committed, Box<Refusal>>) -> bool {
        match (self, answer) {
            (Self::Key { key: _, card: None }, Ok(_)) => false,
            (Self::Key { key: _, card: None }, Err(refusal)) if refusal.code() != Code::NoCard => {
                false
            }
            (Self::Id(_) | Self::Key { key: _, card: _ }, Ok(_) | Err(_)) => {
                kept == self.holding(answer)
            }
        }
    }

    /// Returns `refusal` as it is said of the card: a `no_card`, whose sentence speaks of an id, by the key where the card is named by one.
    fn said(&self, refusal: Box<Refusal>) -> Box<Refusal> {
        match self {
            Self::Key { key, card: _ } if refusal.code() == Code::NoCard => nameless(key.as_str()),
            Self::Id(_) | Self::Key { key: _, card: _ } => refusal,
        }
    }
}

/// Returns the own id of `key`, which stands for its card where the caller is told that there is none: the first 16 bytes of the sha256 of its text. Whoever makes a card may give it any id, this one too: so no card is ever locked or read by it, and a receipt kept under it is the key's only where it holds a `no_card`.
fn own(key: &CardKey) -> CardId {
    let mut own = [0; 16];
    for (kept, byte) in own.iter_mut().zip(Sha256::digest(key.as_str())) {
        *kept = byte;
    }
    CardId::of_bytes(own)
}

/// Refuses `named`, which names no card, or one that is hidden from whoever named it.
pub(crate) fn nameless(named: &str) -> Box<Refusal> {
    Box::new(Refusal::new(
        Code::NoCard,
        &format!("No card is named `{named}`."),
    ))
}

/// A command as its caller sent it.
#[derive(Clone, Copy, Debug)]
pub struct Sent<'a> {
    /// The card that it is sent to.
    pub card: &'a Addressed,
    /// The command.
    pub command: &'a Command,
    /// Its key, the caller's own.
    pub key: &'a CommandKey,
    /// The card's revision that its caller expects, where they expect one.
    pub expect: Option<NonZeroU32>,
}

/// Commits what `sender` sent, where access's check permits it on the grants that the command's unit reads by `access`, and answers what it committed: the card, its revision after the command, and the `seq` of each line that it wrote. It is the one way in for a command that a caller sends.
///
/// It locks the caller's key first, and where the key holds a receipt it answers it, for the same command to the same card, and writes nothing. Else, where `judging` is not of the policy that the unit reads as the last kept, since another was kept after it was read, it writes nothing and refuses the command `busy`. Else it locks the card's board where the command makes cards, then each card that it writes on, in ascending id; reads the time once; refuses a command to a card that is not there; holds a turn to its own card; reads the caller's grants, with no lock of their own, and asks the check for each permission that the command asks; only then says anything of the card, `stale` first, where its caller expects a revision and the card is at another; reads the given facts, decides, and appends what it writes; keeps the receipt last; and finishes. A refused command writes no line, and its refusal is its receipt, but for one that is worth trying again, one that a newer program may decide otherwise, and a bug. A unit that another unit beat to a card of the same id runs once more, as does a split whose card another unit kept after the split read it.
///
/// `judging` is the policy that judges it.
///
/// # Errors
///
/// The command's refusal: the domain's, as its receipt holds it; the check's, `not_permitted` or `person_only`, or `no_card` or `bad_ref` where the card or the create's board is hidden from the caller; `stale`; `key_reused`, where the key holds a receipt of another command, one that this program does not know among them, since the command sent is never that one, or of another card; `bad_ref`, where a create is sent to another card than the one that it creates, or names a board that the policy does not state, or none of several; `busy`, where the store did not answer in time or its connection went, or a policy was kept after `judging` was read, after which the same command sent again under its key may pass, and is kept once at most; and `bug`, where the program broke a bound of its own.
pub async fn commit<S: Store, A: Grants<S::Unit>>(
    store: &S,
    access: &A,
    judging: &Judging,
    sender: &Sender<'_>,
    sent: &Sent<'_>,
) -> Result<Committed, Box<Refusal>> {
    if let Command::Create(create) = sent.command
        && create.id != sent.card.id()
    {
        return Err(Box::new(Refusal::new(
            Code::BadRef,
            "A create is sent to the card that it creates, and this one is sent to another.",
        )));
    }
    let answered = match attempt(store, access, judging, sender, sent).await {
        Err(Stop::Raced) => attempt(store, access, judging, sender, sent).await,
        first @ (Ok(_) | Err(Stop::Answer(_))) => first,
    };
    answered.map_err(|stop| match stop {
        Stop::Answer(refusal) => sent.card.said(refusal),
        Stop::Raced => Box::new(before_finish(Failure::Raced)),
    })
}

/// Runs `sent` in one unit of `store`, as [`commit`] says, once. What it locks before its cards, and the card of a turn that creates, are read before the unit begins, so that the unit never asks the store for a second connection while it holds its first.
async fn attempt<S: Store, A: Grants<S::Unit>>(
    store: &S,
    access: &A,
    judging: &Judging,
    sender: &Sender<'_>,
    sent: &Sent<'_>,
) -> Result<Committed, Stop> {
    let first = first(store, judging, sent).await?;
    let own = own_card(store, sender.caller, sent.command).await?;
    let actor = *sender.caller.actor();
    let unit = store.begin().await?;
    let (unit, earlier) = store.receipt(unit, actor, sent.key).await?;
    if let Some(kept) = earlier {
        // The unit wrote nothing, and is dropped.
        return again(kept, sent).map_err(Stop::Answer);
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
    for id in named::cards(sent.card.id(), sent.command) {
        let (locked, found) = store.lock(unit, id).await?;
        unit = locked;
        if id == sent.card.id() {
            read = found;
        } else if found.is_some() {
            taken = Some(id);
        }
    }
    let card = card(read.as_ref());
    if made_since_read(sent.command, number, card) {
        // The unit wrote nothing, and is dropped.
        return Err(Stop::Raced);
    }
    let (unit, now) = store.now(unit).await?;
    let checking = Checking {
        judging,
        organisation: sender.organisation,
        caller: sender.caller,
        command: sent.command,
        id: sent.card.id(),
        read: read.as_ref(),
        own: own.as_ref(),
        now,
    };
    let (unit, checked) = permitted(access, unit, &checking)
        .await
        .map_err(access_failed)?;
    let passed = checked.and_then(|command| {
        refused_first(sent, card, taken).map_or(Ok(Acting::Command(command)), Err)
    });
    let (unit, answer) = match passed {
        Err(refusal) => (unit, Err(refusal)),
        Ok(acting) => body(store, unit, judging, acting, number).await?,
    };
    kept(store, unit, actor, sent, card, answer).await
}

/// Returns what `sent` is answered where its key holds `kept` already: what the key holds, for the same command to the same card.
///
/// # Errors
///
/// The refusal that the key holds; and `key_reused` where it holds another command, or one to another card.
fn again(kept: KeptReceipt, sent: &Sent<'_>) -> Result<Committed, Box<Refusal>> {
    let answer = kept.receipt.answer();
    if sent.card.holds(kept.card, &answer) && kept.command == Open::Known(sent.command.clone()) {
        return answer;
    }
    Err(Box::new(Refusal::new(
        Code::KeyReused,
        "The key was given before with another command, or to another card, and a key names one command: send this one under a new key.",
    )))
}

/// Keeps `answer`, what `sent` was decided on `read`, as the receipt of its key, which is `actor`'s, last in `unit`, which has read its time; finishes the unit; and answers it. A refusal that is worth trying again is not kept, nor `newer_card`, which a newer program may decide otherwise, nor a bug, which is the program's and never the command's: the unit is dropped, and the command sent again under its key is judged anew.
async fn kept<S: Store>(
    store: &S,
    unit: S::Unit,
    actor: ActorId,
    sent: &Sent<'_>,
    read: Option<&Card>,
    answer: Result<Vec<Entry>, Box<Refusal>>,
) -> Result<Committed, Stop> {
    let receipt = match answer {
        Ok(entries) => Receipt::committed(committed(sent.card.id(), read, &entries)),
        Err(refusal) if refusal.code() == Code::Bug || refusal.code() == Code::NewerCard => {
            return Err(Stop::Answer(refusal));
        }
        Err(refusal) => match Receipt::refused((*refusal).clone()) {
            Some(receipt) => receipt,
            None => return Err(Stop::Answer(refusal)),
        },
    };
    let answer = receipt.clone().answer();
    let card = sent.card.holding(&answer);
    let unit = store
        .keep_receipt(unit, actor, sent.key, card, sent.command, &receipt)
        .await?;
    store
        .finish(unit)
        .await
        .map_err(|failure| Stop::Answer(Box::new(at_finish(failure))))?;
    answer.map_err(Stop::Answer)
}

/// What a command locks before its cards.
enum First {
    /// The board of the cards that it makes, whose next number it takes.
    Board(BoardId),
    /// Nothing: it makes no card, or splits one that the store does not hold, or that holds a line that a newer program wrote, which its lock reads again.
    Cards,
    /// Nothing, since it is refused whatever a lock would read: a command to a card named by a key that no card has, or a create that names a board that the policy does not state, or none of several.
    Refused(Box<Refusal>),
}

/// Returns what `sent` locks before its cards: the board of a create, and of the card that a split splits, read before its unit begins, since a card never leaves its board.
///
/// # Errors
///
/// The store's failure where it read the card that a split splits.
async fn first<S: Store>(store: &S, judging: &Judging, sent: &Sent<'_>) -> Result<First, Stop> {
    if let Addressed::Key { key: _, card: None } = sent.card {
        return Ok(First::Refused(no_card()));
    }
    match named::makes(sent.command) {
        Makes::Nothing => Ok(First::Cards),
        Makes::Card(create) => Ok(match named::board(create, judging) {
            Ok(board) => First::Board(board.id.clone()),
            Err(refusal) => First::Refused(refusal),
        }),
        Makes::Pieces(_) => {
            let read = store.read_card(sent.card.id()).await?;
            let board = card(read.as_ref()).map(|card| card.board.clone());
            Ok(board.map_or(First::Cards, First::Board))
        }
    }
}

/// Returns what the store reads of the card of the turn that `caller` is, where `command` is a create, which the check permits a turn on its own card's board alone; none for any other command, and for any other caller.
///
/// # Errors
///
/// The store's failure where it read the card.
async fn own_card<S: Store>(
    store: &S,
    caller: &Caller,
    command: &Command,
) -> Result<Option<Read>, Failure> {
    if let (Caller::Turn(turn), Makes::Card(_)) = (caller, named::makes(command)) {
        return store.read_card(turn.card).await;
    }
    Ok(None)
}

/// Returns whether `command` is a split whose card its lock found, `card`, where its read before the unit found none, so that it locked no board and took no `number`: another unit kept the card in between, and the split runs once more, to lock its board.
fn made_since_read(command: &Command, number: Option<NonZeroU32>, card: Option<&Card>) -> bool {
    match named::makes(command) {
        Makes::Pieces(_) => number.is_none() && card.is_some(),
        Makes::Card(_) | Makes::Nothing => false,
    }
}

/// Returns the refusal that `sent`, which its caller may send, meets before it is decided, where it meets one: `stale` where its caller expects another revision of the card than the card's, and `duplicate` where a split names a piece whose id a card has, `taken`.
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
