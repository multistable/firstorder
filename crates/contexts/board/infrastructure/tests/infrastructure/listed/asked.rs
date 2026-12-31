// SPDX-License-Identifier: Apache-2.0
//! The list of asks on Postgres, held to each clause of its port's suite that lists them, as the callers' database role; and what only Postgres shows of it: that an ask's words are in its line and never in its card's row, that an ask whose time microseconds do not count is in no list, that a page and the log's last line beside it are read in one snapshot, that a run of the migrations tells which asks wait on the cards that a release before kept, and tells them again of those that hold an act which may have settled one, and by which index a list is read where few of many cards hold an ask.

use std::collections::BTreeSet;
use std::num::NonZeroU16;

use board_ports::suite::{self, ByHand, Stores, board, card, created, organisation};
use board_ports::{Fed, Line, ListReader, ListedAsks, Replay, Store};
use firstorder_board_infrastructure::testing::Empty;
use firstorder_board_infrastructure::{PostgresStore, migrate};
use pg::TestDatabase;
use sqlx::AssertSqlSafe;
use uuid::Uuid;
use wire::Sample;
use wire::board::{
    ActorId, Addressee, AskId, AskKind, AskPut, CardAccepted, CardDeclined, CardMoved, CheckSet,
    CheckState, Grounds, Role, SIGNOFF, Seq, Subject,
};
use wire::log::Event;

use super::plans::statements;
use super::{created_to, rows};

/// The reporter of each card that these tests ask of, whom its asks wait for.
const READER: ActorId = ActorId::numbered(0xe1);

/// A person is listed each ask that waits for them on an open card that they read, and no other.
///
/// Scenario: the suite's clause of that name, on a fresh database of the board's shape.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn a_person_is_listed_the_asks_that_wait_for_them_and_no_other() {
    let empty = Empty::create().await.unwrap();
    suite::a_person_is_listed_the_asks_that_wait_for_them_and_no_other(&empty).await;
    empty.remove().await.unwrap();
}

/// A card's own list holds every ask of it that is not settled, whomever it waits for.
///
/// Scenario: the suite's clause of that name, on a fresh database of the board's shape.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn a_cards_asks_are_listed_whomever_they_wait_for() {
    let empty = Empty::create().await.unwrap();
    suite::a_cards_asks_are_listed_whomever_they_wait_for(&empty).await;
    empty.remove().await.unwrap();
}

/// A list of asks is read a page at a time, the one put first first.
///
/// Scenario: the suite's clause of that name, on a fresh database of the board's shape.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn asks_are_listed_by_when_each_was_put_a_page_at_a_time() {
    let empty = Empty::create().await.unwrap();
    suite::asks_are_listed_by_when_each_was_put_a_page_at_a_time(&empty).await;
    empty.remove().await.unwrap();
}

/// Returns the ask `n` for the reporter of the card 1, as it is put.
fn put(n: u128) -> AskPut {
    AskPut {
        ask: AskId::numbered(n),
        to: Addressee::Reporter.into(),
        ..AskPut::sample()
    }
}

/// Puts `asks` on the card 1, which `store` holds, by a line each in one unit.
async fn putting(store: &PostgresStore, asks: &[AskPut]) {
    let events = asks.iter().map(|ask| Event::AskPut(ask.clone()));
    writing(store, 1, events.collect()).await;
}

/// Writes `events` on the card `n`, which `store` holds, by a line each in one unit.
async fn writing(store: &PostgresStore, n: u8, events: Vec<Event>) {
    let lines: Vec<Line> = events
        .into_iter()
        .map(|event| Line {
            event,
            ..created(card(n), &board("main"), n.into())
        })
        .collect();
    let unit = store.begin().await.unwrap();
    let (unit, _) = store.lock(unit, card(n)).await.unwrap();
    let (unit, _) = store.now(unit).await.unwrap();
    let (unit, _) = store.append(unit, &lines).await.unwrap();
    store.finish(unit).await.unwrap();
}

