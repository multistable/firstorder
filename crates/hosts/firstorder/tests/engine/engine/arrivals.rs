// SPDX-License-Identifier: Apache-2.0
//! What arrived for an attempt, taken by the engine: in the order of the arrivals' numbers, each once and whole, one organisation's apart from another's, and none of a kind that the program does not know. What each kind of arrival makes is in `kinds`, one that keeps failing in `aside`, and the policy that judges a taking, with one that states no board of an arrival's card, in `judged`. A test keeps an arrival by the board's port, as a pool's calls keep theirs.

mod aside;
mod judged;
pub(super) mod kinds;

use std::num::{NonZeroU32, NonZeroU64};
use std::sync::Mutex;

use board_ports::suite::{Twist, Twisted};
use board_ports::{Arrival, ArrivalKind, ArrivalNumber, Inbox, Store as _};
use flow_application::{Engine as _, Failure, LeaseNumber, Taken, Taking, take_once};
use landing_application::testing::Scripted;
use pg::Transaction;
use wire::access::Kind;
use wire::flow::{
    AttemptClaimed, AttemptNumber, AttemptRef, ClaimedArrival, Ending, Occasion, SessionNumber,
    Spend, TurnEnded, TurnNumber, TurnStarted, UsdMicros,
};
use wire::log::Event;

use super::advance::{accepted, platform, unheld};
use super::{Both, MANY, POOL, card, line, offered, order};
use crate::policy::policy;

/// Claims every attempt that is offered, as the runner (of a pool) `one`, at the time of its offer.
const CLAIM: &str =
    "UPDATE attempts SET runner = 'one', heard_at = offered_at WHERE runner IS NULL";

/// Writes `{}` as the body of the last arrival of each organisation, and keeps what came beside it.
const UNREAD: &str = "ALTER TABLE inbox ADD COLUMN IF NOT EXISTS came text;
    UPDATE inbox SET came = body, body = '{}'
        WHERE number = (SELECT max(number) FROM inbox AS each WHERE each.org = inbox.org)";

/// Writes the body of each arrival that [`UNREAD`] wrote over as it came.
const AS_IT_CAME: &str = "UPDATE inbox SET body = came WHERE came IS NOT NULL";

/// Refuses each line (of the log) as its unit is finished, once every statement of the unit has run.
const REFUSE: &str = "CREATE FUNCTION refused() RETURNS trigger LANGUAGE plpgsql AS $$ BEGIN
        RAISE EXCEPTION 'refused';
    END $$;
    CREATE CONSTRAINT TRIGGER refused AFTER INSERT ON events
        DEFERRABLE INITIALLY DEFERRED FOR EACH ROW EXECUTE FUNCTION refused()";

/// Refuses no line from now on.
const ALLOW: &str = "DROP TRIGGER refused ON events";

impl Both {
    /// Makes `count` cards, from the organisation's first, each of which a person accepted and the engine moved to wait for its start, by the lease `lease`; starts the turn 1 of each, a build, and has its attempt 1 offered and claimed. Four lines stand on each, and no arrival is kept.
    pub(super) async fn building(&mut self, lease: LeaseNumber, count: u32) {
        for (n, made) in (1..).zip(self.created(5, count).await) {
            self.written(6, &[accepted(made)]).await;
            self.advance_unread(7, lease, made).await;
            self.written(8, &[line(made, started())]).await;
            self.claimed(9, lease, n, 1).await;
        }
    }

    /// Offers the attempt `a` of the card `n` at `seconds`, and claims it.
    async fn claimed(&self, seconds: u32, lease: LeaseNumber, n: u32, a: u32) {
        let order = order(self, n, a);
        assert!(offered(self, &self.attempts(), seconds, lease, &order).await);
        self.empty.kept(CLAIM).await.unwrap();
    }

    /// Keeps in the organisation's inbox that the runner `one` of the pool [`POOL`] claimed the attempt `a` of the card `n`, as that pool's `claim` does.
    async fn arrived(&self, n: u32, a: u32) {
        self.arrives(ArrivalKind::Claimed, n, a, claimed_body(n, a))
            .await;
    }

    /// Keeps in the organisation's inbox an arrival of `kind` and `body` of the attempt `a` of the card `n`.
    async fn arrives(&self, kind: ArrivalKind, n: u32, a: u32, body: String) {
        let arrival = Arrival::of_attempt(kind, reference(n, a), body, None);
        let board = self.board(10);
        let unit = board.begin().await.unwrap();
        let unit = board.keep_arrivals(unit, &[arrival]).await.unwrap();
        board.finish(unit).await.unwrap();
    }

