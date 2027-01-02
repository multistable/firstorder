// SPDX-License-Identifier: Apache-2.0
//! The events: what an entry of the log says happened, each a kind with a payload of its own. The log is one, so its sum holds the board's kinds, the flow's, access's and the policy's one, each payload in the module of the context that states it.
//!
//! In the code the kinds are one closed sum, so that every fold handles each. Outside, a kind is any text and its payload an object, so that an older reader keeps a line of a kind that it does not know: the schema lists each known kind with its sentence, and gives each kind's payload a definition named for the kind. That form is written from this one list, by [`open_tagged`](crate::open::open_tagged).

use std::num::NonZeroU16;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::access::{
    GrantGiven, GrantRevoked, IdentityBound, IdentityUnbound, InstallationBound, OrgCreated,
    TokenEnded,
};
use crate::board::{
    AskAnswered, AskPut, AskShown, AskWithdrawn, CardAccepted, CardAssigned, CardClosed,
    CardCreated, CardDeclined, CardEdited, CardHandedBack, CardMoved, CardOwnerSet, CardReopened,
    CardSplit, CardTaken, CheckSet, CheckWaived, CommentAdded, CommentEdited, CommentWithdrawn,
    ConsultAsked, ConsultUnanswered, FileAttached, HandoverGiven, LinkAdded, LinkRemoved,
    NoteAdded, ProofGiven, TagAdded, TagRemoved,
};
use crate::flow::{
    AttemptClaimed, AttemptLost, AttemptStarted, CardHandedOn, EffectFailed, OrgPaused, OrgResumed,
    PullClosed, PullMerged, PullOpened, TurnEnded, TurnStarted, TurnStopping,
};
use crate::policy::PolicyChanged;
use crate::sample::Sample;

