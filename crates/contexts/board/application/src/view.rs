// SPDX-License-Identifier: Apache-2.0
//! What a door answers of a card: the card found by its id or its key, and its view under the policy in force, to whoever may read it; and the card that a command is sent to. Who is shown private words is decided here, once. In `feed`, what a door answers of the feed, and in `asked`, of a list of the asks that wait, whose private words are each shown by that one rule; in `listed`, of a list of the open cards, which holds no words but a card's title; and in `turn`, what a turn is told of its own card, by the same view.

mod asked;
mod feed;
mod listed;
pub(crate) mod page;
mod turn;

use std::num::NonZeroU16;

use access_application::{Grants, Target};
use board_domain::{Ask, Card, Comment, Gate, Settling, Standing};
use board_ports::{Failure, Read, Store};
use hidden_text::hides;
use wire::access::Permission;
use wire::board::{self as published, ActorId, Addressee, CardId, CardKey, CardView, CommentId};
use wire::{Code, Open, Refusal};

use crate::act::permitted::as_checked;
use crate::act::permitted::asking::{Asking, told_newer};
use crate::commit::{Addressed, Sender, nameless};
use crate::failed::{Doing, met};
use crate::in_force::access_failed;
use crate::judging::{Judging, gate};
use crate::lookups;

pub use asked::{AsksAsked, list_asks};
pub use feed::feed;
pub use listed::{CardsAsked, list_cards};
pub use turn::turn_card;

/// Returns the card that `named` names, by its id or its key, as the store reads it outside any unit, under `judging`, or the store's failure; none where no card has it.
///
/// # Errors
///
/// `bad_ref` where `named` is neither an id nor a key.
async fn found<S: Store>(
    store: &S,
    judging: &Judging,
    named: &str,
) -> Result<Result<Option<Read>, Failure>, Box<Refusal>> {
    if let Ok(id) = named.parse::<CardId>() {
        Ok(store.read_card(id).await)
    } else if let Ok(key) = named.parse::<CardKey>() {
        Ok(lookups::card(store, judging, &key).await)
    } else {
        Err(Box::new(Refusal::new(
            Code::BadRef,
            &format!(
                "`{named}` names no card: a card is named by its id, a UUID, or by its key, its board's prefix in capitals, `-` and its number from 1."
            ),
        )))
    }
}

/// Refuses the card that `named` names, which holds a line of the kind `kind` in its shape `v` that a newer program wrote.
fn newer_card(named: &str, kind: &str, v: NonZeroU16) -> Box<Refusal> {
    Box::new(Refusal::new(
        Code::NewerCard,
        &format!(
            "The card `{named}` holds a line, `{kind}` of version {v}, that a newer program wrote, and this one does not read it."
        ),
    ))
}

/// Returns the card that `sender` names for a command, by its id or its key, `named`. A key that no card has is no refusal here, so that a command to it is answered as one to a card that is hidden: by its key's receipt first, and else by a `no_card` that its key keeps. The key of a card that holds a line that a newer program wrote is one that no card has, but to a sender who reads the cards of its board, by the grants that a unit of its own reads by `access`.
///
/// # Errors
///
/// `bad_ref` where `named` is neither an id nor a key; `newer_card` where the card holds such a line and `sender` reads its board's cards; and `busy` or `bug` where a store failed, as a command is answered before its unit's end.
pub async fn card_addressed<S: Store, A: Grants<S::Unit>>(
    store: &S,
    access: &A,
    judging: &Judging,
    sender: &Sender<'_>,
    named: &str,
) -> Result<Addressed, Box<Refusal>> {
    if let Ok(id) = named.parse::<CardId>() {
        return Ok(Addressed::Id(id));
    }
    let failed = |failure| met(failure, Doing::Sending);
    let read = found(store, judging, named).await?.map_err(failed)?;
    let card = match &read {
        None => None,
        Some(Read::Card(card)) => Some(card.id),
        Some(newer @ Read::Newer { board: _, kind, v }) => {
            let unit = store.begin().await.map_err(failed)?;
            // The unit wrote nothing, and is dropped.
            let (_, judged) = asking(judging, sender)
                .reads(access, unit, newer, None)
                .await
                .map_err(|failure| failed(access_failed(failure)))?;
            if told_newer(&judged) {
                return Err(newer_card(named, kind, *v));
            }
            None
        }
    };
    let key = named.parse::<CardKey>().map_err(Box::new)?;
    Ok(Addressed::Key { key, card })
}

