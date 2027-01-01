// SPDX-License-Identifier: Apache-2.0
//! The list of the open cards, as each caller is answered it: that it holds the cards that they read by their ids and no other, whatever they are granted and whether or not their boards are open, with the counts of those cards alone beside it; that a board which they may not read is answered as one that is not there; who is refused it; and how a page tells a card, says where the next begins, and ends by its bytes.

use board_infrastructure::PostgresStore;
use board_infrastructure::testing::Empty;
use board_ports::Line;
use board_ports::suite::created;
use firstorder_board_application::{CardsAsked, Judging, Sender, Store, list_cards};
use serde_json::{Value, json};
use wire::access::{At, Caller, Kind, Role, Surface, Turn};
use wire::board::{
    ActorId, Addressee, AskPut, CardCreated, CardFilter, CardId, CardsPage, Holder, Seq,
};
use wire::log::Event;
use wire::{Code, Refusal, Sample};

use crate::commit::code;
use crate::given::{self, Granted, ORGANISATION, board, card, judging, kept};

/// The person whose list the tests read, whom the policy does not list, so that it gives them a guest's role and nothing else.
pub(super) const READER: ActorId = ActorId::numbered(0xe021);

/// Somebody else.
pub(super) const ANOTHER: ActorId = ActorId::numbered(0xe022);

/// The callers of access's golden file of who reads a card: a role, or `-` for none, and where it is given, a line for each.
const READS: &str = include_str!("../../../../../access/domain/tests/domain/checks/reads.txt");

/// Returns [`READER`], themselves, on the page.
pub(super) const fn reader() -> Caller {
    Caller::Person {
        actor: READER,
        role: Role::Guest,
        surface: Surface::Page,
    }
}

/// Returns the line that creates the card `n` on `on`, numbered as its id, which [`ANOTHER`] reported and owns, which the program holds and which has no engineer, with what `more` changes of it.
pub(super) fn made(n: u8, on: &str, more: impl FnOnce(&mut CardCreated)) -> Line {
    let mut line = created(card(n), &board(on), n.into());
    if let Event::CardCreated(creation) = &mut line.event {
        creation.reporter = ANOTHER;
        creation.owner = Some(ANOTHER);
        creation.holder = Holder::Program.into();
        creation.engineer = None;
        more(creation);
    }
    line
}

/// Returns an ask put to the engineer of the card `n`.
fn asked_of_its_engineer(n: u8) -> Line {
    Line {
        event: Event::AskPut(AskPut {
            to: Addressee::Engineer.into(),
            ..AskPut::sample()
        }),
        ..made(n, "main", |_| {})
    }
}

/// Writes `lines`, each about a card of `on`, in one unit of `store`.
pub(super) async fn written(store: &PostgresStore, on: &str, lines: &[Line]) {
    let unit = store.begin().await.unwrap();
    let (mut unit, _) = store.lock_board(unit, &board(on)).await.unwrap();
    let mut cards: Vec<CardId> = lines.iter().filter_map(|line| line.card).collect();
    cards.dedup();
    for card in cards {
        unit = store.lock(unit, card).await.unwrap().0;
    }
    let (unit, _) = store.now(unit).await.unwrap();
    let (unit, _) = store.append(unit, lines).await.unwrap();
    store.finish(unit).await.unwrap();
}

/// Returns the page that `asked` names, as `caller` is answered it under `judging`, where `access` holds the grants.
async fn listed(
    store: &PostgresStore,
    (access, judging): (&Granted, &Judging),
    caller: &Caller,
    asked: &CardsAsked,
) -> Result<CardsPage, Box<Refusal>> {
    let sender = Sender {
        organisation: &ORGANISATION.parse().unwrap(),
        caller,
    };
    list_cards(store, access, judging, &sender, asked).await
}

/// Returns the ids of the cards that `page` lists, in its order.
fn ids(page: &CardsPage) -> Vec<CardId> {
    let page = serde_json::to_value(page).unwrap();
    let items = page["items"].as_array().unwrap();
    let id = |item: &Value| item["id"].as_str().unwrap().parse().unwrap();
    items.iter().map(id).collect()
}