/// What happened: an entry's kind, and its payload.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", content = "payload")]
pub enum Event {
    /// A card was created.
    #[serde(rename = "card.created")]
    CardCreated(CardCreated),
    /// A card's title, body, type or priority changed.
    #[serde(rename = "card.edited")]
    CardEdited(CardEdited),
    /// A card moved from one role to another.
    #[serde(rename = "card.moved")]
    CardMoved(CardMoved),
    /// A person accepted a card, and its work may begin.
    #[serde(rename = "card.accepted")]
    CardAccepted(CardAccepted),
    /// A person declined a card.
    #[serde(rename = "card.declined")]
    CardDeclined(CardDeclined),
    /// A card was closed.
    #[serde(rename = "card.closed")]
    CardClosed(CardClosed),
    /// A closed card was opened again.
    #[serde(rename = "card.reopened")]
    CardReopened(CardReopened),
    /// A card's work was split among new cards.
    #[serde(rename = "card.split")]
    CardSplit(CardSplit),
    /// A person took a card, and the program stopped acting on it.
    #[serde(rename = "card.taken")]
    CardTaken(CardTaken),
    /// A person handed a card back to the program.
    #[serde(rename = "card.handed_back")]
    CardHandedBack(CardHandedBack),
    /// A card was given an engineer.
    #[serde(rename = "card.assigned")]
    CardAssigned(CardAssigned),
    /// Words were added to a card.
    #[serde(rename = "comment.added")]
    CommentAdded(CommentAdded),
    /// A comment was written again.
    #[serde(rename = "comment.edited")]
    CommentEdited(CommentEdited),
    /// A comment was withdrawn.
    #[serde(rename = "comment.withdrawn")]
    CommentWithdrawn(CommentWithdrawn),
    /// An agent noted a step that it took, for people to see.
    #[serde(rename = "note.added")]
    NoteAdded(NoteAdded),
    /// A tag was added to a card.
    #[serde(rename = "tag.added")]
    TagAdded(TagAdded),
    /// A tag was taken away from a card.
    #[serde(rename = "tag.removed")]
    TagRemoved(TagRemoved),
    /// A card was tied to a thing outside it, or to another card.
    #[serde(rename = "link.added")]
    LinkAdded(LinkAdded),
    /// A link was taken away.
    #[serde(rename = "link.removed")]
    LinkRemoved(LinkRemoved),
    /// A file was attached to a card.
    #[serde(rename = "file.attached")]
    FileAttached(FileAttached),
    /// An ask was put to a person.
    #[serde(rename = "ask.put")]
    AskPut(AskPut),
    /// An ask reached its addressee.
    #[serde(rename = "ask.shown")]
    AskShown(AskShown),
    /// An ask was answered.
    #[serde(rename = "ask.answered")]
    AskAnswered(AskAnswered),
    /// An ask was withdrawn.
    #[serde(rename = "ask.withdrawn")]
    AskWithdrawn(AskWithdrawn),
    /// A check was set, or its state changed.
    #[serde(rename = "check.set")]
    CheckSet(CheckSet),
    /// A check was waived.
    #[serde(rename = "check.waived")]
    CheckWaived(CheckWaived),
    /// A turn began, in a session of its card.
    #[serde(rename = "turn.started")]
    TurnStarted(TurnStarted),
    /// An attempt of a turn went without a result, and the turn goes on with its next.
    #[serde(rename = "attempt.lost")]
    AttemptLost(AttemptLost),
    /// The program asked a turn to stop.
    #[serde(rename = "turn.stopping")]
    TurnStopping(TurnStopping),
    /// A turn ended.
    #[serde(rename = "turn.ended")]
    TurnEnded(TurnEnded),
    /// The program handed a card to a person, since its work on it could go no further.
    #[serde(rename = "card.handed_on")]
    CardHandedOn(CardHandedOn),
    /// The engine found open a pull that a link ties to the card.
    #[serde(rename = "pull.opened")]
    PullOpened(PullOpened),
    /// The engine found merged a pull that a link ties to the card.
    #[serde(rename = "pull.merged")]
    PullMerged(PullMerged),
    /// The engine found closed without merging a pull that a link ties to the card.
    #[serde(rename = "pull.closed")]
    PullClosed(PullClosed),
    /// A pool claimed an attempt of a turn.
    #[serde(rename = "attempt.claimed")]
    AttemptClaimed(AttemptClaimed),
    /// An attempt of a turn was heard to run.
    #[serde(rename = "attempt.started")]
    AttemptStarted(AttemptStarted),
    /// A role was given to a member, at the organisation or at one board.
    #[serde(rename = "grant.given")]
    GrantGiven(GrantGiven),
    /// A grant was revoked.
    #[serde(rename = "grant.revoked")]
    GrantRevoked(GrantRevoked),
    /// A card was given another owner.
    #[serde(rename = "card.owner_set")]
    CardOwnerSet(CardOwnerSet),
    /// An organisation was made, with its first admin.
    #[serde(rename = "org.created")]
    OrgCreated(OrgCreated),
    /// Objects of the policy were written or removed, and the policy took its next number.
    #[serde(rename = "policy.changed")]
    PolicyChanged(PolicyChanged),
    /// A member was bound to the identity by which they sign in.
    #[serde(rename = "identity.bound")]
    IdentityBound(IdentityBound),
    /// A member was unbound from the identity by which they signed in.
    #[serde(rename = "identity.unbound")]
    IdentityUnbound(IdentityUnbound),
    /// An act that the program owes outside for a card has failed for an hour, and the program goes on trying.
    #[serde(rename = "effect.failed")]
    EffectFailed(EffectFailed),
    /// A card's proof was given: what whoever gave it says ran on the card's change, one entry for each repository that it names.
    #[serde(rename = "proof.given")]
    ProofGiven(ProofGiven),
    /// A token was ended before its time, by its id.
    #[serde(rename = "token.ended")]
    TokenEnded(TokenEnded),
    /// A build's turn put a question to an investigation of its own card.
    #[serde(rename = "consult.asked")]
    ConsultAsked(ConsultAsked),
    /// The program said that no investigation answers a consult, and why.
    #[serde(rename = "consult.unanswered")]
    ConsultUnanswered(ConsultUnanswered),
    /// An installation of the program's app was bound to the organisation, by a member's consent.
    #[serde(rename = "installation.bound")]
    InstallationBound(InstallationBound),
    /// A person paused the organisation: no turn of it begins, and each that runs is stopped, until it is resumed.
    #[serde(rename = "org.paused")]
    OrgPaused(OrgPaused),
    /// A person resumed an organisation that was paused.
    #[serde(rename = "org.resumed")]
    OrgResumed(OrgResumed),
    /// An investigation's turn answered the consult that stood on its own card, by a comment.
    #[serde(rename = "handover.given")]
    HandoverGiven(HandoverGiven),
}

