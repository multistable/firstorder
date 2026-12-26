// SPDX-License-Identifier: Apache-2.0
//! The clauses of the log's chain: each line is kept with its digest, the digest of the line before it and a salt of its own, in its organisation's log; and a run of lines read back for the check shows a line changed, taken out or no longer a line, at its place.

use std::collections::BTreeSet;
use std::num::NonZeroU16;

use board_domain::chain::{Broken, How, Tip, Whole};
use serde_json::json;
use wire::Open;
use wire::board::Seq;

use crate::suite::given::{
    OTHER, board, card, case, created, kept_policy, linked_to, note, organisation, policy, sure,
    written,
};
use crate::suite::{ByHand, Stores};
use crate::{Chained, Line, Store};

/// Each line is kept with a salt of its own, the digest of the line before it, none for the log's first, and its own digest, whatever unit and whatever handle wrote it, and a run of lines reads back as a chain that holds, whole or a part at a time.
///
/// Scenario: on one handle, a unit creates the card 1 and notes it; on another, a unit notes it twice, the second time as led to by the line 1; a line of a kind that this program does not know is written by hand, as a newer program keeps it. The log is read for the check whole, and judged; then two lines at a time, each part from the tip that the part before reached.
///
/// Expected behavior:
/// - before any line, the run holds none, and the check reaches no tip;
/// - the run holds the lines 1 to 5, the last of the kind that this program does not know;
/// - the first carries no digest of a line before, and each other carries the digest of the one before it;
/// - no two lines carry one salt;
/// - the line 4 says that the line 1 led to it, and no other line names one;
/// - the check finds the run whole, at the tip 5 with that line's digest, no line redacted, read whole and read in parts alike.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn each_line_is_kept_with_its_digest_and_that_of_the_line_before_it<S: Stores>(
    stores: &S,
) {
    let (one, other) = (stores.store(), stores.store());
    let main = board("main");
    kept_policy(&one, &policy(&["main"])).await;
    let empty = run(&one).await;
    let made = [created(card(1), &main, 1), note(card(1), "noted")];
    written(&one, Some(&main), &[card(1)], &made).await;
    let led = Line {
        cause: Seq::new(1),
        ..note(card(1), "once more")
    };
    let noted = [note(card(1), "again"), led];
    written(&other, None, &[card(1)], &noted).await;
    stores.write_by_hand(newer()).await;

    let whole = run(&one).await;
    let mut tip = None;
    for _ in 0..3 {
        let two = NonZeroU16::MIN.saturating_add(1);
        let after = tip.as_ref().map(|tip: &Tip| tip.seq);
        let part = sure(one.chained(after, two).await, "chained");
        tip = sure(part.verify(tip, &BTreeSet::new()), "the check").tip;
    }

    assert_eq!(reached(&empty), Ok(None));
    assert_eq!(numbers(&whole), [1, 2, 3, 4, 5]);
    assert_eq!(
        whole.lines.last().map(|line| line.kind.as_str()),
        Some("card.unknown")
    );
    let digests: Vec<_> = whole.lines.iter().map(|line| &line.digest).collect();
    let before: Vec<_> = whole.lines.iter().map(|line| line.prev.as_ref()).collect();
    let mut expected = vec![None];
    expected.extend(digests.iter().take(4).map(|digest| Some(*digest)));
    assert_eq!(before, expected);
    let salts: BTreeSet<_> = whole.lines.iter().map(|line| line.salt.0).collect();
    assert_eq!(salts.len(), 5);
    let causes: Vec<_> = whole.lines.iter().map(|line| line.cause).collect();
    assert_eq!(causes, [None, None, None, Seq::new(1), None]);
    let last = whole.lines.last().map(|line| Tip {
        seq: line.seq,
        digest: line.digest.clone(),
    });
    assert_eq!(
        whole.verify(None, &BTreeSet::new()),
        Ok(Whole {
            tip: last.clone(),
            redacted: 0
        })
    );
    assert_eq!(tip, last);
}

