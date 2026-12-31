// SPDX-License-Identifier: Apache-2.0
//! What a door answers of the asks that wait in an organisation: a page of those that wait for its caller, or of every one that is not settled on the card that they name, the one put first first.
//!
//! Which cards the caller reads is asked of access's check as for a list of cards, once for each board, those that the policy hides among them, since no other list says that an ask on one waits. The words of an ask that is private are shown by the one rule that shows them on its card, so that neither the list nor the card tells what the other withholds.

use std::collections::{BTreeMap, BTreeSet};

use access_application::{Grants, Target};
use board_domain::Card;
use board_ports::{Failure, Fed, KeptAsk, ListedAsks, Store};
use hidden_text::hides;
use wire::access::Permission;
use wire::board::{AskPut, AskedCard, AsksPage, BoardId, CardId, CardKey, ListedAsk, Seq, Waiting};
use wire::endpoints::LONGEST_ANSWER;
use wire::log::Event;
use wire::policy::Board;
use wire::{Open, Page, Refusal, Time};

use super::listed::{Boards, most, reader, whole};
use super::page::guidance;
use super::{Reader, Said, Words, asking, judged_on, newer_card, put_hides};
use crate::act::permitted::as_checked;
use crate::commit::Sender;
use crate::failed::read_failed;
use crate::in_force::access_failed;
use crate::judging::Judging;

/// Which page of a list of asks a door asks for.
#[derive(Clone, Copy, Debug, Default)]
pub struct AsksAsked {
    /// The card whose asks the list holds, whomever they wait for. None where it holds those that wait for the caller, on every card.
    pub card: Option<CardId>,
    /// The line of the log that put the last ask of the page before, which the page before gives. None where it begins at the ask put first.
    pub after: Option<Seq>,
    /// The most asks that the page holds. None where it holds as many as a page may.
    pub limit: Option<usize>,
}

/// Returns the page that `asked` names of the asks that are not settled on the open cards that `sender` reads under `judging`, on the grants that a unit of its own reads by `access`: those that wait for `sender`, or, where `asked` names a card, every one of that card, by when each was put and then by the line that put it. Beside the page stand how many there are in all, the boards that hold them, and the log's last line as they were read. A card that they may not read, one that is closed and one that is not there answer alike: nothing in the page says that something was left out. A turn, which reads its own card alone, is listed none.
///
/// The page holds [`Page::MOST`] asks at the most, and ends before its answer passes [`LONGEST_ANSWER`], but that it always lists one where any stands there. An ask that is private stands in it without its words where `sender` may not read them.
///
/// # Errors
///
/// `not_permitted` where the credential of `sender` holds no `card.read`, as [`list_cards`](super::list_cards) says; `newer_card` where a newer program wrote the line that put an ask of the page, or the ask that comes next after it, since nothing else would say that it waits; and `busy` or `bug` where a store failed, as a read is answered, or where such a line does not read.
pub async fn list_asks<S: Store, A: Grants<S::Unit>>(
    store: &S,
    access: &A,
    judging: &Judging,
    sender: &Sender<'_>,
    asked: &AsksAsked,
) -> Result<AsksPage, Box<Refusal>> {
    let AsksAsked { card, after, limit } = *asked;
    let (most, read) = most(limit);
    let reader = reader(store, access, judging, sender, Boards::Every).await?;
    let kept = if reader.reads_none() {
        ListedAsks::default()
    } else {
        let read = store.asks(&reader, card, after, read).await;
        read.map_err(read_failed)?
    };
    let puts: Vec<Put> = kept
        .asks
        .into_iter()
        .filter_map(|ask| {
            let board = judging.board(&ask.board)?;
            Some(put(ask, board))
        })
        .collect::<Result<_, _>>()?;
    let withheld = withheld(store, access, judging, sender, &puts).await?;
    let told = puts.into_iter().map(|put| {
        let words = if withheld.contains(&put.line) {
            Words::Withheld
        } else {
            Words::Shown
        };
        Open::from(Waiting::Ask(told(put, words)))
    });
    Ok(AsksPage {
        page: Page::following(
            told.collect(),
            whole(kept.total),
            most,
            LONGEST_ANSWER,
            |last| match last {
                Open::Known(Waiting::Ask(ask)) => ask.line.get().to_string(),
                Open::Unknown(newer) => newer.to_string(),
            },
            |total, last| guidance(total, last, after.map(Seq::get), NONE),
        ),
        boards: kept.boards.into_iter().collect(),
        place: kept.head,
    })
}

/// What a page that lists no ask, and that was asked after none, says.
const NONE: &str = "No ask that the caller may see waits among those that were asked for.";

/// An ask of a page: as its line says that it was put, and its card.
struct Put {
    /// The number of its line.
    line: Seq,
    /// When it was put.
    asked: Time,
    /// The ask, as its line gives it.
    given: AskPut,
    /// Its card, as the list tells it.
    card: AskedCard,
}

