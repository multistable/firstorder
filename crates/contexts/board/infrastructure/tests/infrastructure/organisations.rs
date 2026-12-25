// SPDX-License-Identifier: Apache-2.0
//! The stores of two organisations on one database: each keeps and reads its own log, head, policies, boards, cards, links and keys alone, a card's id and a command's key may be the same in both, and a unit of one is refused by the other's store.

use std::num::{NonZeroU16, NonZeroU32};
use std::str::FromStr;

use board_ports::suite::{board, card, created};
use board_ports::{Failure, Fed, Read, Replay, Store, Wanted};
use firstorder_board_infrastructure::PostgresStore;
use firstorder_board_infrastructure::testing::Empty;
use pg::{Bound, Key};
use wire::Sample;
use wire::board::{
    ActorId, BoardId, Command, CommandKey, LinkAdded, LinkId, LinkKind, LinkRemoved, Receipt,
    Target,
};
use wire::log::Event;
use wire::policy::default_policy;

/// Returns the store of the organisation `org` on `empty`'s database, as the migrations' role takes it.
fn of(empty: &Empty, org: &str) -> PostgresStore {
    PostgresStore::new(Bound::new(
        empty.database().clone(),
        Key::read(org).unwrap(),
    ))
}

/// Keeps the default policy, whose one board is `main`, in a unit of `store`'s own, and returns its number.
async fn kept_policy(store: &PostgresStore) -> u32 {
    let unit = store.begin().await.unwrap();
    let (unit, number) = store.keep_policy(unit, &default_policy()).await.unwrap();
    store.finish(unit).await.unwrap();
    number.get().get()
}

/// Creates `card` on `on`, numbered `number`, in a unit of `store`'s own, with the lines `after` on it beside its creation, and keeps it.
pub(super) async fn created_on(
    store: &PostgresStore,
    on: &BoardId,
    card: wire::board::CardId,
    number: u32,
    after: &[Event],
) {
    let mut lines = vec![created(card, on, number)];
    for event in after {
        let mut line = created(card, on, number);
        line.event = event.clone();
        lines.push(line);
    }
    let unit = store.begin().await.unwrap();
    let (unit, _) = store.lock_board(unit, on).await.unwrap();
    let (unit, _) = store.lock(unit, card).await.unwrap();
    let (unit, _) = store.now(unit).await.unwrap();
    let (unit, _) = store.append(unit, &lines).await.unwrap();
    store.finish(unit).await.unwrap();
}

/// Returns the `seq` of each line that `store` follows from its log's start, and its head.
async fn followed(store: &PostgresStore) -> (Vec<u64>, Option<u64>) {
    let followed = store.follow(None, NonZeroU16::MAX).await.unwrap();
    let seqs = followed
        .lines
        .iter()
        .map(|fed| match fed {
            Fed::Line(entry) => entry.seq.get().get(),
            Fed::Newer {
                seq,
                card: _,
                kind: _,
                v: _,
            } => seq.get().get(),
        })
        .collect();
    (seqs, followed.head.map(|head| head.get().get()))
}

/// Returns the revision of the card that `read` reads, and how many links it holds; none where it reads no card.
fn revision_and_links(read: Option<Read>) -> Option<(u32, usize)> {
    match read {
        Some(Read::Card(card)) => Some((card.revision.get(), card.links.len())),
        Some(Read::Newer { kind: _, v: _ }) | None => None,
    }
}

