// SPDX-License-Identifier: Apache-2.0
//! What the engine does as an organisation is paused and resumed: which cards each wakes, what it stops, that it begins nothing meanwhile, that a pause which comes as it judges a card stops the card's turn all the same, that a pause that stands no more stops nothing, whoever follows its line, and that a card's own pause and its organisation's each end by their own word; that of two pauses at once one is kept; and how the organisation stands meanwhile, as whoever may read its boards is told it, and nobody else.

use access_ports::suite::actor;
use board_application::SignedIn;
use board_ports::Store as _;
use board_ports::suite::Stores as _;
use flow_application::{Advanced, Pausing, Turned};
use landing_application::testing::Scripted;
use pg::TestDatabase;
use wire::access::Kind;
use wire::board::CardId;
use wire::flow::{AttemptRef, Ending, OrganisationState, ReturnedLoss, StandingPause, TurnNumber};
use wire::{Code, Open};

use super::super::advance::kept_back;
use super::super::arrivals::kinds::end;
use super::super::arrivals::reference;
use super::super::claims::begun;
use super::super::offers::{LAPSES_AFTER, person};
use super::super::pools::{made, pool};
use super::super::stalled::Stop;
use super::super::turns::Program;
use super::super::{Both, MANY, at, card, following};
use super::{advanced, organisation};
use crate::policy::policy;

impl Program {
    /// Returns whether a turn of the organisation was ever begun, and how many attempts its pause has yet to stop, where it is paused, as Grace is told it now.
    async fn stands(&self) -> (bool, Option<u32>) {
        let read = self.both.state(self.seconds, SignedIn::Laptop(actor(1)));
        let state = read.await.unwrap();
        (state.had_turn, state.paused.map(|pause| pause.stopping))
    }
}

/// Returns the first attempt of the turn 2 of the card `n`.
fn second_turn(n: u32) -> AttemptRef {
    AttemptRef {
        turn: TurnNumber::FIRST.next(),
        ..reference(n, 1)
    }
}

/// A pause wakes the cards that have an attempt, and no other, and has the engine withdraw the one that no pool claimed and stop the one that a pool did; a resume wakes the cards whose turn the pause alone kept back, and no other, and has the engine begin them.
///
/// Scenario: of four cards that wait to start, the first's attempt is claimed, the second's is offered, the third is under a hold of turns, and the fourth is made later. The engine has followed every line, and no card is due. The organisation is paused, and the engine follows that and advances the two that are due; the fourth card is made, and the engine follows the log and advances the first, the second and the fourth. The organisation is resumed, and the engine follows that and advances the two that are due.
///
/// Expected behavior:
/// - by the pause the first two are due: the first's turn is stopping, and the second's ends, stopped;
/// - under it the first waits until its turn's limit, and the beginnings of the second's turn 2 and of the fourth's turn 1 are left; no card is due then;
/// - by the resume the second and the fourth are due, and those two turns begin.
#[tokio::test]
async fn a_pause_wakes_what_has_an_attempt_and_a_resume_what_it_kept_back() {
    let (both, lease) = begun(2).await;
    let mut program = both.driven(lease, 1);
    let first = program.waiting().await;
    program.advances(first).await;
    program.claims(&[]).await;
    program.takes(first).await;
    let limit = at(program.seconds - 1 + 14_400);
    let second = program.waiting().await;
    program.advances(second).await;
    let third = program.waiting().await;
    program.tagged(third, "paused").await;
    program.follows().await;
    for card in [first, second, third] {
        program.advances(card).await;
    }
    let before = program.both.due(program.seconds).await;

    program.paused().await;
    program.follows().await;
    let stopped = program.both.due(program.seconds).await;
    let stops = [
        program.advances(first).await,
        program.advances(second).await,
    ];
    let fourth = program.waiting().await;
    program.follows().await;
    let mut under_it = Vec::new();
    for card in [first, second, fourth] {
        under_it.push(program.advances(card).await);
    }
    let rests = program.both.due(program.seconds).await;
    program.resumed().await;
    program.follows().await;
    let resumed = program.both.due(program.seconds).await;
    let begins = [
        program.advances(second).await,
        program.advances(fourth).await,
    ];
    program.both.remove().await;

    assert_eq!((before, rests), (vec![], vec![]));
    assert_eq!(stopped, [first, second]);
    let withdrawn = Turned::Ended(reference(2, 1), Ending::Stopped);
    assert_eq!(
        stops,
        [Turned::Stopping(reference(1, 1)), withdrawn].map(Advanced::Turned)
    );
    let until = Some(limit);
    assert_eq!(
        under_it,
        [
            Advanced::Waits { until },
            kept_back(TurnNumber::FIRST.next(), Kind::Build),
            kept_back(TurnNumber::FIRST, Kind::Build),
        ]
    );
    assert_eq!(resumed, [second, fourth]);
    let begun = [second_turn(2), reference(4, 1)];
    assert_eq!(
        begins,
        begun.map(|one| Advanced::Turned(Turned::Began(one)))
    );
}

