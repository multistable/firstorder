// SPDX-License-Identifier: Apache-2.0
//! The feed's pages, as each caller reads them: a test for each line that a reader may not see, and the private words of a line held equal to those of a card's view; in `closed`, the lines of a board that the policy closes; in `pages`, pages held equal to the log read whole; in `people`, whom a page names; in `unread`, pages over a line that does not read. That no page holds another organisation's lines is the store's to hold, by its suite.

mod closed;
mod pages;
mod people;
mod unread;

use std::num::{NonZeroU16, NonZeroU32};

use board_infrastructure::PostgresStore;
use board_infrastructure::testing::{DatabaseRole, Empty};
use board_ports::Line;
use board_ports::suite::{ByHand, Stores as _, created_on};
use firstorder_board_application::{Fed, Judging, Sender, Store, feed, follow};
use serde_json::{Value, json};
use wire::access::{
    At, Caller, Connector, GrantGiven, GrantRevoked, IdentityBound, IdentityUnbound,
    InstallationBound, Kind, OrgCreated, Role, Surface, TokenEnded, Turn,
};
use wire::board::{
    ActorId, Addressee, AskAnswered, AskId, AskPut, AskWithdrawn, CardId, CardView, CommentAdded,
    CommentEdited, CommentId, NoteAdded, PolicyNumber, Seq, Via,
};
use wire::log::Event;
use wire::policy::PolicyChanged;
use wire::{Code, Refusal, Sample};

use crate::given::{
    self, Granted, ORGANISATION, board, card, comment_id, first_owner, judging, kept,
};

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

/// Returns how far the log was read for `page`, as its end says it.
fn gone(page: &[Value]) -> Option<u64> {
    page.last().unwrap()["end"]["after"].as_u64()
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
pub(super) async fn log(store: &PostgresStore) -> Vec<Value> {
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
            }
            | Fed::Unread {
                seq: _,
                card: _,
                kind: _,
            } => None,
        })
        .collect()
}

/// Returns a note of the words `text`.
fn note(text: &str) -> Event {
    Event::NoteAdded(NoteAdded {
        text: text.to_owned(),
        private: false,
    })
}

/// A line of a board that its reader may not read is passed over, and nothing but numbers says that it was there.
///
/// Scenario: the cards 1 and 3 are created on `main` and the card 2 on `other`, each with a note. The feed is read by an engineer of every board, by a person who is an engineer on `main` alone, and by a guest; and that person asks for the card 2, for the card 9, which there is none of, for the card 3, and for the card 1, whose lines are not the log's last.
///
/// Expected behavior:
/// - the engineer reads the six lines, whole;
/// - the person reads the lines of the cards 1 and 3 alone, as the engineer reads them, and the page ends as the engineer's does;
/// - the card 2 and the card 9 answer alike, an end and nothing else, which says that the log had come to its sixth line, and not that the card 2's last is the fourth; the card 3 answers its two lines;
/// - the card 1 answers its two lines, and ends as the card 2 and the card 9 do, after the log's sixth line and not after its own last;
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
    let first = read(&store, by, &reader, None, Some(card(1)))
        .await
        .unwrap();
    let guests = read(&store, by, &guest, None, None).await.unwrap();
    let mut whole = log(&store).await;
    empty.remove().await.unwrap();

    let end = json!({"end": {"why": "closed", "after": 6}});
    whole.push(end.clone());
    assert_eq!(every.unwrap(), whole);
    assert_eq!(told(&own), (vec![1, 2, 5, 6], "closed"));
    assert_eq!((&own[..2], &own[2..]), (&whole[..2], &whole[4..]));
    assert_eq!(told(&third), (vec![5, 6], "closed"));
    assert_eq!(told(&first), (vec![1, 2], "closed"));
    assert_eq!(first.last(), Some(&end));
    assert_eq!((&hidden, &none, &guests), (&vec![end], &hidden, &hidden));
}

