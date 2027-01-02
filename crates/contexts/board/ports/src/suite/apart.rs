// SPDX-License-Identifier: Apache-2.0
//! The clauses of organisations kept apart: a store keeps and reads its own organisation's log, head, policies with their objects, boards, cards, links and keys alone, in units bound to it alone; one card's id and one command's key may name something in each of two organisations; a command's key waits for its own organisation's units alone, and an organisation's lines for its own head alone; the lock that waits for no other unit finds its own organisation's card alone; in `reads`, what a unit reads of its own organisation alone; and, in `policies`, the lock under which it keeps its policy.

mod policies;
mod reads;

use std::num::{NonZeroU16, NonZeroU32};
use std::slice;
use std::str::FromStr;

use wire::board::{BoardId, CommandKey, Target};
use wire::object::Id;

use crate::suite::Stores;
use crate::suite::given::{
    OTHER, board, card, created, created_on, kept_policy, linked, linked_to, organisation, policy,
    read, sure, unlinked, written,
};
use crate::suite::receipts::{actor, kept, key, sent, under};
use crate::suite::waits::answered;
use crate::{Failure, Fed, KeptObject, NOT_ITS_ORGANISATIONS, Read, Replay, Store, Wanted};

pub use policies::an_organisations_policy_and_objects_wait_for_its_own_lock_alone;
pub use reads::each_organisations_policy_facts_and_revisions_are_its_own;

/// One card's id lives in two organisations, each with its own head, its own numbers of lines, cards and policies, and its own links.
///
/// Scenario: on one database, the store's organisation and `beta` each follow their log before any line, and each keeps a policy of the board `main`. The store's own creates the card 1 on `main`; `beta` creates the card 1 on `main` too, in one unit with a link of it to an address, and then the card 2. Each follows its log, reads the card 1, and the store's own reads the card 2, which only `beta` holds; each reads `main`'s cards numbered 1 and 2, finds the cards linked to the address, and replays its log.
///
/// Expected behavior:
/// - before any line, each follows no line and stands at no head;
/// - each keeps its policy as its own number 1;
/// - the store's own log holds the line 1 alone, at the head 1; `beta`'s the lines 1, 2 and 3, at the head 3;
/// - the store's own reads its card 1 at its revision 1 with no link, and `beta` its own at revision 2 with one link;
/// - the store's own reads no card 2;
/// - `main`'s number 1 is the card 1 in each, and its number 2 the card 2 in `beta` and no card in the store's own;
/// - the address finds no card in the store's own and the card 1 in `beta`;
/// - the store's own replay folds 1 card from 1 line, and `beta`'s 2 cards from 3 lines, and neither finds a card drifted.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn one_card_id_lives_in_two_organisations_each_with_its_own_head_and_numbers<
    S: Stores,
>(
    stores: &S,
) {
    let (ours, theirs) = (stores.store(), stores.store_of(&organisation(OTHER)));
    let address = "https://example.com/beta";
    let main = board("main");
    let link = linked_to(card(1), 1, Target::Address(address.to_owned())).event;

    let before = (logged(&ours).await, logged(&theirs).await);
    let policies = (
        kept_policy(&ours, &policy(&["main"])).await,
        kept_policy(&theirs, &policy(&["main"])).await,
    );
    created_on(&ours, &main, card(1), 1, &[]).await;
    created_on(&theirs, &main, card(1), 1, slice::from_ref(&link)).await;
    created_on(&theirs, &main, card(2), 2, &[]).await;
    let logs = (logged(&ours).await, logged(&theirs).await);
    let cards = (
        revision_and_links(read(&ours, card(1)).await),
        revision_and_links(read(&theirs, card(1)).await),
        read(&ours, card(2)).await,
    );
    let mut numbered = Vec::new();
    for store in [&ours, &theirs] {
        for number in [NonZeroU32::MIN, NonZeroU32::MIN.saturating_add(1)] {
            let found = sure(store.read_numbered(&main, number).await, "read_numbered");
            numbered.push(match found {
                Some(Read::Card(card)) => Some(card.id),
                Some(Read::Newer {
                    board: _,
                    kind: _,
                    v: _,
                })
                | None => None,
            });
        }
    }
    let found = (linked(&ours, address).await, linked(&theirs, address).await);
    let replayed = (
        sure(ours.replay().await, "replay"),
        sure(theirs.replay().await, "replay"),
    );

    assert_eq!(before, ((Vec::new(), None), (Vec::new(), None)));
    assert_eq!(policies, (1, 1));
    assert_eq!(logs, ((vec![1], Some(1)), (vec![1, 2, 3], Some(3))));
    assert_eq!(cards, (Some((1, 0)), Some((2, 1)), None));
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
                drifted: Vec::new(),
                unread: Vec::new(),
            },
            Replay {
                cards: 2,
                newer: 0,
                lines: 3,
                drifted: Vec::new(),
                unread: Vec::new(),
            }
        )
    );
}