    /// Writes the body of the organisation's last arrival by hand as `{}`, which does not read, until [`AS_IT_CAME`] writes it back.
    async fn unread(&self) {
        self.empty.kept(UNREAD).await.unwrap();
    }

    /// Takes the organisation's next arrival at `seconds` for the lease `lease`.
    pub(super) async fn takes(&self, seconds: u32, lease: LeaseNumber) -> Result<Taking, Failure> {
        self.takes_on(&self.board(seconds), lease).await
    }

    /// Takes the organisation's next arrival for the lease `lease` on `board`, the board's store as it is or as twisted.
    async fn takes_on<B: Inbox<Unit = Transaction>>(
        &self,
        board: &B,
        lease: LeaseNumber,
    ) -> Result<Taking, Failure> {
        take_once(
            board,
            &self.flow(),
            &self.attempts(),
            &self.access(),
            platform(),
            lease,
        )
        .await
    }

    /// Returns how many claims of its attempt 1 the log holds of the card `n`.
    async fn claims(&self, n: u32) -> usize {
        let lines = self.entries(card(n)).await;
        lines.iter().filter(|line| line.event == claim(1)).count()
    }

    /// Returns the number of the last arrival of the organisation that the engine took, or 0.
    async fn last_taken(&self) -> u64 {
        let unit = self.board(0).begin().await.unwrap();
        let (_, taken) = flow_application::Store::taken(&self.flow(), unit)
            .await
            .unwrap();
        taken.map_or(0, |taken| taken.get().get())
    }

    /// Returns the number of the first arrival that the organisation's inbox holds and none took, or none.
    async fn next(&self) -> Option<u64> {
        let board = self.board(0);
        let unit = board.begin().await.unwrap();
        let (_, next) = board.next_arrival(unit, None).await.unwrap();
        next.map(|next| next.number.get().get())
    }

    /// Follows the organisation's log to its head, and leaves no card due.
    async fn at_rest(&self, seconds: u32, lease: LeaseNumber) {
        self.follow(seconds, lease, MANY).await;
        self.empty
            .kept("UPDATE runs SET due_at = NULL")
            .await
            .unwrap();
    }
}

/// Returns the number of the attempt `a`.
fn attempt(a: u32) -> AttemptNumber {
    AttemptNumber::new(NonZeroU32::new(a).unwrap())
}

/// Returns what names the attempt `a` of the turn 1 of the card `n`.
pub(super) fn reference(n: u32, a: u32) -> AttemptRef {
    AttemptRef {
        card: card(n),
        turn: TurnNumber::FIRST,
        attempt: attempt(a),
    }
}

/// Returns that the arrival `n` was taken.
pub(super) fn taken(n: u64) -> Taking {
    Taking::Taken(Taken::new(NonZeroU64::new(n).unwrap()))
}

/// Returns the event that starts the turn 1 of a card, a build.
fn started() -> Event {
    Event::TurnStarted(TurnStarted {
        turn: TurnNumber::FIRST,
        session: SessionNumber::FIRST,
        kind: Kind::Build.into(),
        occasion: Occasion::First.into(),
    })
}

/// Returns the body of the arrival that says that the runner `one` of the pool [`POOL`] claimed the attempt `a` of the card `n`.
fn claimed_body(n: u32, a: u32) -> String {
    let AttemptRef {
        card,
        turn,
        attempt,
    } = reference(n, a);
    let body = ClaimedArrival {
        card,
        turn,
        attempt,
        pool: POOL.parse().unwrap(),
        runner: "one".parse().unwrap(),
    };
    serde_json::to_string(&body).unwrap()
}

/// Returns the line of the claim of the attempt `a`, as [`Both::arrived`] tells it.
fn claim(a: u32) -> Event {
    Event::AttemptClaimed(AttemptClaimed {
        turn: TurnNumber::FIRST,
        attempt: attempt(a),
        pool: POOL.parse().unwrap(),
        runner: "one".parse().unwrap(),
    })
}

