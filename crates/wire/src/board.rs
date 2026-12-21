// SPDX-License-Identifier: Apache-2.0
//! The board's shapes: the payloads of its events, the commands that a caller asks of a card, the ids, names and values that both refer to, what a line of the log names beside its event, and the receipt that a command's key keeps.
//!
//! Each file holds one concept: its values, the payloads of its events, the arguments of its commands, and their samples.

mod ask;
mod card;
mod check;
mod command;
mod comment;
mod file;
mod holder;
mod ids;
mod key;
mod line;
mod link;
mod moves;
mod receipt;
mod role;
mod tag;

pub use ask::{
    Answer, Ask, AskAnswered, AskDefault, AskKind, AskOption, AskPut, AskShown, AskWithdrawn,
    ConfirmShown, Need, Seconds, WithdrawAsk,
};
pub use card::{
    CardClosed, CardCreated, CardEdited, CardReopened, CardSplit, Close, Closing, Create, Edit,
    Piece, Priority, Reopen, Split,
};
pub use check::{Check, CheckSet, CheckState, CheckWaived, Stage, Subject, Waive};
pub use command::{Command, PlatformCommand};
pub use comment::{
    Addressee, Comment, CommentAdded, CommentEdited, CommentWithdrawn, EditComment, Note,
    NoteAdded, WithdrawComment,
};
pub use file::{Attach, Bytes, FileAttached};
pub use holder::{
    Assign, Assignment, CardAssigned, CardHandedBack, CardTaken, HandBack, Holder, Take,
};
pub(crate) use ids::name;
pub use ids::{
    ActorId, AskId, BoardId, CardId, CardType, CheckName, CommandKey, CommentId, FileId, LinkId,
    LinkKind, OptionKey, TagName,
};
pub use key::{CardKey, Prefix};
pub use line::{GREATEST_EXACT, PolicyNumber, Seq, Spot, Via};
pub use link::{Link, LinkAdded, LinkRemoved, Target, Unlink};
pub use moves::{Accept, CardAccepted, CardDeclined, CardMoved, Decline, Grounds, Move, Why};
pub use receipt::{Committed, Receipt};
pub use role::Role;
pub use tag::{Tag, TagAdded, TagRemoved, Untag};
