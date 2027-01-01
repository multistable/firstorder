// SPDX-License-Identifier: Apache-2.0
//! What the clauses are given: ids, lines and policies, and the units that write them.

use std::collections::BTreeMap;
use std::fmt::Debug;
use std::num::{NonZeroU16, NonZeroU32};
use std::str::FromStr;

use jiff::Timestamp;
use wire::access::OrganisationId;
use wire::board::{
    ActorId, Addressee, BoardId, CardCreated, CardId, CardSplit, CommentAdded, CommentEdited,
    CommentId, LinkAdded, LinkId, LinkKind, LinkRemoved, NoteAdded, Piece, PolicyNumber, TagAdded,
    TagId, TagRemoved, Target, Via,
};
use wire::log::{Entry, Event};
use wire::{Open, Sample, Time};

use crate::{Failure, Fed, Line, Read, Store};

/// Returns the value of `result`, and fails the clause, saying that `what` failed, where it is a failure.
#[expect(
    clippy::panic,
    reason = "a clause asserts for the test that calls it, and fails it as an assertion does"
)]
pub(super) fn sure<T, E: Debug>(result: Result<T, E>, what: &str) -> T {
    match result {
        Ok(value) => value,
        Err(failure) => panic!("{what} failed: {failure:?}"),
    }
}

/// Returns the case of `failure`, where there is one, by its name, so that a clause compares a failure whatever sentence it holds.
pub(super) fn case(failure: Option<&Failure>) -> Option<&'static str> {
    failure.map(|failure| match failure {
        Failure::Busy(_) => "Busy",
        Failure::Lost => "Lost",
        Failure::Raced => "Raced",
        Failure::Misused(_) => "Misused",
        Failure::Unread(_) => "Unread",
        Failure::Corrupt(_) => "Corrupt",
    })
}

/// The organisation that a clause names beside the store's own, which the store of [`Stores::store`](crate::suite::Stores::store) is not.
pub(super) const OTHER: &str = "beta";

/// Returns the organisation's id `id`.
#[must_use]
pub fn organisation(id: &str) -> OrganisationId {
    sure(OrganisationId::from_str(id), "an organisation's id")
}

/// Returns the card's id numbered `n`: ids rise as their numbers do. A store's own tests take it too.
#[must_use]
pub fn card(n: u8) -> CardId {
    CardId::numbered(n.into())
}

/// Returns the board's id `name`. A store's own tests take it too.
///
/// # Panics
///
/// Where `name` is no board's id, as an assertion fails.
#[must_use]
pub fn board(name: &str) -> BoardId {
    sure(BoardId::from_str(name), "a board's id")
}

/// Returns an address of `length` characters that do not compress, as a long token in an address may be: after its scheme and its host, each is one of 64, drawn by a fixed sequence of numbers, so that it is the same at every call. A store's own tests take it too.
#[must_use]
pub fn incompressible(length: usize) -> String {
    const SYMBOLS: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";
    let mut address = String::with_capacity(length);
    address.push_str("https://example.com/?t=");
    let mut state: u64 = 0x9e37_79b9_7f4a_7c15;
    while address.len() < length {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        let drawn = usize::try_from(state >> 58).unwrap_or(0);
        address.push(SYMBOLS.get(drawn).map_or('A', |symbol| char::from(*symbol)));
    }
    address
}

/// Returns a line that creates `card` on `board`, numbered `number`, out of no other card, by one actor through a laptop, under the policy 1. A store's own tests take it too.
///
/// # Panics
///
/// Where `number` is zero, as an assertion fails.
#[must_use]
pub fn created(card: CardId, board: &BoardId, number: u32) -> Line {
    grown(card, board, number, None)
}

/// Returns a line that creates `card` on `board`, numbered `number`, grown out of `from` where it is given, as [`created`] does.
pub(super) fn grown(card: CardId, board: &BoardId, number: u32, from: Option<CardId>) -> Line {
    let mut made = sure(
        CardCreated::samples().into_iter().next().ok_or("none"),
        "a sample of a card's creation",
    );
    made.id = card;
    made.board = board.clone();
    made.number = sure(NonZeroU32::new(number).ok_or("zero"), "a card's number");
    made.from = from;
    line(card, Event::CardCreated(made))
}

/// Returns a line that creates `card` on `board`, numbered `number`, its reporter `reporter`, as [`created`] does.
pub(super) fn reported(card: CardId, board: &BoardId, number: u32, reporter: ActorId) -> Line {
    let mut made = created(card, board, number);
    if let Event::CardCreated(creation) = &mut made.event {
        creation.reporter = reporter;
    }
    made
}