/// A link removed in one organisation stays in another that holds a link of the same id on a card of the same id.
///
/// Scenario: on one database, the store's organisation and `beta` each keep a policy of the board `main`, and each creates the card 1 on `main` in one unit with the link 1 of it to one address. Then the store's own removes the link 1 from its card 1. Each finds the cards linked to the address, and replays its log.
///
/// Expected behavior:
/// - the address finds no card in the store's own, and the card 1 in `beta`;
/// - neither replay finds a card drifted.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn a_link_removed_in_one_organisation_stays_in_the_other<S: Stores>(stores: &S) {
    let (ours, theirs) = (stores.store(), stores.store_of(&organisation(OTHER)));
    let address = "https://example.com/both";
    let main = board("main");
    let link = linked_to(card(1), 1, Target::Address(address.to_owned())).event;
    kept_policy(&ours, &policy(&["main"])).await;
    kept_policy(&theirs, &policy(&["main"])).await;
    created_on(&ours, &main, card(1), 1, slice::from_ref(&link)).await;
    created_on(&theirs, &main, card(1), 1, slice::from_ref(&link)).await;

    written(&ours, None, &[card(1)], &[unlinked(card(1), 1)]).await;
    let found = (linked(&ours, address).await, linked(&theirs, address).await);
    let drifted = (
        sure(ours.replay().await, "replay").drifted,
        sure(theirs.replay().await, "replay").drifted,
    );

    assert_eq!(found, (Vec::new(), vec![card(1)]));
    assert_eq!(drifted, (Vec::new(), Vec::new()));
}

/// A command's key is its organisation's: one actor's key in one organisation holds nothing of the same actor's same key in another, and each keeps its own receipt under it.
///
/// Scenario: on one database, the store's organisation keeps a receipt under an actor's key `same`, sent to the card 1; then `beta` locks the same actor's key `same`, reads what it holds, and keeps a receipt of another command under it, sent to the card 2; then each reads its own.
///
/// Expected behavior:
/// - `beta` reads nothing under the key before it keeps its own, and its receipt is kept;
/// - the store's own reads its receipt, sent to the card 1, and `beta` its own, sent to the card 2.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn a_commands_key_is_its_organisations_alone<S: Stores>(stores: &S) {
    let (ours, theirs) = (stores.store(), stores.store_of(&organisation(OTHER)));
    let [(first, first_receipt), (second, second_receipt)] = sent();
    let same = key("same");

    kept(&ours, actor(9), &same, card(1), &first, &first_receipt).await;
    kept(&theirs, actor(9), &same, card(2), &second, &second_receipt).await;
    let read = [
        under(&ours, actor(9), "same").await,
        under(&theirs, actor(9), "same").await,
    ]
    .map(|receipt| receipt.map(|receipt| receipt.card));

    assert_eq!(read, [Some(card(1)), Some(card(2))]);
}