/// One card's id lives in two organisations, each with its own head, its own numbers of lines, cards and policies, and its own links.
///
/// Scenario: on one database, the organisations `one` and `two` each follow their log before any line, and each keeps the default policy, whose board is `main`. `one` creates the card 1 on `main`; `two` creates the card 1 on `main` too, in one unit with a link of it to an address, and then the card 2. Each follows its log, reads the card 1, and `one` reads the card 2, which only `two` holds; each reads `main`'s cards numbered 1 and 2, finds the cards linked to the address, and replays its log.
///
/// Expected behavior:
/// - before any line, each follows no line and stands at no head;
/// - each keeps its policy as its own number 1;
/// - `one`'s log holds the line 1 alone, at the head 1; `two`'s the lines 1, 2 and 3, at the head 3;
/// - `one` reads its card 1 at its revision 1 with no link, and `two` its own at revision 2 with one link;
/// - `one` reads no card 2;
/// - `main`'s number 1 is the card 1 in each, and its number 2 the card 2 in `two` and no card in `one`;
/// - the address finds no card in `one` and the card 1 in `two`;
/// - `one`'s replay folds 1 card from 1 line, and `two`'s 2 cards from 3 lines, and neither finds a card drifted.
#[tokio::test]
async fn one_card_id_lives_in_two_organisations_each_with_its_own_head_and_numbers() {
    let empty = Empty::create().await.unwrap();
    let (one, two) = (of(&empty, "one"), of(&empty, "two"));
    let address = "https://example.com/two";
    let linked = Event::LinkAdded(LinkAdded {
        link: LinkId::from_str("00000000-0000-0000-0000-000000000001").unwrap(),
        kind: LinkKind::try_from("related".to_owned()).unwrap(),
        target: Target::Address(address.to_owned()).into(),
    });

    let before = (followed(&one).await, followed(&two).await);
    let policies = (kept_policy(&one).await, kept_policy(&two).await);
    let main = board("main");
    created_on(&one, &main, card(1), 1, &[]).await;
    created_on(&two, &main, card(1), 1, &[linked]).await;
    created_on(&two, &main, card(2), 2, &[]).await;
    let logs = (followed(&one).await, followed(&two).await);
    let cards = (
        revision_and_links(one.read_card(card(1)).await.unwrap()),
        revision_and_links(two.read_card(card(1)).await.unwrap()),
        one.read_card(card(2)).await,
    );
    let mut numbered = Vec::new();
    for store in [&one, &two] {
        for number in [1, 2] {
            let read = store
                .read_numbered(&main, NonZeroU32::new(number).unwrap())
                .await
                .unwrap();
            numbered.push(match read {
                Some(Read::Card(card)) => Some(card.id),
                Some(Read::Newer { kind: _, v: _ }) | None => None,
            });
        }
    }
    let found = (
        one.linked(address).await.unwrap(),
        two.linked(address).await.unwrap(),
    );
    let replayed = (one.replay().await.unwrap(), two.replay().await.unwrap());
    empty.remove().await.unwrap();

    assert_eq!(before, ((Vec::new(), None), (Vec::new(), None)));
    assert_eq!(policies, (1, 1));
    assert_eq!(logs, ((vec![1], Some(1)), (vec![1, 2, 3], Some(3))));
    assert_eq!(cards, (Some((1, 0)), Some((2, 1)), Ok(None)));
    assert_eq!(
        numbered,
        [Some(card(1)), None, Some(card(1)), Some(card(2))]
    );
    assert_eq!(found, (Vec::new(), vec![card(1)]));
    assert_eq!(
        replayed,
        (
            Replay {
                cards: 1,
                newer: 0,
                lines: 1,
                drifted: Vec::new()
            },
            Replay {
                cards: 2,
                newer: 0,
                lines: 3,
                drifted: Vec::new()
            }
        )
    );
}

