// SPDX-License-Identifier: Apache-2.0
//! The store's port: one unit of the store at a time, and the reads that need none.

use std::collections::BTreeMap;
use std::future::Future;
use std::num::{NonZeroU16, NonZeroU32};

use wire::Time;
use wire::board::{
    ActorId, BoardId, CardFilter, CardId, Command, CommandKey, PolicyNumber, Receipt, Seq,
};
use wire::log::Entry;
use wire::object::Id;

use crate::{
    CardNamed, Chained, Facts, Failure, Followed, KeptObject, KeptPolicy, KeptReceipt, Line,
    ListReader, ListedAsks, ListedCards, Paged, PolicyAndObject, PolicyAndObjects, Read, Replay,
    Wanted, WithLines,
};

/// The sentence of the [`Failure::Misused`] that every store gives for a unit that is not bound to its organisation, bound to another or to none, whatever the call: so that a caller, and the suite, tell it from a call out of order.
pub const NOT_ITS_ORGANISATIONS: &str = "A unit came that is not bound to the store's organisation: a unit writes and reads the log, the cards, the policies with what is kept of their objects, the keys and the inbox of its own organisation alone.";

/// The board's store, of one organisation: what keeps its log, its cards, its policies with what is kept of their objects, and the receipts of its commands' keys. It keeps and reads no other organisation's.
///
/// What a caller writes, it writes in a unit of the store: one transaction, begun by [`Store::begin`] and kept by [`Store::finish`], all of whose writes are kept or lost together. A unit takes its locks in one order: its organisation's policy's comes before them all, where it keeps a policy or anything of its objects; then its command's key, one at most; then its boards', each by ascending id, as a unit that creates a card does, by a lock that bars another unit's lock of the same board and nothing else, as [`Store::lock_board`] says; then its cards', each card that its lines touch, and the own card of a turn that creates one, by ascending id; then those of the other contexts that write in the unit: access's grants', then a consent's, which access locks as it binds by it or ends it, and holds from its keeping as a new row is held, then access's tokens', then the flow's effects, those of a card, each card's by ascending id, or of the consent that the unit locked, then the flow's pools', each by ascending id, under which alone the flow's store locks the rows of a pool's runners, then the attempts that a pool claimed, with the offers that it is to claim, which it waits for no other unit to let go, then the flow's attempts of a card, each card's by ascending id, then the flow's row of the organisation, alone or shared with other units, then the engine's fleet's, under which alone, but for a place made with its organisation, it locks the engine's places and the cards' due times, none of the runners', the places' and the due times' held to this order; then the organisation's newest arrival, where it keeps one, and each arrival that it takes, by ascending number, as [`Inbox`](crate::Inbox) says; then the log's head; it reads the time once, after its other locks and before the newest arrival, an arrival that it takes and the head, and every line that it writes carries that time; and it keeps its command's receipt last. A unit that binds an installation by a consent waits besides for another unit that binds the same one, by a route's row, which has no place in the order: so it binds one alone, and before it takes the fleet's lock, the organisation's newest arrival or the head, each of which units that bind nothing wait for. A call that takes one of the locks held to this order, and takes it out of that order, fails with [`Failure::Misused`], so that two units never wait on each other, but where one of them locks the attempts of a card twice, as flow's port says (`crates/contexts/flow/ports/src/attempts.rs` and `crates/contexts/flow/ports/src/pools.rs`).
///
/// Each call of a unit takes it and gives it back only where it succeeds, so that a unit that met a failure is dropped and never reaches [`Store::finish`]. A call of a unit that is not bound to the store's organisation, bound to another or to none, [`Store::finish`] among them, fails with [`Failure::Misused`] of [`NOT_ITS_ORGANISATIONS`], whatever the call and before anything else is asked of the unit, its order among them, and writes nothing.
///
/// A caller that reads more of a card than one call answers, all of one moment, begins its unit by [`Store::begin_on`]. The reads that need no unit, [`Store::read_card`], [`Store::read_numbered`], [`Store::linked`], [`Store::listed`], [`Store::asks`], [`Store::follow`], [`Store::page`], [`Store::chained`] and [`Store::replay`], each take a connection of their own.
pub trait Store: Send + Sync {
    /// A unit of the store. Another context's store that names the same unit writes in it, so that what it keeps is kept or lost with the board's lines. Dropped before [`Store::finish`], it writes nothing.
    type Unit: Send;

