// SPDX-License-Identifier: Apache-2.0
//! Words on a card: comments, which anyone but an automation may write and only their author edits or withdraws; those that pass an agent's held words on, which an engineer alone writes; and notes, which agents write.

use wire::access::Caller;
use wire::board::{
    Addressee, Comment, CommentAdded, CommentEdited, CommentId, CommentWithdrawn, EditComment,
    Note, NoteAdded, Pass, WithdrawComment,
};
use wire::log::Event;
use wire::{Code, Open};

use super::held::{self, Keeping, SentAs};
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
    new(card, command.comment)?;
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
        passes: None,
        body: command.body.clone(),
    };
    match Keeping::of(Some(card), caller, given) {
        Keeping::AsSent => Ok(vec![Event::CommentAdded(added)]),
        Keeping::Held => held::comment(card, added, SentAs::AComment, given),
    }
}

/// Decides that an engineer passes a held comment on, as themselves: a comment of their own that names it, for whom they say, or else for whom the agent meant the words; and private as they say, or else where the agent sent the words so, whoever it is for, but for everyone, for whom no words are private. Whether the words are as they were held is said by nothing. A comment that was passed on already, or whose ask was withdrawn, is passed on as any other; its ask is settled as the line folds, where it still waits.
pub(super) fn pass(card: &Card, command: &Pass, caller: &Caller) -> Result<Vec<Event>, Refused> {
    may(Who::of(caller), &[Who::Engineer], "pass held words on")?;
    new(card, command.comment)?;
    let Some(passed) = card.comments.get(&command.passes) else {
        return Err(refuse(
            Code::NoComment,
            "The card has no comment of the id that it passes on.",
        ));
    };
    let Some(meant) = &passed.held_for else {
        return Err(refuse(
            Code::BadRequest,
            "The comment that it passes on is not held, so there is nothing to pass on: send the words as a comment that passes nothing on.",
        ));
    };
    if passed.standing == Standing::Withdrawn {
        return Err(refuse(
            Code::BadRequest,
            "The comment that it passes on was withdrawn, and words that were taken back are not passed on: send what is still to be said as a comment that passes nothing on.",
        ));
    }
    words(&command.body, "comment")?;
    let to = match (command.to, &meant.to) {
        (Some(to), _) => to,
        (None, Open::Known(to)) => *to,
        (None, Open::Unknown(_)) => {
            return Err(refuse(
                Code::BadRequest,
                "The words were meant for somebody whom this program does not know: say whom the comment is for.",
            ));
        }
    };
    let said = match to {
        Addressee::Everyone => command.private,
        Addressee::Reporter | Addressee::Engineer | Addressee::DuplicateReporters => {
            command.private.or(Some(meant.private))
        }
    };
    Ok(vec![Event::CommentAdded(CommentAdded {
        comment: command.comment,
        reply_to: None,
        to: Open::Known(to),
        private: private(said, to)?,
        held_for: None,
        passes: Some(command.passes),
        body: command.body.clone(),
    })])
}

/// Refuses a new comment of the id `comment` where `card` has one.
pub(super) fn new(card: &Card, comment: CommentId) -> Result<(), Refused> {
    if card.comments.contains_key(&comment) {
        return Err(refuse(
            Code::Duplicate,
            "The card has a comment of this id already.",
        ));
    }
    Ok(())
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
    comment: CommentId,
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