/// Returns, of the comments and the asks here, the lines of the card 1 after its creation: a comment for everyone; one for the reporter alone, written again; an ask of the engineer alone, answered; and one of the engineer alone, withdrawn.
fn words() -> Vec<Event> {
    let comment = |n: u8, to: Addressee, private: bool| {
        Event::CommentAdded(CommentAdded {
            comment: comment_id(n),
            reply_to: None,
            to: to.into(),
            private,
            held_for: None,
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

/// Returns whether `view` shows the words that `entry`, a line whole, writes: a comment's, an ask's as it was put, an answer's or a withdrawal's reason, these two as the line gives them; none where it writes of neither a comment nor an ask.
fn viewed(view: &CardView, entry: &Value) -> Option<bool> {
    let payload = &entry["item"]["payload"];
    let said = |field: &str, shown: Option<&str>| {
        assert!(shown.is_none_or(|shown| payload[field] == shown), "{entry}");
        shown.is_some()
    };
    let comment = serde_json::from_value::<CommentId>(payload["comment"].clone()).ok();
    let ask = serde_json::from_value::<AskId>(payload["ask"].clone()).ok();
    let comments = view.comments.iter();
    let asks = view.asks.iter();
    let body = comments
        .filter(|shown| Some(shown.comment) == comment)
        .map(|shown| shown.body.is_some());
    let put = asks
        .filter(|shown| Some(shown.ask) == ask)
        .map(|shown| match entry["item"]["kind"].as_str() {
            Some("ask.answered") => said("words", shown.words.as_deref()),
            Some("ask.withdrawn") => said("reason", shown.reason.as_deref()),
            _ => shown.put.is_some(),
        });
    body.chain(put).next()
}

/// Private words are left out of the feed as a view of their card leaves them out: the line stands, with who wrote it, when and for whom, and without its words, for each reader to whom the view would not show them.
///
/// Scenario: the card 1 is created on `main` with a comment for everyone, one for its reporter alone, written again, and two asks of its engineer alone, one answered and one withdrawn. Four whom the policy lists as reporters, who hold no `private.read`, read the feed, and view the card: the writer, the card's reporter, its engineer, and one who is nobody to it; and so does the policy's first owner, who is nobody to it and holds every permission.
///
/// Expected behavior:
/// - for each reader and each of the seven lines, the line holds its payload where, and only where, the view shows the words of its comment or its ask: of the answer's line, the words of the answer, and of the withdrawal's, its reason, as the line gives them;
/// - the writer is told each line whole; the reporter not the asks' four; the engineer not the comment's two; whoever is nobody to it none of the six; and the first owner each line whole;
/// - a line without its words is what the log holds of it but its payload, and `to`, whom the words are for;
/// - what whoever is nobody to it is told holds no private word.
#[tokio::test]
async fn private_words_are_left_out_of_the_feed_as_a_view_leaves_them_out() {
    let empty = kept(&BOARDS).await;
    let store = empty.store();
    created_on(&store, &board("main"), card(1), 1, &words()).await;
    let readers = [WRITER, REPORTER, ENGINEER, OTHER];
    let mut judging = listing(&[]);
    let listed = readers.map(|actor| (actor, Role::Reporter));
    judging.listed.extend(listed);
    let nobody = Granted::default();
    let whole = log(&store).await;
    let named = card(1).to_string();

    let mut withheld = Vec::new();
    for (actor, role) in listed.into_iter().chain([(first_owner(), Role::Owner)]) {
        let (caller, by) = (on_page(actor, role), (&nobody, &judging));
        let page = read(&store, by, &caller, None, None).await.unwrap();
        let view = given::viewed(&store, by, &named, &caller).await.unwrap();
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
        [
            vec![],
            vec![5, 6, 7, 8],
            vec![3, 4],
            vec![3, 4, 5, 6, 7, 8],
            vec![]
        ]
    );
}

/// The organisation's own lines are its administrators' to read, but its making, which every member reads, and no guest.
///
/// Scenario: a log holds the making of the organisation, a grant given at the board `main`, its revocation, a change of the policy, a member's binding to an identity, their unbinding, the end of an engineer's own token, and an installation that was bound, none on a card. The feed is read by the administrator; by an engineer; by a reporter; by a guest who is granted an engineer's role on `main`, the board that the grant names; and by a guest who is granted nothing.
///
/// Expected behavior:
/// - the administrator reads the eight lines whole;
/// - the engineer, whose token it was, and the reporter read the making alone;
/// - neither guest reads any, and each is told that the log was read to its eighth line.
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
        Event::PolicyChanged(PolicyChanged::samples().remove(0)),
        Event::IdentityBound(IdentityBound::samples().remove(0)),
        Event::IdentityUnbound(IdentityUnbound::samples().remove(0)),
        Event::TokenEnded(TokenEnded {
            actor: Some(WRITER),
            ..TokenEnded::sample()
        }),
        Event::InstallationBound(InstallationBound::samples().remove(0)),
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
        on_page(REPORTER, Role::Reporter),
        on_page(OTHER, Role::Guest),
        on_page(ENGINEER, Role::Guest),
    ] {
        let page = read(&store, (&on_main, &judging), &caller, None, None);
        pages.push(page.await.unwrap());
    }
    let whole = log(&store).await;
    empty.remove().await.unwrap();

    assert_eq!(whole.len(), 8);
    assert_eq!(pages[0][..8], whole);
    for page in &pages[1..3] {
        assert_eq!(page[..1], whole[..1]);
        assert_eq!(told(page), (vec![1], "closed"));
    }
    for page in &pages[3..] {
        assert_eq!(told(page), (vec![], "closed"));
    }
    assert!(pages.iter().all(|page| gone(page) == Some(8)), "{pages:?}");
}

/// A line of a kind, or a shape of its kind, that this program does not know goes out by its number, its card and its kind alone, to whoever reads its board, or to the administrators where it is on no card.
///
/// Scenario: a card is created on each board, the first with a private comment for its reporter; then a line of the kind `card.painted` is written by hand on each card, and one on none; and last a line of a known kind, `comment.added`, in its second shape, on the first card. The feed is read by a person who is an engineer on `main` alone, by an engineer of the organisation, and by the administrator.
///
/// Expected behavior:
/// - the person is told of each of the two lines on the first card its number, its card and its kind, and nothing else; and of neither of the others;
/// - the engineer is told so of the three lines on a card, and not of the one on none;
/// - the administrator is told so of each of the four, the one on none with no card;
/// - the comment's line stands without its words, since the program cannot read a card that holds such a line, and so cannot tell whom it may show them.
#[tokio::test]
async fn a_newer_programs_line_is_told_by_its_kind_and_its_place_alone() {
    let empty = kept(&BOARDS).await;
    let store = empty.store();
    let private = &words()[1..2];
    created_on(&store, &board("main"), card(1), 1, private).await;
    created_on(&store, &board("other"), card(2), 1, &[]).await;
    let first = NonZeroU16::MIN;
    for (on, kind, v) in [
        (Some(card(1)), "card.painted", first),
        (Some(card(2)), "card.painted", first),
        (None, "card.painted", first),
        (Some(card(1)), "comment.added", first.saturating_add(1)),
    ] {
        let kind = kind.to_owned();
        empty
            .write_by_hand(ByHand::Line { card: on, kind, v })
            .await;
    }
    let judging = listing(&[WRITER]);
    let on_main = on_main();
    let by = (&on_main, &judging);

    let own = read(&store, by, &on_page(OTHER, Role::Guest), None, None)
        .await
        .unwrap();
    let engineer = on_page(WRITER, Role::Engineer);
    let engineers = read(&store, by, &engineer, None, None).await.unwrap();
    let administrator = on_page(first_owner(), Role::Owner);
    let every = read(&store, by, &administrator, None, None).await.unwrap();
    empty.remove().await.unwrap();

    let newer = [
        json!({"item": {"seq": 4, "card": card(1), "kind": "card.painted"}}),
        json!({"item": {"seq": 5, "card": card(2), "kind": "card.painted"}}),
        json!({"item": {"seq": 6, "kind": "card.painted"}}),
        json!({"item": {"seq": 7, "card": card(1), "kind": "comment.added"}}),
    ];
    assert_eq!(told(&own), (vec![1, 2, 4, 7], "closed"));
    assert_eq!((&own[2], &own[3]), (&newer[0], &newer[3]));
    assert_eq!(told(&engineers), (vec![1, 2, 3, 4, 5, 7], "closed"));
    assert_eq!((&engineers[3..5], &engineers[5]), (&newer[..2], &newer[3]));
    assert_eq!(every[3..7], newer);
    let comment = &own[1]["item"];
    assert_eq!(comment["actor"], json!(WRITER));
    assert_eq!((comment.get("payload"), comment.get("to")), (None, None));
}

/// A person reads the feed, themselves or through their laptop, and every other caller is refused it.
///
/// Scenario: a card is created on `main`. The feed is asked for by a person through their laptop, by a live turn, by a connector that speaks for that person, by an extension, by an automation and by the platform.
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
            number: wire::flow::TurnNumber::FIRST,
            live: true,
        }),
        Caller::Connector {
            connector: Connector::Slack,
            actor: WRITER,
            role: Role::Engineer,
        },
        Caller::Extension { actor: WRITER },
        Caller::Automation { actor: WRITER },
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