/// Of two units at once, the second carries on from the line that the first kept: no two lines follow one line.
///
/// Scenario: the cards 1 and 2 are created on `main` in one unit. A unit notes the card 1, and holds the head; a unit of another handle locks the card 2, reads the time and notes it while the first holds the head, and the first finishes once the second waits; then the second finishes. The log is read for the check.
///
/// Expected behavior:
/// - the second unit waits for the head, which the store's tests see;
/// - the line 3 is the first unit's, and carries the digest of the line 2; the line 4 is the second's, and carries the digest of the line 3;
/// - the check finds the run whole, at the tip 4.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn of_two_units_at_once_the_second_carries_on_from_the_firsts_line<S: Stores>(
    stores: &S,
) {
    let (first, second) = (stores.store(), stores.store());
    let main = board("main");
    kept_policy(&first, &policy(&["main"])).await;
    let made = [created(card(1), &main, 1), created(card(2), &main, 2)];
    written(&first, Some(&main), &[card(1), card(2)], &made).await;
    let unit = sure(first.begin().await, "begin");
    let (unit, _) = sure(first.lock(unit, card(1)).await, "lock");
    let (unit, _) = sure(first.now(unit).await, "now");
    let (holding, _) = sure(
        first.append(unit, &[note(card(1), "first")]).await,
        "append",
    );
    let unit = sure(second.begin().await, "begin");
    let (unit, _) = sure(second.lock(unit, card(2)).await, "lock");
    let (waiting, _) = sure(second.now(unit).await, "now");

    let noted = [note(card(2), "second")];
    let (appended, finished) = stores
        .both(second.append(waiting, &noted), async {
            stores.waiting().await;
            first.finish(holding).await
        })
        .await;
    sure(finished, "finish");
    sure(second.finish(sure(appended, "append").0).await, "finish");
    let run = run(&first).await;

    let cards: Vec<_> = run
        .lines
        .iter()
        .map(|line| line.spot.map(|spot| spot.card))
        .collect();
    assert_eq!(
        cards,
        [Some(card(1)), Some(card(2)), Some(card(1)), Some(card(2))]
    );
    let before: Vec<_> = run.lines.iter().skip(2).map(|line| &line.prev).collect();
    let kept: Vec<_> = run
        .lines
        .iter()
        .skip(1)
        .take(2)
        .map(|line| Some(line.digest.clone()))
        .collect();
    assert_eq!(before, kept.iter().collect::<Vec<_>>());
    assert_eq!(reached(&run), Ok(Some(4)));
}

/// Each organisation's log is a chain of its own, and no line of one follows a line of another.
///
/// Scenario: on one database, the store's organisation and `beta` each keep a policy of the board `main`; the store's own creates the card 1 on `main`, then `beta` creates its card 1 on `main`, then the store's own notes its card, then `beta` its own twice. Each reads its log for the check.
///
/// Expected behavior:
/// - the store's own run holds the lines 1 and 2 of its organisation, and `beta`'s the lines 1, 2 and 3 of `beta`;
/// - the first line of each carries no digest of a line before;
/// - the check finds each whole from no tip, at the tips 2 and 3.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn each_organisations_lines_are_a_chain_of_their_own<S: Stores>(stores: &S) {
    let (ours, theirs) = (stores.store(), stores.store_of(&organisation(OTHER)));
    let main = board("main");
    kept_policy(&ours, &policy(&["main"])).await;
    kept_policy(&theirs, &policy(&["main"])).await;
    let made = [created(card(1), &main, 1)];
    written(&ours, Some(&main), &[card(1)], &made).await;
    written(&theirs, Some(&main), &[card(1)], &made).await;
    let noted = [note(card(1), "noted")];
    written(&ours, None, &[card(1)], &noted).await;
    written(&theirs, None, &[card(1)], &noted).await;
    written(&theirs, None, &[card(1)], &noted).await;

    let (own, other) = (run(&ours).await, run(&theirs).await);

    assert_eq!(
        (numbers(&own), numbers(&other)),
        (vec![1, 2], vec![1, 2, 3])
    );
    assert_ne!(own.organisation, other.organisation);
    assert_eq!(other.organisation, organisation(OTHER));
    for run in [&own, &other] {
        assert_eq!(run.lines.first().map(|line| &line.prev), Some(&None));
    }
    assert_eq!((reached(&own), reached(&other)), (Ok(Some(2)), Ok(Some(3))));
}

