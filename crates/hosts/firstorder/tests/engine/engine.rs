// SPDX-License-Identifier: Apache-2.0
//! The flow's use cases but an organisation's making, the engine's holding the lease and following the log here, advancing a card in `advance`, performing what it owes outside in `effects` and working in every organisation in `organisations`, those of an organisation's pools and its pause in `pools`, those of a turn's attempt in `attempts`, those of a pool's claims and returns in `claims`, what arrived for an attempt taken in `arrivals`, a turn's lines written and read back in `turns`, what a turn host asks, over HTTP, in `turn_endpoints`, and the hostile cases that it plays there in `hostile`, and a consent that binds an installation (of the forge's app) in `forge`, run on one database that holds the board's store, the flow's and access's, each brought to its shape by its own history: held here since a test of the flow's `application` may not take the board's store, and the use cases run over them all. Beside them, `locks` holds the one order in which a unit takes the three stores' locks, and `tokens` the board's use case that ends a token over two of them.

mod advance;
mod arrivals;
mod attempts;
mod claims;
mod effects;
mod forge;
mod hostile;
mod locks;
mod offers;
mod organisations;
mod pools;
mod stalled;
mod tokens;
mod turn_endpoints;
mod turns;

use std::collections::BTreeMap;
use std::num::{NonZeroU16, NonZeroU32};

use access_infrastructure::PostgresStore as AccessStore;
use board_infrastructure::PostgresStore as BoardStore;
use board_infrastructure::testing::{Empty, bound_to};
use board_ports::{Line, Store as _};
use flow_application::{
    Engine, Failure, Following, LEASE_SECONDS, Lease, LeaseNumber, Store as _, follow_once,
    hold_lease,
};
use flow_infrastructure::{
    PostgresAttempts, PostgresCell as FlowCell, PostgresPools, PostgresStore as FlowStore,
};
use flow_processes::{Beat, Memory, Tried, Worked, beat};
use landing_application::testing::Scripted;
use offers::{POOL, offered, order, stopped};
use pg::{Bound, TestDatabase, Timeouts, Transaction};
use serde_json::json;
use wire::access::OrganisationId;
use wire::board::{BoardId, CardCreated, CardId, NoteAdded, PolicyNumber, Via};
use wire::log::{Entry, Event};
use wire::{Sample, Time};

/// The instant that the tests count their seconds from, in whole seconds since the Unix epoch: the start of 2027.
const EPOCH: i64 = 1_798_761_600;

/// The most lines that a test follows at once, where it states no fewer.
const MANY: u16 = 100;

/// One database of its own on the tests' server, of the board's shape, the flow's and access's, and the organisation whose stores a test works on.
struct Both {
    /// The database, made empty, of the board's shape.
    empty: Empty,
    /// The organisation.
    organisation: OrganisationId,
    /// The next card's id and its number on the organisation's board, from 1.
    next: u32,
}

impl Both {
    /// Makes the database, as [`Both::create_with`] does, whose units wait for a lock and sit idle as every test's do.
    async fn create() -> Self {
        Self::create_with(TestDatabase::TIMEOUTS).await
    }

    /// Makes the database, whose units wait for a lock and sit idle as `timeouts` say, brings it to the program's tables, as `migrate` does, and keeps a policy of one board in the organisation `local`.
    async fn create_with(timeouts: Timeouts) -> Self {
        let empty = Empty::unshaped(timeouts).await.unwrap();
        crate::shaped::shaped(empty.database()).await;
        let both = Self {
            empty,
            organisation: "local".parse().unwrap(),
            next: 1,
        };
        both.keep(&crate::policy::policy()).await;
        both
    }

    /// Works on the stores of the organisation `organisation` from now on, whose cards are numbered from 1 again, so that two organisations' cards share their ids.
    fn within(&mut self, organisation: &str) {
        self.organisation = organisation.parse().unwrap();
        self.next = 1;
    }

    /// Returns the database bound to the organisation, as the migrations' database role takes it, as which every store here runs: a test here keeps policies and cards, which the platform's may not, and fences units for the engine's lease, which the callers' may not.
    fn bound(&self) -> Bound {
        bound_to(self.empty.database().clone(), &self.organisation)
    }

