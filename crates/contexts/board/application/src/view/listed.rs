// SPDX-License-Identifier: Apache-2.0
//! What a door answers of the open cards of an organisation: a page of those that its caller reads, the newest first, and the count of each column beside it.
//!
//! A list never hides a card that [`view`](super::view) answers the same caller, and never tells of one that it does not. So access's check is asked, once for each board, which of its cards the caller reads, and what it says narrows the page and the counts alike, inside the store's one read.

use std::num::NonZeroU16;

use access_application::Grants;
use board_ports::{Counted, Failure, KeptCard, ListReader, ListedCards, Store};
use hidden_text::hides;
use wire::board::{BoardId, CardFilter, CardKey, CardsPage, ColumnCount, ListedCard, Seq};
use wire::endpoints::{AFTER, LONGEST_ANSWER};
use wire::policy::Board;
use wire::{Page, Refusal};

use super::asking;
use crate::act::permitted::asking::Share;
use crate::act::permitted::unpermitted;
use crate::commit::Sender;
use crate::failed::{Doing, met};
use crate::in_force::access_failed;
use crate::judging::Judging;

/// Which page of a list of the open cards a door asks for.
#[derive(Clone, Debug, Default)]
pub struct CardsAsked {
    /// What the list is narrowed by.
    pub filter: CardFilter,
    /// The line of the log that created the last card of the page before, which the page before gives. None where it begins at the newest card.
    pub after: Option<Seq>,
    /// The most cards that the page holds. None where it holds as many as a page may.
    pub limit: Option<NonZeroU16>,
}

/// Returns the page that `asked` names of the open cards that `sender` reads under `judging`, on the grants that a unit of its own reads by `access`, the newest first by the line that created each, and beside it the count of each column, over every card that they read and that `asked` leaves, whatever its role: the two are read at one moment, and narrowed alike. A board that the policy hides is left out unless `asked` names it. A board that they may not read, one that the policy does not state and one that no card stands on answer alike: nothing in the page says that something was left out. A turn, which reads its own card alone, is listed none.
///
/// The page holds [`Page::MOST`] cards at the most, and ends before its answer passes [`LONGEST_ANSWER`], but that it always lists one where any stands there. A card is told as the store keeps it, so that one that holds a line which a newer program wrote is listed too, as that program left it.
///
/// # Errors
///
/// `not_permitted` where the credential of `sender` holds no `card.read`, as an automation's does not, whichever boards the policy states, hides or closes and whichever `asked` names; and `busy` or `bug` where a store failed, as a read is answered.
pub async fn list_cards<S: Store, A: Grants<S::Unit>>(
    store: &S,
    access: &A,
    judging: &Judging,
    sender: &Sender<'_>,
    asked: &CardsAsked,
) -> Result<CardsPage, Box<Refusal>> {
    let CardsAsked {
        filter,
        after,
        limit,
    } = asked;
    let most = limit.map_or(MOST, |limit| limit.min(MOST));
    let reader = reader(store, access, judging, sender, filter.board.as_ref()).await?;
    // Whoever reads none of what they ask for is answered with no read of the cards, so that no store is asked for a board by a name that the policy does not state, which may be a text that the store cannot hold.
    let kept = if reader.reads_none() {
        ListedCards::default()
    } else {
        store
            .listed(&reader, filter, *after, most.saturating_add(1))
            .await
            .map_err(failed)?
    };
    let total = kept
        .counts
        .iter()
        .filter(|counted| filter.role.is_none_or(|role| counted.role == role.into()))
        .fold(0, |total: u64, counted| total.saturating_add(counted.cards));
    let cards = kept.cards.into_iter().filter_map(|card| {
        let board = judging.board(&card.board)?;
        Some(told(card, board))
    });
    Ok(CardsPage {
        page: Page::following(
            cards.collect(),
            whole(total),
            most.get().into(),
            LONGEST_ANSWER,
            |last| last.created.get().to_string(),
            |total, last| guidance(total, last, *after),
        ),
        columns: kept.counts.into_iter().map(column).collect(),
    })
}

