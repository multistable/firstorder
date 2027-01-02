// SPDX-License-Identifier: Apache-2.0
//! The board's shapes: the payloads of its events, the commands that a caller asks of a card, the ids, names and values that both refer to, what a line of the log names beside its event, the receipt that a command's key keeps, and what a replay of the log answers.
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

/// What `dev replay` answers, and its refusal. Its files stand in `src/board/replay/`, for the reason that the views' do.
mod replay {
    mod broken;
    mod replayed;

    pub use broken::{BrokenChain, HowBroken};
    pub use replayed::{DriftedCard, ReplayFound, Replayed, UnreadLine};
}

/// A card's proof: its entries, and the event and the command that give one. Its file stands in `src/board/proof/`, for the reason that the views' do.
mod proof {
    mod given;

    pub use given::{
        Ended, EntryGiven, NotRun, PROOF, Proof, ProofEntry, ProofGiven, ProofSaid, Ran,
    };
}

/// A consult: a build's question to an investigation of its own card, the hand-over that answers it, and what becomes of it. Its file stands in `src/board/consult/`, for the reason that the views' do.
mod consult {
    mod asked;

    pub use asked::{
        Consult, ConsultAsked, ConsultSettling, ConsultUnanswered, ConsultView, Handover,
        HandoverGiven, UnansweredWhy,
    };
}

/// The plan: a project's brief, its criteria, pieces, milestones and decisions (of a plan), and how it is read. Its files stand in `src/board/plan/`, for the reason that the views' do. Its types are named under its own path, since a plan's piece is a piece in the widened sense, and `wire::board::Piece` is a split's.
pub mod plan {
    mod body;
    mod criterion;
    mod dollars;
    mod milestone;
    mod notes;
    mod piece;
    mod reading;

    pub use body::{Plan, Second};
    pub use criterion::{Criterion, Oracle};
    pub use dollars::Dollars;
    pub use milestone::{Milestone, Signer};
    pub use notes::{Learned, OpenQuestion, PlanDecision};
    pub use piece::{Id, Piece, PieceHolder, Size};
}

/// The views: what an endpoint answers of a thing, folded from its lines. Their files stand in `src/board/view/`, and it has no file of its own, since this folder holds as many files as a folder may.
mod view {
    mod asked;
    mod card;
    mod listed;
    mod may;
    mod people;
    mod turn;

    pub use asked::{AskedCard, AsksPage, ListedAsk, UnreadableAsk, UnreadableWhy, Waiting};
    pub use card::{
        AskView, BriefView, CardView, CheckView, ClosedView, CommentView, Gate, Settling, Standing,
    };
    pub use listed::{CardFilter, CardsPage, ColumnCount, ListedCard};
    pub use may::MayView;
    pub use people::{NamedActor, OnCard, Part};
    pub use turn::TurnCard;
}

pub use ask::{
    Answer, Ask, AskAnswered, AskDefault, AskKind, AskOption, AskPut, AskShown, AskWithdrawn,
    ConfirmShown, Need, Seconds, WithdrawAsk,
};
pub use card::{
    CardClosed, CardCreated, CardEdited, CardReopened, CardSplit, Close, Closing, Create, Edit,
    Piece, Priority, Reopen, Split,
};
pub use check::{Check, CheckSet, CheckState, CheckWaived, SIGNOFF, Stage, Subject, Waive};
pub use command::{Command, PlatformCommand};
pub use comment::{
    Addressee, Comment, CommentAdded, CommentEdited, CommentWithdrawn, EditComment, HeldFor, Note,
    NoteAdded, Pass, WithdrawComment,
};
pub use consult::{
    Consult, ConsultAsked, ConsultSettling, ConsultUnanswered, ConsultView, Handover,
    HandoverGiven, UnansweredWhy,
};
pub use file::{Attach, Bytes, FileAttached};
pub use holder::{
    Assign, Assignment, CardAssigned, CardHandedBack, CardOwnerSet, CardTaken, HandBack, Holder,
    SetOwner, Take,
};
pub use ids::{
    ActorId, AskId, BoardId, CardId, CardType, ChannelId, CheckName, CommandKey, CommentId,
    ConsultId, FileId, LinkId, LinkKind, OptionKey, TagId, UuidId,
};
pub(crate) use ids::{id, name, slug_id};
pub use key::{CardKey, Prefix};
pub use line::{GREATEST_EXACT, PolicyNumber, Seq, Spot, Via};
pub use link::{Link, LinkAdded, LinkRemoved, Target, Unlink};
pub use moves::{Accept, CardAccepted, CardDeclined, CardMoved, Decline, Grounds, Move, Why};
pub use proof::{Ended, EntryGiven, NotRun, PROOF, Proof, ProofEntry, ProofGiven, ProofSaid, Ran};
pub use receipt::{Committed, Receipt};
pub use replay::{BrokenChain, DriftedCard, HowBroken, ReplayFound, Replayed, UnreadLine};
pub use role::Role;
pub use tag::{AlsoPausedView, Pause, PausedView, Resume, Tag, TagAdded, TagRemoved, Untag};
pub use view::{
    AskView, AskedCard, AsksPage, BriefView, CardFilter, CardView, CardsPage, CheckView,
    ClosedView, ColumnCount, CommentView, Gate, ListedAsk, ListedCard, MayView, NamedActor, OnCard,
    Part, Settling, Standing, TurnCard, UnreadableAsk, UnreadableWhy, Waiting,
};