/// Returns every ask of the card 1 that is not settled, as a reader of `main` is listed them.
async fn listed(store: &PostgresStore) -> ListedAsks {
    let reader = ListReader {
        actor: READER,
        whole: vec![board("main")],
        reported: Vec::new(),
        owned: Vec::new(),
    };
    let page = store.asks(&reader, Some(card(1)), None, NonZeroU16::MAX);
    page.await.unwrap()
}

/// Returns each ask of `page` that this program reads, as its line says that it was put, with the line's number.
fn puts(page: ListedAsks) -> Vec<(u64, AskPut)> {
    let mut puts = Vec::new();
    for ask in page.asks {
        if let Fed::Line(entry) = ask.line {
            let seq = u64::from(entry.seq.get());
            if let Event::AskPut(put) = entry.event {
                puts.push((seq, put));
            }
        }
    }
    puts
}

/// What an ask says is read from its line each time that it is listed, and its card's row holds none of it: so words that are taken out of the line are in no list.
///
/// Scenario: an ask that offers options is put on the card 1. It is listed, and the card's row is read. Then, by hand, the payload of its line is given an empty question and no option, and the ask is listed again.
///
/// Expected behavior:
/// - the first list holds the ask as it was put;
/// - the card's row holds neither its question nor the text of any of its options;
/// - the second list holds the ask as its line now says it: with no question, and no option.
#[tokio::test]
async fn an_asks_words_are_read_from_its_line_and_never_from_its_cards_row() {
    let empty = Empty::create().await.unwrap();
    let store = empty.store();
    created_to(&store, 1).await;
    let whole = put(1);
    putting(&store, std::slice::from_ref(&whole)).await;

    let before = puts(listed(&store).await);
    let row = rows(&empty).await.concat();
    let blanked = AskPut {
        question: String::new(),
        options: Vec::new(),
        recommend: None,
        default: None,
        ..whole.clone()
    };
    let payload = serde_json::to_string(&blanked).unwrap();
    empty.write_by_hand(ByHand::Payload(2, payload)).await;
    let after = puts(listed(&store).await);
    empty.remove().await.unwrap();

    let options = whole.options.iter().map(|option| &option.text);
    let words: Vec<&String> = options.chain([&whole.question]).collect();
    assert!(words.len() > 1 && words.iter().all(|words| !words.is_empty()));
    for words in words {
        assert!(!row.contains(words.as_str()), "{words}: {row}");
    }
    assert_eq!(before, [(2, whole)]);
    assert_eq!(after, [(2, blanked)]);
}

/// An ask whose line has a time that microseconds do not count is in no list and in no count, and fails none.
///
/// Scenario: two asks are put on the card 1 by the lines 2 and 3, and by hand the line 2 is moved to such a time. The card's asks are listed.
///
/// Expected behavior:
/// - the list holds the ask of the line 3 alone, and says that it holds one, on `main`.
#[tokio::test]
async fn an_ask_put_past_what_microseconds_count_is_in_no_list() {
    let empty = Empty::create().await.unwrap();
    let store = empty.store();
    created_to(&store, 1).await;
    putting(&store, &[put(1), put(2)]).await;
    empty.write_by_hand(ByHand::Far(2)).await;

    let page = listed(&store).await;
    empty.remove().await.unwrap();

    assert_eq!((page.total, &page.boards), (1, &[board("main")].into()));
    assert_eq!(puts(page), [(3, put(2))]);
}