    /// Keeps the policy that `files` state as the next, the last kept from then on, and returns its number.
    async fn keep(&self, files: &BTreeMap<String, String>) -> PolicyNumber {
        let board = BoardStore::new(self.bound());
        let unit = board.begin().await.unwrap();
        let unit = board.lock_policy(unit).await.unwrap();
        let (unit, number) = board.keep_policy(unit, files).await.unwrap();
        board.finish(unit).await.unwrap();
        number
    }

    /// Returns every line of `card`, in the card's order, as the log holds them.
    async fn entries(&self, card: CardId) -> Vec<Entry> {
        let board = BoardStore::new(self.bound());
        let (unit, _) = board
            .lock(board.begin().await.unwrap(), card)
            .await
            .unwrap();
        let (unit, entries) = board.lines(unit, card).await.unwrap();
        board.finish(unit).await.unwrap();
        entries
    }

    /// Drops the database from the server.
    async fn remove(self) {
        self.empty.remove().await.unwrap();
    }

    /// Returns the board's store, whose units each take `seconds` as their time.
    fn board(&self, seconds: u32) -> BoardStore {
        BoardStore::new(self.bound().fixed(micros(seconds)))
    }

    /// Returns the flow's store.
    fn flow(&self) -> FlowStore {
        FlowStore::new(self.bound())
    }

    /// Returns the flow's store of the organisation's pools.
    fn pools(&self) -> PostgresPools {
        PostgresPools::new(self.bound())
    }

    /// Returns the flow's store of the attempts of the organisation's turns.
    fn attempts(&self) -> PostgresAttempts {
        PostgresAttempts::new(self.bound())
    }

    /// Returns access's store, of the organisation that the board's units are bound to.
    fn access(&self) -> AccessStore {
        AccessStore::new(self.bound())
    }

    /// Returns the cell's side of the flow's store, bound to no organisation, each of whose calls is at `seconds`.
    fn cell(&self, seconds: u32) -> FlowCell {
        FlowCell::new(self.empty.database().fixed(micros(seconds)))
    }

    /// Holds the lease numbered `mine`, none of whose beats failed, or none, at `seconds`.
    async fn hold(&self, seconds: u32, mine: Option<LeaseNumber>) -> Option<Lease> {
        let mine = mine.map(|number| (number, 0));
        hold_lease(&self.cell(seconds), mine).await.unwrap()
    }

    /// Follows the log once for the lease numbered `lease`, in a unit at `seconds`, at most `limit` lines.
    async fn follow(&self, seconds: u32, lease: LeaseNumber, limit: u16) -> Following {
        let limit = NonZeroU16::new(limit).unwrap();
        follow_once(&self.board(seconds), &self.flow(), lease, limit)
            .await
            .unwrap()
    }

    /// Creates `count` cards on the board, one line each, in a unit at `seconds`, and returns them.
    async fn created(&mut self, seconds: u32, count: u32) -> Vec<CardId> {
        let board = self.board(seconds);
        let (mut unit, _) = board
            .lock_board(board.begin().await.unwrap(), &fo())
            .await
            .unwrap();
        let mut lines = Vec::new();
        for _ in 0..count {
            unit = board.lock(unit, card(self.next)).await.unwrap().0;
            lines.push(creation(self.next));
            self.next += 1;
        }
        let (unit, _) = board.now(unit).await.unwrap();
        let (unit, _) = board.append(unit, &lines).await.unwrap();
        board.finish(unit).await.unwrap();
        lines.iter().filter_map(|line| line.card).collect()
    }

    /// Adds a note to `card`, in a unit at `seconds`.
    async fn noted(&self, seconds: u32, card: CardId) {
        let note = Event::NoteAdded(NoteAdded {
            text: "Seen.".to_owned(),
            private: false,
        });
        self.written(seconds, &[line(card, note)]).await;
    }

    /// Writes `lines`, each on a card that the board holds, in a unit at `seconds`.
    async fn written(&self, seconds: u32, lines: &[Line]) {
        let unit = self.writing(seconds, lines).await;
        self.board(seconds).finish(unit).await.unwrap();
    }