    /// Begins a unit.
    ///
    /// # Errors
    ///
    /// [`Failure::Busy`] where no connection is free in time, and [`Failure::Lost`] where the database cannot be reached.
    fn begin(&self) -> impl Future<Output = Result<Self::Unit, Failure>> + Send;

    /// Keeps all that `unit` wrote, and answers once it is durable. Before it, a unit that met a failure wrote nothing; a connection lost during it leaves it unknown whether the unit was kept.
    ///
    /// # Errors
    ///
    /// [`Failure::Misused`] where `unit` is bound to no organisation, or to another, and nothing is kept; [`Failure::Lost`] where the connection went before the database answered, which leaves it unknown whether the unit was kept; and [`Failure::Corrupt`], with the database's code, where the database refused to keep the unit, which then wrote nothing.
    fn finish(&self, unit: Self::Unit) -> impl Future<Output = Result<(), Failure>> + Send;

    /// Locks `actor`'s `key`, before the unit's boards and its cards, and returns what an earlier unit kept under it: the command as it was sent, to its card, and its receipt. None where the key holds nothing. A second unit of the key waits until this one ends, then reads what it kept. Whether a command sent again under the key is the one kept, to the same card, is the caller's to judge, on the parsed values: the store compares no text. What a newer program kept reads: a command that this program does not read, by a name or by a value that it does not know, and a refusal of a code or a class that it does not know, each as it came.
    ///
    /// # Errors
    ///
    /// [`Failure::Misused`] after a board's or a card's lock, after the time was read, or for a second key, [`Failure::Busy`] where the lock was not given in time, [`Failure::Corrupt`] where what the key holds is not in the published form of a command and its receipt, and [`Failure::Lost`] as anywhere.
    fn receipt(
        &self,
        unit: Self::Unit,
        actor: ActorId,
        key: &CommandKey,
    ) -> impl Future<Output = Result<(Self::Unit, Option<KeptReceipt>), Failure>> + Send;

    /// Locks `board` as kept, before the unit's cards, and returns the number that the board's next card takes. A second unit that locks the board waits until this one ends. A unit that writes a line on a card that is kept there, and has not locked the board itself, as a split has, waits for no such lock: it holds the log's head as it writes the card's row, for which this unit may be waiting. So a store on Postgres takes the board's row `FOR NO KEY UPDATE`, and no call of it takes the row `FOR UPDATE`, which bars the check that a card's board is there.
    ///
    /// # Errors
    ///
    /// [`Failure::Misused`] after a card's lock, after the time was read or after a board of a greater id, [`Failure::Busy`] where the lock was not given in time, and [`Failure::Corrupt`] where the store keeps no such board.
    fn lock_board(
        &self,
        unit: Self::Unit,
        board: &BoardId,
    ) -> impl Future<Output = Result<(Self::Unit, NonZeroU32), Failure>> + Send;

    /// Locks `card` as kept, and returns the card folded from its lines, read after the lock. Every card that the unit's lines touch is named here first, in ascending id, any number of them. None where the store holds no such card: it is the unit's to create, under its board's lock, and of two units that create a card of one id on two boards at once, the later meets [`Failure::Raced`] at [`Store::append`].
    ///
    /// # Errors
    ///
    /// [`Failure::Misused`] after a card of a greater id, after the time was read or after the head, [`Failure::Busy`] where the lock was not given in time, [`Failure::Unread`] where a line of a kind and a shape that this program knows does not read, and [`Failure::Corrupt`] where no line creates a card that the store keeps.
    fn lock(
        &self,
        unit: Self::Unit,
        card: CardId,
    ) -> impl Future<Output = Result<(Self::Unit, Option<Read>), Failure>> + Send;

    /// Locks `card` as kept where no other unit holds its lock, and else answers at once: it never waits for another unit, and meets no failure for a lock that another unit holds. It takes the card's place among the unit's locks, as [`Store::lock`] does, and answers what [`Locking`] says.
    ///
    /// # Errors
    ///
    /// [`Failure::Misused`] after a card of a greater id, after the time was read, after the head, or for a card that the unit skipped; [`Failure::Corrupt`] as [`Store::lock`]; [`Failure::Busy`] or [`Failure::Lost`] as anywhere, but never for a lock that another unit holds.
    fn lock_if_free(
        &self,
        unit: Self::Unit,
        card: CardId,
    ) -> impl Future<Output = Result<Locking<Self::Unit>, Failure>> + Send;

