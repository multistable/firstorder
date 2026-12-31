// SPDX-License-Identifier: Apache-2.0
//! What a door answers of the asks that wait in an organisation: a page of those that wait for its caller, or of every one that is not settled on the card that they name, the one put first first.
//!
//! Which cards the caller reads is asked of access's check as for a list of cards, once for each board, those that the policy hides among them, since no other list says that an ask on one waits. The words of an ask that is private, and its kind among them, are shown by the one rule that shows them on its card, so that neither the list nor the card tells what the other withholds. An ask whose line this program does not read stands in the page in its own place, told by its card alone, and holds up none of the others.

use std::collections::{BTreeMap, BTreeSet};

use access_application::{Grants, Target};
use board_domain::Card;
use board_ports::{Fed, KeptAsk, ListedAsks, Store};
use hidden_text::hides;
use wire::access::Permission;
use wire::board::{
    AskId, AskPut, AskedCard, AsksPage, BoardId, CardId, CardKey, ListedAsk, Seq, UnreadableAsk,
    UnreadableWhy, Waiting,
};
use wire::endpoints::LONGEST_ANSWER;
use wire::log::{Entry, Event};
use wire::policy::Board;
use wire::{Open, Page, Refusal, Time};

use super::listed::{Boards, most, reader, whole};
use super::page::guidance;
use super::{Reader, Said, Words, asking, judged_on, put_hides};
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
/// The page holds [`Page::MOST`] asks at the most, and ends before its answer passes [`LONGEST_ANSWER`], but that it always lists one where any stands there. An ask that is private stands in it without its words and its kind where `sender` may not read them, and one whose line this program does not read as [`Waiting::Unreadable`].
///
/// # Errors
///
/// `not_permitted` where the credential of `sender` holds no `card.read`, as [`list_cards`](super::list_cards) says; and `busy` or `bug` where a store failed, as a read is answered.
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
    let asks: Vec<Found> = kept
        .asks
        .into_iter()
        .filter_map(|ask| {
            let board = judging.board(&ask.board)?;
            Some(found(ask, board))
        })
        .collect();
    let withheld = withheld(store, access, judging, sender, &asks).await?;
    let told = asks.into_iter().map(|ask| {
        let words = if withheld.contains(&ask.line) {
            Words::Withheld
        } else {
            Words::Shown
        };
        Open::from(told(ask, words))
    });
    Ok(AsksPage {
        page: Page::following(
            told.collect(),
            whole(kept.total),
            most,
            LONGEST_ANSWER,
            |last| match last {
                Open::Known(Waiting::Ask(ask)) => ask.line.get().to_string(),
                Open::Known(Waiting::Unreadable(ask)) => ask.line.get().to_string(),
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

/// An ask of a page: its card, and what this program reads of its line.
struct Found {
    /// The number of its line.
    line: Seq,
    /// Its card, as the list tells it.
    card: AskedCard,
    /// The ask, as its line says that it was put; or why the line does not read.
    read: Result<Put, UnreadableWhy>,
}

/// An ask, as its line says that it was put.
struct Put {
    /// When it was put.
    asked: Time,
    /// The ask, as its line gives it.
    given: AskPut,
}

/// Returns `ask`, of a card on `board`, with what its line reads as.
fn found(ask: KeptAsk, board: &Board) -> Found {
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
    let (line, read) = match line {
        Fed::Line(entry) => (entry.seq, put(*entry)),
        Fed::Newer {
            seq,
            card: _,
            kind: _,
            v: _,
        } => (seq, Err(UnreadableWhy::Newer)),
        Fed::Unread {
            seq,
            card: _,
            kind: _,
        } => (seq, Err(UnreadableWhy::Spoilt)),
    };
    Found { line, card, read }
}

/// Returns the ask that `entry` puts. One that puts none, though its card keeps it as one that does, is spoilt.
fn put(entry: Entry) -> Result<Put, UnreadableWhy> {
    if let Event::AskPut(given) = entry.event {
        return Ok(Put {
            asked: entry.at,
            given,
        });
    }
    Err(UnreadableWhy::Spoilt)
}

/// Returns the lines of those of `asks` whose words `sender` is not shown, by what [`Said`] says of each on its card: the cards of those that are private are read, and access's check is asked who reads private words on a board only where some there would be left out, since each refusal of the check is a line of the program's log. The words of one whose card does not fold are left out, as [`judged_on`] says.
///
/// # Errors
///
/// `busy` or `bug` where a store failed, as a read is answered.
async fn withheld<S: Store, A: Grants<S::Unit>>(
    store: &S,
    access: &A,
    judging: &Judging,
    sender: &Sender<'_>,
    asks: &[Found],
) -> Result<BTreeSet<Seq>, Box<Refusal>> {
    let private: Vec<(&Found, AskId)> = asks
        .iter()
        .filter_map(|found| {
            let given = &found.read.as_ref().ok()?.given;
            given.private.then_some((found, given.ask))
        })
        .collect();
    let mut cards = BTreeMap::new();
    for id in private.iter().map(|(found, _)| found.card.id) {
        if cards.contains_key(&id) {
            continue;
        }
        cards.insert(id, judged_on(store, id).await.map_err(read_failed)?);
    }
    let reads = |(found, ask): &(&Found, AskId), private: bool| {
        let reader = Reader {
            actor: *sender.caller.actor(),
            private,
        };
        let card = cards.get(&found.card.id).and_then(Option::as_ref);
        words(*ask, card, reader) == Words::Shown
    };
    let left_out = private.iter().filter(|ask| !reads(ask, false));
    let boards: BTreeSet<&BoardId> = left_out.map(|(found, _)| &found.card.board).collect();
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
        .filter(|ask| !reads(ask, held.contains(&ask.0.card.board)));
    Ok(still.map(|(found, _)| found.line).collect())
}

/// Returns whether `reader` is shown the words of `ask`, which are private, on `card`, where it folds and holds the ask.
fn words(ask: AskId, card: Option<&Card>, reader: Reader) -> Words {
    let on = card.and_then(|card| Some((card, card.asks.get(&ask)?)));
    on.map_or(Words::Withheld, |(card, ask)| {
        Said::ask(ask).read_by(card, reader)
    })
}

/// Returns `found` as a list tells it: with its words and its kind where `words` says so, and whether the words hide something; or, where its line does not read, by its card and why.
fn told(found: Found, words: Words) -> Waiting {
    let Found { line, card, read } = found;
    let Put { asked, given } = match read {
        Ok(put) => put,
        Err(why) => {
            let why = why.into();
            return Waiting::Unreadable(UnreadableAsk { line, why, card });
        }
    };
    let told = ListedAsk {
        line,
        ask: given.ask,
        to: given.to.clone(),
        kind: None,
        asked,
        private: given.private,
        question: None,
        put_hides: false,
        options: Vec::new(),
        recommend: None,
        card,
    };
    Waiting::Ask(match words {
        Words::Shown => ListedAsk {
            put_hides: put_hides(&given),
            kind: Some(given.kind),
            question: Some(given.question),
            options: given.options,
            recommend: given.recommend,
            ..told
        },
        Words::Withheld => told,
    })
}