    /// Writes `lines` as [`Both::written`] does, and returns the unit, which holds the head of the organisation's log until it is finished.
    async fn writing(&self, seconds: u32, lines: &[Line]) -> Transaction {
        let board = self.board(seconds);
        let mut cards: Vec<CardId> = lines.iter().filter_map(|line| line.card).collect();
        cards.sort_unstable();
        cards.dedup();
        let unit = self.locked(seconds, &cards).await;
        let (unit, _) = board.now(unit).await.unwrap();
        board.append(unit, lines).await.unwrap().0
    }

    /// Begins a unit at `seconds` that locks `cards`, given in the order of their ids, and returns it: it holds their locks until it is finished.
    async fn locked(&self, seconds: u32, cards: &[CardId]) -> Transaction {
        let board = self.board(seconds);
        let mut unit = board.begin().await.unwrap();
        for card in cards {
            unit = board.lock(unit, *card).await.unwrap().0;
        }
        unit
    }

    /// Waits until no unit holds a card or an attempt, by a lock of every one, which is let go of at once. A unit that is dropped, as a refused or a failed one is, is rolled back later, by a task of the driver's, and holds its rows until then. Both tables are locked, since they are the two that the program reads by skipping a locked row, an advance, a taking and the try of an effect the cards and a claim the attempts, and a test's dropped unit may hold a row of either: an attempt's alone, where the test made no card.
    async fn until_free(&self) {
        let waits = "SELECT FROM cards FOR UPDATE; SELECT FROM attempts FOR UPDATE";
        self.empty.kept(waits).await.unwrap();
    }

    /// Returns the cards due by `seconds`, the earliest due first.
    async fn due(&self, seconds: u32) -> Vec<CardId> {
        let limit = NonZeroU16::new(MANY).unwrap();
        self.flow().due(at(seconds), limit).await.unwrap()
    }
}

/// Returns what the engine did in each organisation, in order, in the beat that answered `beaten`.
fn each(beaten: Result<Beat, Failure>) -> Vec<(OrganisationId, Worked)> {
    match beaten.unwrap() {
        Beat::Held {
            lease: _,
            worked,
            unrenewed: _,
        } => worked
            .into_iter()
            .map(|(organisation, did)| (organisation, did.unwrap()))
            .collect(),
        Beat::StandsBy => panic!("the engine stood by"),
    }
}

/// Has `engine`, which keeps `memory`, beat once, and waits for the calls in flight then, those that the beat handed out among them: what the engine does of its own is done once this ends. Returns what the beat answered, and what each call brought back, in the order that they came. A test that does something between two beats of one engine hands each of them the same `memory`.
async fn beats_through<E: Engine<Within: 'static>>(
    engine: &E,
    memory: &mut Memory,
) -> (Result<Beat, Failure>, Vec<Tried>) {
    let beaten = Box::pin(beat(engine, memory)).await;
    let mut tried = Vec::new();
    while let Some(back) = memory.back().await {
        tried.push(back.tried);
    }
    (beaten, tried)
}

/// Returns the instant `seconds` after the tests' epoch, in microseconds since the Unix epoch, as a database's clock is fixed at it.
fn micros(seconds: u32) -> i64 {
    (EPOCH + i64::from(seconds)) * 1_000_000
}

/// Returns the instant `seconds` after the tests' epoch.
fn at(seconds: u32) -> Time {
    let epoch: Time = serde_json::from_value(json!("2027-01-01T00:00:00Z")).unwrap();
    epoch.plus_seconds(seconds)
}

/// Returns the lease that the engine claimed or renewed at `seconds`, numbered `number`.
fn lasting(number: LeaseNumber, seconds: u32) -> Lease {
    Lease {
        number,
        until: at(seconds + LEASE_SECONDS),
    }
}

/// Returns the answer of a follow that followed the last `lines` lines of the log, each of which read.
fn following(lines: usize) -> Following {
    Following::Followed {
        lines,
        more: false,
        unread: Vec::new(),
    }
}

/// Returns the board `fo`, the policy's one board.
fn fo() -> BoardId {
    "fo".parse().unwrap()
}

/// Returns the card whose id is numbered `n`.
fn card(n: u32) -> CardId {
    CardId::numbered(n.into())
}

/// Returns the line that creates the card whose id is numbered `n`, as the card `n` of the board `fo`.
fn creation(n: u32) -> Line {
    let mut made = CardCreated::samples().swap_remove(0);
    made.id = card(n);
    made.board = fo();
    made.number = NonZeroU32::new(n).unwrap();
    made.from = None;
    line(card(n), Event::CardCreated(made))
}