/// A pause of one organisation holds back nothing of another's, and what it held back in its own begins in the beat that follows the resume.
///
/// Scenario: `acme` and `beta` each have a pool and a card in intake. `acme` is paused at 6 s, and the engine beats at 10 s; `acme` is resumed at 50 s, and the engine beats at 60 s, once its first lease ran out.
///
/// Expected behavior:
/// - in the first beat the beginning of `acme`'s turn is left, since the organisation is paused, and `beta`'s begins;
/// - in the second `acme`'s begins.
#[tokio::test]
async fn a_pause_of_one_organisation_holds_back_nothing_of_anothers() {
    let mut both = Both::create().await;
    for name in ["beta", "acme"] {
        both.within(name);
        both.keep(&policy()).await;
        made(&both, &pool("main", 2)).await.unwrap();
        both.created(5, 1).await;
    }

    both.paused(6).await;
    let paused = advanced(both.beaten(10).await);
    both.resumed(50).await;
    let resumed = advanced(both.beaten(60).await).swap_remove(0);
    both.remove().await;

    let begins = || Advanced::Turned(Turned::Began(reference(1, 1)));
    let held = kept_back(TurnNumber::FIRST, Kind::Investigate);
    assert_eq!(
        paused,
        [("acme", held), ("beta", begins())]
            .map(|(name, did)| (organisation(name), vec![(card(1), Ok(did))]))
    );
    let begun = vec![(card(1), Ok(begins()))];
    assert_eq!(resumed, (organisation("acme"), begun));
}

/// A pause that stands no more stops nothing, whoever follows its line: the engine reads whether the organisation is paused, and takes no line's word for it, so that a log followed again from its start changes nothing.
///
/// Scenario: a card's turn is begun and claimed, and the claim taken. The organisation is paused and resumed, and the engine follows both lines at once and advances the card; its place is then taken away by hand, and it follows the whole log and advances the card again. The pool calls, naming the attempt.
///
/// Expected behavior:
/// - each time the card is due, and its advance waits until the claim would lapse;
/// - no line is written on the card, and the pool is told to remove nothing.
#[tokio::test]
async fn a_pause_that_was_resumed_stops_nothing_as_its_line_is_followed() {
    let (both, lease) = begun(1).await;
    let mut program = both.driven(lease, 1);
    let made = program.waiting().await;
    program.advances(made).await;
    program.claims(&[]).await;
    let claimed = program.seconds;
    program.takes(made).await;
    program.follows().await;
    program.advances(made).await;
    let lines = program.both.entries(made).await.len();

    program.paused().await;
    program.resumed().await;
    let mut seen = Vec::new();
    for from_its_start in [false, true] {
        if from_its_start {
            program.both.empty.kept("DELETE FROM places").await.unwrap();
        }
        program.follows().await;
        let due = program.both.due(program.seconds).await;
        seen.push((due, program.advances(made).await));
    }
    let wrote = program.both.entries(made).await.len() - lines;
    let removes = program.claims(&[reference(1, 1)]).await.stopped;
    program.both.remove().await;

    let until = Some(at(claimed + LAPSES_AFTER));
    let waits = (vec![made], Advanced::Waits { until });
    assert_eq!(seen, [waits.clone(), waits]);
    assert_eq!((wrote, removes), (0, vec![]));
}