/// An organisation's arrivals are taken in the order of their numbers, one in each unit, and the engine's place is at the last taken.
///
/// Scenario: the attempt of the card 2 is told to be claimed, and then that of the card 1. The engine takes three times.
///
/// Expected behavior:
/// - the first taking takes the arrival 1 and writes the claim on the card 2 alone, and the place is at 1;
/// - the second takes the arrival 2 and writes the claim on the card 1, and the place is at 2;
/// - the third finds nothing.
#[tokio::test]
async fn an_organisations_arrivals_are_taken_in_the_order_of_their_numbers() {
    let mut both = Both::create().await;
    let lease = both.hold(0, None).await.unwrap().number;
    both.building(lease, 2).await;
    both.arrived(2, 1).await;
    both.arrived(1, 1).await;

    let mut seen = Vec::new();
    for seconds in [11, 12, 13] {
        let took = both.takes(seconds, lease).await;
        let claims = [both.claims(1).await, both.claims(2).await];
        seen.push((took, claims, both.last_taken().await));
    }
    both.remove().await;

    assert_eq!(
        seen,
        [
            (Ok(taken(1)), [0, 1], 1),
            (Ok(taken(2)), [1, 1], 2),
            (Ok(Taking::Nothing), [1, 1], 2)
        ]
    );
}

/// An arrival is taken once, and whole: a unit that is not kept leaves the arrival, the line and the place as they were, and the next look takes it.
///
/// Scenario: the attempt of a card is told to be claimed. The database refuses every line as its unit is finished, and the engine takes; it then refuses none, and the engine takes twice.
///
/// Expected behavior:
/// - the first taking fails, with no claim written, the arrival still the inbox's next, and the place at none;
/// - the second takes the arrival 1: the claim is written, the inbox holds nothing more, and the place is at 1;
/// - the third finds nothing, and writes no claim again.
#[tokio::test]
async fn an_arrival_is_taken_once_and_whole() {
    let mut both = Both::create().await;
    let lease = both.hold(0, None).await.unwrap().number;
    both.building(lease, 1).await;
    both.arrived(1, 1).await;

    let mut seen = Vec::new();
    for (seconds, statement) in [(11, Some(REFUSE)), (12, Some(ALLOW)), (13, None)] {
        if let Some(statement) = statement {
            both.empty.kept(statement).await.unwrap();
        }
        let took = both.takes(seconds, lease).await.ok();
        let place = both.last_taken().await;
        seen.push((took, both.claims(1).await, both.next().await, place));
    }
    both.remove().await;

    assert_eq!(
        seen,
        [
            (None, 0, Some(1), 0),
            (Some(taken(1)), 1, None, 1),
            (Some(Taking::Nothing), 1, None, 1),
        ]
    );
}

/// A claim whose turn has ended owes the card's log no line, and is taken all the same, so that it holds back none after it.
///
/// Scenario: the turn 1 of the card 1 ends lost; the claim of its attempt 1 is told then, and that of the card 2 after it. The engine takes twice.
///
/// Expected behavior:
/// - the first taking takes the arrival 1: the card 1 holds the lines that it held, the inbox's next is 2, and the place is at 1;
/// - the second takes the arrival 2, and writes the claim on the card 2.
#[tokio::test]
async fn a_claim_whose_turn_has_ended_is_taken_with_no_line_written() {
    let mut both = Both::create().await;
    let lease = both.hold(0, None).await.unwrap().number;
    both.building(lease, 2).await;
    let ended = Event::TurnEnded(TurnEnded {
        turn: TurnNumber::FIRST,
        attempt: attempt(1),
        how: Ending::Lost.into(),
        spend: Spend {
            usd_micros: UsdMicros::new(0).unwrap(),
        },
        read_through: None,
    });
    both.written(10, &[line(card(1), ended)]).await;
    both.arrived(1, 1).await;
    both.arrived(2, 1).await;
    let before = both.entries(card(1)).await;

    let took = both.takes(11, lease).await;
    let after = both.entries(card(1)).await;
    let left = (both.next().await, both.last_taken().await);
    let second = (both.takes(12, lease).await, both.claims(2).await);
    both.remove().await;

    assert_eq!((took, left), (Ok(taken(1)), (Some(2), 1)));
    assert_eq!(after, before);
    assert_eq!(second, (Ok(taken(2)), 1));
}