/// A command's key waits for its own organisation's units alone: a unit of one organisation that holds an actor's key keeps no unit of another from locking the same actor's same key, and from keeping its receipt under it.
///
/// Scenario: on one database, a unit of the store's organisation locks an actor's key `same`, and holds it; while it holds it, a unit of `beta` locks the same actor's key `same`, keeps a receipt under it, sent to the card 2, and finishes; then the store's own unit keeps a receipt under the key, sent to the card 1, and finishes. Then each reads its own.
///
/// Expected behavior:
/// - `beta`'s unit is kept while the store's own still holds its key, where a wait for that key would end `Busy`;
/// - the store's own unit is then kept;
/// - the store's own reads its receipt, sent to the card 1, and `beta` its own, sent to the card 2.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn a_commands_key_waits_for_its_own_organisations_units_alone<S: Stores>(stores: &S) {
    let (ours, theirs) = (stores.store(), stores.store_of(&organisation(OTHER)));
    let [(first, first_receipt), (second, second_receipt)] = sent();
    let same = key("same");

    let unit = sure(ours.begin().await, "begin");
    let (holding, _) = sure(ours.receipt(unit, actor(9), &same).await, "receipt");
    let other = async {
        let unit = theirs.begin().await?;
        let (unit, _) = theirs.receipt(unit, actor(9), &same).await?;
        let (unit, _) = theirs.now(unit).await?;
        let unit = theirs
            .keep_receipt(unit, actor(9), &same, card(2), &second, &second_receipt)
            .await?;
        theirs.finish(unit).await
    }
    .await;
    let (unit, _) = sure(ours.now(holding).await, "now");
    let unit = sure(
        ours.keep_receipt(unit, actor(9), &same, card(1), &first, &first_receipt)
            .await,
        "keep_receipt",
    );
    let held = ours.finish(unit).await;
    let read = [
        under(&ours, actor(9), "same").await,
        under(&theirs, actor(9), "same").await,
    ]
    .map(|receipt| receipt.map(|receipt| receipt.card));

    assert_eq!(other, Ok::<(), Failure>(()));
    assert_eq!(held, Ok(()));
    assert_eq!(read, [Some(card(1)), Some(card(2))]);
}

/// A unit of another organisation's store, or of a database bound to none, is `Misused` by the store, at every call that takes a unit, and writes nothing.
///
/// Scenario: on one database, the store's organisation and `beta` each keep a policy of the board `main`. For each call of the store that takes a unit, two units are handed to `beta`'s store: one that the store's own began and brought, through its own calls, to the step at which the call takes a unit (its card locked before `lines`; its time read before `facts`; its board and its card locked and its time read before `append`; its key locked and its time read before `keep_receipt`; its policy locked before `keep_policy` and `keep_object`), so that the one thing wrong with it is whose it is; and one begun on the database bound to no organisation, which no store brings to a step, so that `lines`, `facts`, `append`, `keep_receipt`, `keep_policy` and `keep_object` could refuse it for its order as well. Then each follows its log.
///
/// Expected behavior:
/// - every call, with either unit, is `Misused` of [`NOT_ITS_ORGANISATIONS`], the whole failure compared, so that a refusal for the unit's order is no answer;
/// - neither log holds a line.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn a_unit_of_another_organisation_is_misused<S: Stores>(stores: &S) {
    let (ours, theirs) = (stores.store(), stores.store_of(&organisation(OTHER)));
    let main = board("main");
    kept_policy(&ours, &policy(&["main"])).await;
    kept_policy(&theirs, &policy(&["main"])).await;
    let [(command, receipt), _] = sent();
    let same = key("other");
    let settings = sure(Id::from_str("settings"), "an object's id");
    let object = KeptObject::UNWRITTEN;
    let made = created(card(1), &main, 1);
    let nothing = Wanted {
        capped: None,
        from: None,
    };

    let mut refused = Vec::new();
    for bound in [true, false] {
        for call in 0_u8..17 {
            let unit = if bound {
                brought(&ours, call, &main, &same).await
            } else {
                stores.unbound().await
            };
            let failure = match call {
                0 => theirs.finish(unit).await.err(),
                1 => theirs.receipt(unit, actor(9), &same).await.err(),
                2 => theirs.lock_board(unit, &main).await.err(),
                3 => theirs.lock(unit, card(1)).await.err(),
                4 => theirs.lines(unit, card(1)).await.err(),
                5 => theirs.now(unit).await.err(),
                6 => theirs.facts(unit, &nothing).await.err(),
                7 => theirs.append(unit, slice::from_ref(&made)).await.err(),
                8 => theirs
                    .keep_receipt(unit, actor(9), &same, card(1), &command, &receipt)
                    .await
                    .err(),
                9 => theirs.keep_policy(unit, &policy(&["main"])).await.err(),
                10 => theirs.lock_if_free(unit, card(1)).await.err(),
                11 => theirs.lock_policy(unit).await.err(),
                12 => theirs
                    .policy_and_object(unit, "settings", &settings)
                    .await
                    .err(),
                13 => theirs
                    .keep_object(unit, "settings", &settings, &object)
                    .await
                    .err(),
                14 => theirs.policy_and_objects(unit, "settings").await.err(),
                15 => theirs.turn_begun(unit).await.err(),
                _ => theirs.policy(unit).await.err(),
            };
            refused.push(failure);
        }
    }
    let logs = (logged(&ours).await, logged(&theirs).await);

    let not_its = Some(Failure::Misused(NOT_ITS_ORGANISATIONS));
    assert_eq!(refused, vec![not_its; 34]);
    assert_eq!(logs, ((Vec::new(), None), (Vec::new(), None)));
}

