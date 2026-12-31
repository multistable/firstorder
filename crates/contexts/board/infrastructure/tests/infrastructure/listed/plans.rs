// SPDX-License-Identifier: Apache-2.0
//! By which index each of the two statements of a list of cards is read, over an organisation of ten thousand cards beside another of as many, under the row rule: the text of each is read from its description, which the crate is built from.

use firstorder_board_infrastructure::testing::Empty;
use sqlx::AssertSqlSafe;
use uuid::Uuid;

/// Ten thousand cards in each of two organisations, `test`, which the store is bound to, and `beta`: on five boards, in six roles, of three types and none, of forty-one owners, forty-three reporters and as many who hold one, a tag on one in ninety-seven, and one in thirteen of them closed.
const CARDS: &str = r#"INSERT INTO boards (org, id, next_number)
    SELECT org, 'b' || n, 10001 FROM unnest(ARRAY['test', 'beta']) org, generate_series(0, 4) n;
INSERT INTO cards (org, id, board, number, revision, created, title, type, role, since, holder,
    owner, reporter, engineer, tags, open)
SELECT org, md5(org || n)::uuid, 'b' || n % 5, n, 3, n * 3, '"A card"',
    (ARRAY['"bug"', '"feature"', '"question"', NULL])[1 + n % 4],
    (ARRAY['"intake"', '"waiting_for_yes"', '"waiting_to_start"', '"working"', '"needs_person"',
        '"landing"'])[1 + n % 11 % 6],
    timestamptz '2027-01-01' + n * interval '1 minute',
    CASE n % 3 WHEN 0 THEN '{"who":"program"}' WHEN 1 THEN '{"who":"no_one"}'
        ELSE '{"who":"person","actor":"' || lpad((n % 43)::text, 8, '0')
            || '-0000-0000-0000-000000000000"}' END,
    (lpad((n % 41)::text, 8, '0') || '-0000-0000-0000-000000000000')::uuid,
    (lpad((n % 43)::text, 8, '0') || '-0000-0000-0000-000000000000')::uuid,
    NULL, CASE n % 97 WHEN 0 THEN ARRAY['rare'] ELSE ARRAY[]::text[] END, n % 13 <> 0
FROM unnest(ARRAY['test', 'beta']) org, generate_series(1, 10000) n;
ANALYZE cards;"#;

/// The first person of the cards' owners, reporters and holders.
const FIRST: Uuid = Uuid::from_u128(1 << 96);

/// What a list is asked for: the values of its statements' parameters after the organisation.
#[derive(Clone, Copy)]
struct Asked {
    /// The boards that its reader reads whole.
    whole: &'static [&'static str],
    /// The boards of which they read what they reported, and what they own.
    theirs: &'static [&'static str],
    /// The board that it is narrowed to.
    board: Option<&'static str>,
    /// The owner that it is narrowed to.
    owner: Option<Uuid>,
    /// The holder that it is narrowed to, as the text of its JSON.
    holder: Option<&'static str>,
    /// The tag that it is narrowed to.
    tag: Option<&'static str>,
    /// The type that it is narrowed to, as the text of its JSON.
    card_type: Option<&'static str>,
    /// The role that its page is narrowed to, as the text of its JSON.
    role: Option<&'static str>,
    /// The number of the line that created the last card of the page before.
    after: Option<i64>,
}

/// A list of nothing, by a reader of none of the boards.
const NOTHING: Asked = Asked {
    whole: &[],
    theirs: &[],
    board: None,
    owner: None,
    holder: None,
    tag: None,
    card_type: None,
    role: None,
    after: None,
};

/// The whole list, by a reader of every board.
const EVERY: Asked = Asked {
    whole: &["b0", "b1", "b2", "b3", "b4"],
    ..NOTHING
};

/// Returns the two statements of a list that begin with `opening`, its counts' and its page's, each as its description holds it.
pub(super) fn statements(opening: &str) -> [String; 2] {
    let mut found = Vec::new();
    for file in std::fs::read_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/.sqlx")).unwrap() {
        let text = std::fs::read_to_string(file.unwrap().path()).unwrap();
        let description: serde_json::Value = serde_json::from_str(&text).unwrap();
        let statement = description["query"].as_str().unwrap().to_owned();
        if statement.starts_with(opening) {
            found.push(statement);
        }
    }
    found.sort_by_key(|statement| !statement.contains("count(*)"));
    found.try_into().unwrap()
}

/// Returns the lines of the plan of each of `statements`, the counts' and the page's of a hundred cards and one, for what `asked` says, as the database role of the callers has it in the organisation `test`.
async fn plans(empty: &Empty, statements: &[String; 2], asked: Asked) -> [Vec<String>; 2] {
    let mut read = Vec::new();
    for statement in statements {
        let explained = AssertSqlSafe(format!("EXPLAIN (COSTS OFF) {statement}"));
        let mut plan = sqlx::query_scalar::<_, String>(explained)
            .bind("test")
            .bind(asked.whole)
            .bind(asked.theirs)
            .bind(asked.theirs)
            .bind(FIRST)
            .bind(asked.board)
            .bind(asked.owner)
            .bind(asked.holder)
            .bind(asked.tag)
            .bind(asked.card_type);
        if !statement.contains("count(*)") {
            plan = plan.bind(asked.role).bind(asked.after).bind(101_i64);
        }
        let mut unit = empty.bound().begin().await.unwrap();
        read.push(plan.fetch_all(unit.connection()).await.unwrap());
    }
    read.try_into().unwrap()
}

