// SPDX-License-Identifier: Apache-2.0
//! The feed's pages, as each caller reads them: a test for each line that a reader may not see, the private words of a line held equal to those of a card's view, and pages held equal to the log read whole. That no page holds another organisation's lines is the store's to hold, by its suite.

use std::num::{NonZeroU16, NonZeroU32};

use board_infrastructure::PostgresStore;
use board_infrastructure::testing::{DatabaseRole, Empty};
use board_ports::Line;
use board_ports::suite::{ByHand, Stores as _, created_on};
use firstorder_board_application::{Fed, Judging, Sender, Store, card_named, feed, follow, view};
use serde_json::{Value, json};
use wire::access::{
    At, Caller, Connector, GrantGiven, GrantRevoked, Kind, OrgCreated, Role, Surface, Turn,
};
use wire::board::{
    ActorId, Addressee, AskAnswered, AskId, AskPut, AskWithdrawn, CardId, CardView, CommentAdded,
    CommentEdited, CommentId, NoteAdded, PolicyNumber, Seq, Via,
};
use wire::log::Event;
use wire::{Code, Refusal, Sample};

use crate::given::{Granted, ORGANISATION, board, card, comment_id, first_owner, judging, kept};

/// The boards of every policy here.
const BOARDS: [&str; 2] = ["main", "other"];

/// Whoever writes each line that the suite writes, and so each comment and ask here.
const WRITER: ActorId = ActorId::numbered(0xa110);

/// The reporter of each card that the suite creates.
const REPORTER: ActorId = ActorId::numbered(3);

/// The engineer of each card that the suite creates.
const ENGINEER: ActorId = ActorId::numbered(4);

/// A person who is nobody to any card here.
const OTHER: ActorId = ActorId::numbered(0xe015);

/// Returns `actor` on the page, with the role `role`.
const fn on_page(actor: ActorId, role: Role) -> Caller {
    Caller::Person {
        actor,
        role,
        surface: Surface::Page,
    }
}

/// Returns the policy of [`BOARDS`], which lists each of `engineers` as one, who so reads every board.
fn listing(engineers: &[ActorId]) -> Judging {
    let mut judging = judging(&BOARDS);
    let listed = engineers.iter().map(|actor| (*actor, Role::Engineer));
    judging.listed.extend(listed);
    judging
}

/// Returns the grants where [`OTHER`] is an engineer on the board `main` alone.
fn on_main() -> Granted {
    let granted = Granted::default();
    granted.give(OTHER, "engineer", At::Board(board("main")));
    granted
}

/// Returns the page after `after` that `caller` is answered, of the log or of `card`, each line as it is written.
async fn read(
    store: &PostgresStore,
    (access, judging): (&Granted, &Judging),
    caller: &Caller,
    after: Option<u64>,
    card: Option<CardId>,
) -> Result<Vec<Value>, Box<Refusal>> {
    let sender = Sender {
        organisation: &ORGANISATION.parse().unwrap(),
        caller,
    };
    let after = after.and_then(Seq::new);
    let lines = feed(store, access, judging, &sender, after, card).await?;
    Ok(lines
        .iter()
        .map(|line| serde_json::to_value(line).unwrap())
        .collect())
}

/// Returns the numbers of the lines that `page` holds, and why it ended, which its last line and no other says.
fn told(page: &[Value]) -> (Vec<u64>, &str) {
    let (end, items) = page.split_last().unwrap();
    let seqs = items
        .iter()
        .map(|line| line["item"]["seq"].as_u64().unwrap())
        .collect();
    (seqs, end["end"]["why"].as_str().unwrap())
}

/// Returns the lines of the whole log that this program reads, as the feed writes each whole, by their numbers from 1.
async fn log(store: &PostgresStore) -> Vec<Value> {
    let followed = follow(store, None, NonZeroU16::MAX).await.unwrap();
    followed
        .lines
        .iter()
        .filter_map(|line| match line {
            Fed::Line(entry) => Some(json!({ "item": entry })),
            Fed::Newer {
                seq: _,
                card: _,
                kind: _,
                v: _,
            } => None,
        })
        .collect()
}

/// Returns a note of the words `text`.
fn note(text: &str) -> Event {
    Event::NoteAdded(NoteAdded {
        text: text.to_owned(),
    })
}