/// Returns a unit that `store` began and brought, through its own calls, to the step at which [`a_unit_of_another_organisation_is_misused`]'s call numbered `call` takes a unit: the card 1 locked for `lines` (4); the time read for `facts` (6); `board` and the card 1 locked and the time read for `append` (7); the actor 9's `key` locked and the time read for `keep_receipt` (8); the policy locked for `keep_policy` (9) and `keep_object` (13); and none taken for any other.
async fn brought<S: Store>(store: &S, call: u8, board: &BoardId, key: &CommandKey) -> S::Unit {
    let mut unit = sure(store.begin().await, "begin");
    if matches!(call, 9 | 13) {
        unit = sure(store.lock_policy(unit).await, "lock_policy");
    }
    if call == 7 {
        unit = sure(store.lock_board(unit, board).await, "lock_board").0;
    }
    if matches!(call, 4 | 7) {
        unit = sure(store.lock(unit, card(1)).await, "lock").0;
    }
    if call == 8 {
        unit = sure(store.receipt(unit, actor(9), key).await, "receipt").0;
    }
    if matches!(call, 6..=8) {
        unit = sure(store.now(unit).await, "now").0;
    }
    unit
}

/// An organisation's lines wait for its own head alone: a unit of one organisation that holds its head keeps no unit of another from numbering and keeping its lines.
///
/// Scenario: on one database, the store's organisation and `beta` each keep a policy of the board `main`. A unit of the store's own creates the card 1 on `main` and appends its line, and holds its head; while it holds it, a unit of `beta` creates the card 1 on `main` and finishes; then the store's own unit finishes.
///
/// Expected behavior:
/// - `beta`'s unit is kept while the store's own still holds its head, where a wait for that head would end `Busy`;
/// - the store's own unit is then kept;
/// - each log holds the line 1 alone, at the head 1.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn an_organisations_lines_wait_for_its_own_head_alone<S: Stores>(stores: &S) {
    let (ours, theirs) = (stores.store(), stores.store_of(&organisation(OTHER)));
    let main = board("main");
    kept_policy(&ours, &policy(&["main"])).await;
    kept_policy(&theirs, &policy(&["main"])).await;

    let unit = sure(ours.begin().await, "begin");
    let (unit, _) = sure(ours.lock_board(unit, &main).await, "lock_board");
    let (unit, _) = sure(ours.lock(unit, card(1)).await, "lock");
    let (unit, _) = sure(ours.now(unit).await, "now");
    let (holding, _) = sure(
        ours.append(unit, &[created(card(1), &main, 1)]).await,
        "append",
    );
    let other = async {
        let unit = theirs.begin().await?;
        let (unit, _) = theirs.lock_board(unit, &main).await?;
        let (unit, _) = theirs.lock(unit, card(1)).await?;
        let (unit, _) = theirs.now(unit).await?;
        let (unit, _) = theirs.append(unit, &[created(card(1), &main, 1)]).await?;
        theirs.finish(unit).await
    }
    .await;
    let held = ours.finish(holding).await;
    let logs = (logged(&ours).await, logged(&theirs).await);

    assert_eq!(other, Ok::<(), Failure>(()));
    assert_eq!(held, Ok(()));
    assert_eq!(logs, ((vec![1], Some(1)), (vec![1], Some(1))));
}

