// SPDX-License-Identifier: Apache-2.0
//! A command committed under its key: what its caller asked, permitted by access's check, decided and kept in one unit of the store with its receipt, or answered as the key's receipt says. In `leaking`, what refuses a command that holds a credential, before anything is read or kept; and in `before`, what is read before that unit begins.

mod before;
mod leaking;

use std::num::NonZeroU32;

use access_application::Grants;
use board_domain::{Card, evolve};
use board_ports::{Failure, KeptReceipt, Read, Store};
use sha2::{Digest as _, Sha256};
use wire::access::{Caller, OrganisationId};
use wire::board::{ActorId, CardId, CardKey, Command, CommandKey, Committed, Receipt};
use wire::log::{Entry, Event};
use wire::{Code, Open, Refusal};

use crate::act::permitted::{Checking, Permitted, card, permitted};
use crate::act::{Acting, body};
use crate::commit::before::{Before, First, before};
use crate::failed::{at_finish, before_finish};
use crate::in_force::{access_failed, still_in_force};
use crate::judging::Judging;
use crate::named::{self, Makes};

pub use leaking::leaks;

use leaking::unleaking;

/// Why an attempt at a command stopped short of its receipt.
enum Stop {
    /// It is answered so: a refusal, as the key's receipt holds it or as nothing kept it.
    Answer(Box<Refusal>),
    /// Another unit kept a card of the same id first, on another board, or kept the card that a split splits after the split read it and before its lock, or revoked the grant by which the caller of a create saw the board that was found for it; and the command runs once more.
    Raced,
}

impl From<Failure> for Stop {
    /// Reads a failure of the store before `finish`: a race, which runs the command once more, or the refusal that it answers.
    fn from(failure: Failure) -> Self {
        match failure {
            Failure::Raced => Self::Raced,
            Failure::Busy(_)
            | Failure::Lost
            | Failure::Misused(_)
            | Failure::Unread(_)
            | Failure::Corrupt(_)
            | Failure::AnotherStore {
                code: _,
                sentence: _,
            } => Self::Answer(Box::new(before_finish(failure))),
        }
    }
}