    /// Returns every line of `card`, in the card's order, as the unit sees them. Misused without the card's lock.
    ///
    /// # Errors
    ///
    /// [`Failure::Misused`] where the unit has not locked `card`, or where the card holds a line that a newer program wrote, which its lock answered as [`Read::Newer`]; [`Failure::Unread`] where a line of a kind and a shape that this program knows does not read; [`Failure::Busy`] or [`Failure::Lost`] as anywhere.
    fn lines(
        &self,
        unit: Self::Unit,
        card: CardId,
    ) -> impl Future<Output = Result<(Self::Unit, Vec<Entry>), Failure>> + Send;

    /// Returns whether the log holds the start of a turn, a line of the kind `turn.started`, of whichever card and however long ago. A line is never taken out of the log, so once it holds one it always does. It asks by the kind alone, so a start that this program does not read is one too. It takes no lock and waits for no other unit.
    ///
    /// # Errors
    ///
    /// [`Failure::Misused`] where `unit` is bound to no organisation, or to another; [`Failure::Busy`] or [`Failure::Lost`] as anywhere.
    fn turn_begun(
        &self,
        unit: Self::Unit,
    ) -> impl Future<Output = Result<(Self::Unit, bool), Failure>> + Send;

    /// Returns the unit's time, read from the store's clock at the first call, the database's or one that a test fixed, which comes after the unit's other locks and before the organisation's newest arrival, an arrival that the unit takes and the head, since [`Inbox::take_arrival`](crate::Inbox::take_arrival) and [`Store::append`] need the time before they lock. A later call answers the same time, wherever it comes.
    ///
    /// # Errors
    ///
    /// [`Failure::Misused`] where `unit` is bound to no organisation, or to another, or where the time is first read after an arrival or after the head; [`Failure::Corrupt`] where the clock reads past what a time holds; [`Failure::Busy`] or [`Failure::Lost`] as anywhere.
    fn now(
        &self,
        unit: Self::Unit,
    ) -> impl Future<Output = Result<(Self::Unit, Time), Failure>> + Send;

    /// Returns the given facts that `wanted` names, read under the locks that the unit holds: a capped tag's count under its board's lock. It reads what the unit has written: called after [`Store::append`], a count holds the cards that the unit itself made, so a caller asks before it appends.
    ///
    /// # Errors
    ///
    /// [`Failure::Misused`] for a count of a board that the unit has not locked, or before the time was read; [`Failure::Unread`] where a line of a kind and a shape that this program knows, which the reporter is read from, does not read; [`Failure::Busy`] or [`Failure::Lost`] as anywhere.
    fn facts(
        &self,
        unit: Self::Unit,
        wanted: &Wanted,
    ) -> impl Future<Output = Result<(Self::Unit, Facts), Failure>> + Send;

    /// Writes `lines`, in their order, and returns them as the log holds them. It locks the head, last of the unit's locks, and holds it until the unit finishes; gives each line the next `seq` under it, never one taken from a sequence, the next revision of its card, where it names one, and the unit's time; keeps with it a salt drawn for it alone, the digest of the line before it, none for an organisation's first, and its own digest, as the board's domain works each out; keeps of each card that the lines touch its board, its number and its revision, what a list tells of it (`board_domain::Listed`), which of its asks wait and for whom (`board_domain::WaitingAsk`) and whether it is open, all as its lines then fold, since a card is read by folding its lines and a list folds none; of a card that holds a line that this program cannot read, it moves the revision alone; and moves each board's next number on by the cards that the lines create.
    ///
    /// # Errors
    ///
    /// [`Failure::Misused`] before the time was read, for a line on a card that the unit has not named by [`Store::lock`], for a card created without its board's lock, for a line other than its creation on a card that the store does not hold and no line before it creates, for a line that creates a card or changes a card's links and names no card, or for a line that has no canonical text, as one whose payload holds a fraction; [`Failure::Raced`] where another unit kept a card of the same id first, on another board; [`Failure::Corrupt`] for a number past its bound, where the log lacks the line that its head says is its last, or where the system gives no random bytes for a line's salt; [`Failure::Busy`] or [`Failure::Lost`] as anywhere.
    fn append(
        &self,
        unit: Self::Unit,
        lines: &[Line],
    ) -> impl Future<Output = Result<(Self::Unit, Vec<Entry>), Failure>> + Send;