/// Returns a program whose organisation was paused as its engine was about to offer a turn's next attempt, and the turn's card: the turn is begun and claimed, and its attempt is returned, preempted; the engine beats, takes that, reads no pause, and freezes before it asks where the next attempt is offered; the organisation is paused meanwhile, and the engine goes on.
async fn paused_as_it_would_offer() -> (Program, CardId) {
    let (both, lease) = begun(1).await;
    let mut program = both.driven(lease, 1);
    let made = program.waiting().await;
    program.advances(made).await;
    program.claims(&[]).await;
    let lost = ReturnedLoss::Preempted;
    program.returns(reference(1, 1), lost).await;

    program.seconds += 2;
    let (now, stop) = (program.seconds, Stop::Before(&["offer_to"]));
    let (forge, pausing) = (Scripted::default(), program.both.paused(now - 1));
    let both = &program.both;
    both.frozen_over(now, Some(lease), stop, &forge, pausing)
        .await;
    (program, made)
}

/// Has the engine of `program` look `times` times at what is due, each time once it followed the log, and returns what its advances answered, in order.
async fn looks(program: &mut Program, times: usize) -> Vec<Advanced> {
    let mut answers = Vec::new();
    for _ in 0..times {
        program.follows().await;
        for card in program.both.due(program.seconds).await {
            answers.push(program.advances(card).await);
        }
    }
    answers
}

/// A pause that comes as the engine is about to offer a turn's next attempt, and is resumed by the time that the engine looks at the card again, stops nothing: the turn goes on with that attempt.
///
/// Scenario: a card's turn is begun and claimed, and its attempt is returned, preempted. The engine beats, takes that, and freezes before it asks where the next attempt is offered; the organisation is paused meanwhile, and the engine goes on. The pool calls; the organisation is resumed; and the engine follows the log and advances the card.
///
/// Expected behavior:
/// - under the pause the card is due at once, and the pool is handed nothing;
/// - once the organisation is resumed, the attempt 2 is offered.
#[tokio::test]
async fn a_pause_kept_as_the_engine_would_offer_and_resumed_by_its_next_look_stops_nothing() {
    let (mut program, made) = paused_as_it_would_offer().await;

    let due = program.both.due(program.seconds).await;
    let handed = program.hands(&[]).await;
    program.resumed().await;
    let next = looks(&mut program, 1).await;
    program.both.remove().await;

    assert_eq!((due, handed), (vec![made], vec![]));
    let offered = Turned::Offered(reference(1, 2));
    assert_eq!(next, [Advanced::Turned(offered)]);
}

/// A pause that comes as the engine is about to offer a turn's next attempt stops the turn as it stops any other, however long it lasts: the turn never reaches its limit under it, nobody is handed the card, and the card's next turn begins once the organisation is resumed.
///
/// Scenario: a card's turn is begun and claimed, and its attempt is returned, preempted. The engine beats, takes that, and freezes before it asks where the next attempt is offered; the organisation is paused meanwhile, and the engine goes on. It looks three times at what is due, each time once it followed the log; as long passes as a turn may take, and it looks three times more; the organisation is resumed, and it looks once.
///
/// Expected behavior:
/// - before the limit the turn 1 ends, stopped, and the beginning of the turn 2 is left, since the organisation is paused;
/// - past the limit no card is due;
/// - by the resume the turn 2 begins.
#[tokio::test]
async fn a_pause_kept_as_the_engine_would_offer_stops_the_turn_however_long_it_lasts() {
    let (mut program, _) = paused_as_it_would_offer().await;

    let before = looks(&mut program, 3).await;
    program.waits_out_the_limit();
    let past = looks(&mut program, 3).await;
    program.resumed().await;
    let resumed = looks(&mut program, 1).await;
    program.both.remove().await;

    let stopped = Turned::Ended(reference(1, 2), Ending::Stopped);
    let held = kept_back(TurnNumber::FIRST.next(), Kind::Build);
    assert_eq!(
        [before, past, resumed],
        [
            vec![Advanced::Turned(stopped), held],
            vec![],
            vec![Advanced::Turned(Turned::Began(second_turn(1)))],
        ]
    );
}

