// SPDX-License-Identifier: Apache-2.0
//! An arrival that the engine keeps failing to take, set aside at its third failure: what is counted as one, what a claim, a return, a word that an attempt has ended and one that it is gone each cost their turn once set aside, and how a person has an arrival taken again.

use flow_application::{
    Advanced, ArrivalNumber, Attempt, Begin, Dropped, Failure, LeaseNumber, Step, Taking, Turned,
    Unable, keep_untaken,
};
use wire::Sample;
use wire::access::Kind;
use wire::board::CommentAdded;
use wire::flow::{Ending, Loss, Occasion, ReturnedLoss, SessionNumber, TurnNumber};
use wire::log::Event;

use super::kinds::{counted, end, loss, stopping};
use super::{AS_IT_CAME, attempt, reference, taken};
use crate::engine::advance::accepted;
use crate::engine::claims::begun;
use crate::engine::offers::LAPSES_AFTER;
use crate::engine::{Both, MANY, at, card, line, stopped};
use crate::policy::policy;

/// A day, in seconds.
const DAY: u32 = 86_400;

/// Moves what the engine has taken in the organisation `local` back to none, as a person does by hand.
const BACK: &str = "UPDATE places SET taken = 0 WHERE org = 'local'";

/// Keeps a policy that does not read as the one in force, which nothing but a hand does.
const TORN: &str = r#"INSERT INTO policies (org, number, files)
    SELECT org, max(number) + 1, '{"tags.toml": "= no policy"}' FROM policies GROUP BY org"#;

impl Both {
    /// Fails to take the organisation's next arrival at `seconds` for the lease `lease`, and has the engine keep that it did; returns the number of the arrival that this set aside, or none.
    async fn fails(&self, seconds: u32, lease: LeaseNumber) -> Option<u64> {
        assert!(self.takes(seconds, lease).await.is_err());
        // The failed unit was dropped, and may hold the card that the next taking locks.
        self.until_free().await;
        let aside = self.untaken(seconds, lease).await.unwrap();
        aside.map(|aside| aside.get().get())
    }

    /// Fails as [`Both::fails`] does three times, a second apart from `seconds` on; returns what each set aside, with the engine's place after it.
    pub(in crate::engine) async fn fails_thrice(
        &self,
        seconds: u32,
        lease: LeaseNumber,
    ) -> Vec<(Option<u64>, u64)> {
        let mut failed = Vec::new();
        for seconds in seconds..seconds + 3 {
            let aside = self.fails(seconds, lease).await;
            failed.push((aside, self.last_taken().await));
        }
        failed
    }

    /// Has the engine keep, at `seconds` for the lease `lease`, that the organisation's next arrival was not taken.
    async fn untaken(
        &self,
        seconds: u32,
        lease: LeaseNumber,
    ) -> Result<Option<ArrivalNumber>, Failure> {
        keep_untaken(&self.board(seconds), &self.flow(), &self.access(), lease).await
    }
}

/// Returns what [`Both::fails_thrice`] does where the third failure, and none before it, sets the arrival `n` aside, the first past the engine's place.
fn set_aside(n: u64) -> [(Option<u64>, u64); 3] {
    [(None, n - 1), (None, n - 1), (Some(n), n)]
}

/// An arrival that keeps failing is set aside at its third failure: the inbox holds it still, as one that was not taken, and the later ones of its organisation are taken.
///
/// Scenario: the attempts of two cards are told to be claimed, and the body of the first arrival is written by hand as `{}`. The engine fails to take it three times, and keeps each failure. It then takes twice.
///
/// Expected behavior:
/// - the first two failures set nothing aside, and the place stays at none; the third sets the arrival 1 aside, and the place is at 1;
/// - the engine then takes the arrival 2, whose claim is written, and finds nothing after it;
/// - the arrival 1 is the first that the inbox holds and none took, and no claim is written on its card.
#[tokio::test]
async fn an_arrival_that_keeps_failing_is_set_aside_at_its_third_failure() {
    let mut both = Both::create().await;
    let lease = both.hold(0, None).await.unwrap().number;
    both.building(lease, 2).await;
    both.arrived(1, 1).await;
    both.unread().await;
    both.arrived(2, 1).await;

    let failed = both.fails_thrice(11, lease).await;
    let next = both.takes(14, lease).await;
    let after = both.takes(15, lease).await;
    let claims = [both.claims(1).await, both.claims(2).await];
    let left = both.next().await;
    both.remove().await;

    assert_eq!(failed, set_aside(1));
    assert_eq!((next, after), (Ok(taken(2)), Ok(Taking::Nothing)));
    assert_eq!((claims, left), ([0, 1], Some(1)));
}