/// Returns how many cards the columns of `page` count, all together.
fn counted(page: &CardsPage) -> u32 {
    page.columns.iter().map(|column| column.cards).sum()
}

/// Whether the boards of the tests' policy are open to the organisation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Boards {
    /// Each is.
    Open,
    /// None is.
    Closed,
}

/// Returns the tests' policy of `main` and `side`, which stand as `boards` says.
pub(super) fn standing(boards: Boards) -> Judging {
    let mut judging = judging(&["main", "side"]);
    for board in &mut judging.boards {
        board.open = boards == Boards::Open;
    }
    judging
}

/// Creates on `main` a card to which the reader is nobody, one that they reported, one that they own, one of which they are the engineer, one that they hold and one whose engineer they are and is asked something, as the cards 1 to 6, and on `side` one to which they are nobody and one that they reported, as the cards 7 and 8.
async fn every_relation(store: &PostgresStore) {
    let on_main = [
        made(1, "main", |_| {}),
        made(2, "main", |made| made.reporter = READER),
        made(3, "main", |made| made.owner = Some(READER)),
        made(4, "main", |made| made.engineer = Some(READER)),
        made(5, "main", |made| {
            made.holder = Holder::Person { actor: READER }.into();
        }),
        made(6, "main", |made| made.engineer = Some(READER)),
        asked_of_its_engineer(6),
    ];
    written(store, "main", &on_main).await;
    let on_side = [
        made(7, "side", |_| {}),
        made(8, "side", |made| made.reporter = READER),
    ];
    written(store, "side", &on_side).await;
}

/// Returns the list that the reader is answered, and the ids of the cards 8 to 1 that a read of each by its id answers them, on the grants and under the policy of `by`.
async fn both_ways(store: &PostgresStore, by: (&Granted, &Judging)) -> (CardsPage, Vec<CardId>) {
    let page = listed(store, by, &reader(), &CardsAsked::default()).await;
    let mut read = Vec::new();
    for n in (1..=8).rev() {
        let view = given::viewed(store, by, &card(n).to_string(), &reader()).await;
        read.extend(view.ok().map(|view| view.id));
    }
    (page.unwrap(), read)
}

/// A list never hides a card that a read of it by its id answers the same caller, and never tells of one that it does not, whoever they are; and it counts the cards that it lists and no other.
///
/// Scenario: two boards hold eight open cards, to which the reader is nobody, the reporter, the owner, the engineer, the holder and the addressee of an ask. The reader is given nothing, and then each role at each place that access's golden file of who reads a card names, 22 callers in all, whose board is `main` there and `side` is another. While both boards are open to the organisation, and while both are closed, each is answered the list, and each of the eight cards by its id.
///
/// Expected behavior:
/// - each list holds the cards that the reads by their ids gave, and no other, the newest first;
/// - its columns count as many cards as it lists, and its total is as many;
/// - over the 44 lists, a reader is listed all eight 11 times, and none seven times.
#[tokio::test]
async fn a_list_holds_exactly_the_cards_that_a_read_of_each_by_its_id_gives() {
    let empty = kept(&["main", "side"]).await;
    let store = empty.store();
    every_relation(&store).await;
    let callers: Vec<Vec<&str>> = READS
        .lines()
        .filter(|line| !line.starts_with('#'))
        .map(|line| line.split(' ').take(2).collect())
        .collect();

    let mut met = Vec::new();
    for caller in &callers {
        let access = Granted::default();
        let at = match caller[1] {
            "-" => None,
            "organisation" => Some(At::Organisation),
            "its_board" => Some(At::Board(board("main"))),
            "another_board" => Some(At::Board(board("side"))),
            place => panic!("the golden file names a place that this test does not know: {place}"),
        };
        if let Some(at) = at {
            access.give(READER, caller[0], at);
        }
        let (open, closed) = (standing(Boards::Open), standing(Boards::Closed));
        let (open, closed) = tokio::join!(
            both_ways(&store, (&access, &open)),
            both_ways(&store, (&access, &closed))
        );
        met.push((format!("{}, open", caller.join(" ")), open));
        met.push((format!("{}, closed", caller.join(" ")), closed));
    }
    empty.remove().await.unwrap();

    assert_eq!(met.len(), 44);
    let mut sizes = Vec::new();
    for (caller, (page, read)) in met {
        assert_eq!(ids(&page), read, "{caller}");
        let told = u32::try_from(read.len()).unwrap();
        assert_eq!(
            (counted(&page), page.page.total()),
            (told, told),
            "{caller}"
        );
        sizes.push(told);
    }
    let of = |size| sizes.iter().filter(|met| **met == size).count();
    assert_eq!((of(8), of(0)), (11, 7), "{sizes:?}");
}