/// A card's pause and its organisation's, one over the other, each end by their own word: whichever came first, and whichever ends first, no turn goes on or begins on the card while either stands, and the next begins once neither does.
///
/// Scenario: the turns of four cards are begun and claimed, and the claims taken. The cards 1 and 2 are paused, then the organisation, and then the cards 3 and 4. The pool calls, naming no attempt, and the engine takes what arrived. The cards 1 and 4 are resumed, then the organisation, and then the cards 2 and 3. After each of these the engine looks once at what is due, and once more after the organisation is resumed, so that it has followed the lines of what it began.
///
/// Expected behavior:
/// - each turn is stopping by the first of its two pauses, and under both waits until its limit; each ends, stopped, once its attempt is gone, and its card then waits, for no time;
/// - as the cards 1 and 4 are resumed, the beginnings of their turns 2 are left, since the organisation is paused; they begin as it is resumed;
/// - the cards 2 and 3, paused still, are not due then; their turns 2 begin as they are resumed.
#[tokio::test]
async fn a_cards_pause_and_its_organisations_each_end_by_their_own_word() {
    let (both, lease) = begun(4).await;
    let mut program = both.driven(lease, 1);
    let mut cards = Vec::new();
    for _ in 0..4 {
        let made = program.waiting().await;
        program.advances(made).await;
        cards.push(made);
    }
    program.claims(&[]).await;
    // The four claims are taken a second apart, in the order of their cards.
    let limit = program.seconds + 14_400;
    program.takes(cards[0]).await;
    looks(&mut program, 1).await;

    let mut stops = Vec::new();
    for card in [cards[0], cards[1]] {
        program.tagged(card, "paused").await;
    }
    stops.push(looks(&mut program, 1).await);
    program.paused().await;
    stops.push(looks(&mut program, 1).await);
    for card in [cards[2], cards[3]] {
        program.tagged(card, "paused").await;
    }
    stops.push(looks(&mut program, 1).await);
    program.claims(&[]).await;
    program.takes(cards[0]).await;
    let mut ends = Vec::new();
    for card in &cards {
        ends.push(program.both.entries(*card).await.pop().unwrap().event);
    }
    stops.push(looks(&mut program, 1).await);

    let mut begins = Vec::new();
    for card in [cards[0], cards[3]] {
        program.untagged(card, "paused").await;
    }
    begins.push(looks(&mut program, 1).await);
    program.resumed().await;
    begins.push(looks(&mut program, 1).await);
    looks(&mut program, 1).await;
    for card in [cards[1], cards[2]] {
        program.untagged(card, "paused").await;
    }
    begins.push(looks(&mut program, 1).await);
    program.both.remove().await;

    let stopping = |n| Advanced::Turned(Turned::Stopping(reference(n, 1)));
    let waits = |n| Advanced::Waits {
        until: Some(at(limit + n)),
    };
    assert_eq!(
        stops,
        [
            vec![stopping(1), stopping(2)],
            vec![waits(1), waits(2), stopping(3), stopping(4)],
            vec![waits(3), waits(4)],
            vec![Advanced::Waits { until: None }; 4],
        ]
    );
    assert_eq!(ends, vec![end(1, Ending::Stopped); 4]);
    let held = kept_back(TurnNumber::FIRST.next(), Kind::Build);
    let begun = |n| Advanced::Turned(Turned::Began(second_turn(n)));
    assert_eq!(
        begins,
        [
            vec![held; 2],
            vec![begun(1), begun(4)],
            vec![begun(2), begun(3)],
        ]
    );
}

/// Of two pauses at once the second waits for the first, and is answered with it: one pause stands, and one line says so.
///
/// Scenario: a unit pauses the organisation for the person 1 at 5 s, and stays open; the person 2 pauses it at 6 s, and once that waits, the unit is kept. The engine follows the log.
///
/// Expected behavior:
/// - the second is answered with the first's pause, which stands;
/// - the log holds one line.
#[tokio::test]
async fn of_two_pauses_at_once_the_second_waits_and_is_answered_with_the_first() {
    let both = Both::create().await;
    let lease = both.hold(0, None).await.unwrap().number;

    let (unit, first) = both.paused_open(5).await;
    let caller = person(2);
    let second = both.pausing(6, &caller, Some("Another."));
    let (second, ()) = TestDatabase::both(second, async {
        both.empty.waiting().await;
        both.board(5).finish(unit).await.unwrap();
    })
    .await;
    let already = match second {
        Pausing::Already(pause) => Some(pause),
        Pausing::Paused(_, _) => None,
    };
    let followed = both.follow(7, lease, MANY).await;
    both.remove().await;

    assert_eq!(already, Some(first));
    assert_eq!(followed, following(1));
}

