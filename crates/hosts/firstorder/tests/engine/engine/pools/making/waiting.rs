// SPDX-License-Identifier: Apache-2.0
//! What the making of an organisation's first pool does for the cards that wait for one, as the engine's next beats find them: a person who makes it sees their work begin.

use access_ports::Store as _;
use board_ports::Store as _;
use board_ports::suite::Stores as _;
use flow_application::{Advanced, Making, Turned, make_pool};
use landing_application::testing::Scripted;
use pg::TestDatabase;
use wire::access::{Kind, OrganisationId, Role};
use wire::board::{CardId, TagAdded, TagId};
use wire::flow::{AttemptNumber, AttemptRef, Ending, TurnNumber};
use wire::log::Event;

use super::{GRACE, asked, laptop, peopled, person, word};
use crate::engine::advance::{accepted, investigation, left_first, left_investigation};
use crate::engine::claims::answered::Given;
use crate::engine::organisations::advanced;
use crate::engine::pools::{kept, made, pool};
use crate::engine::stalled::Stop;
use crate::engine::{Both, card, line};
use crate::policy::policy;

/// Returns the first attempt of the first turn of the card numbered `n`.
fn attempt(n: u32) -> AttemptRef {
    AttemptRef {
        card: card(n),
        turn: TurnNumber::FIRST,
        attempt: AttemptNumber::FIRST,
    }
}

/// Beats once at `seconds`, and returns what the advance of each card answered, in order, with its organisation.
async fn beaten(both: &Both, seconds: u32) -> Vec<(OrganisationId, CardId, Advanced)> {
    let organisations = advanced(both.beaten(seconds).await).into_iter();
    let cards = organisations.flat_map(|(id, answers)| {
        let each = answers.into_iter();
        each.map(move |(card, answer)| (id.clone(), card, answer.unwrap()))
    });
    cards.collect()
}

/// The first pool that an organisation makes has the engine's next beat offer what waited for one, a turn that begins and one that goes on, and look at no other card and in no other organisation; a pool made after it, or asked for again, has the engine look at none.
///
/// Scenario: `beta` holds the card 1, accepted. `local` holds the card 1, accepted; the card 2, under a hold of turns; and the card 3, whose first turn started and has no attempt kept. No pool stands. The engine beats at 60 s, 110 s and 160 s. At 161 s Grace's laptop makes the pool `main`, and the engine beats at 210 s, 260 s and 310 s. At 311 s Grace asks for `main` again, and makes the pool `spare`; and the engine beats at 360 s.
///
/// Expected behavior:
/// - by the second beat each organisation's card 1 has its build left, since there is no pool, and `local`'s cards 2 and 3 wait at no time; the third beat advances no card;
/// - once `main` is made, the next beat advances `local`'s cards 1 and 3 alone: the first's build begins, and the third's attempt is offered; the one after finds that the first waits, and the third advances no card;
/// - once `spare` is made, the next beat advances no card.
#[tokio::test]
async fn the_first_pool_has_the_engine_offer_what_waited_for_it_and_no_later_one_does() {
    let (mut both, lease) = peopled().await;
    let tag = TagAdded {
        tag: TagId::try_from("paused".to_owned()).unwrap(),
        plain: false,
        reason: None,
    };
    let [started, _] = investigation(card(3), Ending::Completed);
    both.within("beta");
    both.keep(&policy()).await;
    both.created(5, 1).await;
    both.written(6, &[accepted(card(1))]).await;
    both.within("local");
    both.created(5, 3).await;
    let held = line(card(2), Event::TagAdded(tag));
    both.written(6, &[accepted(card(1)), held, started]).await;
    let given = Given::new(&both, lease);
    let grace = || person(GRACE, Role::Owner);

    beaten(&both, 60).await;
    let left = beaten(&both, 110).await;
    let quiet = beaten(&both, 160).await;
    let first = asked(&given, 161, laptop(GRACE, Role::Owner), "main", 2).await;
    let offered = beaten(&both, 210).await;
    let followed = beaten(&both, 260).await;
    let then_quiet = beaten(&both, 310).await;
    let again = asked(&given, 311, grace(), "main", 2).await;
    let second = asked(&given, 311, grace(), "spare", 1).await;
    let still_quiet = beaten(&both, 360).await;
    both.remove().await;

    let of = |name: &str, n, did| (name.parse::<OrganisationId>().unwrap(), card(n), did);
    let builds = || left_first(Kind::Build);
    assert_eq!(left, [of("beta", 1, builds()), of("local", 1, builds())]);
    assert_eq!(quiet, []);
    let (begins, goes_on) = (Turned::Began(attempt(1)), Turned::Offered(attempt(3)));
    assert_eq!(
        offered,
        [
            of("local", 1, Advanced::Turned(begins)),
            of("local", 3, Advanced::Turned(goes_on)),
        ]
    );
    assert_eq!(followed, [of("local", 1, Advanced::Waits { until: None })]);
    assert_eq!(then_quiet, []);
    let words = [first, again, second].map(|asked| word(&asked));
    assert_eq!(words, ["made", "kept", "made"]);
    assert_eq!(still_quiet, []);
}

