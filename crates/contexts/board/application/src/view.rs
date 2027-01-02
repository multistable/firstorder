// SPDX-License-Identifier: Apache-2.0
//! What a door answers of a card: its view under the policy in force, to whoever may read it, as `opened` finds the card and lets its reader in; and the card that a command is sent to. Who is shown private words is decided here, once. In `feed`, what a door answers of the feed, and in `asked`, of a list of the asks that wait, whose private words are each shown by that one rule; in `listed`, of a list of the open cards, which holds no words but a card's title; in `turn`, what a turn is told of its own card, by the same view; in `may`, what the reader of a card may do there; and in `people`, whom a card's view and a page of the feed name.

mod asked;
mod feed;
mod listed;
mod may;
mod opened;
pub(crate) mod page;
mod people;
mod turn;

use std::num::NonZeroU16;

use access_application::{Grants, Target};
use board_domain::{Ask, Card, Comment, Consult, ConsultSettling, Gate, Settling, Standing, Stop};
use board_ports::{Failure, Read, Store};
use hidden_text::hides;
use wire::access::Permission;
use wire::board::{
    self as published, ActorId, Addressee, CardId, CardKey, CardView, CommentId, ConsultId,
};
use wire::{Code, Open, Refusal};

use crate::act::permitted::as_checked;
use crate::act::permitted::asking::{Asking, told_newer};
use crate::commit::{Addressed, Sender};
use crate::failed::{Doing, met};
use crate::in_force::access_failed;
use crate::judging::{Judging, gate};
use crate::lookups;

pub use asked::{AsksAsked, list_asks};
pub use feed::feed;
pub use listed::{CardsAsked, list_cards};
pub use opened::{Opened, opened};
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
        Err(unnamed(named))
    }
}

/// Refuses `named`, which is neither a card's id nor a key.
fn unnamed(named: &str) -> Box<Refusal> {
    Box::new(Refusal::new(
        Code::BadRef,
        &format!(
            "`{named}` names no card: a card is named by its id, a UUID, or by its key, its board's prefix in capitals, `-` and its number from 1."
        ),
    ))
}