    /// Keeps `receipt` under the key that [`Store::receipt`] locked, `actor`'s `key`, with `command` as it was sent, the card that it was sent to, `card`, and the unit's time. It is the last call before [`Store::finish`], so it is kept with the unit's lines or not at all.
    ///
    /// # Errors
    ///
    /// [`Failure::Misused`] where the unit has not locked that key, before the time was read, a second time, or where the key holds a receipt already; [`Failure::Corrupt`] where `command` or `receipt` does not write; [`Failure::Busy`] or [`Failure::Lost`] as anywhere.
    fn keep_receipt(
        &self,
        unit: Self::Unit,
        actor: ActorId,
        key: &CommandKey,
        card: CardId,
        command: &Command,
        receipt: &Receipt,
    ) -> impl Future<Output = Result<Self::Unit, Failure>> + Send;

    /// Locks the organisation's policy, first of the unit's locks, for a unit that is to keep a policy or anything of its objects: whoever keeps one reads the last under this lock, so that it is kept on what its keeper read. A second unit that locks it waits until this one ends, then reads what it kept; a unit that only reads the policy asks for no lock, and never waits. Asked again before another lock, it is held already.
    ///
    /// # Errors
    ///
    /// [`Failure::Misused`] after another lock of the unit, or after the time was read; [`Failure::Busy`] where the lock was not given in time; and [`Failure::Lost`] as anywhere.
    fn lock_policy(
        &self,
        unit: Self::Unit,
    ) -> impl Future<Output = Result<Self::Unit, Failure>> + Send;

    /// Keeps a policy, its files' texts each under its file's name, under the policy's lock, and returns its number, one more than the last. Each board that it names and the store does not keep yet is kept from then, its next card taking the number 1; a board is never kept anew.
    ///
    /// # Errors
    ///
    /// [`Failure::Misused`] without the lock of [`Store::lock_policy`], after a lock that comes after it, after the time was read, or for files that do not read as a policy; [`Failure::Busy`] where a writer that took no lock kept a policy of the number first, and as anywhere; [`Failure::Corrupt`] where the files do not write, or where the policy's number is past its bound; and [`Failure::Lost`] as anywhere.
    fn keep_policy(
        &self,
        unit: Self::Unit,
        files: &BTreeMap<String, String>,
    ) -> impl Future<Output = Result<(Self::Unit, PolicyNumber), Failure>> + Send;

    /// Returns the last policy kept. None where none is.
    ///
    /// # Errors
    ///
    /// [`Failure::Misused`] where `unit` is bound to no organisation, or to another; [`Failure::Corrupt`] where its number or its files do not read; [`Failure::Busy`] or [`Failure::Lost`] as anywhere.
    fn policy(
        &self,
        unit: Self::Unit,
    ) -> impl Future<Output = Result<(Self::Unit, Option<KeptPolicy>), Failure>> + Send;

    /// Returns the last policy kept, which holds the spec of each of its objects, and what the store keeps beside it of the object `id` of `collection`, both as they stood at one moment, so that a read beside a unit that keeps the two answers both as they were before it or both as it left them. The object is [`KeptObject::UNWRITTEN`] where the store keeps nothing of it, whether or not the policy holds one of its id. None where no policy is kept.
    ///
    /// # Errors
    ///
    /// [`Failure::Misused`] where `unit` is bound to no organisation, or to another; [`Failure::Corrupt`] where what is kept does not read; [`Failure::Busy`] or [`Failure::Lost`] as anywhere.
    fn policy_and_object(
        &self,
        unit: Self::Unit,
        collection: &str,
        id: &Id,
    ) -> impl Future<Output = Result<(Self::Unit, Option<PolicyAndObject>), Failure>> + Send;

    /// Returns the last policy kept and what the store keeps beside it of every object of `collection`, all as they stood at one moment, as [`Store::policy_and_object`] reads them of one object. None where no policy is kept.
    ///
    /// # Errors
    ///
    /// [`Failure::Misused`] where `unit` is bound to no organisation, or to another; [`Failure::Corrupt`] where what is kept does not read, of any object of the collection; [`Failure::Busy`] or [`Failure::Lost`] as anywhere.
    fn policy_and_objects(
        &self,
        unit: Self::Unit,
        collection: &str,
    ) -> impl Future<Output = Result<(Self::Unit, Option<PolicyAndObjects>), Failure>> + Send;