/// The lock that waits for no other unit finds its own organisation's card alone: another organisation's lock of a card of the same id neither has it skipped nor makes it free, and another organisation's card is no card.
///
/// Scenario: on one database, the store's organisation and `beta` each keep a policy of the board `main`. `beta` creates the cards 1 and 2 on `main`, and the store's own the card 1. A unit of `beta` locks its cards 1 and 2 and holds them, while a unit of the store's own locks the card 1 if it is free, then the card 2 if it is free. Then the store's own holds its card 1 in a unit, while another unit of its own locks the card 1 if it is free.
///
/// Expected behavior:
/// - the store's own unit locks its card 1, where `beta` holds its card of the same id;
/// - it finds no card 2, which `beta` alone holds, and holds locked;
/// - its other unit skips its card 1, which its first holds, where `beta`'s card of the same id is free.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn a_lock_that_does_not_wait_finds_its_organisations_card_alone<S: Stores>(stores: &S) {
    let (ours, theirs) = (stores.store(), stores.store_of(&organisation(OTHER)));
    let main = board("main");
    kept_policy(&ours, &policy(&["main"])).await;
    kept_policy(&theirs, &policy(&["main"])).await;
    created_on(&theirs, &main, card(1), 1, &[]).await;
    created_on(&theirs, &main, card(2), 2, &[]).await;
    created_on(&ours, &main, card(1), 1, &[]).await;

    let unit = sure(theirs.begin().await, "begin");
    let (unit, _) = sure(theirs.lock(unit, card(1)).await, "lock");
    let (held, _) = sure(theirs.lock(unit, card(2)).await, "lock");
    let unit = sure(ours.begin().await, "begin");
    let (beside, _, unit) = answered(ours.lock_if_free(unit, card(1)).await);
    let unit = sure(unit.ok_or(beside), "lock_if_free");
    let (only_theirs, _, unit) = answered(ours.lock_if_free(unit, card(2)).await);
    drop((unit, held));

    let unit = sure(ours.begin().await, "begin");
    let (holding, _) = sure(ours.lock(unit, card(1)).await, "lock");
    let unit = sure(ours.begin().await, "begin");
    let (skipped, _, _) = answered(ours.lock_if_free(unit, card(1)).await);
    drop(holding);

    assert_eq!(beside, "Locked");
    assert_eq!(only_theirs, "NoCard");
    assert_eq!(skipped, "Elsewhere");
}

/// Returns the `seq` of each line that `store` follows from its log's start, and its head.
async fn logged<S: Store>(store: &S) -> (Vec<u64>, Option<u64>) {
    let followed = sure(store.follow(None, NonZeroU16::MAX).await, "follow");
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
            }
            | Fed::Unread {
                seq,
                card: _,
                kind: _,
            } => seq.get().get(),
        })
        .collect();
    (seqs, followed.head.map(|head| head.get().get()))
}

/// Returns the revision of the card that `read` reads, and how many links it holds; none where it reads no card.
fn revision_and_links(read: Option<Read>) -> Option<(u32, usize)> {
    match read {
        Some(Read::Card(card)) => Some((card.revision.get(), card.links.len())),
        Some(Read::Newer {
            board: _,
            kind: _,
            v: _,
        })
        | None => None,
    }
}