/// How an organisation stands is told to whoever access's check lets read its boards, and to all of them alike: to each person whom the policy lists, at a laptop and at a page, and to one whom it does not list and who was given a viewer's role at the organisation. It is told to no other guest, to nobody who was given the role `member` alone, and to no automation.
///
/// Scenario: the policy lists Grace, an owner, Alan, an engineer, and Ada, a reporter. Of three more, whom it does not list, the actor 4 is given the role `viewer` at the organisation, the actor 5 nothing, and the actor 6 the role `member`. Grace pauses the organisation at 6 s, for a bill. At 7 s how it stands is asked by the laptop of each of the six, from a page by Grace and by the actor 5, and by an automation.
///
/// Expected behavior:
/// - the three, the actor 4 and Grace at her page are told the same: the pause since 6 s, by Grace, for the bill, with no attempt yet to stop; that the policy names no repository; and that no turn was ever begun;
/// - the actor 5, at a laptop and at a page, the actor 6 and the automation are refused, `not_permitted`.
#[tokio::test]
async fn whoever_reads_its_boards_is_told_how_an_organisation_stands_and_nobody_else() {
    let both = Both::create().await;
    both.peopled().await;
    both.gives(4, "viewer").await;
    both.gives(6, "member").await;
    both.paused(6).await;

    let laptops = [1, 2, 3, 4].map(|n| SignedIn::Laptop(actor(n)));
    let readers = laptops.into_iter().chain([SignedIn::Page(actor(1))]);
    let others = [
        SignedIn::Laptop(actor(5)),
        SignedIn::Page(actor(5)),
        SignedIn::Laptop(actor(6)),
        SignedIn::Automation(actor(7)),
    ];
    let (mut told, mut refused) = (Vec::new(), Vec::new());
    for reader in readers {
        told.push(both.state(7, reader).await);
    }
    for reader in others {
        let read = both.state(7, reader).await;
        refused.push(read.map_err(|refusal| refusal.code()));
    }
    both.remove().await;

    let paused = StandingPause {
        since: at(6),
        by: actor(1),
        name: Some("Grace".to_owned()),
        reason: Some("A bill.".to_owned()),
        reason_hides: false,
        stopping: 0,
    };
    let stands = OrganisationState {
        paused: Some(paused),
        has_repository: false,
        had_turn: false,
    };
    assert_eq!(told, vec![Ok(stands); 5]);
    let unpermitted = Err(Open::Known(Code::NotPermitted));
    assert_eq!(refused, vec![unpermitted; 4]);
}

/// That a turn was ever begun is read of the log, and so is told for good, of one that ended too and of which the store keeps no attempt any more; and a pause is told with what it has yet to stop, until it is resumed.
///
/// Scenario: a card waits to start. Its turn is begun, its attempt claimed, and the claim taken; Grace pauses the organisation; the engine follows that and asks the turn to stop; the pool lets go of the attempt, which ends the turn; and the organisation is resumed. Grace asks how it stands before the turn begins, and after each of these five.
///
/// Expected behavior:
/// - no turn was ever begun before the first, and one was from then on, also once the store keeps no attempt of the card;
/// - the pause has one attempt yet to stop until it is let go of, once it was asked to stop too, and then none; and once resumed, there is no pause.
#[tokio::test]
async fn a_turn_that_ended_was_begun_all_the_same() {
    let (both, lease) = begun(1).await;
    both.peopled().await;
    let mut program = both.driven(lease, 1);
    let made = program.waiting().await;

    let mut told = vec![program.stands().await];
    program.advances(made).await;
    program.claims(&[]).await;
    program.takes(made).await;
    told.push(program.stands().await);
    program.paused().await;
    told.push(program.stands().await);
    program.follows().await;
    program.advances(made).await;
    told.push(program.stands().await);
    program.claims(&[]).await;
    program.takes(made).await;
    let kept = program.kept(made).await;
    told.push(program.stands().await);
    program.resumed().await;
    told.push(program.stands().await);
    program.both.remove().await;

    assert_eq!(kept, vec![]);
    let begun = |stopping| (true, stopping);
    assert_eq!(
        told,
        [
            (false, None),
            begun(None),
            begun(Some(1)),
            begun(Some(1)),
            begun(Some(0)),
            begun(None)
        ]
    );
}