/// Returns what asks the check of `sender` for a read, under `judging`: a turn with no board of its own card, so that it reads that card alone.
const fn asking<'a>(judging: &'a Judging, sender: &Sender<'a>) -> Asking<'a> {
    Asking {
        judging,
        sender: *sender,
        own: None,
    }
}

/// Returns the view of the card that `named` names, by its id or its key, as `sender` reads it under `judging`, where the check says that they read it, as it judges a command to it: they hold `card.read` on it, by a grant or by who they are to it, on the grants that a unit of its own reads by `access`, which writes nothing and locks nothing. A card that they may not read is answered in the words of one that is not there, whatever it holds.
///
/// The view is all of the card but what a person decided of it, which it shows as the gate that its board gives it, and but the private words of each comment and ask that `sender` neither wrote nor is whom they are for, where they hold no `private.read` on the card's board. Beside each title, body, comment and ask whose words it shows, those that settled an ask among them, it says whether they hold hidden text.
///
/// # Errors
///
/// `bad_ref` where `named` is neither an id nor a key; `no_card` where no card has it, and where `sender` may not read the card that has it; `newer_card` where they may, and the card holds a line that a newer program wrote; `bug` where they may, and a line of it does not read; and `busy` or `bug` where a store failed, as a read is answered, or where the policy does not state the card's board, since each card's board was stated when it was created.
pub async fn view<S: Store, A: Grants<S::Unit>>(
    store: &S,
    access: &A,
    judging: &Judging,
    sender: &Sender<'_>,
    named: &str,
) -> Result<CardView, Box<Refusal>> {
    let asking = asking(judging, sender);
    let by_id = named.parse::<CardId>().ok();
    let (read, target) = match found(store, judging, named).await? {
        Ok(Some(read)) => {
            let target = asking.card(&read, by_id);
            (Ok(read), target)
        }
        Ok(None) => return Err(nameless(named)),
        Err(Failure::Unread(unread)) => {
            // Where the card's row keeps no board's id, nobody can say who reads the card.
            let Some(board) = &unread.board else {
                return Err(nameless(named));
            };
            let target = asking.unfolded(board, by_id);
            (Err(unread), target)
        }
        Err(failure) => return Err(met(failure, Doing::Reading)),
    };
    let failed = |failure| met(access_failed(failure), Doing::Reading);
    let unit = store
        .begin()
        .await
        .map_err(|failure| met(failure, Doing::Reading))?;
    let (unit, judged) = asking
        .holds(access, unit, Permission::CardRead, target)
        .await
        .map_err(failed)?;
    if judged.is_err() {
        return Err(nameless(named));
    }
    let card = match read {
        Ok(Read::Card(card)) => *card,
        Ok(Read::Newer { board: _, kind, v }) => return Err(newer_card(named, &kind, v)),
        Err(unread) => return Err(met(Failure::Unread(unread), Doing::Reading)),
    };
    let mut reader = Reader {
        actor: *sender.caller.actor(),
        private: false,
    };
    // Asked only where the card holds words that hang on it, since each refusal of the check
    // is a line of the program's log.
    if withholds(&card, reader) {
        let board = Target::Board(as_checked(&card.board, judging));
        // The unit wrote nothing, and is dropped.
        let (_, judged) = asking
            .holds(access, unit, Permission::PrivateRead, board)
            .await
            .map_err(failed)?;
        reader.private = judged.is_ok();
    }
    viewed(card, judging, reader)
}

