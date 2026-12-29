// SPDX-License-Identifier: Apache-2.0
//! The feed read page after page: each after the line that the end of the page before says, together the log read whole, and no request paging through more of it than one may.

use board_ports::suite::created_on;
use wire::access::Role;
use wire::log::Event;

use super::{BOARDS, OTHER, WRITER, gone, listing, log, note, on_main, on_page, read, told};
use crate::given::{board, card, kept};

/// The feed read a page at a time is the log read whole, each line once and in its order, 500 at most in a page, however many lines its reader may not see stand between.
///
/// Scenario: a log holds 1300 lines: 400 of a card on `main`, 600 of one on `other`, and 300 of another on `main`. An engineer of every board, and a person who is an engineer on `main` alone, each read the feed from its start, each page after the line that the end of the page before says, until a page says that the log held no more.
///
/// Expected behavior:
/// - the engineer's pages hold 500, 500 and 300 items, and together the log as a follower reads it whole;
/// - the person's hold 500 and 200, and together the log's lines of the two cards on `main`;
/// - each page but the last ends for its limit.
#[tokio::test]
async fn the_feed_read_in_pages_is_the_log_read_whole() {
    let empty = kept(&BOARDS).await;
    let store = empty.store();
    for (n, on, number, notes) in [
        (1, "main", 1, 399),
        (2, "other", 1, 599),
        (3, "main", 2, 299),
    ] {
        let notes: Vec<Event> = (0..notes).map(|n| note(&format!("The step {n}"))).collect();
        created_on(&store, &board(on), card(n), number, &notes).await;
    }
    let judging = listing(&[WRITER]);
    let on_main = on_main();
    let mut whole = log(&store).await;
    let mut all = Vec::new();
    for caller in [on_page(WRITER, Role::Engineer), on_page(OTHER, Role::Guest)] {
        let (mut pages, mut items, mut after) = (Vec::new(), Vec::new(), None);
        loop {
            let page = read(&store, (&on_main, &judging), &caller, after, None);
            let page = page.await.unwrap();
            let (seqs, why) = told(&page);
            let closed = why == "closed";
            pages.push((seqs.len(), why.to_owned()));
            after = gone(&page);
            items.extend_from_slice(&page[..seqs.len()]);
            if closed {
                break;
            }
        }
        all.push((pages, items));
    }
    empty.remove().await.unwrap();

    let page = |items: usize, why: &str| (items, why.to_owned());
    assert_eq!(
        all[0].0,
        [page(500, "limit"), page(500, "limit"), page(300, "closed")]
    );
    assert_eq!(all[1].0, [page(500, "limit"), page(200, "closed")]);
    assert_eq!(whole.len(), 1300);
    assert_eq!(all[0].1, whole);
    whole.drain(400..1000);
    assert_eq!(all[1].1, whole);
}

/// The log of the organisation `test` whose first line is on `main` and whose others, but the last, are 5,100 on `other`: copies of its second line, whose digests nobody checks here.
const LONG: &str = r"
    UPDATE events SET seq = 5102, prev = digest WHERE org = 'test' AND seq = 3;
    INSERT INTO events
        (org, seq, card, revision, at, actor, via, kind, v, body, policy, cause, board, prev, digest, salt)
    SELECT org, seq + n, card, revision + n, at, actor, via, kind, v, body, policy, cause, board, prev, digest, salt
    FROM events, generate_series(1, 5099) AS n WHERE org = 'test' AND seq = 2;
    UPDATE head SET seq = 5102 WHERE org = 'test'
";

/// One request pages through 5,000 lines at most, beside the cards that it folds to judge private words, whatever it finds, and says how far it read, so that a reader of few lines goes on from there and is shown or passed over no line twice.
///
/// Scenario: a log holds a line on `main`, 5,100 on `other` and one on `main` again. A person who is an engineer on `main` alone reads the feed from its start, then after the line that the end says, and then so again; and asks for the lines of the card on `other`.
///
/// Expected behavior:
/// - the first page holds the first line, and ends for its limit after the line 5,000;
/// - the second holds the last line, and ends after it, since the log holds no more;
/// - the third holds none, and ends after the same line;
/// - the card on `other` is answered as one that is not there, by the end alone, after the log's last line.
#[tokio::test]
async fn a_request_reads_so_many_lines_at_most_and_says_how_far_it_read() {
    let empty = kept(&BOARDS).await;
    let store = empty.store();
    for (n, on, number) in [(1, "main", 1), (2, "other", 1), (3, "main", 2)] {
        created_on(&store, &board(on), card(n), number, &[]).await;
    }
    empty.kept(LONG).await.unwrap();
    let judging = listing(&[WRITER]);
    let on_main = on_main();
    let by = (&on_main, &judging);
    let reader = on_page(OTHER, Role::Guest);

    let mut pages = Vec::new();
    let mut after = None;
    for _ in 0..3 {
        let page = read(&store, by, &reader, after, None).await.unwrap();
        after = gone(&page);
        pages.push(page);
    }
    let hidden = read(&store, by, &reader, None, Some(card(2))).await;
    pages.push(hidden.unwrap());
    empty.remove().await.unwrap();

    let read: Vec<_> = pages.iter().map(|page| (told(page), gone(page))).collect();
    assert_eq!(
        read,
        [
            ((vec![1], "limit"), Some(5000)),
            ((vec![5102], "closed"), Some(5102)),
            ((vec![], "closed"), Some(5102)),
            ((vec![], "closed"), Some(5102)),
        ]
    );
}
