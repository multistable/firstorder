// SPDX-License-Identifier: Apache-2.0
//! What the clauses are given: ids, lines and policies, and the units that write them.

use std::collections::BTreeMap;
use std::fmt::Debug;
use std::num::NonZeroU32;
use std::str::FromStr;

use wire::Sample;
use wire::board::{ActorId, BoardId, CardCreated, CardId, NoteAdded, PolicyNumber, Via};
use wire::log::{Entry, Event};

use crate::{Failure, Line, Read, Store};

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
        Failure::Busy => "Busy",
        Failure::Lost => "Lost",
        Failure::Raced => "Raced",
        Failure::Misused(_) => "Misused",
        Failure::Corrupt(_) => "Corrupt",
    })
}

/// Returns the card's id numbered `n`: ids rise as their numbers do. A store's own tests take it too.
#[must_use]
pub fn card(n: u8) -> CardId {
    sure(
        CardId::from_str(&format!("00000000-0000-0000-0000-{n:012}")),
        "a card's id",
    )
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

/// Returns a line that creates `card` on `board`, numbered `number`, by one actor through a laptop, under the policy 1. A store's own tests take it too.
///
/// # Panics
///
/// Where `number` is zero, as an assertion fails.
#[must_use]
pub fn created(card: CardId, board: &BoardId, number: u32) -> Line {
    let mut made = sure(
        CardCreated::samples().into_iter().next().ok_or("none"),
        "a sample of a card's creation",
    );
    made.id = card;
    made.board = board.clone();
    made.number = sure(NonZeroU32::new(number).ok_or("zero"), "a card's number");
    line(card, Event::CardCreated(made))
}

/// Returns a line that notes `text` on `card`.
pub(super) fn note(card: CardId, text: &str) -> Line {
    line(
        card,
        Event::NoteAdded(NoteAdded {
            text: text.to_owned(),
        }),
    )
}

/// Returns a line of `event` on `card`, by one actor through a laptop, under the policy 1.
fn line(card: CardId, event: Event) -> Line {
    Line {
        card,
        event,
        actor: sure(
            ActorId::from_str("00000000-0000-0000-0000-00000000a110"),
            "an actor's id",
        ),
        via: Via::Laptop,
        policy: PolicyNumber::new(NonZeroU32::MIN),
        cause: None,
    }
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
    let people = "person = []\n\n[working]\ndays = [\"monday\"]\nzone = \"Europe/London\"\n\n[reminders]\nremind_after_working_days = 1\nlead_after_working_days = 2\nsomeone_else_after_working_days = 3\nunseen_after_hours = 24\n";
    BTreeMap::from([
        ("board.toml".to_owned(), board_toml),
        ("people.toml".to_owned(), people.to_owned()),
        ("tags.toml".to_owned(), "[tag]\n".to_owned()),
    ])
}

/// Keeps a policy of `files` in a unit of its own, and returns its number.
pub(super) async fn kept_policy<S: Store>(store: &S, files: &BTreeMap<String, String>) -> u32 {
    let unit = sure(store.begin().await, "begin");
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
        Some(Read::Newer { kind: _, v: _ }) | None => None,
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
