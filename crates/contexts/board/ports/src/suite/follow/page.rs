// SPDX-License-Identifier: Apache-2.0
//! The clause of a page of the log: each line with its board, of the whole log or of one card alone, and of the store's own organisation.

use std::num::NonZeroU16;

use wire::Sample as _;
use wire::access::GrantGiven;
use wire::board::Seq;
use wire::log::Event;

use super::seqs;
use crate::suite::given::{
    OTHER, about_none, board, card, created, followed, kept_policy, note, organisation, policy,
    sure, written,
};
use crate::suite::{ByHand, Stores};
use crate::{Fed, Paged, Store};

/// A page gives the lines after the one that it is asked after, in `seq` order and no more than it is asked for, each with the board of its card, or with none where it names no card; asked for one card, it gives that card's lines and no other's; and it gives none of another organisation's.
///
/// Scenario: a policy keeps the boards `main` and `other`. The card 1 is created on `main` and the card 2 on `other`, the card 1 is noted, a grant is given, and a line of a kind that this program does not know is written by hand on the card 1. Another organisation creates a card 1 of its own on `other`. Pages are asked for of the whole log and of a card, whole, after a line and within a limit.
///
/// Expected behavior:
/// - the whole log is the five lines as a follower reads them, on `main`, `other`, `main`, none and `main`;
/// - two lines after the second are the 3rd and the 4th, and after the fifth there is none;
/// - the card 1's lines are the 1st, the 3rd and the 5th; after the first, one at most, the 3rd; and those of a card that the store does not hold are none;
/// - the other organisation's page is its own one line, on `other`, of the whole log and of its card 1.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn a_page_gives_each_line_with_its_board_or_one_cards_lines_alone<S: Stores>(stores: &S) {
    let store = stores.store();
    let theirs = stores.store_of(&organisation(OTHER));
    let (main, other) = (board("main"), board("other"));
    let files = policy(&["main", "other"]);
    kept_policy(&store, &files).await;
    kept_policy(&theirs, &files).await;
    for (id, on) in [(card(1), &main), (card(2), &other)] {
        written(&store, Some(on), &[id], &[created(id, on, 1)]).await;
    }
    let grant = GrantGiven::samples().into_iter().map(Event::GrantGiven);
    let mut lines = vec![note(card(1), "noted")];
    lines.extend(grant.take(1).map(about_none));
    written(&store, None, &[card(1)], &lines).await;
    stores
        .write_by_hand(ByHand::Line {
            card: Some(card(1)),
            kind: "card.unknown".to_owned(),
            v: NonZeroU16::MIN,
        })
        .await;
    let foreign = [created(card(1), &other, 1)];
    written(&theirs, Some(&other), &[card(1)], &foreign).await;
    let (one, all) = (NonZeroU16::MIN, NonZeroU16::MAX);
    let two = one.saturating_add(1);

    let whole = sure(store.page(None, None, all).await, "page");
    let mut parts = Vec::new();
    for (after, of, limit) in [
        (Seq::new(2), None, two),
        (Seq::new(5), None, all),
        (None, Some(card(1)), all),
        (Seq::new(1), Some(card(1)), one),
        (None, Some(card(9)), all),
    ] {
        let page = sure(store.page(after, of, limit).await, "page");
        parts.push(seqs(&fed(page)));
    }
    let own = followed(&theirs).await;
    for of in [None, Some(card(1))] {
        let page = sure(theirs.page(None, of, all).await, "page");
        assert_eq!(boards(&page), [Some("other".to_owned())]);
        assert_eq!(fed(page), own);
    }

    assert_eq!(
        boards(&whole),
        [
            Some("main"),
            Some("other"),
            Some("main"),
            None,
            Some("main")
        ]
        .map(|on| on.map(str::to_owned))
    );
    assert_eq!(fed(whole), followed(&store).await);
    assert_eq!(parts, [vec![3, 4], vec![], vec![1, 3, 5], vec![3], vec![]]);
}

/// Returns the board of each line of `page`, in their order.
fn boards(page: &[Paged]) -> Vec<Option<String>> {
    page.iter()
        .map(|paged| paged.board.as_ref().map(|board| board.as_str().to_owned()))
        .collect()
}

/// Returns the lines of `page` as a follower reads them.
fn fed(page: Vec<Paged>) -> Vec<Fed> {
    page.into_iter().map(|paged| paged.line).collect()
}