impl Event {
    /// Every kind that this program writes, in the order of the kinds, each with the shape of its payload that it writes now, `v`, from 1.
    pub const KINDS: &[(&'static str, NonZeroU16)] = &[
        ("card.created", NonZeroU16::MIN),
        ("card.edited", NonZeroU16::MIN),
        ("card.moved", NonZeroU16::MIN),
        ("card.accepted", NonZeroU16::MIN),
        ("card.declined", NonZeroU16::MIN),
        ("card.closed", NonZeroU16::MIN),
        ("card.reopened", NonZeroU16::MIN),
        ("card.split", NonZeroU16::MIN),
        ("card.taken", NonZeroU16::MIN),
        ("card.handed_back", NonZeroU16::MIN),
        ("card.assigned", NonZeroU16::MIN),
        ("comment.added", NonZeroU16::MIN),
        ("comment.edited", NonZeroU16::MIN),
        ("comment.withdrawn", NonZeroU16::MIN),
        ("note.added", NonZeroU16::MIN),
        ("tag.added", NonZeroU16::MIN),
        ("tag.removed", NonZeroU16::MIN),
        ("link.added", NonZeroU16::MIN),
        ("link.removed", NonZeroU16::MIN),
        ("file.attached", NonZeroU16::MIN),
        ("ask.put", NonZeroU16::MIN),
        ("ask.shown", NonZeroU16::MIN),
        ("ask.answered", NonZeroU16::MIN),
        ("ask.withdrawn", NonZeroU16::MIN),
        ("check.set", NonZeroU16::MIN),
        ("check.waived", NonZeroU16::MIN),
        ("turn.started", NonZeroU16::MIN),
        ("attempt.lost", NonZeroU16::MIN),
        ("turn.stopping", NonZeroU16::MIN),
        ("turn.ended", NonZeroU16::MIN),
        ("card.handed_on", NonZeroU16::MIN),
        ("pull.opened", NonZeroU16::MIN),
        ("pull.merged", NonZeroU16::MIN),
        ("pull.closed", NonZeroU16::MIN),
        ("attempt.claimed", NonZeroU16::MIN),
        ("attempt.started", NonZeroU16::MIN),
        ("grant.given", NonZeroU16::MIN),
        ("grant.revoked", NonZeroU16::MIN),
        ("card.owner_set", NonZeroU16::MIN),
        ("org.created", NonZeroU16::MIN),
        ("policy.changed", NonZeroU16::MIN),
        ("identity.bound", NonZeroU16::MIN),
        ("identity.unbound", NonZeroU16::MIN),
        ("effect.failed", NonZeroU16::MIN),
        ("proof.given", NonZeroU16::MIN),
        ("token.ended", NonZeroU16::MIN),
        ("consult.asked", NonZeroU16::MIN),
        ("consult.unanswered", NonZeroU16::MIN),
        ("installation.bound", NonZeroU16::MIN),
        ("org.paused", NonZeroU16::MIN),
        ("org.resumed", NonZeroU16::MIN),
        ("handover.given", NonZeroU16::MIN),
    ];

    /// Returns the event's kind, as it is written.
    #[must_use]
    pub const fn kind(&self) -> &'static str {
        self.listed().0
    }

    /// Returns the shape of the event's payload that this program writes, `v`, from 1.
    #[must_use]
    pub const fn v(&self) -> NonZeroU16 {
        self.listed().1
    }