/// A policy kept after each of the taking's two reads of the one in force, before its unit's, leaves the arrival for the next look, which writes its line by the policy kept last.
///
/// Scenario: the attempt of a card is told to be claimed. The engine takes through the board's store twisted so that a second policy is kept right after its first read of the policy, and a third right after its second; then it takes again, through the store as it is.
///
/// Expected behavior:
/// - the first taking answers that it was overtaken: no claim is written, the arrival is still the inbox's next, and the place is at none;
/// - the second takes the arrival 1, and the claim's line carries the number of the third policy, 3.
#[tokio::test]
async fn a_taking_overtaken_by_a_kept_policy_keeps_nothing_and_the_next_look_takes() {
    let mut both = Both::create().await;
    let lease = both.hold(0, None).await.unwrap().number;
    both.building(lease, 1).await;
    both.arrived(1, 1).await;
    // The unit after each read asks for the policy too, where none is kept.
    let kept = Mutex::new([Some(policy()), None, Some(unheld())].into());
    let late = Twisted::new(both.board(11), Twist::KeptAfterThePolicy(kept));

    let overtaken = both.takes_on(&late, lease).await;
    let claims = both.claims(1).await;
    let left = (both.next().await, both.last_taken().await);
    let took = both.takes(12, lease).await;
    let lines = both.entries(card(1)).await;
    both.remove().await;

    assert_eq!(overtaken, Ok(Taking::Overtaken));
    assert_eq!((claims, left), (0, (Some(1), 0)));
    assert_eq!(took, Ok(taken(1)));
    let claimed = lines.iter().find(|line| line.event == claim(1)).unwrap();
    assert_eq!(claimed.policy.get().get(), 3);
}

/// An arrival whose card holds a newer program's line is not taken, and is answered by its number, as one of a kind that the program does not know is.
///
/// Scenario: the attempt of a card is told to be claimed. The engine takes through the board's store twisted so that the card's lock reads a line that a newer program wrote.
///
/// Expected behavior:
/// - the taking answers that the card of the arrival 1 holds a newer line;
/// - no claim is written, the arrival is still the inbox's next, and the place is at none.
#[tokio::test]
async fn an_arrival_whose_card_holds_a_newer_programs_line_waits_and_is_answered_by_its_number() {
    let mut both = Both::create().await;
    let lease = both.hold(0, None).await.unwrap().number;
    both.building(lease, 1).await;
    both.arrived(1, 1).await;
    let newer = Twisted::new(both.board(11), Twist::Newer);

    let waits = both.takes_on(&newer, lease).await;
    let claims = both.claims(1).await;
    let left = (both.next().await, both.last_taken().await);
    both.remove().await;

    let first = ArrivalNumber::new(1).unwrap();
    assert_eq!(waits, Ok(Taking::Newer(first)));
    assert_eq!((claims, left), (0, (Some(1), 0)));
}

/// The engine finds an organisation whose inbox moved among all of them, and takes an arrival in its own organisation's unit alone, though the two organisations' cards share their ids.
///
/// Scenario: in `acme` and in `beta` the attempt of a card is claimed, each log is followed to its head and no card is due. The attempt of `beta`'s card is told to be claimed. The engine asks which organisations have work, takes in `acme`, and then in `beta`; it follows `beta`'s log, leaves no card due, and asks again.
///
/// Expected behavior:
/// - `beta` alone has work before, and none has after;
/// - the taking in `acme` finds nothing, and writes nothing there;
/// - the one in `beta` takes the arrival 1 and writes the claim there, and leaves `acme`'s place at none.
#[tokio::test]
async fn an_organisations_arrival_is_found_among_all_and_taken_in_its_own_unit_alone() {
    let mut both = Both::create().await;
    let lease = both.hold(0, None).await.unwrap().number;
    both.at_rest(1, lease).await;
    for name in ["acme", "beta"] {
        both.within(name);
        both.keep(&policy()).await;
        both.building(lease, 1).await;
        both.at_rest(10, lease).await;
    }
    both.arrived(1, 1).await;
    let forge = Scripted::default();

    let before = both.engine(11, &forge).organisations_with_work().await;
    let mut seen = Vec::new();
    for name in ["acme", "beta"] {
        both.within(name);
        let took = both.takes(11, lease).await;
        seen.push((took, both.claims(1).await));
    }
    both.at_rest(12, lease).await;
    let after = both.engine(13, &forge).organisations_with_work().await;
    both.within("acme");
    let place = both.last_taken().await;
    both.remove().await;

    assert_eq!(before, Ok(["beta".parse().unwrap()].into()));
    assert_eq!(seen, [(Ok(Taking::Nothing), 0), (Ok(taken(1)), 1)]);
    assert_eq!((after, place), (Ok([].into()), 0));
}

