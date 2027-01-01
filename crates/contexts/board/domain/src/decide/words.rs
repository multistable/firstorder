// SPDX-License-Identifier: Apache-2.0
//! Words on a card: comments, which anyone but an automation may write and only their author edits or withdraws, and notes, which agents write.

use wire::access::Caller;
use wire::board::{
    Addressee, Comment, CommentAdded, CommentEdited, CommentWithdrawn, EditComment, Note,
    NoteAdded, WithdrawComment,
};
use wire::log::Event;
use wire::{Code, Open};

use super::held::{self, Keeping};
use super::who::{Refused, Who, actor, may, private, refuse, words};
use crate::card::{Card, Comment as Written, Standing};
use crate::given::Given;

/// Decides a comment, which every caller may write but an automation, whom [`tabled`](super::who::tabled) refuses before, since no row of the command table is one's. Where its words are [held](Keeping), it writes what [`held::comment`] says.
pub(super) fn comment(
    card: &Card,
    command: &Comment,
    caller: &Caller,
    given: &Given,
) -> Result<Vec<Event>, Refused> {
    if card.comments.contains_key(&command.comment) {
        return Err(refuse(
            Code::Duplicate,
            "The card has a comment of this id already.",
        ));
    }
    if let Some(reply_to) = command.reply_to
        && !card.comments.contains_key(&reply_to)
    {
        return Err(refuse(
            Code::NoComment,
            "The card has no comment of the id that the reply answers.",
        ));
    }
    words(&command.body, "comment")?;
    let to = command.to.unwrap_or(Addressee::Everyone);
    let added = CommentAdded {
        comment: command.comment,
        reply_to: command.reply_to,
        to: Open::Known(to),
        private: private(command.private, to)?,
        held_for: None,
        body: command.body.clone(),
    };
    match Keeping::of(Some(card), caller, given) {
        Keeping::AsSent => Ok(vec![Event::CommentAdded(added)]),
        Keeping::Held => held::comment(card, added, given),
    }
}

/// Decides a comment's new writing, by its author.
pub(super) fn edit(
    card: &Card,
    command: &EditComment,
    caller: &Caller,
) -> Result<Vec<Event>, Refused> {
    let written = own(card, command.comment, caller)?;
    words(&command.body, "comment")?;
    if written.body == command.body {
        return Err(refuse(
            Code::Duplicate,
            "The comment says this already: the edit changes nothing.",
        ));
    }
    Ok(vec![Event::CommentEdited(CommentEdited {
        comment: command.comment,
        revision: written.revision.saturating_add(1),
        body: command.body.clone(),
    })])
}

/// Decides a comment's withdrawal, by its author; and of the ask that waits on it, where it is held.
pub(super) fn withdraw(
    card: &Card,
    command: &WithdrawComment,
    caller: &Caller,
) -> Result<Vec<Event>, Refused> {
    own(card, command.comment, caller)?;
    let withdrawn = Event::CommentWithdrawn(CommentWithdrawn {
        comment: command.comment,
    });
    Ok([withdrawn]
        .into_iter()
        .chain(held::withdrawn(card, command.comment))
        .collect())
}

/// Returns the comment that `caller` wrote, while it stands.
fn own<'card>(
    card: &'card Card,
    comment: wire::board::CommentId,
    caller: &Caller,
) -> Result<&'card Written, Refused> {
    let Some(written) = card.comments.get(&comment) else {
        return Err(refuse(
            Code::NoComment,
            "The card has no comment of this id.",
        ));
    };
    if written.author != actor(caller) {
        return Err(refuse(
            Code::NotYours,
            "The comment is another's, and only its author changes it.",
        ));
    }
    if written.standing == Standing::Withdrawn {
        return Err(refuse(Code::Duplicate, "The comment is withdrawn already."));
    }
    Ok(written)
}

/// Decides a note, a step that an agent took: private, where its words are held. Nothing waits on it.
pub(super) fn note(
    card: &Card,
    command: &Note,
    caller: &Caller,
    given: &Given,
) -> Result<Vec<Event>, Refused> {
    may(
        Who::of(caller),
        &[Who::Laptop, Who::Build, Who::Investigation],
        "put a note on a card",
    )?;
    words(&command.text, "note")?;
    Ok(vec![Event::NoteAdded(NoteAdded {
        text: command.text.clone(),
        private: match Keeping::of(Some(card), caller, given) {
            Keeping::AsSent => false,
            Keeping::Held => true,
        },
    })])
}