/// A line of a board that its reader may not read is passed over, and nothing says that it was there.
///
/// Scenario: the cards 1 and 3 are created on `main` and the card 2 on `other`, each with a note. The feed is read by an engineer of every board, by a person who is an engineer on `main` alone, and by a guest; and that person asks for the card 2, for the card 9, which there is none of, and for the card 3.
///
/// Expected behavior:
/// - the engineer reads the six lines, whole;
/// - the person reads the lines of the cards 1 and 3 alone, as the engineer reads them, and the page ends as the engineer's does;
/// - the card 2 and the card 9 answer alike, an end and nothing else; the card 3 answers its two lines;
/// - the guest reads no line, and is not refused.
#[tokio::test]
async fn a_line_of_a_board_that_its_reader_may_not_read_is_passed_over() {
    let empty = kept(&BOARDS).await;
    let store = empty.store();
    for (n, on, number) in [(1, "main", 1), (2, "other", 1), (3, "main", 2)] {
        created_on(&store, &board(on), card(n), number, &[note("noted")]).await;
    }
    let judging = listing(&[WRITER]);
    let on_main = on_main();
    let by = (&on_main, &judging);
    let reader = on_page(OTHER, Role::Guest);
    let guest = on_page(REPORTER, Role::Guest);

    let every = read(&store, by, &on_page(WRITER, Role::Engineer), None, None).await;
    let own = read(&store, by, &reader, None, None).await.unwrap();
    let hidden = read(&store, by, &reader, None, Some(card(2)))
        .await
        .unwrap();
    let none = read(&store, by, &reader, None, Some(card(9)))
        .await
        .unwrap();
    let third = read(&store, by, &reader, None, Some(card(3)))
        .await
        .unwrap();
    let guests = read(&store, by, &guest, None, None).await.unwrap();
    let mut whole = log(&store).await;
    empty.remove().await.unwrap();

    let end = json!({"end": {"why": "closed"}});
    whole.push(end.clone());
    assert_eq!(every.unwrap(), whole);
    assert_eq!(told(&own), (vec![1, 2, 5, 6], "closed"));
    assert_eq!((&own[..2], &own[2..]), (&whole[..2], &whole[4..]));
    assert_eq!((&hidden, &none, &guests), (&vec![end], &hidden, &hidden));
    assert_eq!(told(&third), (vec![5, 6], "closed"));
}

/// Returns, of the comments and the asks here, the lines of the card 1 after its creation: a comment for everyone; one for the reporter alone, written again; an ask of the engineer alone, answered; and one of the engineer alone, withdrawn.
fn words() -> Vec<Event> {
    let comment = |n: u8, to: Addressee, private: bool| {
        Event::CommentAdded(CommentAdded {
            comment: comment_id(n),
            reply_to: None,
            to: to.into(),
            private,
            body: format!("The secret {n}"),
        })
    };
    let ask = |n: u128| {
        Event::AskPut(AskPut {
            ask: AskId::numbered(n),
            to: Addressee::Engineer.into(),
            private: true,
            question: "The secret question".to_owned(),
            ..AskPut::samples().remove(0)
        })
    };
    vec![
        comment(1, Addressee::Everyone, false),
        comment(2, Addressee::Reporter, true),
        Event::CommentEdited(CommentEdited {
            comment: comment_id(2),
            revision: NonZeroU32::MIN.saturating_add(1),
            body: "The secret 2, again".to_owned(),
        }),
        ask(1),
        Event::AskAnswered(AskAnswered {
            ask: AskId::numbered(1),
            option: None,
            words: Some("The secret answer".to_owned()),
        }),
        ask(2),
        Event::AskWithdrawn(AskWithdrawn {
            ask: AskId::numbered(2),
            reason: "The secret reason".to_owned(),
        }),
    ]
}

/// Returns whether `view` shows the words of the comment or the ask that the item `item`, whose line is `entry`, writes of; none where it writes of neither.
fn viewed(view: &CardView, entry: &Value) -> Option<bool> {
    let payload = &entry["item"]["payload"];
    let comment = serde_json::from_value::<CommentId>(payload["comment"].clone()).ok();
    let ask = serde_json::from_value::<AskId>(payload["ask"].clone()).ok();
    let comments = view.comments.iter();
    let asks = view.asks.iter();
    let body = comments
        .filter(|shown| Some(shown.comment) == comment)
        .map(|shown| shown.body.is_some());
    let put = asks
        .filter(|shown| Some(shown.ask) == ask)
        .map(|shown| shown.put.is_some());
    body.chain(put).next()
}

