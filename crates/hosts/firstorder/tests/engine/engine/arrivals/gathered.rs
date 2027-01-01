// SPDX-License-Identifier: Apache-2.0
//! When the reading is due that a delivery (of the forge) brings forward: once the deliveries that come together have gathered, counted from the first of them, so that however many come a card costs one reading; no later than it was due without them; and not at all by a delivery that comes while a try of it runs.

use flow_application::{EffectKey, Performed};
use flow_processes::{Rotation, Tried, beat};
use landing_application::testing::{found, pull};
use wire::landing::PullState;

use super::delivered::{LATEST, commented, over};
use super::taken;
use crate::engine::effects::{Held, again, link, scripted};
use crate::engine::{Both, at, card, each};

/// Deliveries that come together cost one reading of each card: the first makes it due a minute on, those that are taken in that minute change nothing, and the next one after the reading begins another minute.
///
/// Scenario: a card is linked to pull 1, which was read at 10 s, open. Four deliveries that name it are kept, and the engine takes them at 20 s, 21 s, 50 s and 79 s. The reading is performed once it is due, and finds the pull open; a fifth delivery is then taken at 90 s.
///
/// Expected behavior:
/// - each of the four is taken, and after each the reading is due at 80 s;
/// - nothing is due at 79 s; the reading at 80 s asks the forge for the pull once, and is due again at 980 s, its floor;
/// - after the fifth it is due at 150 s.
#[tokio::test]
async fn deliveries_that_come_together_cost_a_card_one_reading() {
    let mut both = Both::create().await;
    let lease = both.hold(0, None).await.unwrap().number;
    both.reading(lease, &[1]).await;
    let landing = over(commented());
    let forge = scripted(vec![(1, Ok(found(1, PullState::Open)))]);

    let mut seen = Vec::new();
    for (n, seconds) in (1..).zip([20, 21, 50, 79]) {
        both.delivered(n, "issue_comment", "comment").await;
        let took = both.hears(seconds, lease, &landing).await;
        seen.push((took, both.readings().await));
    }
    let early = both.owed(79).await;
    let effect = both.owing().await;
    let performed = both.performs(80, effect, &forge).await;
    both.delivered(5, "issue_comment", "comment").await;
    let fifth = both.hears(90, lease, &landing).await;
    let after = both.readings().await;
    both.remove().await;

    let due = |seconds| vec![(card(1), at(seconds))];
    let each = (1..=4).map(|n| (Ok(taken(n)), due(80)));
    assert_eq!(seen, each.collect::<Vec<_>>());
    assert_eq!((early, performed), (vec![], Ok(again(980))));
    assert_eq!(forge.asked().len(), 1);
    assert_eq!((fifth, after), (Ok(taken(5)), due(150)));
}

/// A delivery puts no reading off: one that is due within the minute stays due when it was.
///
/// Scenario: a card is linked to pull 1, which was read at 10 s, open, so that its reading is due at 910 s. A delivery that names the pull is taken at 860 s.
///
/// Expected behavior:
/// - the delivery is taken, and the reading is due at 910 s, as it was, and not at 920 s.
#[tokio::test]
async fn a_delivery_puts_no_reading_off() {
    let mut both = Both::create().await;
    let lease = both.hold(0, None).await.unwrap().number;
    both.reading(lease, &[1]).await;
    both.delivered(1, "issue_comment", "comment").await;

    let took = both.hears(860, lease, &over(commented())).await;
    let due = both.readings().await;
    both.remove().await;

    assert_eq!((took, due), (Ok(taken(1)), vec![(card(1), at(910))]));
}

/// A delivery that comes while a try of the reading runs leaves the try and the reading as they are: what the try came too early to see waits for the next reading, at the floor (of a card's reads) or at the next delivery's word, whichever is sooner.
///
/// Scenario: a card is linked to pull 1, which was read at 10 s, open. The reading is performed at 910 s, as it is due, over a forge that is held open; while it is, a delivery that names the pull is taken at 911 s. The forge then answers that the pull is open; and another delivery is taken at 920 s.
///
/// Expected behavior:
/// - the first delivery is taken, and once the forge answered the reading is due at 1810 s, as after any other;
/// - once the second is taken, it is due at 980 s.
#[tokio::test]
async fn a_delivery_that_comes_while_a_reading_runs_changes_nothing_of_it() {
    let mut both = Both::create().await;
    let lease = both.hold(0, None).await.unwrap().number;
    both.reading(lease, &[1]).await;
    let landing = over(commented());
    both.delivered(1, "issue_comment", "comment").await;
    both.delivered(2, "issue_comment", "comment").await;
    let effect = both.owing().await;
    let forge = Held::holding(PullState::Open);

    let (performed, first) = tokio::join!(
        both.performs(910, effect, &forge),
        forge.while_asked(both.hears(911, lease, &landing)),
    );
    let settled = both.readings().await;
    let second = both.hears(920, lease, &landing).await;
    let after = both.readings().await;
    both.remove().await;

    let due = |seconds| vec![(card(1), at(seconds))];
    assert_eq!(performed, Ok(again(1810)));
    assert_eq!((first, settled), (Ok(taken(1)), due(1810)));
    assert_eq!((second, after), (Ok(taken(2)), due(980)));
}

/// A beat takes a delivery, and the first beat once the deliveries have gathered performs the reading that it brought forward, so that the card's log says what became of the pull about a minute after the delivery; and the reading, and not the delivery, says what the pull is.
///
/// Scenario: a card is linked to pull 1, which was read at 10 s, open. A delivery that says that pull 1 was commented on is kept, and the forge now holds the pull merged. The engine beats at 20 s, at 79 s and at 80 s.
///
/// Expected behavior:
/// - the first beat takes the arrival 1, and performs nothing; nor does the second;
/// - the third asks the forge for pull 1, and settles the reading, of which nothing more is owed;
/// - the card's log holds `pull.opened` and then `pull.merged` of its link.
#[tokio::test]
async fn a_beat_performs_the_reading_that_a_delivery_brought_forward() {
    let mut both = Both::create().await;
    let lease = both.hold(0, None).await.unwrap().number;
    let made = both.reading(lease, &[1]).await[0];
    both.delivered(1, "issue_comment", "comment").await;
    let commit = LATEST.parse().unwrap();
    let merged = PullState::Merged { commit };
    let mut forge = commented();
    forge.script(pull(1), Ok(found(1, merged.clone())));

    let (mut mine, mut rest, mut rotation) = (Some(lease), None, Rotation::default());
    let mut beats = Vec::new();
    for seconds in [20, 79, 80] {
        let engine = both.engine(seconds, &forge);
        let beaten = beat(&engine, &mut mine, &mut rest, &mut rotation).await;
        let did = each(beaten)
            .pop()
            .map(|(_, did)| (did.taken, did.performed));
        beats.push(did.unwrap_or_else(|| (vec![], Ok(vec![]))));
    }
    let lines = both.pull_lines(made).await;
    both.remove().await;

    let settled = Tried {
        effect: EffectKey::ReadPulls(made),
        became: Ok(Performed::Settled),
        rest: None,
    };
    assert_eq!(
        beats,
        [
            (vec![Ok(taken(1))], Ok(vec![])),
            (vec![], Ok(vec![])),
            (vec![], Ok(vec![settled])),
        ]
    );
    assert_eq!(forge.asked(), [vec![pull(1)]]);
    assert_eq!(lines, [(link(1), PullState::Open), (link(1), merged)]);
}
