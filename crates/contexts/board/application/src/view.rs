// SPDX-License-Identifier: Apache-2.0
//! What a door answers of a card: the card found by its id or its key, outside any unit, and its view under the policy in force.

use board_domain::{Ask, Card, Comment, Gate, Settled, Standing};
use board_ports::{Failure, Read, Store};
use wire::board::{self as published, CardId, CardKey, CardView, CommentId};
use wire::{Code, Refusal};

use crate::failed::before_finish;
use crate::judging::{Judging, gate};
use crate::lookups;

/// Returns the card that `named` names, by its id or its key, folded from its lines outside any unit, under `judging`.
///
/// # Errors
///
/// `bad_ref` where `named` is neither an id nor a key; `not_found` where no card has it; `newer_card` where the card holds a line that a newer program wrote; and `busy` or `bug` where the store failed, as a read before a unit's end answers.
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
        None => Err(Box::new(Refusal::new(
            Code::NoCard,
            &format!("No card is named `{named}`."),
        ))),
        Some(Read::Newer { kind, v }) => Err(Box::new(Refusal::new(
            Code::NewerCard,
            &format!(
                "The card `{named}` holds a line, `{kind}` of version {v}, that a newer program wrote, and this one does not read it."
            ),
        ))),
        Some(Read::Card(card)) => Ok(*card),
    }
}

/// Returns the view of `card` under `judging`: all of the card but what a person decided of it, which it shows as the gate that its board gives it.
///
/// # Errors
///
/// `bug` where the policy states no board of the card's prefix's, since each card's board was stated when it was created.
pub fn view(card: Card, judging: &Judging) -> Result<CardView, Box<Refusal>> {
    let Some(board) = judging.boards.iter().find(|board| board.id == card.board) else {
        return Err(Box::new(before_finish(Failure::Corrupt(format!(
            "The card `{}` is on the board `{}`, which the policy in force does not state.",
            card.id, card.board
        )))));
    };
    let key = CardKey::of(&board.prefix, card.number);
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
        title: card.title,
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
        comments: card
            .comments
            .into_iter()
            .map(|(id, comment)| comment_view(id, comment))
            .collect(),
        files: card.files.into_values().collect(),
        asks: card.asks.into_values().map(ask_view).collect(),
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
        change_signoff: card.change_signoff.map(Into::into),
    })
}

/// Returns the view of the comment `id`, `comment`.
fn comment_view(id: CommentId, comment: Comment) -> published::CommentView {
    published::CommentView {
        comment: id,
        author: comment.author,
        via: comment.via,
        at: comment.at,
        reply_to: comment.reply_to,
        body: comment.body,
        revision: comment.revision,
        standing: standing(comment.standing).into(),
    }
}

/// Returns the view of `ask`: as it was put, and how it was settled, with the option that answered it.
fn ask_view(ask: Ask) -> published::AskView {
    let (settled, option) = match ask.settled {
        None => (None, None),
        Some(Settled::Answered { option }) => (Some(published::Settling::Answered.into()), option),
        Some(Settled::Withdrawn) => (Some(published::Settling::Withdrawn.into()), None),
    };
    published::AskView {
        put: ask.put,
        asker: ask.asker,
        shown: ask.shown,
        settled,
        option,
    }
}

/// Returns whether a comment stands, as the view writes it.
const fn standing(standing: Standing) -> published::Standing {
    match standing {
        Standing::Stands => published::Standing::Stands,
        Standing::Withdrawn => published::Standing::Withdrawn,
    }
}