/// An arrival of a kind that the program does not know is neither taken nor passed: its organisation's later ones wait behind it, and no other organisation's do.
///
/// Scenario: in `acme` the attempts of two cards are told to be claimed, the first by an arrival whose kind is then written `newer`; in `beta` that of one card is told to be claimed. The engine takes twice in `acme`, and once in `beta`.
///
/// Expected behavior:
/// - each taking in `acme` answers that the arrival 1 is not known; neither card has a line of a claim, the arrival 1 is still the inbox's next, and the place is at none;
/// - the taking in `beta` takes its arrival 1.
#[tokio::test]
async fn an_arrival_of_a_kind_not_known_holds_back_its_organisations_later_ones_alone() {
    let mut both = Both::create().await;
    let lease = both.hold(0, None).await.unwrap().number;
    for (name, count) in [("beta", 1), ("acme", 2)] {
        both.within(name);
        both.keep(&policy()).await;
        both.building(lease, count).await;
        for n in 1..=count {
            both.arrived(n, 1).await;
        }
    }
    both.empty
        .kept("UPDATE inbox SET kind = 'newer' WHERE org = 'acme' AND number = 1")
        .await
        .unwrap();

    let takings = [both.takes(11, lease).await, both.takes(12, lease).await];
    let first = both.entries(card(1)).await.len();
    let second = both.entries(card(2)).await.len();
    let left = (both.next().await, both.last_taken().await);
    both.within("beta");
    let other = both.takes(13, lease).await;
    both.remove().await;

    let unknown = Ok(Taking::Unknown(ArrivalNumber::new(1).unwrap()));
    assert_eq!(takings, [unknown.clone(), unknown]);
    assert_eq!((first, second, left), (4, 4, (Some(1), 0)));
    assert_eq!(other, Ok(taken(1)));
}

/// An arrival that cannot be taken now is left whole for a later look: the engine waits for no card's lock, writes nothing for a lease that is another's, and fails where the arrival does not read or names no card.
///
/// Scenario: the attempt of a card is told to be claimed. The engine takes while another unit holds the card's lock; then for a lease that another engine's followed; then, for that later lease, with the arrival's body written by hand as `{}`, and with it naming a card that the board does not hold; and last with the body as it came.
///
/// Expected behavior:
/// - the takings answer, in turn, that the card was passed over, that the lease is superseded, a failure of the board's store that names the arrival by its number, and that no such card is held; after each, the arrival is still the inbox's next, and the place is at none;
/// - the last takes the arrival 1.
#[tokio::test]
async fn an_arrival_that_cannot_be_taken_is_left_for_a_later_look() {
    let mut both = Both::create().await;
    let lease = both.hold(0, None).await.unwrap().number;
    both.building(lease, 1).await;
    both.arrived(1, 1).await;
    let mut seen = Vec::new();

    let holding = both.locked(10, &[card(1)]).await;
    seen.push((both.takes(11, lease).await, both.next().await));
    both.board(11).finish(holding).await.unwrap();
    let later = both.hold(60, None).await.unwrap().number;
    seen.push((both.takes(61, lease).await, both.next().await));
    for body in [
        "ALTER TABLE inbox ADD COLUMN came text;
        UPDATE inbox SET came = body, body = '{}'",
        "UPDATE inbox SET body = replace(came, '-000000000001\"', '-000000000009\"')",
    ] {
        both.empty.kept(body).await.unwrap();
        seen.push((both.takes(62, later).await, both.next().await));
    }
    both.empty
        .kept("UPDATE inbox SET body = came")
        .await
        .unwrap();
    let place = both.last_taken().await;
    let last = both.takes(63, later).await;
    both.remove().await;

    let unread = "The body of the arrival 1 does not read.".to_owned();
    assert_eq!(
        seen,
        [
            (Ok(Taking::PassedOver(card(1))), Some(1)),
            (Ok(Taking::Superseded), Some(1)),
            (
                Err(Failure::Board(board_application::Failure::Corrupt(unread))),
                Some(1)
            ),
            (Err(Failure::NoSuchCard(card(9))), Some(1)),
        ]
    );
    assert_eq!((place, last), (0, Ok(taken(1))));
}