/// An arrival for a card that holds an unread line cannot be taken, and those behind it, of other cards, wait for no longer than its third failure, which sets it aside.
///
/// Scenario: the attempts of two cards are told to be claimed, the first card's first, and the text of that card's creation is spoilt by hand. The engine fails to take an arrival three times, and keeps each failure. It then takes once.
///
/// Expected behavior:
/// - the first two failures set nothing aside, and the third sets the arrival 1 aside;
/// - the engine then takes the arrival 2, whose claim is written on the second card.
#[tokio::test]
async fn an_arrival_for_a_card_that_holds_an_unread_line_is_set_aside_at_its_third_failure() {
    let mut both = Both::create().await;
    let lease = both.hold(0, None).await.unwrap().number;
    both.building(lease, 2).await;
    both.arrived(1, 1).await;
    both.arrived(2, 1).await;
    both.spoilt(1).await;

    let failed = both.fails_thrice(11, lease).await;
    let next = both.takes(14, lease).await;
    let claims = both.claims(2).await;
    both.remove().await;

    assert_eq!(failed, set_aside(1));
    assert_eq!((next, claims), (Ok(taken(2)), 1));
}

/// What is no failure of the next arrival's is not counted as one: that the lease is another's, or that the policy in force does not read, since nothing that is told of an attempt can be taken then, whatever it says.
///
/// Scenario: the attempt of a card is told to be claimed, and the arrival's body is written by hand as `{}`. The engine fails to take it twice, and keeps each failure; it keeps one more for a lease that another engine's followed; then, for that later lease, one while the last policy kept, which is written by hand, does not read. One that reads is then kept, and the engine fails once more.
///
/// Expected behavior:
/// - neither of the two that are not the arrival's sets it aside, and the place stays at none;
/// - the last, which is its third, does.
#[tokio::test]
async fn a_failure_that_is_not_the_arrivals_own_is_not_counted() {
    let mut both = Both::create().await;
    let lease = both.hold(0, None).await.unwrap().number;
    both.building(lease, 1).await;
    both.arrived(1, 1).await;
    both.unread().await;

    let mut aside = vec![both.fails(11, lease).await, both.fails(12, lease).await];
    let later = both.hold(60, None).await.unwrap().number;
    let superseded = both.untaken(61, lease).await;
    both.empty.kept(TORN).await.unwrap();
    aside.push(both.fails(62, later).await);
    let before = both.last_taken().await;
    both.keep(&policy()).await;
    let third = both.fails(63, later).await;
    both.remove().await;

    assert_eq!((aside, superseded), (vec![None; 3], Ok(None)));
    assert_eq!((before, third), (0, Some(1)));
}

/// A claim whose arrival is set aside leaves its turn without a limit, and its card is not due when the claim would lapse, but only an hour before the last time of its work order, when an offer that still stood would be written anew.
///
/// Scenario: the engine begins a card's turn, follows its log and advances the card, which no pool has claimed yet. The pool claims the attempt, and the body of the arrival that tells it is written by hand as `{}`: the engine fails to take it three times. The pool is not heard again, no other line is written, and the engine advances the card once, [`LAPSES_AFTER`] seconds after the claim.
///
/// Expected behavior:
/// - before the claim, the card waits until no time;
/// - the third failure sets the arrival aside: no claim is written, and no card is due within 23 hours of the offer, past the claim's lapse and a turn's limit; the card is due then;
/// - the advance lapses the claim and asks the attempt to go; no card is due within a day then, and the card's log holds its turn's start last, and no end.
#[tokio::test]
async fn a_claim_set_aside_leaves_its_turn_without_a_limit() {
    let (mut both, lease) = begun(1).await;
    let made = both.created(5, 1).await.remove(0);
    both.written(6, &[accepted(made)]).await;
    both.advanced(7, lease, made).await;
    both.advanced(8, lease, made).await;
    both.follow(9, lease, MANY).await;
    let waits = both.advanced(10, lease, made).await;

    both.claimed_by_hand().await;
    both.arrived(1, 1).await;
    both.unread().await;
    let aside = both.fails_thrice(11, lease).await;
    both.follow(14, lease, MANY).await;
    // The attempt was offered at 8 s, to be started within a day.
    let due = [both.due(82_807).await, both.due(82_808).await];

    // The claim was last heard of as the attempt was offered, at 8 s.
    let lapsed = both.advanced(8 + LAPSES_AFTER, lease, made).await;
    let (kept, after) = (both.kept_of(1).await, both.due(DAY).await);
    let entries = both.entries(made).await;
    let kinds: Vec<_> = entries.iter().map(|entry| entry.event.kind()).collect();
    both.remove().await;

    assert_eq!(waits, Advanced::Waits { until: None });
    assert_eq!((aside, due), (set_aside(1).to_vec(), [vec![], vec![made]]));
    assert_eq!(lapsed, Advanced::Turned(Turned::Lapsed(reference(1, 1))));
    assert_eq!(
        (kept, after),
        (vec![(attempt(1), Attempt::Leaving)], vec![])
    );
    let lines = [
        "card.created",
        "card.accepted",
        "card.moved",
        "turn.started",
    ];
    assert_eq!(kinds, lines);
}