/// Returns what `plan` does with the cards, in its order: each index that it reads them by, `the table` where it reads every row, and `a sort` where it puts them in the order of the list itself.
fn read_by(plan: &[String]) -> Vec<&'static str> {
    let named = [
        ("cards_board_number_key", NUMBERS),
        ("cards_listed_by_column", "cards_listed_by_column"),
        ("cards_listed_by_owner", "cards_listed_by_owner"),
        ("cards_listed_by_holder", "cards_listed_by_holder"),
        ("cards_listed", "cards_listed"),
        ("cards_asking", "cards_asking"),
        ("Seq Scan", "the table"),
        ("Sort Key: cards.created", "a sort"),
    ];
    let of = |line: &String| named.iter().find(|(text, _)| line.contains(text));
    plan.iter().filter_map(of).map(|(_, name)| *name).collect()
}

/// The index by which a board's cards are read by their numbers, which no list has made.
const NUMBERS: &str = "cards_board_number_key";

/// Each list whose plans the test reads: what it is, what it is asked for, what its page is read by, and what its counts are.
const CASES: [(&str, Asked, &[&str], &[&str]); 10] = [
    ("whole", EVERY, &["cards_listed"], &[NUMBERS]),
    (
        "after a card",
        Asked {
            after: Some(9_000),
            ..EVERY
        },
        &["cards_listed"],
        &[NUMBERS],
    ),
    (
        "a board",
        Asked {
            board: Some("b1"),
            ..EVERY
        },
        &["cards_listed"],
        &[NUMBERS],
    ),
    (
        "a role",
        Asked {
            role: Some("\"working\""),
            ..EVERY
        },
        &["cards_listed"],
        &[NUMBERS],
    ),
    (
        "a board and a role",
        Asked {
            board: Some("b1"),
            role: Some("\"working\""),
            ..EVERY
        },
        &["a sort", "cards_listed_by_column"],
        &[NUMBERS],
    ),
    (
        "an owner",
        Asked {
            owner: Some(FIRST),
            ..EVERY
        },
        &["a sort", "cards_listed_by_owner"],
        &["cards_listed_by_owner"],
    ),
    (
        "a holder",
        Asked {
            holder: Some("{\"who\":\"person\",\"actor\":\"00000001-0000-0000-0000-000000000000\"}"),
            ..EVERY
        },
        &["a sort", "cards_listed_by_holder"],
        &["cards_listed_by_holder"],
    ),
    (
        "a tag",
        Asked {
            tag: Some("rare"),
            ..EVERY
        },
        &["a sort", NUMBERS],
        &[NUMBERS],
    ),
    (
        "a type",
        Asked {
            card_type: Some("\"bug\""),
            ..EVERY
        },
        &["cards_listed"],
        &[NUMBERS],
    ),
    (
        "a guest's own",
        Asked {
            theirs: EVERY.whole,
            ..NOTHING
        },
        &["a sort", NUMBERS, "cards_listed_by_owner"],
        &[NUMBERS, "cards_listed_by_owner"],
    ),
];

/// Each statement of a list of an organisation of ten thousand cards is read by an index, whichever filter narrows it, by a reader of whole boards and by one of their own cards alone: none reads the rows of another organisation, and a page that no filter makes small is read in the order of the list and ends at its last card.
///
/// Scenario: two organisations each keep ten thousand cards, and the callers' database role, bound to one of them, is asked for the plan of each statement of its list: whole; after a card; narrowed by a board, by a role, by both, by an owner, by a person who holds, by a tag and by a type; and for one who reads of each board what they reported and what they own.
///
/// Expected behavior:
/// - none reads the whole table;
/// - the page of the whole list, of the list after a card, of a board, of a role and of a type is read along the index of the organisation's cards, with no sort;
/// - the page of a board's column, of an owner and of a holder is read by the index of each, and the few cards that it gives are sorted;
/// - the page of a tag and of a guest is read by the boards, the guest's by the owner too, and sorted;
/// - the counts of an owner and of a holder are read by the index of each, and every other by the boards.
#[tokio::test]
async fn a_page_of_a_long_list_is_read_along_an_index_whichever_filter_narrows_it() {
    let empty = Empty::create().await.unwrap();
    empty.kept(CARDS).await.unwrap();
    let statements = statements("WITH narrowed AS");
    let mut met = Vec::new();
    for (_, asked, ..) in CASES {
        met.push(plans(&empty, &statements, asked).await);
    }
    empty.remove().await.unwrap();

    for ([counts, page], (name, _, page_by, counts_by)) in met.iter().zip(CASES) {
        assert_eq!(read_by(page), page_by, "{name}: {page:#?}");
        assert_eq!(read_by(counts), counts_by, "{name}: {counts:#?}");
    }
}
