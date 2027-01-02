// SPDX-License-Identifier: Apache-2.0
//! The commands: what a caller asks of a card, which the board judges, and the platform's own, which no caller can send.
//!
//! A command's name is in its endpoint's path, so no union of them is published: the schema gives one definition of each command's arguments, named for the command, written from this one list by [`by_case`](crate::open::by_case). A command that makes something carries the new thing's id, which the caller makes. A command names each thing by the field that its events name it by, so that a value copied from an event into a command keeps its name.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::board::{
    Accept, Answer, Ask, Assign, Attach, Check, Close, Comment, ConfirmShown, Consult, Create,
    Decline, Edit, EditComment, HandBack, Handover, Link, Move, Note, Pass, Pause, Proof, Reopen,
    Resume, Role, SetOwner, Split, Tag, Take, Unlink, Untag, Waive, Why, WithdrawAsk,
    WithdrawComment,
};
use crate::open::Grows;
use crate::sample::Sample;

/// What a caller asks of a card, with its arguments.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "command", content = "args", rename_all = "kebab-case")]
pub enum Command {
    /// Creates a new card.
    Create(Create),
    /// Changes a card's title, body, type or priority.
    Edit(Edit),
    /// Moves a card to another role.
    Move(Move),
    /// Accepts a card, so that its work may begin.
    Accept(Accept),
    /// Declines a card.
    Decline(Decline),
    /// Closes a card.
    Close(Close),
    /// Opens a closed card again.
    Reopen(Reopen),
    /// Splits a card's work among new cards.
    Split(Split),
    /// Takes a card, so that the program stops acting on it.
    Take(Take),
    /// Hands a card back to the program.
    HandBack(HandBack),
    /// Gives a card an engineer.
    Assign(Assign),
    /// Gives a card another owner.
    SetOwner(SetOwner),
    /// Adds words to a card.
    Comment(Comment),
    /// Writes a comment again.
    EditComment(EditComment),
    /// Withdraws a comment.
    WithdrawComment(WithdrawComment),
    /// Passes an agent's held words on, by a comment of the caller's own.
    Pass(Pass),
    /// Notes a step that an agent took, for people to see.
    Note(Note),
    /// Adds a tag to a card.
    Tag(Tag),
    /// Takes a tag away from a card.
    Untag(Untag),
    /// Pauses a card, so that none of its turns runs until it is resumed.
    Pause(Pause),
    /// Resumes a paused card, whose work goes on where it stood.
    Resume(Resume),
    /// Ties a card to a thing outside it, or to another card.
    Link(Link),
    /// Takes a link away.
    Unlink(Unlink),
    /// Attaches a file to a card.
    Attach(Attach),
    /// Puts an ask to a person.
    Ask(Ask),
    /// Answers an ask.
    Answer(Answer),
    /// Withdraws an ask.
    WithdrawAsk(WithdrawAsk),
    /// Confirms that an ask reached its addressee.
    ConfirmShown(ConfirmShown),
    /// Sets the state of a check.
    Check(Check),
    /// Waives a check.
    Waive(Waive),
    /// Gives a card's proof: what whoever gives it says ran on the card's change, one entry for each repository that it names.
    Proof(Proof),
    /// Puts a build's question to an investigation of its own card.
    Consult(Consult),
    /// Answers the consult that stands on a card, by a comment.
    Handover(Handover),
}

impl Command {
    /// The name of each command, as it is written, in the order of the commands.
    pub const NAMES: &[&str] = &[
        "create",
        "edit",
        "move",
        "accept",
        "decline",
        "close",
        "reopen",
        "split",
        "take",
        "hand-back",
        "assign",
        "set-owner",
        "comment",
        "edit-comment",
        "withdraw-comment",
        "pass",
        "note",
        "tag",
        "untag",
        "pause",
        "resume",
        "link",
        "unlink",
        "attach",
        "ask",
        "answer",
        "withdraw-ask",
        "confirm-shown",
        "check",
        "waive",
        "proof",
        "consult",
        "handover",
    ];
}

/// What the platform itself does to a card, inside its own unit of work. No caller can send one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PlatformCommand {
    /// Moves a card to another role, for one of the platform's codes, its `why`.
    Move {
        /// The role to move the card to.
        to: Role,
        /// Why.
        why: Why,
    },
}

/// A command that a newer program wrote is one that names itself, in text, and that this program does not read: by a name that it does not know, or under a name that it knows, since a command's values come from sets that may grow. What does not name itself is malformed.
impl Grows for Command {
    fn another(value: &Value) -> bool {
        value.get("command").is_some_and(Value::is_string)
    }
}

impl Sample for Command {
    /// Returns the samples of each command's arguments, in the order of the commands.
    fn samples() -> Vec<Self> {
        let mut all = Vec::new();
        all.extend(Create::samples().into_iter().map(Self::Create));
        all.extend(Edit::samples().into_iter().map(Self::Edit));
        all.extend(Move::samples().into_iter().map(Self::Move));
        all.extend(Accept::samples().into_iter().map(Self::Accept));
        all.extend(Decline::samples().into_iter().map(Self::Decline));
        all.extend(Close::samples().into_iter().map(Self::Close));
        all.extend(Reopen::samples().into_iter().map(Self::Reopen));
        all.extend(Split::samples().into_iter().map(Self::Split));
        all.extend(Take::samples().into_iter().map(Self::Take));
        all.extend(HandBack::samples().into_iter().map(Self::HandBack));
        all.extend(Assign::samples().into_iter().map(Self::Assign));
        all.extend(SetOwner::samples().into_iter().map(Self::SetOwner));
        all.extend(Comment::samples().into_iter().map(Self::Comment));
        all.extend(EditComment::samples().into_iter().map(Self::EditComment));
        all.extend(
            WithdrawComment::samples()
                .into_iter()
                .map(Self::WithdrawComment),
        );
        all.extend(Pass::samples().into_iter().map(Self::Pass));
        all.extend(Note::samples().into_iter().map(Self::Note));
        all.extend(Tag::samples().into_iter().map(Self::Tag));
        all.extend(Untag::samples().into_iter().map(Self::Untag));
        all.extend(Pause::samples().into_iter().map(Self::Pause));
        all.extend(Resume::samples().into_iter().map(Self::Resume));
        all.extend(Link::samples().into_iter().map(Self::Link));
        all.extend(Unlink::samples().into_iter().map(Self::Unlink));
        all.extend(Attach::samples().into_iter().map(Self::Attach));
        all.extend(Ask::samples().into_iter().map(Self::Ask));
        all.extend(Answer::samples().into_iter().map(Self::Answer));
        all.extend(WithdrawAsk::samples().into_iter().map(Self::WithdrawAsk));
        all.extend(ConfirmShown::samples().into_iter().map(Self::ConfirmShown));
        all.extend(Check::samples().into_iter().map(Self::Check));
        all.extend(Waive::samples().into_iter().map(Self::Waive));
        all.extend(Proof::samples().into_iter().map(Self::Proof));
        all.extend(Consult::samples().into_iter().map(Self::Consult));
        all.extend(Handover::samples().into_iter().map(Self::Handover));
        all
    }
}
