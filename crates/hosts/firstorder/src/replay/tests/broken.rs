// SPDX-License-Identifier: Apache-2.0
//! The replay of logs whose chain is broken: a line changed, blanked or taken away by hand, a head that is not the last line's number, and a row that is no line. The break is named by its log, its line and how, and the replay goes on to the next log.

use board_ports::suite::{ByHand, card};
use wire::board::{BrokenChain, HowBroken, ReplayFound, Seq, UnreadLine};

use super::{cards_of, found, organisation, replayed, three_organisations};
use crate::handed::address;

/// Returns the log of the organisation whose id is `id` as a replay names it, broken at the line `seq`, by `how`.
pub(super) fn broken(id: &str, seq: u64, how: HowBroken) -> BrokenChain {
    BrokenChain {
        organisation: organisation(id),
        seq: Seq::new(seq).unwrap(),
        how: how.into(),
    }
}

/// A line that was changed after it was written is named by its log, by its number and by which of its two digests does not fit, though every card folds as kept, and a log whose lines are as they were written is not named.
///
/// Scenario: `acme`, `beta`, `gamma` and `delta`, which access does not list, hold the card 1 each, with two notes, the lines 1 to 3. By hand, the words of `acme`'s line 2 are changed to other words; those of `beta`'s line 2 are blanked, and its salt with them, its digests left; and the digest that `gamma`'s line 3 carries of the line before it is changed to its own. The database is replayed.
///
/// Expected behavior:
/// - it answers 4 organisations, 4 cards and 12 lines, none newer, and no card that drifted;
/// - it names `acme`'s log and `beta`'s at the line 2, by the line's own digest, and `gamma`'s at the line 3, by the digest of the line before;
/// - it does not name `delta`'s.
#[tokio::test]
async fn a_line_that_was_changed_is_named_by_its_log_its_number_and_how() {
    let empty = three_organisations().await;
    for id in ["acme", "beta", "gamma", "delta"] {
        cards_of(&empty, &organisation(id), &[(1, 2)]).await;
    }
    empty
        .kept(
            r#"UPDATE events SET body = '{"text":"It was never said."}'
                WHERE org = 'acme' AND seq = 2;
            UPDATE events SET body = '{"text":""}', salt = decode(repeat('00', 16), 'hex')
                WHERE org = 'beta' AND seq = 2;
            UPDATE events SET prev = digest WHERE org = 'gamma' AND seq = 3"#,
        )
        .await
        .unwrap();

    let answer = replayed(&address(&empty)).await;
    empty.remove().await.unwrap();

    let expected = ReplayFound {
        broken: vec![
            broken("acme", 2, HowBroken::Digest),
            broken("beta", 2, HowBroken::Digest),
            broken("gamma", 3, HowBroken::Prev),
        ],
        ..found([4, 4, 12, 0], &[])
    };
    assert_eq!(answer.ok(), Some(expected));
}

/// A line that was taken away is found at the line after it, by that line's number, beside the card that it was about, which no longer folds as kept.
///
/// Scenario: `acme` and `beta` hold the card 1 each, with two notes, the lines 1 to 3; `acme`'s line 2 is taken out by hand; and the database is replayed.
///
/// Expected behavior:
/// - it answers 3 organisations, 2 cards and the 5 lines that are left, none newer, and names `acme`'s card 1 as drifted;
/// - it names `acme`'s log at the line 3, by its number, and no other.
#[tokio::test]
async fn a_line_that_was_taken_away_is_found_at_the_line_after_it() {
    let empty = three_organisations().await;
    for id in ["acme", "beta"] {
        cards_of(&empty, &organisation(id), &[(1, 2)]).await;
    }
    let taken = ByHand::Removed(2);
    empty.write_in(&organisation("acme"), taken).await.unwrap();

    let answer = replayed(&address(&empty)).await;
    empty.remove().await.unwrap();

    let expected = ReplayFound {
        broken: vec![broken("acme", 3, HowBroken::Number)],
        ..found([3, 2, 5, 0], &[("acme", card(1))])
    };
    assert_eq!(answer.ok(), Some(expected));
}

/// A head that is not the number of its log's last line is found, at the first number that only one of the two reaches: so is a line that was taken from the log's end, after which every line that is left holds.
///
/// Scenario: `acme`, `beta` and `gamma` hold the card 1 each, with two notes, the lines 1 to 3. By hand, `acme`'s line 3 is taken out, `beta`'s head is moved back to 1, and `gamma`'s forward to 5. The database is replayed.
///
/// Expected behavior:
/// - it answers 3 organisations, 3 cards and the 8 lines that are left, none newer, and names `acme`'s card 1, which lost its last line, as drifted;
/// - it names, each by its head, `acme`'s log at 3, `beta`'s at 2 and `gamma`'s at 4.
#[tokio::test]
async fn a_head_that_is_not_the_last_lines_number_is_found() {
    let empty = three_organisations().await;
    for id in ["acme", "beta", "gamma"] {
        cards_of(&empty, &organisation(id), &[(1, 2)]).await;
    }
    let taken = ByHand::Removed(3);
    empty.write_in(&organisation("acme"), taken).await.unwrap();
    empty
        .kept(
            "UPDATE head SET seq = 1 WHERE org = 'beta';
            UPDATE head SET seq = 5 WHERE org = 'gamma'",
        )
        .await
        .unwrap();

    let answer = replayed(&address(&empty)).await;
    empty.remove().await.unwrap();

    let expected = ReplayFound {
        broken: vec![
            broken("acme", 3, HowBroken::Head),
            broken("beta", 2, HowBroken::Head),
            broken("gamma", 4, HowBroken::Head),
        ],
        ..found([3, 3, 8, 0], &[("acme", card(1))])
    };
    assert_eq!(answer.ok(), Some(expected));
}