/// A guest is listed the open cards that they reported and those that they own, and is told of no other, in no count and no sentence, though it stands on the same board.
///
/// Scenario: on `main`, open to the organisation, stand a card that the guest reported, one that they own and one of another's, the cards 1 to 3. They are listed the board; and again once the policy closes it, by its name and without it, and a board that the policy does not state, by a name and by a null character, which no text of the store holds.
///
/// Expected behavior:
/// - while it is open they are listed the cards 2 and 1, and counted two, in all and in intake;
/// - once it is closed they are listed nothing and counted nothing, with it named and without, in the very answer of a board that is not there.
#[tokio::test]
async fn a_guest_is_listed_the_cards_that_they_reported_or_own_and_told_of_no_other() {
    let empty = kept(&["main", "side"]).await;
    let store = empty.store();
    let lines = [
        made(1, "main", |made| made.reporter = READER),
        made(2, "main", |made| made.owner = Some(READER)),
        made(3, "main", |_| {}),
    ];
    written(&store, "main", &lines).await;
    let access = Granted::default();

    let every = CardsAsked::default();
    let on = |name| CardsAsked {
        filter: CardFilter {
            board: Some(board(name)),
            ..CardFilter::default()
        },
        ..CardsAsked::default()
    };
    let (open, closed) = (standing(Boards::Open), standing(Boards::Closed));
    let mut met = Vec::new();
    for (judging, asked) in [
        (&open, &every),
        (&closed, &every),
        (&closed, &on("main")),
        (&closed, &on("nowhere")),
        (&closed, &on("\0")),
    ] {
        met.push(listed(&store, (&access, judging), &reader(), asked).await);
    }
    empty.remove().await.unwrap();

    let met: Vec<CardsPage> = met.into_iter().map(Result::unwrap).collect();
    assert_eq!(ids(&met[0]), [card(2), card(1)]);
    assert_eq!((met[0].page.total(), counted(&met[0])), (2, 2));
    let none = json!({
        "items": [],
        "count": 0,
        "total": 0,
        "truncated": false,
        "guidance": "No open card that the caller may see is among those that were asked for.",
        "columns": [],
    });
    for page in &met[1..] {
        assert_eq!(serde_json::to_value(page).unwrap(), none);
    }
}

/// A board that the policy hides is left out of a list, unless it is named.
///
/// Scenario: the policy hides `side`, on which stands the card 2, beside `main`, on which stands the card 1. An engineer is listed the cards of no board that they name, and then those of `side`.
///
/// Expected behavior:
/// - the first list holds the card 1 alone, and counts one;
/// - the second holds the card 2 alone, and counts one.
#[tokio::test]
async fn a_hidden_board_is_left_out_of_a_list_unless_it_is_named() {
    let empty = kept(&["main", "side"]).await;
    let store = empty.store();
    written(&store, "main", &[made(1, "main", |_| {})]).await;
    written(&store, "side", &[made(2, "side", |_| {})]).await;
    let mut judging = standing(Boards::Open);
    judging.boards[1].hidden = true;
    let named = CardsAsked {
        filter: CardFilter {
            board: Some(board("side")),
            ..CardFilter::default()
        },
        ..CardsAsked::default()
    };

    let access = Granted::default();
    let mut met = Vec::new();
    for asked in [&CardsAsked::default(), &named] {
        let page = listed(&store, (&access, &judging), &given::caller(), asked).await;
        let page = page.unwrap();
        met.push((ids(&page), counted(&page)));
    }
    empty.remove().await.unwrap();

    assert_eq!(met, [(vec![card(1)], 1), (vec![card(2)], 1)]);
}