/// Refuses a read of `card`, whose board the policy in force does not state.
fn unstated(card: &Card) -> Box<Refusal> {
    Box::new(Refusal::new(
        Code::Bug,
        &format!(
            "The card `{}` is on the board `{}`, which the policy in force does not state.",
            card.id, card.board
        ),
    ))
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

/// Returns the view of the card that `named` names, by its id or its key, as `sender` reads it under `judging`, where the check says that they read it, by the grants that `access` holds, as [`opened`] opens it to them. A card that they may not read is answered in the words of one that is not there, whatever it holds.
///
/// The view is all of the card but what a person decided of it, which it shows as the gate that its board gives it, and but the private words of each comment and ask that `sender` neither wrote nor is whom they are for, where they hold no `private.read` on the card's board. Beside each title, body, comment, consult and ask whose words it shows, those that settled an ask among them, it says whether they hold hidden text. It says what `sender` may do on the card, each thing as the check would say it of their command, and logs nothing by saying so. Last, it says by what name the policy calls each whom it names by their actor, and never their address.
///
/// # Errors
///
/// As [`opened`] refuses it; and `busy` or `bug` where a store failed, as a read is answered.
pub async fn view<S: Store, A: Grants<S::Unit>>(
    store: &S,
    access: &A,
    judging: &Judging,
    sender: &Sender<'_>,
    named: &str,
) -> Result<CardView, Box<Refusal>> {
    let (unit, card, reader) = read_for(store, access, judging, sender, named).await?;
    // The unit wrote nothing, and is dropped.
    let (_, holding) = asking(judging, sender)
        .holding(access, unit)
        .await
        .map_err(|failure| met(access_failed(failure), Doing::Reading))?;
    let may = may::of_card(&card, judging, sender, &holding);
    let view = viewed(card, judging, reader)?;
    Ok(CardView {
        may: Some(may),
        people: people::of_card(&view, judging),
        ..view
    })
}

/// Returns the card that `named` names, opened to `sender`, with the unit that opened it, and `sender` as the reader of its private words.
///
/// # Errors
///
/// As [`opened`] refuses it; and `busy` or `bug` where the store of the grants failed, as a read is answered.
async fn read_for<S: Store, A: Grants<S::Unit>>(
    store: &S,
    access: &A,
    judging: &Judging,
    sender: &Sender<'_>,
    named: &str,
) -> Result<(S::Unit, Card, Reader), Box<Refusal>> {
    let opened = opened(store, access, judging, sender, named).await?;
    // The lines are the card's own, which its fold tells of already.
    let Opened {
        mut unit,
        card,
        lines: _,
    } = opened;
    let mut reader = Reader {
        actor: *sender.caller.actor(),
        private: false,
    };
    // Asked only where the card holds words that hang on it, since each refusal of the check
    // is a line of the program's log.
    if withholds(&card, reader) {
        let board = Target::Board(as_checked(&card.board, judging));
        let (asked, judged) = asking(judging, sender)
            .holds(access, unit, Permission::PrivateRead, board)
            .await
            .map_err(|failure| met(access_failed(failure), Doing::Reading))?;
        unit = asked;
        reader.private = judged.is_ok();
    }
    Ok((unit, card, reader))
}

/// Returns the view of `card` under `judging`, as `reader`, who may read it, is shown it, without what they may do on it and without its people.
///
/// # Errors
///
/// `bug` where the policy states no board of the card's.
fn viewed(card: Card, judging: &Judging, reader: Reader) -> Result<CardView, Box<Refusal>> {
    let Some(board) = judging.board(&card.board) else {
        return Err(unstated(&card));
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
            at: closed.stop.at,
            how: closed.how,
            by: Some(closed.stop.by),
            via: Some(closed.stop.via),
        }),
        pieces: card.pieces,
        tags: card.tags.into_values().collect(),
        paused: paused(card.pauses),
        links: card.links.into_values().collect(),
        comments,
        files: card.files.into_values().collect(),
        asks,
        consults: card.consults.into_iter().map(consult_view).collect(),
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
        may: None,
        people: Vec::new(),
    })
}

/// Returns who paused a card, by `pauses`, those that stand on it in their order: the first of them, and the others beside it; none where none stands.
fn paused(pauses: Vec<Stop>) -> Option<published::PausedView> {
    let mut pauses = pauses.into_iter();
    pauses.next().map(|first| published::PausedView {
        by: first.by,
        via: first.via,
        at: first.at,
        also: pauses
            .map(|pause| published::AlsoPausedView {
                by: pause.by,
                via: pause.via,
                at: pause.at,
                reason: pause.reason,
            })
            .collect(),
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

/// Returns the view of the comment `id`, `comment`, with its words, whether they hide something, and whom they were meant for where they are held, where `words` says so.
fn comment_view(id: CommentId, comment: Comment, words: Words) -> published::CommentView {
    let shown = words == Words::Shown;
    let body = shown.then_some(comment.body);
    published::CommentView {
        comment: id,
        author: comment.author,
        via: comment.via,
        at: comment.at,
        reply_to: comment.reply_to,
        to: comment.to,
        private: comment.private,
        held_for: comment.held_for.filter(|_| shown),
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

/// Returns the view of `consult`, whose id is `id`: whole, to every reader, since no turn whose words are held may ask one.
fn consult_view((id, consult): (ConsultId, Consult)) -> published::ConsultView {
    let view = published::ConsultView {
        consult: id,
        asker: consult.asker,
        at: consult.at,
        question_hides: hides(&consult.question),
        question: consult.question,
        settled: None,
        settled_at: consult.settled.as_ref().map(|settled| settled.at),
        why: None,
    };
    match consult.settled.map(|settled| settled.how) {
        None => view,
        Some(ConsultSettling::Unanswered { why }) => published::ConsultView {
            settled: Some(published::ConsultSettling::Unanswered.into()),
            why: Some(why),
            ..view
        },
        Some(ConsultSettling::CardClosed) => published::ConsultView {
            settled: Some(published::ConsultSettling::CardClosed.into()),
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