    /// Keeps `object` as what the store keeps of the object `id` of `collection`, in place of what it kept, under the policy's lock. It judges nothing of it: that its generation follows the one before, and that its writer may write it, is the caller's to judge, on what it read under the lock.
    ///
    /// # Errors
    ///
    /// [`Failure::Misused`] without the lock of [`Store::lock_policy`], after a lock that comes after it, or after the time was read; [`Failure::Corrupt`] where `object` does not write; [`Failure::Busy`] or [`Failure::Lost`] as anywhere.
    fn keep_object(
        &self,
        unit: Self::Unit,
        collection: &str,
        id: &Id,
        object: &KeptObject,
    ) -> impl Future<Output = Result<Self::Unit, Failure>> + Send;

    /// Begins a unit that reads one moment and writes nothing, finds the card that `named` names, and returns the unit with the card and its lines. None where the store holds no such card. It takes no lock and waits for no other unit, and what the unit reads after it, by a call of another context's store too, is of the same moment as the card. Of a card that the store does not hold it asks all that it asks of one that it holds, so that a caller who may not say which it was takes the same reads for either. A call of the unit that would write or lock is a failure of the database's.
    ///
    /// # Errors
    ///
    /// As [`Store::read_card`], and [`Failure::Lost`] or [`Failure::Busy`] as [`Store::begin`].
    fn begin_on(
        &self,
        named: &CardNamed,
    ) -> impl Future<Output = Result<(Self::Unit, Option<WithLines>), Failure>> + Send;

    /// Returns `card` folded from its lines, outside any unit, as [`Store::lock`] reads it. None where the store holds no such card.
    ///
    /// # Errors
    ///
    /// [`Failure::Unread`] where a line of a kind and a shape that this program knows does not read; [`Failure::Corrupt`] where no line creates a card that the store keeps; [`Failure::Busy`] or [`Failure::Lost`] as anywhere.
    fn read_card(&self, card: CardId)
    -> impl Future<Output = Result<Option<Read>, Failure>> + Send;

    /// Returns the card numbered `number` on `board`, folded from its lines, outside any unit, as [`Store::read_card`] reads it. None where the store holds no such card, or keeps no such board. It reads only what a unit kept: a caller that acts on the card locks it, and the lock's read is the truth.
    ///
    /// # Errors
    ///
    /// As [`Store::read_card`].
    fn read_numbered(
        &self,
        board: &BoardId,
        number: NonZeroU32,
    ) -> impl Future<Output = Result<Option<Read>, Failure>> + Send;

    /// Returns the cards that hold a link to the address `address`, each once, in the order of their ids, outside any unit. A link counts from the unit that adds it until the unit that removes it, an address may be the target of links on several cards, and every address is kept and found, whatever its length and its characters. It reads only what a unit kept: a caller that writes on one of the cards locks it, and the lock's read is the truth; one that only brings a card's reading (of its pulls) forward, as the flow's engine does, locks that reading alone.
    ///
    /// # Errors
    ///
    /// [`Failure::Corrupt`] where what the store keeps of a link does not read; [`Failure::Busy`] or [`Failure::Lost`] as anywhere.
    fn linked(&self, address: &str) -> impl Future<Output = Result<Vec<CardId>, Failure>> + Send;

    /// Returns the open cards that `reader` reads and that `filter` leaves, the newest first by the line that created each, at most `limit` of them and none but those that a line before `after` created, from the newest where it is absent; and beside them, for each role that a card stands in of all those that `reader` reads and that the rest of `filter` leaves, whatever its role and whatever `after`, how many stand there and since when the oldest does. The two are read at one moment and narrowed by one rule, so that no count tells of a card that its reader is not listed. It reads only what a unit kept of each card for a list, and folds none: a card that holds a line that this program cannot read is told as the store keeps it, and one of which nothing is kept for a list, as an earlier program leaves it, is not told.
    ///
    /// # Errors
    ///
    /// [`Failure::Corrupt`] where what the store keeps of a card for a list does not read; [`Failure::Busy`] or [`Failure::Lost`] as anywhere.
    fn listed(
        &self,
        reader: &ListReader,
        filter: &CardFilter,
        after: Option<Seq>,
        limit: NonZeroU16,
    ) -> impl Future<Output = Result<ListedCards, Failure>> + Send;