/// A page of asks, how many there are and the log's last line are read in one snapshot, so that whoever follows the feed from that line passes over no ask that the page did not hold.
///
/// Scenario: an ask is put on the card 1 by the line 2. A second session locks the table of the logs' heads whole, and the card's asks are listed: the list reads the asks and their lines, then waits for the head. Once it waits, the session keeps a second ask by the line 3, as a unit would, with the card's row and the head, and lets the table go. The asks are then listed again.
///
/// Expected behavior:
/// - the first list holds the one ask, one in all, and says that the log's last line is the line 2, as they stood when it began to read;
/// - the second holds both, two in all, and says that it is the line 3.
#[tokio::test]
async fn a_page_of_asks_and_its_place_are_read_in_one_snapshot() {
    let empty = Empty::create().await.unwrap();
    let store = empty.store();
    created_to(&store, 1).await;
    putting(&store, &[put(1)]).await;
    let mut holding = empty.database().begin().await.unwrap();
    sqlx::raw_sql("LOCK TABLE head IN ACCESS EXCLUSIVE MODE")
        .execute(holding.connection())
        .await
        .unwrap();
    let keep = async {
        empty.waiting().await;
        sqlx::raw_sql(
            r#"INSERT INTO events (org, seq, card, revision, board, at, actor, via, kind, v, body, policy, cause, prev, digest, salt)
            SELECT org, 3, card, 3, board, at, actor, via, kind, v, body, policy, cause, digest, digest, salt FROM events
            WHERE org = 'test' AND seq = 2;
            UPDATE cards SET revision = 3, asks = replace(asks, '}]', '},{"line":3,"for":[]}]')
            WHERE org = 'test';
            UPDATE head SET seq = 3 WHERE org = 'test';"#,
        )
        .execute(holding.connection())
        .await
        .unwrap();
        holding.finish().await.unwrap();
    };

    let (beside, ()) = tokio::join!(listed(&store), keep);
    let after = listed(&store).await;
    empty.remove().await.unwrap();

    let said = |page: ListedAsks| {
        let (total, head) = (page.total, page.head);
        let lines: Vec<u64> = puts(page).into_iter().map(|(line, _)| line).collect();
        (lines, total, head)
    };
    assert_eq!(said(beside), (vec![2], 1, Seq::new(2)));
    assert_eq!(said(after), (vec![2, 3], 2, Seq::new(3)));
}

/// A run of the board's migrations tells which asks wait on each card that a release before kept, whose row it had written already but for them, of every organisation, and a replay of each finds the asks as the card's lines say.
///
/// Scenario: the cards 1 and 2 are created on `main` in the organisation of the tests, and two asks are put on the card 1; in `beta` the same two are created, and one ask is put on its card 1; and each card's row is read. The database is then brought back to the shape before the asks: their column is dropped, and its migration is taken out of the history. The board's migrations are run, each card's row is read again, and each organisation's log is replayed. Then the asks are taken out of every row by hand, and each is replayed again.
///
/// Expected behavior:
/// - the run ends well, and each row is as it was: `beta`'s card 1 with its one ask, that of the tests with both, and each card 2 with none;
/// - each organisation's first replay finds no drift, and its second names its card 1, and not its card 2.
#[tokio::test]
async fn a_run_of_the_migrations_tells_which_asks_wait_on_the_cards_kept_before() {
    let empty = Empty::create().await.unwrap();
    let stores = [empty.store_of(&organisation("beta")), empty.store()];
    for (store, asks) in stores.iter().zip([&[put(1)][..], &[put(1), put(2)]]) {
        created_to(store, 2).await;
        putting(store, asks).await;
    }
    let before = rows(&empty).await;
    empty
        .kept("ALTER TABLE cards DROP COLUMN asks")
        .await
        .unwrap();
    empty.take_out_the_migration(16).await.unwrap();

    let ran = migrate(empty.database(), TestDatabase::ROLES).await;
    let after = rows(&empty).await;
    let mut replays = Vec::new();
    for store in &stores {
        replays.push(store.replay().await.unwrap());
    }
    empty.kept("UPDATE cards SET asks = '[]'").await.unwrap();
    for store in &stores {
        replays.push(store.replay().await.unwrap());
    }
    empty.remove().await.unwrap();

    assert_eq!(ran, Ok(()));
    assert_eq!(after, before);
    let asks = |row: &String| {
        let row: serde_json::Value = serde_json::from_str(row).unwrap();
        let asks = row["asks"].as_str().unwrap();
        let asks: serde_json::Value = serde_json::from_str(asks).unwrap();
        asks.as_array().unwrap().len()
    };
    assert_eq!(after.iter().map(asks).collect::<Vec<_>>(), [1, 0, 2, 0]);
    let replayed = |lines, drifted: &[_]| Replay {
        cards: 2,
        newer: 0,
        lines,
        drifted: drifted.to_vec(),
        unread: Vec::new(),
    };
    let moved = [card(1)];
    assert_eq!(
        replays,
        [
            replayed(3, &[]),
            replayed(4, &[]),
            replayed(3, &moved),
            replayed(4, &moved),
        ]
    );
}