/// Returns the view of `card` under `judging`, as `reader`, who may read it, is shown it.
///
/// # Errors
///
/// `bug` where the policy states no board of the card's.
fn viewed(card: Card, judging: &Judging, reader: Reader) -> Result<CardView, Box<Refusal>> {
    let Some(board) = judging.board(&card.board) else {
        return Err(Box::new(Refusal::new(
            Code::Bug,
            &format!(
                "The card `{}` is on the board `{}`, which the policy in force does not state.",
                card.id, card.board
            ),
        )));
    };
    let key = CardKey::of(&board.prefix, card.number);
    let (comments, asks) = words(&card, reader);
    let gate = gate(&card, judging).map(|gate| {
        match gate {
            Gate::Gated => published::Gate::Gated,
            Gate::Ungated => published::Gate::Ungated,
            Gate::Untyped => published::Gate::Untyped,
        }
        .into()
    });
    Ok(CardView {
        id: card.id,
        key,
        board: card.board,
        number: card.number,
        title_hides: hides(&card.title),
        title: card.title,
        body_hides: hides(&card.body),
        body: card.body,
        r#type: card.card_type,
        priority: card.priority,
        reporter: card.reporter,
        creator: card.creator,
        engineer: card.engineer,
        holder: card.holder,
        role: card.role,
        from: card.from,
        revision: card.revision,
        gate,
        closed: card.closed.map(|closed| published::ClosedView {
            at: closed.at,
            how: closed.how,
        }),
        pieces: card.pieces,
        tags: card.tags.into_values().collect(),
        paused: card.paused.map(|paused| published::PausedView {
            by: paused.by,
            via: paused.via,
            at: paused.at,
        }),
        links: card.links.into_values().collect(),
        comments,
        files: card.files.into_values().collect(),
        asks,
        checks: card
            .checks
            .into_iter()
            .map(|check| published::CheckView {
                setter: check.setter,
                set: check.set,
            })
            .collect(),
        proof: card.proof,
        brief: card.brief.map(|brief| published::BriefView {
            comment: brief.comment,
            revision: brief.revision,
            at: brief.at,
        }),
        channel: Some(card.channel),
        owner: Some(card.owner),
    })
}

/// Returns whether `card` holds words that `reader` is not shown.
fn withholds(card: &Card, reader: Reader) -> bool {
    let comments = card.comments.values().map(Said::comment);
    let asks = card.asks.values().map(Said::ask);
    comments
        .chain(asks)
        .any(|said| said.read_by(card, reader) == Words::Withheld)
}

/// Returns the views of the comments and of the asks on `card`, as `reader` is shown them.
fn words(card: &Card, reader: Reader) -> (Vec<published::CommentView>, Vec<published::AskView>) {
    let comments = card
        .comments
        .iter()
        .map(|(id, comment)| {
            let words = Said::comment(comment).read_by(card, reader);
            comment_view(*id, comment.clone(), words)
        })
        .collect();
    let asks = card
        .asks
        .values()
        .map(|ask| ask_view(ask.clone(), Said::ask(ask).read_by(card, reader)))
        .collect();
    (comments, asks)
}

/// Whether a reader is shown words.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Words {
    /// They are shown.
    Shown,
    /// They are left out.
    Withheld,
}

/// Whoever reads a card, as far as its private words ask.
#[derive(Clone, Copy, Debug)]
struct Reader {
    /// Who they are.
    actor: ActorId,
    /// Whether they hold `private.read` on the card's board.
    private: bool,
}

/// Returns the card `id` as `store` reads it outside any unit, for whoever judges by it who is shown its private words. None where the store holds none, and where it does not fold, since a newer program wrote a line of it or one of its lines does not read: nobody can then say who reads its private words, so none are shown.
///
/// # Errors
///
/// Any other failure of the store's read.
async fn judged_on<S: Store>(store: &S, id: CardId) -> Result<Option<Card>, Failure> {
    match store.read_card(id).await {
        Ok(Some(Read::Card(card))) => Ok(Some(*card)),
        Ok(
            Some(Read::Newer {
                board: _,
                kind: _,
                v: _,
            })
            | None,
        )
        | Err(Failure::Unread(_)) => Ok(None),
        Err(failure) => Err(failure),
    }
}