/// Returns a line of `event` on `card`, by one actor through a laptop, under the policy 1.
fn line(card: CardId, event: Event) -> Line {
    Line {
        card: Some(card),
        event,
        actor: "00000000-0000-0000-0000-00000000a110".parse().unwrap(),
        via: Via::Laptop,
        policy: PolicyNumber::new(NonZeroU32::MIN),
        cause: None,
    }
}

/// A call renews the engine's own lease where it still stands, claims one where the last ran out, and answers none while another's stands.
///
/// Scenario: an engine with no lease holds at 0 s; it holds its lease at 30 s; another engine with no lease holds at 50 s, after the first lease's first end and before its renewed one; the first holds its lease again at 80 s, after it ran out.
///
/// Expected behavior:
/// - at 0 s, the engine claims a lease lasting until 45 s;
/// - at 30 s, it renews that lease, to last until 75 s;
/// - at 50 s, the other engine has none: the renewal was kept, and the first's lease stands until 75 s;
/// - at 80 s, the first engine claims another lease, of a greater number, lasting until 125 s.
#[tokio::test]
async fn the_engine_renews_its_own_lease_and_claims_one_only_where_the_last_ran_out() {
    let both = Both::create().await;

    let claimed = both.hold(0, None).await.unwrap();
    let renewed = both.hold(30, Some(claimed.number)).await;
    let other = both.hold(50, None).await;
    let again = both.hold(80, Some(claimed.number)).await.unwrap();

    assert_eq!(claimed, lasting(claimed.number, 0));
    assert_eq!(renewed, Some(lasting(claimed.number, 30)));
    assert_eq!(other, None);
    assert!(again.number > claimed.number, "{again:?} after {claimed:?}");
    assert_eq!(again, lasting(again.number, 80));
    both.remove().await;
}

/// An engine whose lease ran out and another engine claimed has none: its call renews nothing, and claims nothing while the other's stands.
///
/// Scenario: an engine claims a lease at 0 s; another claims one at 50 s, once the first ran out; the first holds its lease at 60 s.
///
/// Expected behavior:
/// - the other engine's lease is of a greater number;
/// - the first engine has none.
#[tokio::test]
async fn an_engine_whose_lease_ran_out_and_was_claimed_has_none() {
    let both = Both::create().await;

    let first = both.hold(0, None).await.unwrap();
    let other = both.hold(50, None).await.unwrap();
    let held = both.hold(60, Some(first.number)).await;

    assert!(other.number > first.number, "{other:?} after {first:?}");
    assert_eq!(held, None);
    both.remove().await;
}

/// The renewal that a beat asks for renews the engine's lease while it stands, and claims none once it ran out, though no other engine has one.
///
/// Scenario: an engine claims a lease at 0 s; it renews it at 30 s, and again at 80 s, after its renewed end; an engine with no lease holds at 80 s.
///
/// Expected behavior:
/// - at 30 s, the lease lasts until 75 s;
/// - at 80 s, the renewal answers none, and the other engine claims a lease, so that the renewal claimed none.
#[tokio::test]
async fn a_renewal_alone_claims_no_lease_once_the_last_ran_out() {
    let both = Both::create().await;
    let forge = Scripted::default();
    let number = both.hold(0, None).await.unwrap().number;

    let renewed = both.engine(30, &forge).renew(number, 0).await;
    let late = both.engine(80, &forge).renew(number, 0).await;
    let claimed = both.hold(80, None).await;
    both.remove().await;

    assert_eq!(renewed, Ok(Some(lasting(number, 30))));
    assert_eq!(late, Ok(None));
    assert!(claimed.unwrap().number > number, "{claimed:?}");
}