/// Returns the line of each ask that waits by `row`, a card's as the text of its JSON.
fn waiting(row: &str) -> Vec<u64> {
    let row: serde_json::Value = serde_json::from_str(row).unwrap();
    let asks: serde_json::Value = serde_json::from_str(row["asks"].as_str().unwrap()).unwrap();
    let asks = asks.as_array().unwrap().iter();
    asks.map(|ask| ask["line"].as_u64().unwrap()).collect()
}

/// A run of the board's migrations tells again which asks wait on each card that holds an act which may have settled one, in every organisation, and leaves none of their rows without its asks; and it leaves the row of a card that holds no such act as it was.
///
/// Scenario: in the organisation of the tests and in `beta`, the cards 1 to 5 are created on `main`, and an ask of an acceptance and one of a sign-off are put on each, by the lines 6 to 15. The card 1 is then accepted, the card 2 declined, the card 3 moved into waiting to start by a person, and the card 4's check `signoff` passed, and each card's row is read. By hand, each row is given back the asks that it held before those acts, as a release leaves them for which no act settles an ask; that of the card 5 is given another, by the line 99; and the migration that has them told again is taken out of the history. Each organisation's log is replayed, the board's migrations are run, each row is read again, and each log is replayed again.
///
/// Expected behavior:
/// - of the first rows, those of the cards 1, 2 and 3 say that the ask of a sign-off waits alone, that of the card 4 that the one of an acceptance does, and that of the card 5 that both do;
/// - each organisation's first replay names its five cards;
/// - the run ends well, and after it the row of each card is as it was first read, but that of the card 5, which says what was written by hand;
/// - each organisation's second replay names the card 5 alone.
#[tokio::test]
async fn a_run_of_the_migrations_tells_again_which_asks_wait_where_an_act_may_have_settled_one() {
    let empty = Empty::create().await.unwrap();
    let stores = [empty.store_of(&organisation("beta")), empty.store()];
    for store in &stores {
        created_to(store, 5).await;
        for n in 1..=5 {
            let asks = [(1, AskKind::Acceptance), (2, AskKind::Signoff)].map(|(ask, kind)| {
                Event::AskPut(AskPut {
                    kind: kind.into(),
                    ..put(ask)
                })
            });
            writing(store, n, asks.into()).await;
        }
    }
    let kept = "CREATE TABLE before AS SELECT org, id, asks FROM cards";
    empty.kept(kept).await.unwrap();
    let acts = [
        Event::CardAccepted(CardAccepted::sample()),
        Event::CardDeclined(CardDeclined::sample()),
        Event::CardMoved(CardMoved {
            from: Role::Intake.into(),
            to: Role::WaitingToStart.into(),
            grounds: Grounds::Own,
        }),
        Event::CheckSet(CheckSet {
            check: SIGNOFF.parse().unwrap(),
            subject: Subject::Card.into(),
            state: CheckState::Passed.into(),
            ..CheckSet::sample()
        }),
    ];
    for store in &stores {
        for (n, act) in (1..).zip(&acts) {
            writing(store, n, vec![act.clone()]).await;
        }
    }
    let first = rows(&empty).await;
    let older = r#"UPDATE cards SET asks = before.asks FROM before
            WHERE before.org = cards.org AND before.id = cards.id;
        UPDATE cards SET asks = '[{"line":99,"for":[]}]' WHERE number = 5;
        DROP TABLE before"#;
    empty.kept(older).await.unwrap();
    empty.take_out_the_migration(18).await.unwrap();

    let mut drifted = Vec::new();
    for store in &stores {
        drifted.push(store.replay().await.unwrap().drifted);
    }
    let ran = migrate(empty.database(), TestDatabase::ROLES).await;
    let after = rows(&empty).await;
    for store in &stores {
        drifted.push(store.replay().await.unwrap().drifted);
    }
    empty.remove().await.unwrap();

    let told = |last: &[u64]| {
        let one = [vec![7], vec![9], vec![11], vec![12], last.to_vec()];
        [one.clone(), one].concat()
    };
    let lines = |rows: &[String]| rows.iter().map(|row| waiting(row)).collect::<Vec<_>>();
    assert_eq!((ran, lines(&first)), (Ok(()), told(&[14, 15])));
    for filled in [0..4, 5..9] {
        assert_eq!(after[filled.clone()], first[filled]);
    }
    assert_eq!(lines(&after), told(&[99]));
    let (every, one): (Vec<_>, _) = ((1..=5).map(card).collect(), vec![card(5)]);
    assert_eq!(drifted, [every.clone(), every, one.clone(), one]);
}