/// Words on a card, by who wrote them and for whom.
struct Said<'a> {
    /// Who wrote them.
    author: ActorId,
    /// Whom they are for.
    to: &'a Open<Addressee>,
    /// Whether they are private.
    private: bool,
}

impl<'a> Said<'a> {
    /// Returns the words of `comment`.
    const fn comment(comment: &'a Comment) -> Self {
        Self {
            author: comment.author,
            to: &comment.to,
            private: comment.private,
        }
    }

    /// Returns the words of `ask`: its question and options, its answer, and why it was withdrawn.
    const fn ask(ask: &'a Ask) -> Self {
        Self {
            author: ask.asker,
            to: &ask.put.to,
            private: ask.put.private,
        }
    }

    /// Returns whether `reader`, who reads `card`, is shown the words on it. It is the one place that decides it, for the card's view, for the feed's lines and for a list of asks: words that are not private, to every reader; private words, to their author, to whom they are for, and to whoever holds `private.read` on the card's board; and to no one else, the reporters of the cards closed as duplicates among them, whom the card alone does not name.
    fn read_by(&self, card: &Card, reader: Reader) -> Words {
        let theirs = self.author == reader.actor || card.addresses(self.to, reader.actor);
        if !self.private || theirs || reader.private {
            Words::Shown
        } else {
            Words::Withheld
        }
    }
}

/// Returns the view of the comment `id`, `comment`, with its words, and whether they hide something, where `words` says so.
fn comment_view(id: CommentId, comment: Comment, words: Words) -> published::CommentView {
    let body = (words == Words::Shown).then_some(comment.body);
    published::CommentView {
        comment: id,
        author: comment.author,
        via: comment.via,
        at: comment.at,
        reply_to: comment.reply_to,
        to: comment.to,
        private: comment.private,
        body_hides: body.as_deref().is_some_and(hides),
        body,
        revision: comment.revision,
        standing: standing(comment.standing).into(),
    }
}

/// Returns the view of `ask`: whom it is for, and how it was settled, by whom and when, to every reader; and, where `words` says so, the ask as it was put, the option and the words that answered it and why it was withdrawn, and whether these hide something.
fn ask_view(ask: Ask, words: Words) -> published::AskView {
    let shown = words == Words::Shown;
    let (settled_by, settled_at) = ask
        .settled
        .as_ref()
        .map(|settled| (settled.by, settled.at))
        .unzip();
    let view = published::AskView {
        ask: ask.put.ask,
        to: ask.put.to.clone(),
        private: ask.put.private,
        put_hides: shown && put_hides(&ask.put),
        put: shown.then_some(ask.put),
        asker: ask.asker,
        shown: ask.shown,
        settled: None,
        settled_by,
        settled_at,
        option: None,
        words: None,
        reason: None,
        settled_hides: false,
    };
    match ask.settled.map(|settled| settled.how) {
        None => view,
        Some(Settling::Answered { option, words }) => published::AskView {
            settled: Some(published::Settling::Answered.into()),
            option: option.filter(|_| shown),
            settled_hides: shown && words.as_deref().is_some_and(hides),
            words: words.filter(|_| shown),
            ..view
        },
        Some(Settling::Withdrawn { reason }) => published::AskView {
            settled: Some(published::Settling::Withdrawn.into()),
            settled_hides: shown && hides(&reason),
            reason: shown.then_some(reason),
            ..view
        },
    }
}

/// Returns whether an ask, as it was put, holds hidden text: in its question, or in the key or the text of an option.
fn put_hides(put: &published::AskPut) -> bool {
    hides(&put.question)
        || put
            .options
            .iter()
            .any(|option| hides(option.key.as_str()) || hides(&option.text))
}

/// Returns whether a comment stands, as the view writes it.
const fn standing(standing: Standing) -> published::Standing {
    match standing {
        Standing::Stands => published::Standing::Stands,
        Standing::Withdrawn => published::Standing::Withdrawn,
    }
}
