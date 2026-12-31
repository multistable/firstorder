// SPDX-License-Identifier: Apache-2.0
//! What a door answers of the open cards of an organisation: a page of those that its caller reads, the newest first, and the count of each column beside it.
//!
//! A list never hides a card that [`view`](super::view) answers the same caller, and never tells of one that it does not. So access's check is asked, once for each board, which of its cards the caller reads, and what it says narrows the page and the counts alike, inside the store's one read.

use std::num::NonZeroU16;

use access_application::Grants;
use board_ports::{Counted, KeptCard, ListReader, ListedCards, Store};
use hidden_text::hides;
use wire::board::{BoardId, CardFilter, CardKey, CardsPage, ColumnCount, ListedCard, Seq};
use wire::endpoints::LONGEST_ANSWER;
use wire::policy::Board;
use wire::{Page, Refusal};

use super::asking;
use super::page::guidance;
use crate::act::permitted::unpermitted;
use crate::commit::Sender;
use crate::failed::read_failed;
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
    pub limit: Option<usize>,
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
    let (most, read) = most(*limit);
    let boards = filter.board.as_ref().map_or(Boards::Shown, Boards::Named);
    let reader = reader(store, access, judging, sender, boards).await?;
    // Whoever reads none of what they ask for is answered with no read of the cards, so that no store is asked for a board by a name that the policy does not state, which may be a text that the store cannot hold.
    let kept = if reader.reads_none() {
        ListedCards::default()
    } else {
        store
            .listed(&reader, filter, *after, read)
            .await
            .map_err(read_failed)?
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
            most,
            LONGEST_ANSWER,
            |last| last.created.get().to_string(),
            |total, last| guidance(total, last, after.map(Seq::get), NONE),
        ),
        columns: kept.counts.into_iter().map(column).collect(),
    })
}

/// What a page that lists no card, and that was asked after none, says.
const NONE: &str = "No open card that the caller may see is among those that were asked for.";

/// Which boards of the policy a list is of.
#[derive(Clone, Copy, Debug)]
pub(super) enum Boards<'a> {
    /// The one that is named, though the policy hides it.
    Named(&'a BoardId),
    /// Every one but those that the policy hides.
    Shown,
    /// Every one, those that the policy hides among them.
    Every,
}

/// Returns `sender` as the reader of a list, with what they read of each board that `judging` states and that `of` holds, by what the check says once for each.
///
/// # Errors
///
/// As [`list_cards`] says.
pub(super) async fn reader<S: Store, A: Grants<S::Unit>>(
    store: &S,
    access: &A,
    judging: &Judging,
    sender: &Sender<'_>,
    of: Boards<'_>,
) -> Result<ListReader, Box<Refusal>> {
    let asking = asking(judging, sender);
    let boards = judging.boards.iter().filter(|board| match of {
        Boards::Named(named) => board.id == *named,
        Boards::Shown => !board.hidden,
        Boards::Every => true,
    });
    let boards: Vec<&BoardId> = boards.map(|board| &board.id).collect();
    // The unit writes nothing, and is dropped.
    let unit = store.begin().await.map_err(read_failed)?;
    let (unit, reader) = asking
        .reader(access, unit, &boards)
        .await
        .map_err(|failure| read_failed(access_failed(failure)))?;
    // Whoever reads none is answered that there is none, whichever boards were asked of, or though none was; but where their credential reads no card, they are told that.
    if reader.reads_none() {
        let (_, held) = asking
            .within_ceiling(access, unit)
            .await
            .map_err(|failure| read_failed(access_failed(failure)))?;
        held.map_err(|refused| unpermitted(&refused))?;
    }
    Ok(reader)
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

/// Returns `counted`, how many a store counts, as a page says it: one past its number is said as the most that it holds.
pub(super) fn whole(counted: u64) -> u32 {
    u32::try_from(counted).unwrap_or(u32::MAX)
}

/// Returns how many a page that is asked for `limit` things holds at the most, and how many its store is asked for, one more, so that the page says whether more stand.
pub(super) fn most(limit: Option<usize>) -> (usize, NonZeroU16) {
    let most = limit.map_or(Page::<()>::MOST, |limit| limit.min(Page::<()>::MOST));
    let read = NonZeroU16::MIN.saturating_add(u16::try_from(most).unwrap_or(u16::MAX));
    (most, read)
}