/// A line changed by hand after it was kept is found at that line, and one taken out of the middle at the line after it.
///
/// Scenario: a card is created and noted four times, the lines 1 to 5. The text of the line 4's payload is changed by hand, and the log is read for the check; then the line 2 is taken out by hand, and it is read again.
///
/// Expected behavior:
/// - before any change, the check finds the run whole, at the tip 5;
/// - after the change, it finds the line 4, by its digest;
/// - after the line 2 went, it finds the line 3, by its number.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn a_line_changed_or_taken_out_by_hand_is_found_at_its_place<S: Stores>(stores: &S) {
    let store = stores.store();
    noted(&store, 4).await;
    let kept = run(&store).await;

    let changed = json!({ "text": "It was never said." }).to_string();
    stores.write_by_hand(ByHand::Payload(4, changed)).await;
    let changed = run(&store).await;
    stores.write_by_hand(ByHand::Removed(2)).await;
    let removed = run(&store).await;

    assert_eq!(reached(&kept), Ok(Some(5)));
    assert_eq!(reached(&changed), Err((4, How::Digest)));
    assert_eq!(numbers(&removed), [1, 3, 4, 5]);
    assert_eq!(reached(&removed), Err((3, How::Number)));
}

/// A line taken from the log's end leaves a chain that holds, and shows against the head: the head's number is past the tip that the check reaches. No line is then kept after it.
///
/// Scenario: a card is created and noted twice, the lines 1 to 3, and the line 3 is taken out by hand. The log is read for the check and followed; then a unit notes the card again, and the log is read once more.
///
/// Expected behavior:
/// - the check finds the run whole, at the tip 2, and the head says 3;
/// - the unit's line is `Corrupt`, since the log lacks the line that it would follow;
/// - the log holds the lines 1 and 2 still.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn a_line_taken_from_the_logs_end_shows_against_its_head<S: Stores>(stores: &S) {
    let store = stores.store();
    noted(&store, 2).await;
    stores.write_by_hand(ByHand::Removed(3)).await;

    let left = run(&store).await;
    let head = sure(store.follow(None, NonZeroU16::MAX).await, "follow").head;
    let unit = sure(store.begin().await, "begin");
    let (unit, _) = sure(store.lock(unit, card(1)).await, "lock");
    let (unit, _) = sure(store.now(unit).await, "now");
    let refused = store.append(unit, &[note(card(1), "after")]).await.err();
    let after = run(&store).await;

    assert_eq!(reached(&left), Ok(Some(2)));
    assert_eq!(head, Seq::new(3));
    assert_eq!(case(refused.as_ref()), Some("Corrupt"), "{refused:?}");
    assert_eq!(after, left);
}

/// A row that does not read as a line is reported broken at its number, and no line after it is passed for whole.
///
/// Scenario: a card is created and noted three times, the lines 1 to 4. The number of the policy that judged the line 3 is set by hand to 0, which is no policy's. The log is read for the check from its start, and from the line 2. Then the time of the line 2 is moved by hand to an instant past what microseconds in 64 bits count, and the log is read from its start again.
///
/// Expected behavior:
/// - read from the start, the run holds the lines 1 and 2 and names the row 3, and the check finds the line 3 broken, as a row that is no line;
/// - read from the line 2, it holds no line and names the row 3, and the check finds the same;
/// - once the time of the line 2 is moved, the run holds the line 1 and names the row 2, and the check finds the line 2 broken, as a row that is no line.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn a_row_that_is_no_line_is_reported_broken_with_its_number<S: Stores>(stores: &S) {
    let store = stores.store();
    noted(&store, 3).await;
    stores.write_by_hand(ByHand::Policy(3, 0)).await;

    let whole = run(&store).await;
    let after = sure(store.chained(Seq::new(2), NonZeroU16::MAX).await, "chained");
    stores.write_by_hand(ByHand::Far(2)).await;
    let far = run(&store).await;
    let tip = whole.lines.last().map(|line| Tip {
        seq: line.seq,
        digest: line.digest.clone(),
    });

    let unreadable = Seq::new(3);
    assert_eq!(
        (numbers(&whole), whole.unreadable),
        (vec![1, 2], unreadable)
    );
    assert_eq!(reached(&whole), Err((3, How::Unreadable)));
    assert_eq!((numbers(&after), after.unreadable), (vec![], unreadable));
    assert_eq!(
        after.verify(tip, &BTreeSet::new()).err(),
        unreadable.map(|seq| Broken {
            seq,
            how: How::Unreadable
        })
    );
    assert_eq!((numbers(&far), far.unreadable), (vec![1], Seq::new(2)));
    assert_eq!(reached(&far), Err((2, How::Unreadable)));
}