    /// Returns the event's kind and its `v`, as [`Self::KINDS`] lists them: each case names its place there, and a new case has no answer until it names one.
    const fn listed(&self) -> (&'static str, NonZeroU16) {
        match self {
            Self::CardCreated(_) => Self::at::<0>(),
            Self::CardEdited(_) => Self::at::<1>(),
            Self::CardMoved(_) => Self::at::<2>(),
            Self::CardAccepted(_) => Self::at::<3>(),
            Self::CardDeclined(_) => Self::at::<4>(),
            Self::CardClosed(_) => Self::at::<5>(),
            Self::CardReopened(_) => Self::at::<6>(),
            Self::CardSplit(_) => Self::at::<7>(),
            Self::CardTaken(_) => Self::at::<8>(),
            Self::CardHandedBack(_) => Self::at::<9>(),
            Self::CardAssigned(_) => Self::at::<10>(),
            Self::CommentAdded(_) => Self::at::<11>(),
            Self::CommentEdited(_) => Self::at::<12>(),
            Self::CommentWithdrawn(_) => Self::at::<13>(),
            Self::NoteAdded(_) => Self::at::<14>(),
            Self::TagAdded(_) => Self::at::<15>(),
            Self::TagRemoved(_) => Self::at::<16>(),
            Self::LinkAdded(_) => Self::at::<17>(),
            Self::LinkRemoved(_) => Self::at::<18>(),
            Self::FileAttached(_) => Self::at::<19>(),
            Self::AskPut(_) => Self::at::<20>(),
            Self::AskShown(_) => Self::at::<21>(),
            Self::AskAnswered(_) => Self::at::<22>(),
            Self::AskWithdrawn(_) => Self::at::<23>(),
            Self::CheckSet(_) => Self::at::<24>(),
            Self::CheckWaived(_) => Self::at::<25>(),
            Self::TurnStarted(_) => Self::at::<26>(),
            Self::AttemptLost(_) => Self::at::<27>(),
            Self::TurnStopping(_) => Self::at::<28>(),
            Self::TurnEnded(_) => Self::at::<29>(),
            Self::CardHandedOn(_) => Self::at::<30>(),
            Self::PullOpened(_) => Self::at::<31>(),
            Self::PullMerged(_) => Self::at::<32>(),
            Self::PullClosed(_) => Self::at::<33>(),
            Self::AttemptClaimed(_) => Self::at::<34>(),
            Self::AttemptStarted(_) => Self::at::<35>(),
            Self::GrantGiven(_) => Self::at::<36>(),
            Self::GrantRevoked(_) => Self::at::<37>(),
            Self::CardOwnerSet(_) => Self::at::<38>(),
            Self::OrgCreated(_) => Self::at::<39>(),
            Self::PolicyChanged(_) => Self::at::<40>(),
            Self::IdentityBound(_) => Self::at::<41>(),
            Self::IdentityUnbound(_) => Self::at::<42>(),
            Self::EffectFailed(_) => Self::at::<43>(),
            Self::ProofGiven(_) => Self::at::<44>(),
            Self::TokenEnded(_) => Self::at::<45>(),
            Self::ConsultAsked(_) => Self::at::<46>(),
            Self::ConsultUnanswered(_) => Self::at::<47>(),
            Self::InstallationBound(_) => Self::at::<48>(),
            Self::OrgPaused(_) => Self::at::<49>(),
            Self::OrgResumed(_) => Self::at::<50>(),
            Self::HandoverGiven(_) => Self::at::<51>(),
        }
    }

    /// Returns the kind and the `v` at `PLACE` in [`Self::KINDS`], read as the program is built: a place past the list fails the build.
    const fn at<const PLACE: usize>() -> (&'static str, NonZeroU16) {
        const {
            let Some((_, [listed, ..])) = Self::KINDS.split_at_checked(PLACE) else {
                panic!("a case names a place past the list of kinds");
            };
            *listed
        }
    }