/// Each line followed makes its card due at the time of the unit that follows it, and the place moves past it, so that the next call follows none of it again.
///
/// Scenario: an engine claims a lease at 0 s; two cards are created at 5 s; the engine follows the log at 20 s, and again at 21 s.
///
/// Expected behavior:
/// - at 20 s, the engine follows two lines, and the log holds no more;
/// - no card is due by 19 s, and both are due by 20 s;
/// - at 21 s, it follows none.
#[tokio::test]
async fn each_line_followed_makes_its_card_due_at_the_units_time_and_moves_the_place() {
    let mut both = Both::create().await;
    let lease = both.hold(0, None).await.unwrap().number;
    let cards = both.created(5, 2).await;

    let followed = both.follow(20, lease, MANY).await;
    let before = both.due(19).await;
    let by = both.due(20).await;
    let again = both.follow(21, lease, MANY).await;

    let none = following(0);
    assert_eq!(followed, following(2));
    assert_eq!(before, []);
    assert_eq!(by, cards);
    assert_eq!(again, none);
    both.remove().await;
}

/// A limit leaves the lines past it for the next call: the log holds more while a line stands past the last one read, and no more once as many lines as the limit were left and read.
///
/// Scenario: an engine claims a lease at 0 s; four cards are created at 5 s; the engine follows at most three lines at 10 s, then at most one at 11 s, then at most one at 12 s.
///
/// Expected behavior:
/// - at 10 s, it follows three lines, and the log holds more;
/// - at 11 s, one line was left, as many as the limit: it follows it, and the log holds no more;
/// - at 12 s, it follows none;
/// - all four cards are due by 11 s, the first three by 10 s.
#[tokio::test]
async fn a_limit_leaves_more_and_the_next_call_follows_the_rest() {
    let mut both = Both::create().await;
    let lease = both.hold(0, None).await.unwrap().number;
    let cards = both.created(5, 4).await;

    let first = both.follow(10, lease, 3).await;
    let rest = both.follow(11, lease, 1).await;
    let after = both.follow(12, lease, 1).await;

    assert_eq!(
        first,
        Following::Followed {
            lines: 3,
            more: true,
            unread: vec![],
        }
    );
    assert_eq!(rest, following(1));
    assert_eq!(after, following(0));
    assert_eq!(both.due(10).await, cards[..3]);
    assert_eq!(both.due(11).await, cards);
    both.remove().await;
}

/// An engine whose lease another claimed follows nothing and keeps nothing: the answer says so, no card is made due, and the place stays for the engine that has the lease.
///
/// Scenario: an engine claims a lease at 0 s; two cards are created at 5 s; another engine claims a lease at 50 s; the first follows the log at 51 s, and the other at 52 s.
///
/// Expected behavior:
/// - the first engine's call answers that it was superseded, and no card is due by 51 s;
/// - the other engine follows both lines, which make both cards due at 52 s.
#[tokio::test]
async fn a_superseded_engine_follows_nothing_and_keeps_nothing() {
    let mut both = Both::create().await;
    let first = both.hold(0, None).await.unwrap().number;
    let cards = both.created(5, 2).await;
    let other = both.hold(50, None).await.unwrap().number;

    let superseded = both.follow(51, first, MANY).await;
    let due = both.due(51).await;
    let followed = both.follow(52, other, MANY).await;

    assert_eq!(superseded, Following::Superseded);
    assert_eq!(due, []);
    assert_eq!(followed, following(2));
    assert_eq!(both.due(52).await, cards);
    both.remove().await;
}

/// Following the same lines again leaves what following them once left: a call after one that followed them follows none of them, and a card made due again stays due at its earlier time.
///
/// Scenario: an engine claims a lease at 0 s; two cards are created at 5 s; the engine follows the log at 20 s and again at 25 s; a note is added to the first card at 30 s, and the engine follows the log at 40 s.
///
/// Expected behavior:
/// - at 25 s, it follows no line, and both cards are still due by 20 s;
/// - at 40 s, it follows the note's line, and the first card is still due by 20 s.
#[tokio::test]
async fn following_the_same_lines_again_leaves_what_once_leaves() {
    let mut both = Both::create().await;
    let lease = both.hold(0, None).await.unwrap().number;
    let cards = both.created(5, 2).await;
    both.follow(20, lease, MANY).await;

    let again = both.follow(25, lease, MANY).await;
    let after_again = both.due(20).await;
    both.noted(30, cards[0]).await;
    let noted = both.follow(40, lease, MANY).await;

    assert_eq!(again, following(0));
    assert_eq!(after_again, cards);
    assert_eq!(noted, following(1));
    assert_eq!(both.due(20).await, cards);
    both.remove().await;
}