/// Returns a line that adds the tag `id` to `card`.
pub(super) fn tagged(card: CardId, id: &str) -> Line {
    line(
        card,
        Event::TagAdded(TagAdded {
            tag: tag(id),
            plain: false,
            reason: None,
        }),
    )
}

/// Returns a line that removes the tag `id` from `card`.
pub(super) fn untagged(card: CardId, id: &str) -> Line {
    line(
        card,
        Event::TagRemoved(TagRemoved {
            tag: tag(id),
            reason: None,
        }),
    )
}

/// Returns a line that splits `card` into `pieces`.
pub(super) fn split(card: CardId, pieces: &[CardId]) -> Line {
    let pieces = pieces
        .iter()
        .map(|piece| Piece {
            card: *piece,
            title: "A piece".to_owned(),
        })
        .collect();
    line(card, Event::CardSplit(CardSplit { pieces }))
}

/// Returns a line that writes the comment `comment` on `card`, for everyone on it.
pub(super) fn commented(card: CardId, comment: CommentId) -> Line {
    line(
        card,
        Event::CommentAdded(CommentAdded {
            comment,
            reply_to: None,
            to: Open::Known(Addressee::Everyone),
            private: false,
            held_for: None,
            body: "Go ahead.".to_owned(),
        }),
    )
}

/// Returns a line that writes the comment `comment` on `card` again, as its second writing.
pub(super) fn edited(card: CardId, comment: CommentId) -> Line {
    line(
        card,
        Event::CommentEdited(CommentEdited {
            comment,
            revision: NonZeroU32::MIN.saturating_add(1),
            body: "Go ahead, today.".to_owned(),
        }),
    )
}

/// Returns the tag's id `id`.
pub(super) fn tag(id: &str) -> TagId {
    sure(TagId::from_str(id), "a tag's id")
}

/// The number past which the comments' ids are numbered, so that a comment's id never meets a card's.
const COMMENTS: u128 = 0xc000;

/// Returns the comment's id numbered `n`, past [`COMMENTS`].
pub(super) fn comment(n: u8) -> CommentId {
    CommentId::numbered(COMMENTS + u128::from(n))
}

/// Returns the instant `seconds` whole seconds and `micros` microseconds after the Unix epoch.
pub(super) fn instant(seconds: i64, micros: i32) -> Time {
    Time::from(sure(
        Timestamp::new(seconds, micros.saturating_mul(1000)),
        "an instant",
    ))
}

/// Returns a line that notes `text` on `card`.
pub(super) fn note(card: CardId, text: &str) -> Line {
    line(
        card,
        Event::NoteAdded(NoteAdded {
            text: text.to_owned(),
            private: false,
        }),
    )
}

/// Returns a line of `event` on `card`, by one actor through a laptop, under the policy 1.
pub(super) fn line(card: CardId, event: Event) -> Line {
    Line {
        card: Some(card),
        event,
        actor: ActorId::numbered(0xa110),
        via: Via::Laptop,
        policy: PolicyNumber::new(NonZeroU32::MIN),
        cause: None,
    }
}

/// Returns a line of `event` that names no card, by the actor and through the door of [`line`].
pub(super) fn about_none(event: Event) -> Line {
    Line {
        card: None,
        ..line(card(1), event)
    }
}

/// Returns a line that links `card` to `target`, by the link numbered `link`, of the kind `related`.
pub(super) fn linked_to(card: CardId, link: u8, target: Target) -> Line {
    line(
        card,
        Event::LinkAdded(LinkAdded {
            link: link_id(link),
            kind: sure(LinkKind::try_from("related".to_owned()), "a link's kind"),
            target: target.into(),
        }),
    )
}

/// Returns a line that removes the link numbered `link` from `card`.
pub(super) fn unlinked(card: CardId, link: u8) -> Line {
    line(
        card,
        Event::LinkRemoved(LinkRemoved {
            link: link_id(link),
            reason: "It points elsewhere now.".to_owned(),
        }),
    )
}

/// Returns the link's id numbered `n`.
fn link_id(n: u8) -> LinkId {
    LinkId::numbered(n.into())
}

/// Returns the cards that hold a link to `address`, as `linked` finds them.
pub(super) async fn linked<S: Store>(store: &S, address: &str) -> Vec<CardId> {
    sure(store.linked(address).await, "linked")
}