/// A return that is set aside is made good by its pool's next call, which names the attempt no more: the loss is written as vanished, and not as its runner (of a pool) gave it, so that it counts against the turn, whose next attempt is then offered.
///
/// Scenario: a card's turn is begun and claimed, the claim taken, and a call names the attempt. The runner returns it, preempted, which counts none, and the body of the arrival that tells it, the second, is written by hand as `{}`: the engine fails to take it three times. The pool then claims, naming none, and the engine takes what arrived and advances the card.
///
/// Expected behavior:
/// - the third failure sets the arrival 2 aside: the inbox holds it still, no loss is counted, and the attempt is kept, claimed;
/// - the pool's call is handed nothing, and what it tells writes one loss, vanished, which counts;
/// - the attempt 2 is offered, and is the one that is kept.
#[tokio::test]
async fn a_return_set_aside_is_made_good_by_its_pools_next_call_and_counts_as_vanished() {
    let (both, lease) = begun(1).await;
    let mut program = both.driven(lease, 1);
    let (card, one) = (program.created().await, reference(1, 1));
    program.advances(card).await;
    let claimed = program.hands(&[]).await;
    program.takes(card).await;
    program.hands(&[one]).await;
    program.returns(one, ReturnedLoss::Preempted).await;
    program.both.unread().await;
    let aside = program.both.fails_thrice(20, lease).await;
    program.seconds = 22;

    let left = (program.both.next().await, program.both.kept_of(1).await);
    let before = counted(&program.both, 1).await;
    let handed = program.hands(&[]).await;
    let wrote = program.takes(card).await;
    let after = counted(&program.both, 1).await;
    let next = program.advances(card).await;
    let kept = program.both.kept_of(1).await;
    program.both.remove().await;

    assert_eq!((claimed, aside), (vec![one], set_aside(2).to_vec()));
    assert_eq!(left, (Some(2), vec![(attempt(1), Attempt::Claimed)]));
    assert_eq!((handed, wrote), (vec![], vec![loss(1, Loss::Vanished)]));
    assert_eq!((before, after), (0, 1));
    assert_eq!(next, Advanced::Turned(Turned::Offered(reference(1, 2))));
    assert_eq!(kept, [(attempt(2), Attempt::Offered)]);
}