/// The most cards that a page holds.
const MOST: NonZeroU16 = NonZeroU16::MIN.saturating_add(99);

/// Returns the refusal that a failure of the store answers a read of the list.
fn failed(failure: Failure) -> Box<Refusal> {
    met(failure, Doing::Reading)
}

/// Returns `sender` as the reader of a list, with what they read of each board that `judging` states, by what the check says once for each: of the board `named` alone where it is given, and else of every board but those that the policy hides.
///
/// # Errors
///
/// As [`list_cards`] says.
async fn reader<S: Store, A: Grants<S::Unit>>(
    store: &S,
    access: &A,
    judging: &Judging,
    sender: &Sender<'_>,
    named: Option<&BoardId>,
) -> Result<ListReader, Box<Refusal>> {
    let mut reader = ListReader {
        actor: *sender.caller.actor(),
        whole: Vec::new(),
        reported: Vec::new(),
        owned: Vec::new(),
    };
    let asking = asking(judging, sender);
    // The unit writes nothing, and is dropped.
    let mut unit = store.begin().await.map_err(failed)?;
    let boards = judging.boards.iter();
    for board in boards.filter(|board| named.map_or(!board.hidden, |named| board.id == *named)) {
        let (asked, share) = asking
            .share(access, unit, &board.id)
            .await
            .map_err(|failure| failed(access_failed(failure)))?;
        unit = asked;
        match share {
            Share::Whole => reader.whole.push(board.id.clone()),
            Share::Theirs { reported, owned } => {
                reader.reported.extend(reported.then(|| board.id.clone()));
                reader.owned.extend(owned.then(|| board.id.clone()));
            }
        }
    }
    // Whoever reads none is answered that there is none, whichever boards were asked of, or though none was; but where their credential reads no card, they are told that.
    if reader.reads_none() {
        let (_, held) = asking
            .within_ceiling(access, unit)
            .await
            .map_err(|failure| failed(access_failed(failure)))?;
        held.map_err(|refused| unpermitted(&refused))?;
    }
    Ok(reader)
}

/// Returns what a page of a list of `total` cards, asked after the line `after`, says where more stand after `last`, the last that it lists; or, where it lists none, that none does.
fn guidance(total: u32, last: Option<&ListedCard>, after: Option<Seq>) -> String {
    match (last, after) {
        (Some(last), _) => {
            let last = last.created.get();
            format!(
                "More of the {total} stand after these: ask again as you asked, with `{AFTER}={last}`, for the next page."
            )
        }
        (None, Some(after)) => {
            let after = after.get();
            format!("Of the {total} in all, none stands after `{after}`.")
        }
        (None, None) => {
            "No open card that the caller may see is among those that were asked for.".to_owned()
        }
    }
}

/// Returns `card`, on `board`, as a list tells it.
fn told(card: KeptCard, board: &Board) -> ListedCard {
    let KeptCard {
        id,
        board: _,
        number,
        revision,
        listed,
    } = card;
    ListedCard {
        id,
        key: CardKey::of(&board.prefix, number),
        board: board.id.clone(),
        created: listed.created,
        revision,
        title_hides: hides(&listed.title),
        title: listed.title,
        r#type: listed.card_type,
        role: listed.role,
        since: listed.since,
        holder: listed.holder,
        owner: listed.owner,
        reporter: listed.reporter,
        engineer: listed.engineer,
        tags: listed.tags,
    }
}

/// Returns `counted` as a page says it.
fn column(counted: Counted) -> ColumnCount {
    let Counted {
        role,
        cards,
        oldest,
    } = counted;
    ColumnCount {
        role,
        cards: whole(cards),
        oldest,
    }
}

/// Returns `cards`, a count, as a page says it: one past its number is said as the most that it holds.
fn whole(cards: u64) -> u32 {
    u32::try_from(cards).unwrap_or(u32::MAX)
}