/// Returns `ask`, of a card on `board`, as its line says that it was put.
///
/// # Errors
///
/// `newer_card` where a newer program wrote the line; and `bug` where it does not read, or puts no ask.
fn put(ask: KeptAsk, board: &Board) -> Result<Put, Box<Refusal>> {
    let KeptAsk {
        card: id,
        board: _,
        number,
        revision,
        title,
        card_type,
        line,
    } = ask;
    let card = AskedCard {
        id,
        key: CardKey::of(&board.prefix, number),
        title_hides: hides(&title),
        title,
        board: board.id.clone(),
        r#type: card_type,
        revision,
    };
    let unread = |seq: Seq| {
        read_failed(Failure::Unread(format!(
            "The line {}, which the card `{id}` keeps as one that put an ask, does not read as one.",
            seq.get()
        )))
    };
    match line {
        Fed::Line(entry) => {
            let (line, asked) = (entry.seq, entry.at);
            if let Event::AskPut(given) = entry.event {
                return Ok(Put {
                    line,
                    asked,
                    given,
                    card,
                });
            }
            Err(unread(line))
        }
        Fed::Newer {
            seq: _,
            card: _,
            kind,
            v,
        } => Err(newer_card(&card.key.to_string(), &kind, v)),
        Fed::Unread {
            seq,
            card: _,
            kind: _,
        } => Err(unread(seq)),
    }
}

/// Returns the lines of those of `puts` whose words `sender` is not shown, by what [`Said`] says of each on its card: the cards of those that are private are read, and access's check is asked who reads private words on a board only where some there would be left out, since each refusal of the check is a line of the program's log. The words of one whose card does not fold are left out, as [`judged_on`] says.
///
/// # Errors
///
/// `busy` or `bug` where a store failed, as a read is answered.
async fn withheld<S: Store, A: Grants<S::Unit>>(
    store: &S,
    access: &A,
    judging: &Judging,
    sender: &Sender<'_>,
    puts: &[Put],
) -> Result<BTreeSet<Seq>, Box<Refusal>> {
    let private: Vec<&Put> = puts.iter().filter(|put| put.given.private).collect();
    let mut cards = BTreeMap::new();
    for id in private.iter().map(|put| put.card.id) {
        if cards.contains_key(&id) {
            continue;
        }
        cards.insert(id, judged_on(store, id).await.map_err(read_failed)?);
    }
    let reads = |put: &Put, private: bool| {
        let reader = Reader {
            actor: *sender.caller.actor(),
            private,
        };
        words(
            put,
            cards.get(&put.card.id).and_then(Option::as_ref),
            reader,
        ) == Words::Shown
    };
    let left_out = private.iter().filter(|put| !reads(put, false));
    let boards: BTreeSet<&BoardId> = left_out.map(|put| &put.card.board).collect();
    if boards.is_empty() {
        return Ok(BTreeSet::new());
    }
    let asking = asking(judging, sender);
    let mut held = BTreeSet::new();
    let mut unit = store.begin().await.map_err(read_failed)?;
    for board in boards {
        let target = Target::Board(as_checked(board, judging));
        let (asked, judged) = asking
            .holds(access, unit, Permission::PrivateRead, target)
            .await
            .map_err(|failure| read_failed(access_failed(failure)))?;
        unit = asked;
        if judged.is_ok() {
            held.insert(board);
        }
    }
    // The unit wrote nothing, and is dropped.
    let still = private
        .iter()
        .filter(|put| !reads(put, held.contains(&put.card.board)));
    Ok(still.map(|put| put.line).collect())
}

/// Returns whether `reader` is shown the words of `put`, which are private, on `card`, where it folds and holds the ask.
fn words(put: &Put, card: Option<&Card>, reader: Reader) -> Words {
    let on = card.and_then(|card| Some((card, card.asks.get(&put.given.ask)?)));
    on.map_or(Words::Withheld, |(card, ask)| {
        Said::ask(ask).read_by(card, reader)
    })
}

/// Returns `put` as a list tells it, with its words where `words` says so, and whether they hide something.
fn told(put: Put, words: Words) -> ListedAsk {
    let Put {
        line,
        asked,
        given,
        card,
    } = put;
    let told = ListedAsk {
        line,
        ask: given.ask,
        kind: given.kind.clone(),
        asked,
        private: given.private,
        question: None,
        put_hides: false,
        options: Vec::new(),
        recommend: None,
        card,
    };
    match words {
        Words::Shown => ListedAsk {
            put_hides: put_hides(&given),
            question: Some(given.question),
            options: given.options,
            recommend: given.recommend,
            ..told
        },
        Words::Withheld => told,
    }
}