/// A link removed in one organisation stays in another that holds a link of the same id on a card of the same id.
///
/// Scenario: on one database, the organisations `one` and `two` each keep the default policy, and each creates the card 1 on `main` in one unit with the link 1 of it to one address. Then `one` removes the link 1 from its card 1. Each finds the cards linked to the address, and replays its log.
///
/// Expected behavior:
/// - the address finds no card in `one`, and the card 1 in `two`;
/// - neither replay finds a card drifted.
#[tokio::test]
async fn a_link_removed_in_one_organisation_stays_in_the_other() {
    let empty = Empty::create().await.unwrap();
    let (one, two) = (of(&empty, "one"), of(&empty, "two"));
    let address = "https://example.com/both";
    let link = LinkId::from_str("00000000-0000-0000-0000-000000000001").unwrap();
    let linked = Event::LinkAdded(LinkAdded {
        link,
        kind: LinkKind::try_from("related".to_owned()).unwrap(),
        target: Target::Address(address.to_owned()).into(),
    });
    kept_policy(&one).await;
    kept_policy(&two).await;
    let main = board("main");
    created_on(&one, &main, card(1), 1, std::slice::from_ref(&linked)).await;
    created_on(&two, &main, card(1), 1, &[linked]).await;

    let mut unlinked = created(card(1), &main, 1);
    unlinked.event = Event::LinkRemoved(LinkRemoved {
        link,
        reason: "It points elsewhere now.".to_owned(),
    });
    let unit = one.begin().await.unwrap();
    let (unit, _) = one.lock(unit, card(1)).await.unwrap();
    let (unit, _) = one.now(unit).await.unwrap();
    let (unit, _) = one.append(unit, &[unlinked]).await.unwrap();
    one.finish(unit).await.unwrap();
    let found = (
        one.linked(address).await.unwrap(),
        two.linked(address).await.unwrap(),
    );
    let drifted = (
        one.replay().await.unwrap().drifted,
        two.replay().await.unwrap().drifted,
    );
    empty.remove().await.unwrap();

    assert_eq!(found, (Vec::new(), vec![card(1)]));
    assert_eq!(drifted, (Vec::new(), Vec::new()));
}

/// A command's key is its organisation's: one actor's key in one organisation holds nothing of the same actor's same key in another, and each keeps its own receipt under it.
///
/// Scenario: on one database, the organisation `one` keeps a receipt under an actor's key `same`, sent to the card 1; then `two` locks the same actor's key `same`, reads what it holds, and keeps a receipt of another command under it, sent to the card 2; then each reads its own.
///
/// Expected behavior:
/// - `two` reads nothing under the key before it keeps its own;
/// - `two`'s receipt is kept;
/// - `one` reads its receipt, sent to the card 1, and `two` its own, sent to the card 2.
#[tokio::test]
async fn a_commands_key_is_its_organisations_alone() {
    let empty = Empty::create().await.unwrap();
    let (one, two) = (of(&empty, "one"), of(&empty, "two"));
    let actor = ActorId::numbered(9);
    let key = CommandKey::from_str("same").unwrap();
    let sent: Vec<(Command, Receipt)> = Command::samples()
        .into_iter()
        .zip(Receipt::samples())
        .take(2)
        .collect();
    let [(first, first_receipt), (second, second_receipt)] =
        <[(Command, Receipt); 2]>::try_from(sent).unwrap();

    let unit = one.begin().await.unwrap();
    let (unit, _) = one.receipt(unit, actor, &key).await.unwrap();
    let (unit, _) = one.now(unit).await.unwrap();
    let unit = one
        .keep_receipt(unit, actor, &key, card(1), &first, &first_receipt)
        .await
        .unwrap();
    one.finish(unit).await.unwrap();
    let unit = two.begin().await.unwrap();
    let (unit, unkept) = two.receipt(unit, actor, &key).await.unwrap();
    let (unit, _) = two.now(unit).await.unwrap();
    let kept = two
        .keep_receipt(unit, actor, &key, card(2), &second, &second_receipt)
        .await;
    let kept = match kept {
        Ok(unit) => two.finish(unit).await,
        Err(failure) => Err(failure),
    };
    let mut read = Vec::new();
    for store in [&one, &two] {
        let unit = store.begin().await.unwrap();
        let (_, receipt) = store.receipt(unit, actor, &key).await.unwrap();
        read.push(receipt.map(|receipt| receipt.card));
    }
    empty.remove().await.unwrap();

    assert_eq!(unkept, None);
    assert_eq!(kept, Ok(()));
    assert_eq!(read, [Some(card(1)), Some(card(2))]);
}