/// Returns the files of a policy that names `boards`, each with a prefix of its own, and whose people and tags are the fewest that read.
pub(super) fn policy(boards: &[&str]) -> BTreeMap<String, String> {
    let board_toml = boards
        .iter()
        .zip('A'..='Z')
        .map(|(id, prefix)| {
            format!(
                "[[board]]\nid = \"{id}\"\nprefix = \"P{prefix}\"\nreopen_within_days = 14\ncolumns = [{{ name = \"Triage\", role = \"intake\" }}]\ntypes = {{}}\n\n"
            )
        })
        .collect::<Vec<_>>()
        .concat();
    let people = "person = []\n";
    BTreeMap::from([
        ("board.toml".to_owned(), board_toml),
        ("people.toml".to_owned(), people.to_owned()),
        ("tags.toml".to_owned(), "[tag]\n".to_owned()),
    ])
}

/// Keeps a policy of `files` in a unit of its own, and returns its number.
pub(super) async fn kept_policy<S: Store>(store: &S, files: &BTreeMap<String, String>) -> u32 {
    let unit = sure(store.begin().await, "begin");
    let unit = sure(store.lock_policy(unit).await, "lock_policy");
    let (unit, number) = sure(store.keep_policy(unit, files).await, "keep_policy");
    sure(store.finish(unit).await, "finish");
    number.get().get()
}

/// Writes `lines` in a unit of its own, which locks `board` where one is given, then each of `cards` in its order, reads the time and appends, and returns the lines as the log holds them.
pub(super) async fn written<S: Store>(
    store: &S,
    board: Option<&BoardId>,
    cards: &[CardId],
    lines: &[Line],
) -> Vec<Entry> {
    let mut unit = sure(store.begin().await, "begin");
    if let Some(board) = board {
        unit = sure(store.lock_board(unit, board).await, "lock_board").0;
    }
    for card in cards {
        unit = sure(store.lock(unit, *card).await, "lock").0;
    }
    let (unit, _) = sure(store.now(unit).await, "now");
    let (unit, entries) = sure(store.append(unit, lines).await, "append");
    sure(store.finish(unit).await, "finish");
    entries
}

/// Creates `card` on `on`, numbered `number`, with a line of each of `after` on it beside its creation, in a unit of `store`'s own that locks the board and the card, reads the time and appends, and keeps it. A store's own tests take it too.
pub async fn created_on<S: Store>(
    store: &S,
    on: &BoardId,
    card: CardId,
    number: u32,
    after: &[Event],
) {
    let mut lines = vec![created(card, on, number)];
    lines.extend(after.iter().map(|event| line(card, event.clone())));
    written(store, Some(on), &[card], &lines).await;
}

/// Returns the number that `board`'s next card takes, read in a unit that is then dropped.
pub(super) async fn next_number<S: Store>(store: &S, board: &BoardId) -> u32 {
    let unit = sure(store.begin().await, "begin");
    sure(store.lock_board(unit, board).await, "lock_board")
        .1
        .get()
}

/// Returns `card` as `lock` reads it, in a unit that is then dropped.
pub(super) async fn locked<S: Store>(store: &S, card: CardId) -> Option<Read> {
    let unit = sure(store.begin().await, "begin");
    sure(store.lock(unit, card).await, "lock").1
}

/// Returns the revision of the card that `read` folded, and none where it is no card.
pub(super) fn revision(read: Option<&Read>) -> Option<u32> {
    match read {
        Some(Read::Card(card)) => Some(card.revision.get()),
        Some(Read::Newer {
            board: _,
            kind: _,
            v: _,
        })
        | None => None,
    }
}

/// Returns the `seq` and the revision of each of `entries`, in their order.
pub(super) fn places(entries: &[Entry]) -> Vec<(u64, u32)> {
    entries
        .iter()
        .map(|entry| {
            (
                entry.seq.get().get(),
                entry.spot.map_or(0, |spot| spot.revision.get()),
            )
        })
        .collect()
}

/// Returns `card` as `read_card` reads it.
pub(super) async fn read<S: Store>(store: &S, card: CardId) -> Option<Read> {
    sure(store.read_card(card).await, "read_card")
}

/// Returns the whole log as a follower reads it from its start, in one answer.
pub(super) async fn followed<S: Store>(store: &S) -> Vec<Fed> {
    sure(store.follow(None, NonZeroU16::MAX).await, "follow").lines
}

/// Returns each of `entries` as the feed passes a line that this program reads.
pub(super) fn fed(entries: &[Entry]) -> Vec<Fed> {
    entries
        .iter()
        .map(|entry| Fed::Line(Box::new(entry.clone())))
        .collect()
}