/// A word that an attempt has ended, set aside, is made good by the first call of its pool that names the attempt no more, which is not its next where the runner (of a pool) had yet to name it: the attempt of a going turn is lost, vanished, which counts, and its turn goes on with the next; and a stopping turn ends, stopped. How either ended and what it had spent are written nowhere.
///
/// Scenario: the attempts of two cards are claimed, and the second's turn is stopping, its attempt leaving. What ran each says that it ended, completed, and the body of each arrival is written by hand as `{}`: the engine fails to take each three times. The pool claims, naming the two, and the engine takes; the pool claims, naming none, and the engine takes what arrived and advances the first card.
///
/// Expected behavior:
/// - each third failure sets its arrival aside, 1 and 2;
/// - the call that names the two is handed nothing, and tells nothing that the engine takes;
/// - what the next call tells writes the first card's loss, vanished, which counts, and the second's `turn.ended`, stopped, each with no spend;
/// - the first card's attempt 2 is offered, and no attempt of the second is kept.
#[tokio::test]
async fn an_end_set_aside_is_made_good_by_the_first_call_that_names_its_attempt_no_more() {
    let (mut both, lease) = begun(2).await;
    both.building(lease, 2).await;
    both.written(10, &[line(card(2), stopping())]).await;
    stopped(&both, 10, lease, 2).await;
    let mut aside = Vec::new();
    for (n, seconds) in [(1, 11), (2, 14)] {
        both.ends(n, 1, Ending::Completed).await;
        both.unread().await;
        aside.push(both.fails_thrice(seconds, lease).await);
    }
    let before = both.entries(card(2)).await.len();

    let mut program = both.driven(lease, 16);
    let held = [reference(1, 1), reference(2, 1)];
    let named = (program.hands(&held).await, program.takes_next().await);
    program.hands(&[]).await;
    let first = program.takes(card(1)).await;
    let entries = program.both.entries(card(2)).await.into_iter().skip(before);
    let second: Vec<Event> = entries.map(|entry| entry.event).collect();
    let counts = counted(&program.both, 1).await;
    let next = program.advances(card(1)).await;
    let kept = program.both.kept_of(2).await;
    program.both.remove().await;

    assert_eq!(aside, [set_aside(1), set_aside(2)]);
    assert_eq!(named, (vec![], Ok(Taking::Nothing)));
    assert_eq!((first, counts), (vec![loss(1, Loss::Vanished)], 1));
    assert_eq!((second, kept), (vec![end(1, Ending::Stopped)], vec![]));
    assert_eq!(next, Advanced::Turned(Turned::Offered(reference(1, 2))));
}

/// An arrival set aside that says that an attempt is gone is not told again: the attempt keeps its row and its pool's slot, its turn goes on with no next attempt and ends at its limit, and after that end too the slot stays taken, and the card begins no other turn.
///
/// Scenario: a card's investigation is begun and claimed, by a pool of one slot of an investigation, and the claim taken; a call names the attempt, and the next names none, which tells that it is gone. The body of that arrival, the second, is written by hand as `{}`: the engine fails to take it three times. The investigation of a second card is begun. The pool claims, naming none, the engine takes, and advances the first card; at the turn's limit it advances that card twice. A person comments on it, the engine advances it once that news has gathered, and the pool claims and the engine takes once more.
///
/// Expected behavior:
/// - the third failure sets the arrival 2 aside;
/// - before the limit and after the turn's end alike, the pool's call is handed nothing, though the second card's attempt is offered, and tells nothing that the engine takes; the first card's attempt is kept, claimed before and leaving after;
/// - the first card waits until the claim would lapse, and no next attempt is offered; at the limit its turn ends over its deadline, and the card is handed on;
/// - the turn 2 is owed for the news, and is left, since an attempt stands.
#[tokio::test]
async fn a_gone_set_aside_keeps_its_attempt_and_its_slot_and_its_card_begins_no_other_turn() {
    let (both, lease) = begun(1).await;
    let mut program = both.driven(lease, 1);
    let (card, one) = (program.created().await, reference(1, 1));
    program.advances(card).await;
    program.hands(&[]).await;
    program.takes(card).await;
    program.hands(&[one]).await;
    let heard = program.seconds;
    program.hands(&[]).await;
    program.both.unread().await;
    let aside = program.both.fails_thrice(20, lease).await;
    program.seconds = 22;
    let second = program.created().await;
    let offered = program.advances(second).await;

    let (handed, took) = (program.hands(&[]).await, program.takes_next().await);
    let before = (handed, took, program.both.kept_of(1).await);
    let waits = program.advances(card).await;
    program.waits_out_the_limit();
    let ends = [program.advances(card).await, program.advances(card).await];
    let mut comment = CommentAdded::samples().swap_remove(0);
    comment.reply_to = None;
    program.writes(Event::CommentAdded(comment), card).await;
    program.waits_out_the_limit();
    let held = program.advances(card).await;
    let (handed, took) = (program.hands(&[]).await, program.takes_next().await);
    let after = (handed, took, program.both.kept_of(1).await);
    program.both.remove().await;

    assert_eq!(aside, set_aside(2));
    assert_eq!(offered, Advanced::Turned(Turned::Began(reference(2, 1))));
    let stood = |is| (vec![], Ok(Taking::Nothing), vec![(attempt(1), is)]);
    assert_eq!(before, stood(Attempt::Claimed));
    assert_eq!(after, stood(Attempt::Leaving));
    let until = Some(at(heard + LAPSES_AFTER));
    assert_eq!(waits, Advanced::Waits { until });
    let ended = Turned::Ended(one, Ending::OverDeadline);
    let handed_on = Turned::HandedOn(TurnNumber::FIRST);
    assert_eq!(ends, [ended, handed_on].map(Advanced::Turned));
    let begin = Step::Begin(Begin {
        turn: TurnNumber::FIRST.next(),
        session: SessionNumber::FIRST,
        kind: Kind::Investigate,
        occasion: Occasion::News,
    });
    let why = Unable::AttemptStands;
    assert_eq!(held, Advanced::Left { step: begin, why });
}