/// A unit of one organisation's store, or of a database bound to none, is `Misused` by another organisation's store, at every call that takes a unit, and writes nothing.
///
/// Scenario: on one database, the organisation `two` keeps the default policy. For each call of the store that takes a unit, a unit that `one`'s store began, and one begun on the database bound to no organisation, are handed to `two`'s store. Then `two` follows its log.
///
/// Expected behavior:
/// - every call, with either unit, is `Misused`, saying that the unit is not bound to the store's organisation;
/// - `two`'s log holds no line.
#[tokio::test]
async fn a_unit_of_another_organisation_is_misused() {
    let empty = Empty::create().await.unwrap();
    let (one, two) = (of(&empty, "one"), of(&empty, "two"));
    kept_policy(&two).await;
    let main = board("main");
    let actor = ActorId::numbered(9);
    let key = CommandKey::from_str("other").unwrap();
    let (command, receipt) = Command::samples()
        .into_iter()
        .zip(Receipt::samples())
        .next()
        .unwrap();
    let line = created(card(1), &main, 1);
    let nothing = Wanted {
        capped: None,
        from: None,
        cites: None,
    };

    let mut refused = Vec::new();
    for unbound in [false, true] {
        for call in 0..11 {
            let unit = if unbound {
                empty.database().begin().await.unwrap()
            } else {
                one.begin().await.unwrap()
            };
            let failure = match call {
                0 => two.finish(unit).await.err(),
                1 => two.receipt(unit, actor, &key).await.err(),
                2 => two.lock_board(unit, &main).await.err(),
                3 => two.lock(unit, card(1)).await.err(),
                4 => two.lines(unit, card(1)).await.err(),
                5 => two.now(unit).await.err(),
                6 => two.facts(unit, &nothing).await.err(),
                7 => two.append(unit, std::slice::from_ref(&line)).await.err(),
                8 => two
                    .keep_receipt(unit, actor, &key, card(1), &command, &receipt)
                    .await
                    .err(),
                9 => two.keep_policy(unit, &default_policy()).await.err(),
                _ => two.policy(unit).await.err(),
            };
            refused.push(failure);
        }
    }
    let log = followed(&two).await;
    empty.remove().await.unwrap();

    let misused = Failure::Misused(
        "A unit came that is not bound to the store's organisation: a unit writes and reads the log, the cards, the policies and the keys of its own organisation alone.",
    );
    assert_eq!(refused, vec![Some(misused); 22]);
    assert_eq!(log, (Vec::new(), None));
}

/// An organisation's lines wait for its own head alone: a unit of one organisation that holds its head keeps no unit of another from numbering and keeping its lines.
///
/// Scenario: on one database, the organisations `one` and `two` each keep the default policy. A unit of `one` creates the card 1 on `main` and appends its line, and holds its head; while it holds it, a unit of `two` creates the card 1 on `main` and finishes; then `one`'s unit finishes.
///
/// Expected behavior:
/// - `two`'s unit is kept while `one`'s still holds its head;
/// - `one`'s unit is then kept;
/// - each log holds the line 1 alone, at the head 1.
#[tokio::test]
async fn an_organisations_lines_wait_for_its_own_head_alone() {
    let empty = Empty::create().await.unwrap();
    let (one, two) = (of(&empty, "one"), of(&empty, "two"));
    kept_policy(&one).await;
    kept_policy(&two).await;
    let main = board("main");

    let unit = one.begin().await.unwrap();
    let (unit, _) = one.lock_board(unit, &main).await.unwrap();
    let (unit, _) = one.lock(unit, card(1)).await.unwrap();
    let (unit, _) = one.now(unit).await.unwrap();
    let (holding, _) = one
        .append(unit, &[created(card(1), &main, 1)])
        .await
        .unwrap();
    let other = async {
        let unit = two.begin().await?;
        let (unit, _) = two.lock_board(unit, &main).await?;
        let (unit, _) = two.lock(unit, card(1)).await?;
        let (unit, _) = two.now(unit).await?;
        let (unit, _) = two.append(unit, &[created(card(1), &main, 1)]).await?;
        two.finish(unit).await
    }
    .await;
    let held = one.finish(holding).await;
    let logs = (followed(&one).await, followed(&two).await);
    empty.remove().await.unwrap();

    assert_eq!(other, Ok::<(), Failure>(()));
    assert_eq!(held, Ok(()));
    assert_eq!(logs, ((vec![1], Some(1)), (vec![1], Some(1))));
}