/// Who sends a command: all that a door knows of them, to which the board adds, for access's check, what it alone reads: whom the policy lists and the board of a turn's card.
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
/// It reads every text of the command, and its key, before it does anything else with them, and refuses a command that holds a credential, whoever sent it, so that the store is handed nothing of it. Then it locks the caller's key, and where the key holds a receipt it answers it, for the same command to the same card, and writes nothing. Else, where `judging` is not of the policy that the unit reads as the last kept, since another was kept after it was read, it writes nothing and refuses the command `busy`. Else it locks the card's board where the command makes cards, then each card that it writes on, and the own card of a turn that creates one, in ascending id; reads the time once; refuses a command to a card that is not there; holds a turn to its own card, and to what its guard asks of that card, for a create too; reads the caller's grants, with no lock of their own, and asks the check for each permission that the command asks; only then says anything of the card, `stale` first, where its caller expects a revision and the card is at another; reads the given facts, decides, and appends what it writes; keeps the receipt last; and finishes. A refused command writes no line, and its refusal is its receipt, but for one that is worth trying again, one that a newer program may decide otherwise, and a bug. A unit that another unit beat to a card of the same id runs once more, as does a split whose card another unit kept after the split read it. A create that names no board goes to the one that its caller sees, which is found before the unit: where a policy that closes or opens a board is kept in between, the create is refused `busy` as any command is, and where the board found is hidden from its caller by then, since a grant was revoked, it runs once more, so that nobody is told the name of a board that they do not see.
///
/// `judging` is the policy that judges it.
///
/// # Errors
///
/// The command's refusal: `leak`, where a text of it or its key holds a credential, which its key keeps nothing of; the domain's, as its receipt holds it; the check's, `not_permitted` or `person_only`, or `no_card` or `bad_ref` where the card or the create's board is hidden from the caller; `stale`; `key_reused`, where the key holds a receipt of another command, one that this program does not know among them, since the command sent is never that one, or of another card; `bad_ref`, where a create is sent to another card than the one that it creates, or names a board that the policy does not state, or none where its caller sees none or several; `busy`, where the store did not answer in time or its connection went, or a policy was kept after `judging` was read, after which the same command sent again under its key may pass, and is kept once at most; and `bug`, where the program broke a bound of its own.
pub async fn commit<S: Store, A: Grants<S::Unit>>(
    store: &S,
    access: &A,
    judging: &Judging,
    sender: &Sender<'_>,
    sent: &Sent<'_>,
) -> Result<Committed, Box<Refusal>> {
    unleaking(sender, sent)?;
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

/// Runs `sent` in one unit of `store`, as [`commit`] says, once, after what [`before`] reads for it.
async fn attempt<S: Store, A: Grants<S::Unit>>(
    store: &S,
    access: &A,
    judging: &Judging,
    sender: &Sender<'_>,
    sent: &Sent<'_>,
) -> Result<Committed, Stop> {
    let Before {
        command,
        first,
        own,
        from,
    } = before(store, access, judging, sender, sent).await?;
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
    let (unit, number) = match first {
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
    let (unit, locked) = locked(store, unit, sender.caller, sent, own).await?;
    let card = card(locked.read.as_ref());
    if made_since_read(&command, number, card) {
        // The unit wrote nothing, and is dropped.
        return Err(Stop::Raced);
    }
    // The receipt of a refusal keeps the unit's time too, which is read before it.
    let (unit, _) = store.now(unit).await?;
    let checking = Checking {
        judging,
        organisation: sender.organisation,
        caller: sender.caller,
        command: &command,
        id: sent.card.id(),
        read: locked.read.as_ref(),
        own: locked.own.as_ref(),
        from: from.as_ref(),
    };
    let (unit, checked) = permitted(access, unit, &checking)
        .await
        .map_err(access_failed)?;
    if hides(sent.command, &checked) {
        // The unit wrote nothing, and is dropped.
        return Err(Stop::Raced);
    }
    let passed = checked.and_then(|command| {
        refused_first(sent, card, locked.taken).map_or(Ok(Acting::Command(command)), Err)
    });
    let (unit, answer) = match passed {
        Err(refusal) => (unit, Err(refusal)),
        Ok(acting) => body(store, unit, judging, acting, number).await?,
    };
    kept(store, unit, actor, sent, card, answer).await
}

/// What a command's unit knows of the cards that it locked, and of its turn's own.
struct Locked {
    /// The card that the command is sent to, none where the store holds no such card.
    read: Option<Read>,
    /// The own card of the turn that sent it: as its lock read it, for a create; and as it was read before the unit, for a command to another card.
    own: Option<Read>,
    /// A split's piece whose id a card has.
    taken: Option<CardId>,
}

/// Locks in `unit` the cards that [`named::cards`] says of what `caller` sent, and returns what each lock read, where `own` is what was read before the unit of the turn's own card. A create of a turn's is judged by that card as its lock reads it, so that what a person did of it, kept before, is not missed.
///
/// # Errors
///
/// The store's failure, as its lock says it.
async fn locked<S: Store>(
    store: &S,
    mut unit: S::Unit,
    caller: &Caller,
    sent: &Sent<'_>,
    own: Option<Read>,
) -> Result<(S::Unit, Locked), Failure> {
    let to = sent.card.id();
    let creators_card = named::creators_card(caller, sent.command);
    let mut locked = Locked {
        read: None,
        own,
        taken: None,
    };
    for id in named::cards(caller, to, sent.command) {
        let (held, found) = store.lock(unit, id).await?;
        unit = held;
        if creators_card == Some(id) {
            locked.own.clone_from(&found);
        }
        if id == to {
            locked.read = found;
        } else if creators_card != Some(id) && found.is_some() {
            locked.taken = Some(id);
        }
    }
    Ok((unit, locked))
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

/// Returns whether `command` is a split whose card its lock found, `card`, where its read before the unit found none, so that it locked no board and took no `number`: another unit kept the card in between, and the split runs once more, to lock its board.
fn made_since_read(command: &Command, number: Option<NonZeroU32>, card: Option<&Card>) -> bool {
    match named::makes(command) {
        Makes::Pieces(_) => number.is_none() && card.is_some(),
        Makes::Card(_) | Makes::Nothing => false,
    }
}

/// Returns whether `checked`, what the check said of a create, hides from its caller the board that was found for `command`, the create as they sent it, which names none: they saw that board as it was found, and see it no more, since a grant was revoked in between. Its refusal would name the board, so the create runs once more, and is told of the boards that they see now.
fn hides(command: &Command, checked: &Result<Permitted<'_>, Box<Refusal>>) -> bool {
    match (named::makes(command), checked) {
        (Makes::Card(create), Err(refusal)) => {
            create.board.is_none() && refusal.code() == Code::BadRef
        }
        (Makes::Card(_), Ok(_)) | (Makes::Pieces(_) | Makes::Nothing, Ok(_) | Err(_)) => false,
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

/// Returns what a command to `card` committed with `entries`, the lines that it wrote: the card's revision after them, or before them where none is the card's, `read`'s; where the words of one are held, that they are; and, where one passes held words on, what [`passed`] says.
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
        held: entries
            .iter()
            .any(holds)
            .then(|| Committed::HELD.to_owned()),
        passed: passed(read, entries).map(ToOwned::to_owned),
    }
}

/// Returns what the answer says of the asks on `read`, the card as its lock read it, once `entries`, the lines of a command to it, passed held words on: whether another still waits, whomever it waits for, or that the card is closed. None where they passed none on.
fn passed(read: Option<&Card>, entries: &[Entry]) -> Option<&'static str> {
    if !entries.iter().any(passes) {
        return None;
    }
    let card = entries.iter().fold(read.cloned(), evolve)?;
    let waits = card.asks.values().any(|ask| ask.settled.is_none());
    Some(match (card.closed.is_some(), waits) {
        (true, _) => Committed::PASSED_ONCE_CLOSED,
        (false, true) => Committed::PASSED_BESIDE_ANOTHER,
        (false, false) => Committed::PASSED,
    })
}

/// Returns whether the line `entry` is a comment that passes held words on.
fn passes(entry: &Entry) -> bool {
    if let Event::CommentAdded(added) = &entry.event {
        return added.passes.is_some();
    }
    false
}

/// Returns whether the line `entry` holds words that are held, and that wait for the card's engineer: every one that is held is an ask, or is put as one beside its comment.
fn holds(entry: &Entry) -> bool {
    if let Event::AskPut(put) = &entry.event {
        return put.held_for.is_some();
    }
    false
}