/// A caller whose credential holds no read of a card is refused a list, whatever boards there are, and is not told that there is none; and a guest, whose credential holds it, and a turn, which reads its own card by its id, are listed none where they read none.
///
/// Scenario: another's card stands on `main`, open to the organisation. An automation, a guest and the live turn of that card each ask for the list with no board named, for that of the board `attic`, which the policy does not state, and, once the policy hides each of its boards, for the list with no board named again.
///
/// Expected behavior:
/// - the automation is refused `not_permitted` each time, in the same words, which name `card.read`;
/// - the guest and the turn are listed nothing and counted nothing each time.
#[tokio::test]
async fn a_credential_that_reads_no_card_is_refused_a_list() {
    let empty = kept(&["main"]).await;
    let store = empty.store();
    written(&store, "main", &[made(1, "main", |_| {})]).await;
    let turn = Caller::Turn(Turn {
        actor: ActorId::numbered(0xd001),
        kind: Kind::Build,
        card: card(1),
        number: wire::flow::TurnNumber::FIRST,
        live: true,
    });
    let automation = Caller::Automation { actor: ANOTHER };
    let every = CardsAsked::default();
    let on_the_attic = CardsAsked {
        filter: CardFilter {
            board: Some(board("attic")),
            ..CardFilter::default()
        },
        ..CardsAsked::default()
    };

    let (access, shown) = (Granted::default(), judging(&["main"]));
    let mut hidden = judging(&["main"]);
    hidden.boards[0].hidden = true;
    let (mut refused, mut empties) = (Vec::new(), Vec::new());
    for (judging, asked) in [(&shown, &every), (&shown, &on_the_attic), (&hidden, &every)] {
        let by = (&access, judging);
        refused.push(listed(&store, by, &automation, asked).await);
        empties.push(listed(&store, by, &reader(), asked).await);
        empties.push(listed(&store, by, &turn, asked).await);
    }
    empty.remove().await.unwrap();

    let codes: Vec<Option<Code>> = refused.iter().map(code).collect();
    assert_eq!(codes, [Some(Code::NotPermitted); 3]);
    let words: Vec<String> = refused
        .into_iter()
        .map(|refused| refused.unwrap_err().to_string())
        .collect();
    assert!(words[0].contains("`card.read`"), "{}", words[0]);
    assert_eq!(words[1..], [words[0].clone(), words[0].clone()]);
    for page in empties {
        let page = page.unwrap();
        assert_eq!((ids(&page), counted(&page)), (Vec::new(), 0));
    }
}

/// A page tells of each card what a reader finds it by, says after which card the next begins where it was cut, and stands beside the counts of the whole list; and the last page says of none that follows.
///
/// Scenario: on `main` stand the cards 1, 2 and 3, the third with a title that hides something, a type, an engineer and a tag. An engineer reads the list two cards at a time.
///
/// Expected behavior:
/// - the first page tells the cards 3 and 2, of three, says that it was cut and after which line the next begins, and tells the card 3 whole;
/// - the page after that line tells the card 1 alone, of three, and says neither;
/// - each stands beside the count of three in intake.
#[tokio::test]
async fn a_page_tells_of_each_card_what_finds_it_and_where_the_next_begins() {
    let empty = kept(&["main"]).await;
    let store = empty.store();
    let lines = [
        made(1, "main", |_| {}),
        made(2, "main", |_| {}),
        made(3, "main", |made| {
            made.title = "Export\u{202e}".to_owned();
            made.engineer = Some(READER);
        }),
    ];
    written(&store, "main", &lines).await;
    let two = |after| CardsAsked {
        after,
        limit: Some(2),
        ..CardsAsked::default()
    };

    let (access, judging) = (Granted::default(), judging(&["main"]));
    let mut met = Vec::new();
    for after in [None, Seq::new(2)] {
        let page = listed(&store, (&access, &judging), &given::caller(), &two(after)).await;
        met.push(serde_json::to_value(page.unwrap()).unwrap());
    }
    empty.remove().await.unwrap();

    let since = met[0]["items"][0]["since"].clone();
    assert_eq!(
        met[0]["items"][0],
        json!({
            "id": "00000000-0000-0000-0000-000000000003",
            "key": "PA-3",
            "board": "main",
            "created": 3,
            "revision": 1,
            "title": "Export\u{202e}",
            "title_hides": true,
            "type": "feature",
            "role": "intake",
            "since": since,
            "holder": {"who": "program"},
            "owner": "00000000-0000-0000-0000-00000000e022",
            "reporter": "00000000-0000-0000-0000-00000000e022",
            "engineer": "00000000-0000-0000-0000-00000000e021",
            "tags": [],
        })
    );
    let columns = json!([{"role": "intake", "cards": 3, "oldest": since}]);
    let [first, last] = [0, 1].map(|page| {
        let mut page = met[page].clone();
        let items = page["items"].take();
        let keys = items.as_array().unwrap().iter();
        page["items"] = keys.map(|item| item["key"].clone()).collect();
        page
    });
    assert_eq!(
        first,
        json!({
            "items": ["PA-3", "PA-2"],
            "count": 2,
            "total": 3,
            "truncated": true,
            "after": "2",
            "guidance": "More of the 3 stand after these.",
            "columns": columns,
        })
    );
    assert_eq!(
        last,
        json!({
            "items": ["PA-1"],
            "count": 1,
            "total": 3,
            "truncated": false,
            "columns": columns,
        })
    );
}