/// Private words are left out of the feed as a view of their card leaves them out: the line stands, with who wrote it, when and for whom, and without its words, for each reader to whom the view would not show them.
///
/// Scenario: the card 1 is created on `main` with a comment for everyone, one for its reporter alone, written again, and two asks of its engineer alone, one answered and one withdrawn. Four engineers of the board read the feed, and view the card: the writer, the card's reporter, its engineer, and one who is nobody to it.
///
/// Expected behavior:
/// - for each reader and each of the seven lines, the line holds its payload where, and only where, the view shows the words of its comment or its ask;
/// - the writer is told each line whole; the reporter not the asks' four; the engineer not the comment's two; and the last none of the six;
/// - a line without its words is what the log holds of it but its payload, and `to`, whom the words are for;
/// - what the last is told holds no private word.
#[tokio::test]
async fn private_words_are_left_out_of_the_feed_as_a_view_leaves_them_out() {
    let empty = kept(&BOARDS).await;
    let store = empty.store();
    created_on(&store, &board("main"), card(1), 1, &words()).await;
    let readers = [WRITER, REPORTER, ENGINEER, OTHER];
    let judging = listing(&readers);
    let nobody = Granted::default();
    let whole = log(&store).await;
    let folded = card_named(&store, &judging, &card(1).to_string())
        .await
        .unwrap();

    let mut withheld = Vec::new();
    for actor in readers {
        let caller = on_page(actor, Role::Engineer);
        let page = read(&store, (&nobody, &judging), &caller, None, None)
            .await
            .unwrap();
        let view = view(folded.clone(), &judging, &caller).unwrap();
        let mut without = Vec::new();
        for (line, entry) in page.iter().zip(&whole).skip(1) {
            let shown = line["item"].get("payload").is_some();
            assert_eq!(Some(shown), viewed(&view, entry), "{actor}: {line}");
            if shown {
                assert_eq!(line, entry);
                continue;
            }
            let mut told = entry.clone();
            told["item"].as_object_mut().unwrap().remove("payload");
            let comments = told["item"]["kind"]
                .as_str()
                .unwrap()
                .starts_with("comment");
            told["item"]["to"] = json!(if comments { "reporter" } else { "engineer" });
            assert_eq!(line, &told);
            without.push(line["item"]["seq"].as_u64().unwrap());
        }
        assert_eq!(page.len(), 9);
        if actor == OTHER {
            let told = Value::from(page).to_string();
            assert_eq!(told.matches("secret").count(), 1, "{told}");
        }
        withheld.push(without);
    }
    empty.remove().await.unwrap();

    assert_eq!(
        withheld,
        [vec![], vec![5, 6, 7, 8], vec![3, 4], vec![3, 4, 5, 6, 7, 8]]
    );
}

/// The organisation's own lines are its administrators' to read, but its making, which every member reads.
///
/// Scenario: a log holds the making of the organisation, a grant given at the board `main`, and its revocation, none on a card. The feed is read by the administrator; by an engineer of every board; by a person who is an engineer on `main` alone, the board that the grant names; and by a guest.
///
/// Expected behavior:
/// - the administrator reads the three lines whole;
/// - each of the others reads the making alone.
#[tokio::test]
async fn the_organisations_own_lines_are_its_administrators_but_its_making() {
    // The board's own commands write no line of an organisation's making, so the store runs
    // here as the database role that may write any.
    let empty = Empty::create_as(DatabaseRole::Migrations).await.unwrap();
    let store = empty.store();
    let given = GrantGiven::samples().remove(0);
    let revoked = GrantRevoked { grant: given.grant };
    let lines = [
        Event::OrgCreated(OrgCreated::samples().remove(0)),
        Event::GrantGiven(given),
        Event::GrantRevoked(revoked),
    ]
    .map(|event| Line {
        card: None,
        event,
        actor: WRITER,
        via: Via::Laptop,
        policy: PolicyNumber::new(NonZeroU32::MIN),
        cause: None,
    });
    let (unit, _) = store.now(store.begin().await.unwrap()).await.unwrap();
    let (unit, _) = store.append(unit, &lines).await.unwrap();
    store.finish(unit).await.unwrap();
    let judging = listing(&[WRITER]);
    let on_main = on_main();
    let mut pages = Vec::new();
    for caller in [
        on_page(first_owner(), Role::Owner),
        on_page(WRITER, Role::Engineer),
        on_page(OTHER, Role::Guest),
        on_page(REPORTER, Role::Guest),
    ] {
        let page = read(&store, (&on_main, &judging), &caller, None, None);
        pages.push(page.await.unwrap());
    }
    let whole = log(&store).await;
    empty.remove().await.unwrap();

    assert_eq!(pages[0][..3], whole);
    for page in &pages[1..] {
        assert_eq!(page[..1], whole[..1]);
        assert_eq!(told(page), (vec![1], "closed"));
    }
}