/// Ten thousand open cards in each of two organisations, `test`, which the store is bound to, and `beta`: on five boards, a line each, of forty-one owners and forty-three reporters; one card in twenty holds an ask, five hundred in each, put by the card's own line, for one of five people.
const ASKING: &str = r#"INSERT INTO boards (org, id, next_number)
    SELECT org, 'b' || n, 10001 FROM unnest(ARRAY['test', 'beta']) org, generate_series(0, 4) n;
INSERT INTO cards (org, id, board, number, revision, created, title, role, since, holder,
    owner, reporter, tags, open, asks)
SELECT org, md5(org || n)::uuid, 'b' || n % 5, n, 1, n, '"A card"', '"working"',
    timestamptz '2027-01-01' + n * interval '1 minute', '{"who":"program"}',
    (lpad((n % 41)::text, 8, '0') || '-0000-0000-0000-000000000000')::uuid,
    (lpad((n % 43)::text, 8, '0') || '-0000-0000-0000-000000000000')::uuid,
    ARRAY[]::text[], true,
    CASE n % 20 WHEN 0 THEN '[{"line":' || n || ',"for":["' || lpad((n / 20 % 5)::text, 8, '0')
        || '-0000-0000-0000-000000000000"]}]' ELSE '[]' END
FROM unnest(ARRAY['test', 'beta']) org, generate_series(1, 10000) n;
INSERT INTO events (org, seq, card, revision, at, actor, via, kind, v, body, policy, prev, digest,
    salt)
SELECT org, n, md5(org || n)::uuid, 1, timestamptz '2027-01-01' + n * interval '1 minute',
    '00000000-0000-0000-0000-000000000001', 'laptop', 'ask.put', 1, '{}', 1,
    CASE n WHEN 1 THEN NULL ELSE sha256('') END, sha256(''), decode(md5(''), 'hex')
FROM unnest(ARRAY['test', 'beta']) org, generate_series(1, 10000) n;
ANALYZE cards, events;"#;

/// The first person whom asks wait for, who owns and reported some of the cards too.
const FIRST: Uuid = Uuid::from_u128(1 << 96);

/// Every board of the cards.
const BOARDS: &[&str] = &["b0", "b1", "b2", "b3", "b4"];