    /// Returns the samples of the payload of each kind before `turn.started`, which are of a card and of what stands on it, in the order of the kinds.
    fn samples_of_a_card() -> Vec<Self> {
        let mut all = Vec::new();
        all.extend(CardCreated::samples().into_iter().map(Self::CardCreated));
        all.extend(CardEdited::samples().into_iter().map(Self::CardEdited));
        all.extend(CardMoved::samples().into_iter().map(Self::CardMoved));
        all.extend(CardAccepted::samples().into_iter().map(Self::CardAccepted));
        all.extend(CardDeclined::samples().into_iter().map(Self::CardDeclined));
        all.extend(CardClosed::samples().into_iter().map(Self::CardClosed));
        all.extend(CardReopened::samples().into_iter().map(Self::CardReopened));
        all.extend(CardSplit::samples().into_iter().map(Self::CardSplit));
        all.extend(CardTaken::samples().into_iter().map(Self::CardTaken));
        all.extend(
            CardHandedBack::samples()
                .into_iter()
                .map(Self::CardHandedBack),
        );
        all.extend(CardAssigned::samples().into_iter().map(Self::CardAssigned));
        all.extend(CommentAdded::samples().into_iter().map(Self::CommentAdded));
        all.extend(
            CommentEdited::samples()
                .into_iter()
                .map(Self::CommentEdited),
        );
        all.extend(
            CommentWithdrawn::samples()
                .into_iter()
                .map(Self::CommentWithdrawn),
        );
        all.extend(NoteAdded::samples().into_iter().map(Self::NoteAdded));
        all.extend(TagAdded::samples().into_iter().map(Self::TagAdded));
        all.extend(TagRemoved::samples().into_iter().map(Self::TagRemoved));
        all.extend(LinkAdded::samples().into_iter().map(Self::LinkAdded));
        all.extend(LinkRemoved::samples().into_iter().map(Self::LinkRemoved));
        all.extend(FileAttached::samples().into_iter().map(Self::FileAttached));
        all.extend(AskPut::samples().into_iter().map(Self::AskPut));
        all.extend(AskShown::samples().into_iter().map(Self::AskShown));
        all.extend(AskAnswered::samples().into_iter().map(Self::AskAnswered));
        all.extend(AskWithdrawn::samples().into_iter().map(Self::AskWithdrawn));
        all.extend(CheckSet::samples().into_iter().map(Self::CheckSet));
        all.extend(CheckWaived::samples().into_iter().map(Self::CheckWaived));
        all
    }
}

impl Sample for Event {
    /// Returns the samples of each kind's payload, in the order of the kinds.
    fn samples() -> Vec<Self> {
        let mut all = Self::samples_of_a_card();
        all.extend(TurnStarted::samples().into_iter().map(Self::TurnStarted));
        all.extend(AttemptLost::samples().into_iter().map(Self::AttemptLost));
        all.extend(TurnStopping::samples().into_iter().map(Self::TurnStopping));
        all.extend(TurnEnded::samples().into_iter().map(Self::TurnEnded));
        all.extend(CardHandedOn::samples().into_iter().map(Self::CardHandedOn));
        all.extend(PullOpened::samples().into_iter().map(Self::PullOpened));
        all.extend(PullMerged::samples().into_iter().map(Self::PullMerged));
        all.extend(PullClosed::samples().into_iter().map(Self::PullClosed));
        all.extend(
            AttemptClaimed::samples()
                .into_iter()
                .map(Self::AttemptClaimed),
        );
        all.extend(
            AttemptStarted::samples()
                .into_iter()
                .map(Self::AttemptStarted),
        );
        all.extend(GrantGiven::samples().into_iter().map(Self::GrantGiven));
        all.extend(GrantRevoked::samples().into_iter().map(Self::GrantRevoked));
        all.extend(CardOwnerSet::samples().into_iter().map(Self::CardOwnerSet));
        all.extend(OrgCreated::samples().into_iter().map(Self::OrgCreated));
        all.extend(
            PolicyChanged::samples()
                .into_iter()
                .map(Self::PolicyChanged),
        );
        all.extend(
            IdentityBound::samples()
                .into_iter()
                .map(Self::IdentityBound),
        );
        all.extend(
            IdentityUnbound::samples()
                .into_iter()
                .map(Self::IdentityUnbound),
        );
        all.extend(EffectFailed::samples().into_iter().map(Self::EffectFailed));
        all.extend(ProofGiven::samples().into_iter().map(Self::ProofGiven));
        all.extend(TokenEnded::samples().into_iter().map(Self::TokenEnded));
        all.extend(ConsultAsked::samples().into_iter().map(Self::ConsultAsked));
        all.extend(
            ConsultUnanswered::samples()
                .into_iter()
                .map(Self::ConsultUnanswered),
        );
        all.extend(
            InstallationBound::samples()
                .into_iter()
                .map(Self::InstallationBound),
        );
        all.extend(samples_of_a_pause());
        all.extend(
            HandoverGiven::samples()
                .into_iter()
                .map(Self::HandoverGiven),
        );
        all
    }
}

/// Returns the samples of the two kinds that pause an organisation and resume it, in the order of the kinds.
fn samples_of_a_pause() -> impl Iterator<Item = Event> {
    let paused = OrgPaused::samples().into_iter().map(Event::OrgPaused);
    paused.chain(OrgResumed::samples().into_iter().map(Event::OrgResumed))
}