/// A row that holds a value that no line has breaks the chain at its number, beside its name among the lines that do not read; and a log that holds a row whose number is none that a line has is not held to its chain, since the replay names that row already and a failure to read it would end the replay.
///
/// Scenario: `acme`, `beta` and `gamma` hold the card 1 each, with one note, the lines 1 and 2. By hand, `acme`'s line 2 is given the number 0, `beta`'s line 2 the policy 0, which is no policy's number, and the words of `gamma`'s line 2 are changed to other words. The database is replayed.
///
/// Expected behavior:
/// - it answers 3 organisations, `gamma`'s card alone as folded, and 6 lines, none newer, and no card that drifted;
/// - it names `acme`'s line 2 without a number, and `beta`'s with its own, among the lines that do not read;
/// - it names `beta`'s log at the line 2, as a row that is no line, and `gamma`'s there, by its digest, and does not name `acme`'s.
#[tokio::test]
async fn a_row_that_is_no_line_breaks_its_chain_where_it_has_a_number() {
    let empty = three_organisations().await;
    for id in ["acme", "beta", "gamma"] {
        cards_of(&empty, &organisation(id), &[(1, 1)]).await;
    }
    let other = r#"{"text":"It was never said."}"#.to_owned();
    for (id, row) in [
        ("acme", ByHand::Seq(2, 0)),
        ("beta", ByHand::Policy(2, 0)),
        ("gamma", ByHand::Payload(2, other)),
    ] {
        empty.write_in(&organisation(id), row).await.unwrap();
    }

    let answer = replayed(&address(&empty)).await;
    empty.remove().await.unwrap();

    let unread = |id, seq| UnreadLine {
        organisation: organisation(id),
        seq,
        card: Some(card(1)),
        kind: "note.added".to_owned(),
    };
    let expected = ReplayFound {
        broken: vec![
            broken("beta", 2, HowBroken::Unreadable),
            broken("gamma", 2, HowBroken::Digest),
        ],
        unread: vec![unread("acme", None), unread("beta", Seq::new(2))],
        ..found([3, 1, 6, 0], &[])
    };
    assert_eq!(answer.ok(), Some(expected));
}

/// A row whose number is none that a line has is named though this program does not know its kind or its shape, so that its log is not held to its chain, and the replay goes on to the next one, which is.
///
/// Scenario: `acme`, `beta` and `gamma` hold the card 1 each, with one note, the lines 1 and 2. By hand, `acme`'s line 2 is given a kind that this program does not know and the number 0, one below the first; `beta`'s line 2 a shape of its kind that this program does not know and the number 2^53, one past the greatest; and the words of `gamma`'s line 2 are changed to other words. The database is replayed.
///
/// Expected behavior:
/// - it answers 3 organisations, `gamma`'s card alone as folded, 6 lines, the other two cards as newer, and no card that drifted;
/// - it names `acme`'s row and `beta`'s among the lines that do not read, each by its card and its kind, without a number;
/// - it names `gamma`'s log at the line 2, by its digest, and no other.
#[tokio::test]
async fn a_newer_programs_row_of_no_lines_number_is_named_and_the_next_log_is_held_to_its_chain() {
    let empty = three_organisations().await;
    for id in ["acme", "beta", "gamma"] {
        cards_of(&empty, &organisation(id), &[(1, 1)]).await;
    }
    empty
        .kept(
            r#"UPDATE events SET seq = 0, kind = 'card.weighed' WHERE org = 'acme' AND seq = 2;
            UPDATE events SET seq = 9007199254740992, v = 99 WHERE org = 'beta' AND seq = 2;
            UPDATE events SET body = '{"text":"It was never said."}'
                WHERE org = 'gamma' AND seq = 2"#,
        )
        .await
        .unwrap();

    let answer = replayed(&address(&empty)).await;
    empty.remove().await.unwrap();

    let unnumbered = |id, kind: &str| UnreadLine {
        organisation: organisation(id),
        seq: None,
        card: Some(card(1)),
        kind: kind.to_owned(),
    };
    let expected = ReplayFound {
        broken: vec![broken("gamma", 2, HowBroken::Digest)],
        unread: vec![
            unnumbered("acme", "card.weighed"),
            unnumbered("beta", "note.added"),
        ],
        ..found([3, 1, 6, 2], &[])
    };
    assert_eq!(answer.ok(), Some(expected));
}