/// What a list is asked for: the boards that its reader reads whole, those of which they read what they reported and what they own, the card that it is narrowed to, and the line that put the last ask of the page before.
type Asked = (
    &'static [&'static str],
    &'static [&'static str],
    Option<Uuid>,
    Option<i64>,
);

/// Returns what each of `statements`, the total's and the page's of a hundred asks and one, reads for what `asked` says, as the database role of the callers has it in the organisation `test`: each index, by its name, and each table that is read whole.
async fn read_by(
    empty: &Empty,
    statements: &[String; 2],
    (whole, theirs, card, after): Asked,
) -> [BTreeSet<String>; 2] {
    let mut met = Vec::new();
    for statement in statements {
        let explained = AssertSqlSafe(format!("EXPLAIN (COSTS OFF) {statement}"));
        let mut plan = sqlx::query_scalar::<_, String>(explained)
            .bind("test")
            .bind(whole)
            .bind(theirs)
            .bind(theirs)
            .bind(FIRST)
            .bind(card);
        if !statement.contains("count(*)") {
            plan = plan.bind(after).bind(101_i64);
        }
        let mut unit = empty.bound().begin().await.unwrap();
        let lines = plan.fetch_all(unit.connection()).await.unwrap();
        met.push(lines.iter().filter_map(|line| scanned(line)).collect());
    }
    met.try_into().unwrap()
}

/// Returns what `line`, one of a plan, reads: the index of a scan of one, or the table, with `the whole of` before it, of a scan of every row; none where it reads neither.
fn scanned(line: &str) -> Option<String> {
    let first = |text: &str| text.split(' ').next().map(ToOwned::to_owned);
    if let Some((_, table)) = line.split_once("Seq Scan on ") {
        return first(table).map(|table| format!("the whole of {table}"));
    }
    let (_, index) = line
        .split_once("Scan using ")
        .or_else(|| line.split_once("Bitmap Index Scan on "))?;
    first(index)
}

/// The asks that wait for one person among ten thousand open cards, of which five hundred hold an ask, are found by the index of the cards that hold one, whatever their reader reads of each board and wherever the page begins; those of one card by the card's id; and the time of each by its line's number. None reads the whole of a table.
///
/// Scenario: two organisations each keep ten thousand open cards, one in twenty of which holds an ask, and a line of the log each. The callers' database role, bound to one of them, is asked for the plan of each statement of a list of asks, the total's and the page's: for a reader of every board; after an ask; for one who reads of each board what they reported and what they own; and for the asks of one card.
///
/// Expected behavior:
/// - the first three are read by the index of the cards that hold an ask and the log's own key, and nothing else, each statement alike;
/// - the last is read by the cards' own key and the log's.
#[tokio::test]
async fn the_asks_that_wait_are_found_by_the_few_cards_that_hold_one() {
    let empty = Empty::create().await.unwrap();
    empty.kept(ASKING).await.unwrap();
    let statements = statements("WITH waiting AS");
    let one = Uuid::from_u128(0x2020_2020);
    let cases: [(&str, Asked, &str); 4] = [
        ("whole", (BOARDS, &[], None, None), "cards_asking"),
        (
            "after an ask",
            (BOARDS, &[], None, Some(9_000)),
            "cards_asking",
        ),
        ("a guest's own", (&[], BOARDS, None, None), "cards_asking"),
        ("a card's", (BOARDS, &[], Some(one), None), "cards_pkey"),
    ];
    let mut met = Vec::new();
    for (_, asked, _) in cases {
        met.push(read_by(&empty, &statements, asked).await);
    }
    empty.remove().await.unwrap();

    for ([total, page], (name, _, index)) in met.iter().zip(cases) {
        let by = BTreeSet::from([index.to_owned(), "events_pkey".to_owned()]);
        assert_eq!(page, &by, "{name}: the page");
        assert_eq!(total, &by, "{name}: the total");
    }
}