    /// Returns the asks that are not settled on the open cards that `reader` reads: those that wait for `reader`, as the board's domain says whom an ask waits for, or, where `card` is given, every one of that card, whomever it waits for. The one put first comes first, by the instant of the line that put it and then by the line's number, at most `limit` of them and none but those that come after the line `after` in that order, from the first where it is absent; and beside them are how many the whole list holds, the boards that hold them and the log's head, all read at one moment and narrowed by one rule. Which asks wait, and for whom, it reads from what a unit kept of each card, and folds none, so that a card of which nothing of this is kept, as an earlier program leaves it, has none in the list; and what each says it reads from the line that put it, as the line then stands. An ask whose line has a time that this program cannot count is not in the list; one whose line does not read, or that a newer program wrote in a shape that this one does not know, is, with the line as [`Store::follow`] answers it.
    ///
    /// # Errors
    ///
    /// [`Failure::Corrupt`] where what the store keeps of a card for a list does not read; [`Failure::Busy`] or [`Failure::Lost`] as anywhere.
    fn asks(
        &self,
        reader: &ListReader,
        card: Option<CardId>,
        after: Option<Seq>,
        limit: NonZeroU16,
    ) -> impl Future<Output = Result<ListedAsks, Failure>> + Send;

    /// Returns the lines after `after`, from the first where it is absent, in `seq` order and at most `limit` of them, with the head, outside any unit. It answers only lines whose unit was kept, so a follower never passes a line that is kept later. A line that does not read is answered as [`Fed::Unread`](crate::Fed::Unread), and the lines after it follow. A follower keeps its own place, and asks again for more.
    ///
    /// # Errors
    ///
    /// [`Failure::Corrupt`] where a line's number is no line's, since nobody could then say which line was passed; [`Failure::Busy`] or [`Failure::Lost`] as anywhere.
    fn follow(
        &self,
        after: Option<Seq>,
        limit: NonZeroU16,
    ) -> impl Future<Output = Result<Followed, Failure>> + Send;

    /// Returns the lines after `after`, from the first where it is absent, of the whole log, or of `card` alone where it is given, in `seq` order and at most `limit` of them, each with its board, outside any unit: what a page of the feed is made from. It answers only lines whose unit was kept, and one that does not read, as [`Store::follow`] does, and none of a card that the store does not hold. Who may read a line is the caller's to judge.
    ///
    /// # Errors
    ///
    /// [`Failure::Corrupt`] where a line's number is no line's, or its board no board's id, since nobody could then say who reads it; [`Failure::Busy`] or [`Failure::Lost`] as anywhere.
    fn page(
        &self,
        after: Option<Seq>,
        card: Option<CardId>,
        limit: NonZeroU16,
    ) -> impl Future<Output = Result<Vec<Paged>, Failure>> + Send;

    /// Returns the run of the organisation's lines after `after`, from the first where it is absent, in `seq` order and at most `limit` of them, each as its row keeps it, with its digests and its salt, outside any unit: what the check of the log's chain takes, [`Chained::verify`]. A line of a kind that this program does not know is there as any other. A row that does not read as a line ends the run, which names it, and is never passed over. A caller that reads the log a part at a time asks for the lines after the tip that the part before reached; and one that asks whether a line was taken from the log's end compares the last tip with the head that [`Store::follow`] answers.
    ///
    /// # Errors
    ///
    /// [`Failure::Corrupt`] where a row's number is no line's; [`Failure::Busy`] or [`Failure::Lost`] as anywhere.
    fn chained(
        &self,
        after: Option<Seq>,
        limit: NonZeroU16,
    ) -> impl Future<Output = Result<Chained, Failure>> + Send;

    /// Folds every card from its lines, outside any unit, and compares each fold with the card as kept, what a list tells of it, which of its asks wait and its links among it, reading the lines and what is kept of each card in one snapshot. A card that holds a line of a kind or a shape that this program does not know is counted, and left unfolded, as [`Store::read_card`] leaves it. A line that does not read ends nothing: it is named, and its card is left unfolded. A row whose number is none that a line has is named too, whatever its kind and its shape.
    ///
    /// # Errors
    ///
    /// [`Failure::Busy`] or [`Failure::Lost`] as anywhere.
    fn replay(&self) -> impl Future<Output = Result<Replay, Failure>> + Send;
}

/// What [`Store::lock_if_free`] found of a card's lock, each with the unit, `U`, that asked: one of three, none of them a failure.
#[derive(Debug)]
pub enum Locking<U> {
    /// The unit locked the card, and holds it until it ends: the card, folded from its lines, as [`Store::lock`] reads it.
    Locked(U, Read),
    /// Another unit holds the card's lock, which the unit skipped: it holds nothing of the card, and may go on to a card of a greater id, or to its end, but never back to this card.
    Elsewhere(U),
    /// The store holds no such card: the unit may create it, under its board's lock, as after [`Store::lock`].
    NoCard(U),
}
