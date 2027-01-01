// SPDX-License-Identifier: Apache-2.0
//! A card opened to its reader: found by its id or its key, with its lines, in a unit that reads one moment, once access's check says that they read it. It is the one way in to a read of one card, for the card's view and for a context above that tells something else of the card.

use access_application::Grants;
use board_domain::Card;
use board_ports::{CardNamed, Failure, Read, Store, Unread};
use wire::Refusal;
use wire::access::Permission;
use wire::board::{CardId, CardKey};
use wire::log::Entry;

use super::{asking, newer_card, unnamed, unstated};
use crate::act::permitted::asking::Asking;
use crate::commit::{Sender, nameless};
use crate::failed::{Doing, met};
use crate::in_force::access_failed;
use crate::judging::Judging;

/// A card as its reader opened it, in the unit `U` of the store that it was read in.
#[derive(Debug)]
pub struct Opened<U> {
    /// The unit, which reads one moment, that of the card and its lines, writes nothing and locks nothing. It is dropped, never finished.
    pub unit: U,
    /// The card.
    pub card: Card,
    /// Every line of it, in the card's order.
    pub lines: Vec<Entry>,
}

/// Returns the card that `named` names, by its id or its key, with its lines, as `sender` reads it under `judging`, where the check says that they read it, as it judges a command to it: they hold `card.read` on it, by a grant or by who they are to it, on the grants that the unit of the read reads by `access`. A card that they may not read is answered in the words of one that is not there, whatever it holds, and the store and the check are asked the same of either, but that the store begins one unit more for a card that holds a line which does not read: of a card that is not there the check is asked as of nobody's card on its board, were it closed.
///
/// # Errors
///
/// `bad_ref` where `named` is neither an id nor a key; `no_card` where no card has it, and where `sender` may not read the card that has it; `newer_card` where they may, and the card holds a line that a newer program wrote; `bug` where they may, and a line of it does not read, or the policy does not state its board, since each card's board was stated when it was created; and `busy` or `bug` where a store failed, as a read is answered.
pub async fn opened<S: Store, A: Grants<S::Unit>>(
    store: &S,
    access: &A,
    judging: &Judging,
    sender: &Sender<'_>,
    named: &str,
) -> Result<Opened<S::Unit>, Box<Refusal>> {
    let failed = |failure| met(failure, Doing::Reading);
    let asking = asking(judging, sender);
    let by_id = named.parse::<CardId>().ok();
    let key = named.parse::<CardKey>().ok();
    let mut boards = judging.boards.iter();
    let of_key = (key.as_ref()).and_then(|key| boards.find(|board| &board.prefix == key.prefix()));
    let nobodys = CardId::of_bytes([0; 16]);
    let spot = match (by_id, &key, of_key) {
        (Some(id), _, _) => CardNamed::Id(id),
        (None, Some(key), Some(board)) => CardNamed::Numbered(board.id.clone(), key.number()),
        // No board has the prefix: the store is asked for a card all the same, and its answer
        // is not read, since the key names none.
        (None, Some(_), None) => CardNamed::Id(nobodys),
        (None, None, _) => return Err(unnamed(named)),
    };
    let (unit, found) = match store.begin_on(&spot).await {
        Ok((unit, whole)) => (unit, whole.map(Ok)),
        Err(Failure::Unread(unread)) => {
            let unit = store.begin().await.map_err(failed)?;
            (unit, Some(Err(unread)))
        }
        Err(failure) => return Err(failed(failure)),
    };
    let found = found.filter(|_| by_id.is_some() || of_key.is_some());
    // The board of a card that is not there: its key's, or any, which none of the check's
    // answers names.
    let Some(of_none) = of_key.or_else(|| judging.boards.first()) else {
        return Err(nameless(named));
    };
    let target = match &found {
        Some(Ok(whole)) => asking.card(&whole.read, by_id),
        Some(Err(Unread {
            board: Some(board),
            sentence: _,
        })) => asking.unfolded(board, by_id),
        // Where the card's row keeps no board's id, nobody can say who reads the card.
        Some(Err(Unread {
            board: None,
            sentence: _,
        }))
        | None => Asking::nobodys(of_none.id.clone(), by_id.unwrap_or(nobodys)),
    };
    let (unit, judged) = asking
        .holds(access, unit, Permission::CardRead, target)
        .await
        .map_err(|failure| failed(access_failed(failure)))?;
    let (Some(whole), Ok(())) = (found, judged) else {
        return Err(nameless(named));
    };
    match whole {
        Ok(whole) => match whole.read {
            Read::Card(card) if judging.board(&card.board).is_none() => Err(unstated(&card)),
            Read::Card(card) => Ok(Opened {
                unit,
                card: *card,
                lines: whole.lines,
            }),
            Read::Newer { board: _, kind, v } => Err(newer_card(named, &kind, v)),
        },
        Err(Unread {
            board: None,
            sentence: _,
        }) => Err(nameless(named)),
        Err(unread) => Err(failed(Failure::Unread(unread))),
    }
}
