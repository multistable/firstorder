// SPDX-License-Identifier: Apache-2.0
//! What a door answers of a card: the card found by its id or its key, outside any unit, and its view under the policy in force; and the card that a command is sent to. In `feed`, what it answers of the feed, whose private words are shown by the view's own rule.

mod feed;

use access_application::Grants;
use board_domain::{Ask, Card, Comment, Gate, Settled, Standing};
use board_ports::{Failure, Read, Store};
use hidden_text::hides;
use wire::access::Caller;
use wire::board::{self as published, ActorId, Addressee, CardId, CardKey, CardView, CommentId};
use wire::{Code, Open, Refusal};

use crate::act::permitted::sees_newer;
use crate::commit::{Addressed, Sender, nameless};
use crate::failed::before_finish;
use crate::in_force::access_failed;
use crate::judging::{Judging, gate};
use crate::lookups;

pub use feed::feed;

/// Returns the card that `named` names, by its id or its key, folded from its lines outside any unit, under `judging`.
///
/// # Errors
///
/// `bad_ref` where `named` is neither an id nor a key; `no_card` where no card has it; `newer_card` where the card holds a line that a newer program wrote; and `busy` or `bug` where the store failed, as a read before a unit's end answers.
pub async fn card_named<S: Store>(
    store: &S,
    judging: &Judging,
    named: &str,
) -> Result<Card, Box<Refusal>> {
    let failed = |failure: Failure| Box::new(before_finish(failure));
    let read = if let Ok(id) = named.parse::<CardId>() {
        store.read_card(id).await.map_err(failed)?
    } else if let Ok(key) = named.parse::<CardKey>() {
        lookups::card(store, judging, &key).await.map_err(failed)?
    } else {
        return Err(Box::new(Refusal::new(
            Code::BadRef,
            &format!(
                "`{named}` names no card: a card is named by its id, a UUID, or by its key, its board's prefix in capitals, `-` and its number from 1."
            ),
        )));
    };
    match read {
        None => Err(nameless(named)),
        Some(Read::Newer { kind, v }) => Err(Box::new(Refusal::new(
            Code::NewerCard,
            &format!(
                "The card `{named}` holds a line, `{kind}` of version {v}, that a newer program wrote, and this one does not read it."
            ),
        ))),
        Some(Read::Card(card)) => Ok(*card),
    }
}

/// Returns the card that `sender` names for a command, by its id or its key, `named`. A key that no card has is no refusal here, so that a command to it is answered as one to a card that is hidden: by its key's receipt first, and else by a `no_card` that its key keeps. The key of a card that holds a line that a newer program wrote is one that no card has, but to a sender who may see the card, by the grants that a unit of its own reads by `access`.
///
/// # Errors
///
/// `bad_ref` where `named` is neither an id nor a key; `newer_card` where the card holds such a line and `sender` may see it; and `busy` or `bug` where a store failed, as a read before a unit's end answers.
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
    let card = match card_named(store, judging, named).await {
        Ok(card) => Some(card.id),
        Err(refusal) if refusal.code() == Code::NoCard => None,
        Err(refusal) if refusal.code() == Code::NewerCard => {
            let failed = |failure: Failure| Box::new(before_finish(failure));
            let unit = store.begin().await.map_err(failed)?;
            let who = (sender.organisation, sender.caller);
            // The unit wrote nothing, and is dropped.
            let (_, seen) = sees_newer(access, unit, judging, who, None)
                .await
                .map_err(|failure| failed(access_failed(failure)))?;
            if seen {
                return Err(refusal);
            }
            None
        }
        Err(refusal) => return Err(refusal),
    };
    let key = named.parse::<CardKey>().map_err(Box::new)?;
    Ok(Addressed::Key { key, card })
}

/// Returns the view of `card` under `judging`, as `caller` reads it: all of the card but what a person decided of it, which it shows as the gate that its board gives it, and but the words of each comment and ask that are private and that `caller` neither wrote nor is whom they are for. Beside each title, body, comment and ask whose words it shows, it says whether they hold hidden text.
///
/// # Errors
///
/// `bug` where the policy states no board of the card's, since each card's board was stated when it was created.
pub fn view(card: Card, judging: &Judging, caller: &Caller) -> Result<CardView, Box<Refusal>> {
    let Some(board) = judging.board(&card.board) else {
        return Err(Box::new(before_finish(Failure::Corrupt(format!(
            "The card `{}` is on the board `{}`, which the policy in force does not state.",
            card.id, card.board
        )))));
    };
    let key = CardKey::of(&board.prefix, card.number);
    let (comments, asks) = words(&card, *caller.actor());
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
        brief: card.brief.map(|brief| published::BriefView {
            comment: brief.comment,
            revision: brief.revision,
            at: brief.at,
        }),
        channel: Some(card.channel),
        owner: Some(card.owner),
    })
}

/// Returns the views of the comments and of the asks on `card`, as `reader` is shown them.
fn words(card: &Card, reader: ActorId) -> (Vec<published::CommentView>, Vec<published::AskView>) {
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

/// Words on a card, by who wrote them and for whom.
struct Said<'a> {
    /// Who wrote them.
    author: ActorId,
    /// Whom they are for.
    to: &'a Open<Addressee>,
    /// Whether they are for that person alone.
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

    /// Returns whether `reader` is shown the words on `card`: words that are not private, to every reader; private words, to their author and whom they are for alone, and to no one else, the reporters of the cards closed as duplicates among them, whom the card alone does not name.
    fn read_by(&self, card: &Card, reader: ActorId) -> Words {
        if !self.private || self.author == reader || card.addresses(self.to, reader) {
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

/// Returns the view of `ask`: whom it is for, as it was put and whether that hides something where `words` says so, and how it was settled, with the option that answered it where it shows it as put.
fn ask_view(ask: Ask, words: Words) -> published::AskView {
    let shown = words == Words::Shown;
    let (settled, option) = match ask.settled {
        None => (None, None),
        Some(Settled::Answered { option }) => (Some(published::Settling::Answered.into()), option),
        Some(Settled::Withdrawn) => (Some(published::Settling::Withdrawn.into()), None),
    };
    published::AskView {
        ask: ask.put.ask,
        to: ask.put.to.clone(),
        private: ask.put.private,
        put_hides: shown && put_hides(&ask.put),
        put: shown.then_some(ask.put),
        asker: ask.asker,
        shown: ask.shown,
        settled,
        option: option.filter(|_| shown),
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