/// An arrival that was set aside is taken once a person moves what the engine has taken back to before it, and none that was taken is taken twice; one that fails again then is set aside at that failure.
///
/// Scenario: the attempts of two cards are told to be claimed, and the body of the first arrival is written by hand as `{}`. The engine fails to take it three times, and then takes the second. By hand, as the migrations' database role, what the engine has taken is moved back to none, and the engine fails to take the first once more; then the first arrival's body is written as it came, and what the engine has taken is moved back again. The engine takes twice.
///
/// Expected behavior:
/// - before the first move, the claim is written on the second card alone;
/// - after it, the one failure sets the arrival 1 aside again, and the place is at 1;
/// - after the second move, the engine takes the arrival 1, and the claim is written on the first card;
/// - it passes over the arrival 2, which it had taken, and finds nothing: each card holds one claim, and the inbox none that was not taken.
#[tokio::test]
async fn an_arrival_set_aside_is_taken_once_a_person_moves_the_place_back() {
    let mut both = Both::create().await;
    let lease = both.hold(0, None).await.unwrap().number;
    both.building(lease, 2).await;
    both.arrived(1, 1).await;
    both.unread().await;
    both.arrived(2, 1).await;
    let aside = both.fails_thrice(11, lease).await;
    let second = both.takes(14, lease).await;
    let before = [both.claims(1).await, both.claims(2).await];

    both.empty.kept(BACK).await.unwrap();
    let failed = (both.fails(15, lease).await, both.last_taken().await);
    both.empty.kept(AS_IT_CAME).await.unwrap();
    both.empty.kept(BACK).await.unwrap();
    let again = both.takes(16, lease).await;
    let after = both.takes(17, lease).await;
    let claims = [both.claims(1).await, both.claims(2).await];
    let left = both.next().await;
    both.remove().await;

    assert_eq!(aside, set_aside(1));
    assert_eq!((second, before), (Ok(taken(2)), [0, 1]));
    assert_eq!(failed, (Some(1), 1));
    assert_eq!((again, after), (Ok(taken(1)), Ok(Taking::Nothing)));
    assert_eq!((claims, left), ([1, 1], None));
}

/// A delivery whose arrival's body, which the program wrote, does not read is set aside as any other arrival that keeps failing is, once a policy that reads is in force, and one after it is taken; one whose own body, which the forge wrote, does not read is taken and dropped.
///
/// Scenario: two deliveries are kept, and the body of the first's arrival, which holds the name of the delivery's event and the delivery's own body, is written by hand as `{}`. A policy that does not read is kept by hand, and the engine fails to take the first three times, and keeps each failure; one that reads is kept, and it does so three times more. It then takes once, over a forge that reads nothing of the second's body.
///
/// Expected behavior:
/// - the three failures under the policy that does not read set nothing aside, and the place stays at none, so that the second waits;
/// - of the three after them, the first two set nothing aside, and the third sets the arrival 1 aside;
/// - the second is taken, and dropped as unreadable, by its event's name and for no field;
/// - the arrival 1 is the first that the inbox holds and none took.
#[tokio::test]
async fn a_delivery_whose_arrivals_body_does_not_read_is_set_aside() {
    let both = Both::create().await;
    let lease = both.hold(0, None).await.unwrap().number;
    both.delivered(1, "push", "{}").await;
    both.unread().await;
    both.delivered(2, "push", "{}").await;

    both.empty.kept(TORN).await.unwrap();
    let uncounted = both.fails_thrice(11, lease).await;
    both.keep(&policy()).await;
    let failed = both.fails_thrice(14, lease).await;
    let next = both.takes(17, lease).await;
    let left = both.next().await;
    both.remove().await;

    let unreadable = Dropped::Unreadable {
        event: "push".parse().unwrap(),
        field: None,
    };
    assert_eq!(uncounted, [(None, 0); 3]);
    assert_eq!(failed, set_aside(1));
    assert_eq!((next, left), (Ok(Taking::Dropped(unreadable)), Some(1)));
}