/// A line that has no canonical text is refused as a fault of its caller, and nothing of its unit is kept.
///
/// Scenario: a card is created and noted once, the lines 1 and 2. A unit appends a note, and with it a link to a target of a form that this program does not know, whose locator holds a fraction. The log is read for the check, and the cards linked are asked; then a unit notes the card again.
///
/// Expected behavior:
/// - the append is `Misused`;
/// - the log holds the lines 1 and 2 alone, and the replay finds no card that drifted;
/// - the later note is the line 3, and the check finds the run whole at it.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn a_line_with_no_canonical_text_is_misused_and_nothing_is_kept<S: Stores>(stores: &S) {
    let store = stores.store();
    noted(&store, 1).await;
    let mut fraction = linked_to(card(1), 1, wire::board::Target::Address(String::new()));
    if let wire::log::Event::LinkAdded(link) = &mut fraction.event {
        link.target = Open::Unknown(json!({ "form": "place", "locator": { "at": 0.5 } }));
    }

    let unit = sure(store.begin().await, "begin");
    let (unit, _) = sure(store.lock(unit, card(1)).await, "lock");
    let (unit, _) = sure(store.now(unit).await, "now");
    let refused = store
        .append(unit, &[note(card(1), "beside"), fraction])
        .await
        .err();
    let left = run(&store).await;
    let drifted = sure(store.replay().await, "replay").drifted;
    written(&store, None, &[card(1)], &[note(card(1), "after")]).await;
    let after = run(&store).await;

    assert_eq!(case(refused.as_ref()), Some("Misused"), "{refused:?}");
    assert_eq!(numbers(&left), [1, 2]);
    assert_eq!(drifted, Vec::new());
    assert_eq!(reached(&after), Ok(Some(3)));
}

/// Keeps a policy of the board `main`, creates the card 1 on it, and notes it `times` times, each in a unit of its own, through `store`.
async fn noted<S: Store>(store: &S, times: u8) {
    let main = board("main");
    kept_policy(store, &policy(&["main"])).await;
    let made = [created(card(1), &main, 1)];
    written(store, Some(&main), &[card(1)], &made).await;
    for _ in 0..times {
        written(store, None, &[card(1)], &[note(card(1), "noted")]).await;
    }
}

/// Returns a line on the card 1 of a kind that this program does not know, to write by hand.
fn newer() -> ByHand {
    ByHand::Line {
        card: Some(card(1)),
        kind: "card.unknown".to_owned(),
        v: NonZeroU16::MIN,
    }
}

/// Returns the whole log of `store` as it is read for the check, in one answer.
async fn run<S: Store>(store: &S) -> Chained {
    sure(store.chained(None, NonZeroU16::MAX).await, "chained")
}

/// Returns the number of each line of `run`, in its order.
fn numbers(run: &Chained) -> Vec<u64> {
    run.lines.iter().map(|line| line.seq.get().get()).collect()
}

/// Returns what the check says of `run`, a run from the log's start: the number of the tip that it reaches, or the number of the first line that does not hold, and how.
fn reached(run: &Chained) -> Result<Option<u64>, (u64, How)> {
    run.verify(None, &BTreeSet::new())
        .map(|whole| whole.tip.map(|tip| tip.seq.get().get()))
        .map_err(|broken| (broken.seq.get().get(), broken.how))
}