/// A line of a kind that this program does not know goes out by its kind and its place alone, to whoever reads the lines of that place.
///
/// Scenario: a card is created on each board, the first with a private comment for its reporter; then a line of the kind `card.painted` is written by hand on each card, and one on none. The feed is read by a person who is an engineer on `main` alone, and by the administrator.
///
/// Expected behavior:
/// - the person is told of the line on the first card its number, its card and its kind, and nothing else; and of neither of the others;
/// - the administrator is told so of each of the three, the last with no card;
/// - the comment's line stands without its words, since the program cannot read a card that holds such a line, and so cannot tell whom it may show them.
#[tokio::test]
async fn a_newer_programs_line_is_told_by_its_kind_and_its_place_alone() {
    let empty = kept(&BOARDS).await;
    let store = empty.store();
    let private = &words()[1..2];
    created_on(&store, &board("main"), card(1), 1, private).await;
    created_on(&store, &board("other"), card(2), 1, &[]).await;
    for on in [Some(card(1)), Some(card(2)), None] {
        empty
            .write_by_hand(ByHand::Line {
                card: on,
                kind: "card.painted".to_owned(),
                v: NonZeroU16::MIN,
            })
            .await;
    }
    let judging = judging(&BOARDS);
    let on_main = on_main();
    let by = (&on_main, &judging);

    let own = read(&store, by, &on_page(OTHER, Role::Guest), None, None)
        .await
        .unwrap();
    let administrator = on_page(first_owner(), Role::Owner);
    let every = read(&store, by, &administrator, None, None).await.unwrap();
    empty.remove().await.unwrap();

    let painted = [
        json!({"item": {"seq": 4, "card": card(1), "kind": "card.painted"}}),
        json!({"item": {"seq": 5, "card": card(2), "kind": "card.painted"}}),
        json!({"item": {"seq": 6, "kind": "card.painted"}}),
    ];
    assert_eq!(told(&own), (vec![1, 2, 4], "closed"));
    assert_eq!(own[2], painted[0]);
    assert_eq!(every[3..6], painted);
    let comment = &own[1]["item"];
    assert_eq!(comment["actor"], json!(WRITER));
    assert_eq!((comment.get("payload"), comment.get("to")), (None, None));
}

/// The feed read a page at a time is the log read whole, each line once and in its order, 500 at most in a page, however many lines its reader may not see stand between.
///
/// Scenario: a log holds 1300 lines: 400 of a card on `main`, 600 of one on `other`, and 300 of another on `main`. An engineer of every board, and a person who is an engineer on `main` alone, each read the feed from its start, each page after the last item of the page before, until a page says that the log held no more.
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
            after = seqs.last().copied();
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

/// A person reads the feed, themselves or through their laptop, and every other caller is refused it.
///
/// Scenario: a card is created on `main`. The feed is asked for by a person through their laptop, by a live turn, by a connector that speaks for that person, by an extension and by the platform.
///
/// Expected behavior:
/// - the laptop reads the card's line;
/// - each other is refused `not_permitted`, and the turn is told that it reads its own card's lines as news.
#[tokio::test]
async fn only_a_person_reads_the_feed() {
    let empty = kept(&BOARDS).await;
    let store = empty.store();
    created_on(&store, &board("main"), card(1), 1, &[]).await;
    let judging = listing(&[WRITER]);
    let nobody = Granted::default();
    let laptop = Caller::Laptop {
        actor: WRITER,
        role: Role::Engineer,
    };
    let own = read(&store, (&nobody, &judging), &laptop, None, None).await;
    let mut refused = Vec::new();
    for caller in [
        Caller::Turn(Turn {
            actor: WRITER,
            kind: Kind::Build,
            card: card(1),
            live: true,
        }),
        Caller::Connector {
            connector: Connector::Slack,
            actor: WRITER,
            role: Role::Engineer,
        },
        Caller::Extension { actor: WRITER },
        Caller::Platform { actor: WRITER },
    ] {
        let page = read(&store, (&nobody, &judging), &caller, None, None).await;
        refused.push(page.unwrap_err());
    }
    empty.remove().await.unwrap();

    assert_eq!(told(&own.unwrap()), (vec![1], "closed"));
    for refusal in &refused {
        assert_eq!(refusal.code(), Code::NotPermitted, "{refusal:?}");
    }
    let told = serde_json::to_value(&refused[0]).unwrap();
    assert!(
        told["message"].as_str().unwrap().contains("as news"),
        "{told}"
    );
}