/// A page whose caller names no number of cards holds a hundred, the most that a page holds, and says that more stand.
///
/// Scenario: a hundred and one cards stand on `main`, and an engineer reads the list and names no number.
///
/// Expected behavior:
/// - the page holds the hundred newest, the cards 101 to 2, of 101, and says that it was cut.
#[tokio::test]
async fn a_page_that_is_asked_for_no_number_holds_a_hundred() {
    let empty = kept(&["main"]).await;
    let store = empty.store();
    let lines: Vec<Line> = (1..=101).map(|n| made(n, "main", |_| {})).collect();
    written(&store, "main", &lines).await;

    let by = (&Granted::default(), &judging(&["main"]));
    let page = listed(&store, by, &given::caller(), &CardsAsked::default()).await;
    let page = page.unwrap();
    empty.remove().await.unwrap();

    assert_eq!(ids(&page), (2..=101).rev().map(card).collect::<Vec<_>>());
    assert_eq!((page.page.total(), page.page.truncated()), (101, true));
}

/// A page ends before its answer is longer than a client reads, and the next goes on from its last card.
///
/// Scenario: eleven cards stand on `main`, each with a title of 174763 characters that JSON writes in six bytes each, so 1 MiB of them, given to its row by hand, which alone a list reads. An engineer reads the list, and then the page after its last card.
///
/// Expected behavior:
/// - the first page holds the nine newest, whose titles are 9 MiB as JSON, says that it was cut, and is no longer than 10 MiB as JSON;
/// - the second holds the two others.
#[tokio::test]
async fn a_page_ends_before_its_answer_is_longer_than_a_client_reads() {
    let empty: Empty = kept(&["main"]).await;
    let store = empty.store();
    let lines: Vec<Line> = (1..=11).map(|n| made(n, "main", |_| {})).collect();
    written(&store, "main", &lines).await;
    let titled = r#"UPDATE cards SET title = '"' || repeat('\u0001', 174763) || '"'"#;
    empty.kept(titled).await.unwrap();

    let (access, judging) = (Granted::default(), judging(&["main"]));
    let by = (&access, &judging);
    let first = listed(&store, by, &given::caller(), &CardsAsked::default()).await;
    let first = first.unwrap();
    let after = first.page.after().and_then(|after| after.parse().ok());
    let rest = CardsAsked {
        after: after.and_then(Seq::new),
        ..CardsAsked::default()
    };
    let rest = listed(&store, by, &given::caller(), &rest).await.unwrap();
    empty.remove().await.unwrap();

    assert_eq!(ids(&first), (3..=11).rev().map(card).collect::<Vec<_>>());
    assert!(first.page.truncated());
    let bytes = serde_json::to_vec(&first).unwrap().len();
    assert!(bytes <= 10 * 1024 * 1024, "{bytes}");
    assert_eq!(ids(&rest), [card(2), card(1)]);
}