/// Of two who make an organisation's first pool at once, the one whose unit is kept makes the cards that wait due, and one whose unit is not kept leaves neither its pool nor a card due.
///
/// Scenario: a card's investigation is left, since there is no pool. A unit locks the organisation's tokens and makes the pool `main`, and stays open while the cards due are read. Grace's laptop asks for the pool `spare`, and once it waits, the unit is dropped.
///
/// Expected behavior:
/// - while the unit is open, no card is due;
/// - Grace's laptop makes `spare`, the organisation's first, and there is no pool `main`;
/// - the card is due then, and the engine's next beat begins its turn.
#[tokio::test]
async fn of_two_first_pools_at_once_the_one_that_is_kept_makes_the_card_due() {
    let (mut both, lease) = peopled().await;
    both.created(5, 1).await;
    both.follow(8, lease, 10).await;
    let left = both.advanced(10, lease, card(1)).await;
    let given = Given::new(&both, lease);
    let (board, access) = (both.board(11), both.access());

    let unit = board.begin().await.unwrap();
    let unit = access.lock_tokens(unit).await.unwrap();
    let making = make_pool(&both.pools(), unit, &pool("main", 2)).await;
    let unit = match making.unwrap() {
        Making::Made(unit, _) => unit,
        Making::Kept => panic!("the pool was there already"),
    };
    let open = both.due(1_000).await;
    let second = asked(&given, 12, laptop(GRACE, Role::Owner), "spare", 1);
    let (second, ()) = TestDatabase::both(second, async {
        both.empty.waiting().await;
        drop(unit);
    })
    .await;
    let pools = (kept(&both, "main").await, kept(&both, "spare").await);
    let due = both.due(12).await;
    let begun = beaten(&both, 60).await;
    both.remove().await;

    assert_eq!(left, left_investigation());
    assert_eq!(open, []);
    assert_eq!(word(&second), "made");
    assert_eq!(pools.0, None);
    assert!(pools.1.is_some());
    assert_eq!(due, [card(1)]);
    let begins = Advanced::Turned(Turned::Began(attempt(1)));
    assert_eq!(begun, [("local".parse().unwrap(), card(1), begins)]);
}

/// A pool that is made between the engine's look for one and the end of the card's advance makes the card due, though the advance found no pool.
///
/// Scenario: a card's investigation is owed. The engine beats at 10 s, and freezes once it found no pool, before it keeps that the card waits for one. Grace's laptop makes the pool `main` meanwhile, and the engine goes on. It beats again at 60 s.
///
/// Expected behavior:
/// - the pool is made while the engine is frozen, and the card is due once the engine went on;
/// - the second beat begins the card's turn.
#[tokio::test]
async fn a_pool_kept_as_the_engine_finds_none_makes_the_card_due() {
    let (mut both, lease) = peopled().await;
    both.created(5, 1).await;
    let given = Given::new(&both, lease);

    let making = asked(&given, 11, laptop(GRACE, Role::Owner), "main", 2);
    let (stop, forge) = (Stop::Before(&["await_pool"]), Scripted::default());
    let frozen = both.frozen_over(10, Some(lease), stop, &forge, making);
    let made = frozen.await;
    let due = both.due(11).await;
    let begun = beaten(&both, 60).await;
    both.remove().await;

    assert_eq!(word(&made), "made");
    assert_eq!(due, [card(1)]);
    let begins = Advanced::Turned(Turned::Began(attempt(1)));
    assert_eq!(begun, [("local".parse().unwrap(), card(1), begins)]);
}

/// Of the cards that a release before left at rest where there is a pool, each marked by the migration as one that waits for it, the engine looks at each once: the turn that found no pool then begins, and a card that waits for a person rests again.
///
/// Scenario: `local` has the pool `main`. Its card 1, whose investigation is done, waits for a person's yes, and the card 2 is owed its investigation. The log is followed at 8 s; by hand, as the migration leaves such rows, each card is due at no time and marked. The engine beats at 60 s, 110 s and 160 s.
///
/// Expected behavior:
/// - before the first beat, both cards are due;
/// - the first beat finds that the card 1 waits, at no time, and begins the turn of the card 2, and no card is due then;
/// - the second beat advances the card 2 alone, for its turn's first line, and the third no card.
#[tokio::test]
async fn a_card_left_at_rest_where_there_is_a_pool_is_looked_at_once() {
    let (mut both, lease) = peopled().await;
    made(&both, &pool("main", 2)).await.unwrap();
    both.created(5, 2).await;
    let done = investigation(card(1), Ending::Completed);
    both.written(6, &done).await;
    both.follow(8, lease, 10).await;
    let marked = "UPDATE runs SET due_at = NULL, no_pool_at = now()";
    both.empty.kept(marked).await.unwrap();

    let due = both.due(9).await;
    let looked = beaten(&both, 60).await;
    let rests = both.due(1_000).await;
    let followed = beaten(&both, 110).await;
    let quiet = beaten(&both, 160).await;
    both.remove().await;

    let of = |n, did| ("local".parse::<OrganisationId>().unwrap(), card(n), did);
    let waits = || Advanced::Waits { until: None };
    let begins = Advanced::Turned(Turned::Began(attempt(2)));
    assert_eq!(due, [card(1), card(2)]);
    assert_eq!(looked, [of(1, waits()), of(2, begins)]);
    assert_eq!(rests, []);
    assert_eq!(followed, [of(2, waits())]);
    assert_eq!(quiet, []);
}
