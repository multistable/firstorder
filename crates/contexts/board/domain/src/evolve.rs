// SPDX-License-Identifier: Apache-2.0
//! How each line of the log folds into the card. A fold reads nothing but the card and the line, so that replaying a card's lines in order gives the card again; in `consults`, how its consults fold; in `listed`, what a list of cards tells of it; and, in `waits`, whom each of its asks waits for.

mod consults;
mod listed;
mod waits;

use std::num::NonZeroU32;

use wire::Open;
use wire::board::{
    AskId, AskKind, AskPut, CardClosed, CardCreated, CardEdited, CardMoved, ChannelId, CheckSet,
    CheckState, CheckWaived, Closing, CommentAdded, Grounds, Holder, Role, SIGNOFF, Subject,
    TagAdded, TagId,
};
use wire::flow::TurnStarted;
use wire::log::{Entry, Event};
use wire::policy::PAUSED;

use crate::card::{Ask, Card, Check, Closed, Comment, Decision, Settled, Settling, Standing, Stop};
use crate::decide::holding;
use crate::given::MayRead;
use crate::moves::awaits_yes;

pub use listed::{Listed, listed};
pub use waits::{WaitingAsk, waiting, waits_for};

/// Folds `entry` into `card`: the card that the log's lines before it made, absent before its `card.created`. A line about no card that exists folds into nothing.
#[must_use]
pub fn evolve(card: Option<Card>, entry: &Entry) -> Option<Card> {
    if let Event::CardCreated(created) = &entry.event {
        return Some(self::created(created, entry));
    }
    let mut card = card?;
    card.revision = card.revision.saturating_add(1);
    fold(&mut card, entry);
    Some(card)
}

/// Folds every line of `entries` in order, from no card.
#[must_use]
pub fn replay<'a>(entries: impl IntoIterator<Item = &'a Entry>) -> Option<Card> {
    entries.into_iter().fold(None, evolve)
}

/// Returns the card that `created`, the payload of `entry`, makes, which the line's actor created. A line that an earlier program wrote, with no channel and no owner, makes a card of `direct`, which its reporter owns. A card that is created in a person's hands, as one that its creator takes is, and as each piece of a held card is, whoever splits it, stands taken by that person.
fn created(created: &CardCreated, entry: &Entry) -> Card {
    let taken = match &created.holder {
        Open::Known(Holder::Person { actor }) => Some(Stop {
            by: *actor,
            ..stop(entry, None)
        }),
        Open::Known(Holder::Program | Holder::NoOne) | Open::Unknown(_) => None,
    };
    Card {
        id: created.id,
        board: created.board.clone(),
        number: created.number,
        title: created.title.clone(),
        body: created.body.clone(),
        card_type: created.r#type.clone(),
        priority: created.priority,
        reporter: created.reporter,
        creator: entry.actor,
        channel: created.channel.clone().unwrap_or_else(ChannelId::direct),
        owner: created.owner.unwrap_or(created.reporter),
        engineer: created.engineer,
        holder: created.holder.clone(),
        taken,
        role: created.role.clone(),
        from: created.from,
        revision: NonZeroU32::MIN,
        decision: Decision::Awaited,
        closed: None,
        pieces: Vec::new(),
        tags: std::collections::BTreeMap::new(),
        pauses: Vec::new(),
        links: std::collections::BTreeMap::new(),
        comments: std::collections::BTreeMap::new(),
        files: std::collections::BTreeMap::new(),
        asks: std::collections::BTreeMap::new(),
        consults: std::collections::BTreeMap::new(),
        checks: Vec::new(),
        proof: None,
        brief: None,
        turns: std::collections::BTreeMap::new(),
        began_under: MayRead::OF_NO_TURN,
    }
}

/// Folds a line other than `card.created` into the card.
fn fold(card: &mut Card, entry: &Entry) {
    match &entry.event {
        Event::CardCreated(_)
        | Event::NoteAdded(_)
        | Event::AttemptLost(_)
        | Event::TurnStopping(_)
        | Event::TurnEnded(_)
        | Event::CardHandedOn(_)
        | Event::PullOpened(_)
        | Event::PullMerged(_)
        | Event::PullClosed(_)
        | Event::AttemptClaimed(_)
        | Event::AttemptStarted(_)
        | Event::EffectFailed(_)
        | Event::GrantGiven(_)
        | Event::GrantRevoked(_)
        | Event::OrgCreated(_)
        | Event::PolicyChanged(_)
        | Event::IdentityBound(_)
        | Event::IdentityUnbound(_)
        | Event::TokenEnded(_)
        | Event::InstallationBound(_)
        | Event::OrgPaused(_)
        | Event::OrgResumed(_) => {}
        Event::TurnStarted(started) => fold_start(card, started, entry),
        Event::CardEdited(edited) => fold_edit(card, edited),
        Event::CardMoved(moved) => fold_move(card, moved, entry),
        Event::CardAccepted(accepted) => {
            let brief_revision = accepted.brief_revision;
            fold_decision(card, Decision::Accepted { brief_revision }, entry);
        }
        Event::CardDeclined(_) => fold_decision(card, Decision::Declined, entry),
        Event::CardClosed(closed) => fold_close(card, closed, entry),
        Event::CardReopened(_) => {
            let back = match card.known_role() {
                Some(Role::Dropped) => Role::Intake,
                Some(_) | None => Role::Working,
            };
            card.role = Open::Known(back);
            card.closed = None;
        }
        Event::CardSplit(split) => card
            .pieces
            .extend(split.pieces.iter().map(|piece| piece.card)),
        Event::CardTaken(_) => {
            card.holder = Open::Known(Holder::Person { actor: entry.actor });
            card.taken = Some(stop(entry, None));
        }
        Event::CardHandedBack(_) => {
            card.holder = Open::Known(Holder::Program);
            card.taken = None;
        }
        Event::CardAssigned(assigned) => card.engineer = Some(assigned.engineer),
        Event::CardOwnerSet(set) => card.owner = set.owner,
        Event::TagAdded(tag) => fold_tag(card, tag, entry),
        Event::TagRemoved(removed) => fold_untag(card, &removed.tag),
        Event::LinkAdded(link) => {
            card.links.insert(link.link, link.clone());
        }
        Event::LinkRemoved(link) => {
            card.links.remove(&link.link);
        }
        Event::FileAttached(file) => {
            card.files.insert(file.file, file.clone());
        }
        Event::CheckSet(set) => fold_check(card, set, entry),
        Event::CheckWaived(waived) => fold_waived(card, waived),
        Event::ProofGiven(given) => card.proof = Some(given.clone()),
        Event::ConsultAsked(asked) => consults::asked(card, asked, entry),
        Event::ConsultUnanswered(unanswered) => consults::unanswered(card, unanswered, entry),
        Event::HandoverGiven(given) => consults::answered(card, given, entry),
        Event::CommentAdded(_)
        | Event::CommentEdited(_)
        | Event::CommentWithdrawn(_)
        | Event::AskPut(_)
        | Event::AskShown(_)
        | Event::AskAnswered(_)
        | Event::AskWithdrawn(_) => fold_words(card, entry),
    }
}

/// Folds that a check of the card was waived, where the card holds it.
fn fold_waived(card: &mut Card, waived: &CheckWaived) {
    let check = card
        .checks
        .iter_mut()
        .find(|check| check.set.check == waived.check && check.set.subject == waived.subject);
    if let Some(check) = check {
        check.set.state = Open::Known(CheckState::Waived);
    }
}

/// Folds the start of a turn: the line that it began by, and what the policy let its kind read as it began.
fn fold_start(card: &mut Card, started: &TurnStarted, entry: &Entry) {
    card.turns.insert(started.turn, entry.seq);
    card.began_under = card.began_under.with(started);
}

/// Returns the stop that `entry` makes, for the `reason` that it gives, if it gives one.
fn stop(entry: &Entry, reason: Option<&String>) -> Stop {
    Stop {
        by: entry.actor,
        via: entry.via.clone(),
        at: entry.at,
        reason: reason.cloned(),
    }
}

/// Folds a tag put on the card, which pauses it where the tag is `paused` and is put in effect. A card that stands paused keeps its tag as the first pause put it there, and a pause after it stands beside it, unless one of the same person's, or of the program's, stands already.
fn fold_tag(card: &mut Card, tag: &TagAdded, entry: &Entry) {
    if tag.tag.as_str() == PAUSED {
        let paused = !card.pauses.is_empty();
        let pause = stop(entry, tag.reason.as_ref());
        let stands = card
            .pauses
            .iter()
            .any(|other| other.whose() == pause.whose());
        if !tag.plain && !stands {
            card.pauses.push(pause);
        }
        if paused {
            return;
        }
    }
    card.tags.insert(tag.tag.clone(), tag.clone());
}

/// Folds a tag taken off the card, which ends every pause of it where the tag is `paused`.
fn fold_untag(card: &mut Card, tag: &TagId) {
    if tag.as_str() == PAUSED {
        card.pauses.clear();
    }
    card.tags.remove(tag);
}

/// Folds an edit: each field that it names takes its new value.
fn fold_edit(card: &mut Card, edited: &CardEdited) {
    if let Some(title) = &edited.title {
        card.title.clone_from(title);
    }
    if let Some(body) = &edited.body {
        card.body.clone_from(body);
    }
    if let Some(card_type) = &edited.r#type {
        card.card_type = Some(card_type.clone());
    }
    if let Some(priority) = edited.priority {
        card.priority = priority;
    }
}

/// Folds a yes or a no to the card, `decision`, which settles each open ask of an acceptance on it.
fn fold_decision(card: &mut Card, decision: Decision, entry: &Entry) {
    card.decision = decision;
    settle_by_act(card, AskKind::Acceptance, entry);
}

/// Folds a move: the card enters its role, closes where the role is done or dropped, which settles the consult that stands on it, and, by a person's or a turn's move, is accepted or declined where it leaves a role that waits for a yes for waiting to start or dropped, whatever was decided before: the last yes or no stands, and a yes on a card that is accepted already keeps its acceptance. Either settles the open asks of an acceptance, as [`fold_decision`] does. The move into dropped of the card's reporter, or of who owns it at that line, withdraws the card, and decides nothing: their own, or, in an old log, a turn's that cites their words. The platform's moves follow a decision, and make none.
fn fold_move(card: &mut Card, moved: &CardMoved, entry: &Entry) {
    let from = card.known_role();
    card.role = moved.to.clone();
    match moved.to {
        Open::Known(Role::Done | Role::Dropped) => {
            card.closed = Some(Closed {
                stop: stop(entry, None),
                how: None,
            });
            consults::card_closed(card, entry);
        }
        Open::Known(
            Role::Intake
            | Role::WaitingForYes
            | Role::WaitingToStart
            | Role::Working
            | Role::NeedsPerson
            | Role::AwaitingSignoff
            | Role::Landing,
        )
        | Open::Unknown(_) => card.closed = None,
    }
    let decides = match &moved.grounds {
        Grounds::Own | Grounds::Cited(_) => from.is_some_and(awaits_yes),
        Grounds::Platform(_) => false,
    };
    let withdrawn = match &moved.grounds {
        Grounds::Own => card.withdrawers().include(&entry.actor),
        Grounds::Cited(comment) => card
            .comments
            .get(comment)
            .is_some_and(|words| card.withdrawers().include(&words.author)),
        Grounds::Platform(_) => false,
    };
    match moved.to {
        Open::Known(Role::WaitingToStart) if decides => {
            let accepted = match card.decision {
                Decision::Accepted { brief_revision } => Decision::Accepted { brief_revision },
                Decision::Awaited | Decision::Declined => Decision::Accepted {
                    brief_revision: None,
                },
            };
            fold_decision(card, accepted, entry);
        }
        Open::Known(Role::Dropped) if decides && !withdrawn => {
            fold_decision(card, Decision::Declined, entry);
        }
        Open::Known(_) | Open::Unknown(_) => {}
    }
}

/// Folds a close: the card enters the role that its `how` names, done or dropped, and the consult that stands on it is settled.
fn fold_close(card: &mut Card, closed: &CardClosed, entry: &Entry) {
    if let Open::Known(how) = closed.how {
        card.role = Open::Known(closing_role(how));
    }
    card.closed = Some(Closed {
        stop: stop(entry, closed.words.as_ref()),
        how: Some(closed.how.clone()),
    });
    consults::card_closed(card, entry);
}

/// Returns the role that a card closed so enters: done for work merged, done to data or answered; dropped for a duplicate or work not planned.
#[must_use]
pub const fn closing_role(how: Closing) -> Role {
    match how {
        Closing::Merged | Closing::Data | Closing::Answer => Role::Done,
        Closing::Duplicate | Closing::NotPlanned => Role::Dropped,
    }
}

/// Folds a check's state, in place of the one of its subject and name; the actor that first set it stays its setter. The card's check [`SIGNOFF`], once it is passed, rejected or failed, settles each open ask of a sign-off on it.
fn fold_check(card: &mut Card, set: &CheckSet, entry: &Entry) {
    let same = card
        .checks
        .iter_mut()
        .find(|check| check.set.check == set.check && check.set.subject == set.subject);
    match same {
        Some(check) => check.set = set.clone(),
        None => card.checks.push(Check {
            setter: entry.actor,
            set: set.clone(),
        }),
    }
    let said = match set.state {
        Open::Known(CheckState::Passed | CheckState::Rejected | CheckState::Failed) => true,
        Open::Known(CheckState::Pending | CheckState::Waived | CheckState::NotNeeded)
        | Open::Unknown(_) => false,
    };
    if said && set.check.as_str() == SIGNOFF && set.subject == Open::Known(Subject::Card) {
        settle_by_act(card, AskKind::Signoff, entry);
    }
}

/// Returns the comment that `added`, the payload of `entry`, writes, as first written.
fn comment(added: &CommentAdded, entry: &Entry) -> Comment {
    Comment {
        line: entry.seq,
        author: entry.actor,
        via: entry.via.clone(),
        at: entry.at,
        reply_to: added.reply_to,
        to: added.to.clone(),
        private: added.private,
        held_for: added.held_for.clone(),
        passes: added.passes,
        body: added.body.clone(),
        revision: NonZeroU32::MIN,
        standing: Standing::Stands,
    }
}

/// Returns the ask that `put`, the payload of `entry`, puts.
fn ask(put: &AskPut, entry: &Entry) -> Ask {
    Ask {
        put: put.clone(),
        asker: entry.actor,
        shown: None,
        settled: None,
    }
}

/// Settles the ask `id` of `card` as `how` says, by the actor of `entry`, at its time; a card that holds no such ask stays as it is.
fn settle(card: &mut Card, id: AskId, entry: &Entry, how: Settling) {
    if let Some(ask) = card.asks.get_mut(&id) {
        ask.settled = Some(Settled {
            by: entry.actor,
            at: entry.at,
            how,
        });
    }
}

/// Returns how an ask is settled by the act that `entry` is, which it asked for: answered, by the line's actor, at its time, with no option and no words.
fn by_its_act(entry: &Entry) -> Settled {
    Settled {
        by: entry.actor,
        at: entry.at,
        how: Settling::Answered {
            option: None,
            words: None,
        },
    }
}

/// Settles each open ask of `kind` on `card` by the act that `entry` is, whomever it is for. One that is settled already stays as it is. An answer or a withdrawal that a log holds after the act stands in the act's place, since [`settle`] takes a settled ask too.
fn settle_by_act(card: &mut Card, kind: AskKind, entry: &Entry) {
    let kind = Open::Known(kind);
    for ask in card.asks.values_mut() {
        if ask.settled.is_none() && ask.put.kind == kind {
            ask.settled = Some(by_its_act(entry));
        }
    }
}

/// Folds a comment of `card`; and, where it passes a held one on, settles the ask that holds that one, where it still waits, as its act.
fn fold_comment(card: &mut Card, added: &CommentAdded, entry: &Entry) {
    card.comments.insert(added.comment, comment(added, entry));
    if let Some(passed) = added.passes
        && let Some(ask) = card.asks.get_mut(&holding(passed))
        && ask.holds_a_comment()
    {
        ask.settled = Some(by_its_act(entry));
    }
}

/// Folds a comment's or an ask's line.
fn fold_words(card: &mut Card, entry: &Entry) {
    match &entry.event {
        Event::CommentAdded(added) => fold_comment(card, added, entry),
        Event::CommentEdited(edited) => {
            if let Some(comment) = card.comments.get_mut(&edited.comment) {
                comment.body.clone_from(&edited.body);
                comment.revision = edited.revision;
            }
        }
        Event::CommentWithdrawn(withdrawn) => {
            if let Some(comment) = card.comments.get_mut(&withdrawn.comment) {
                comment.standing = Standing::Withdrawn;
            }
        }
        Event::AskPut(put) => {
            card.asks.insert(put.ask, ask(put, entry));
        }
        Event::AskShown(shown) => {
            if let Some(ask) = card.asks.get_mut(&shown.ask) {
                ask.shown = ask.shown.or(Some(entry.at));
            }
        }
        Event::AskAnswered(answered) => {
            let how = Settling::Answered {
                option: answered.option.clone(),
                words: answered.words.clone(),
            };
            settle(card, answered.ask, entry, how);
        }
        Event::AskWithdrawn(withdrawn) => {
            let reason = withdrawn.reason.clone();
            settle(card, withdrawn.ask, entry, Settling::Withdrawn { reason });
        }
        Event::CardCreated(_)
        | Event::CardEdited(_)
        | Event::CardMoved(_)
        | Event::CardAccepted(_)
        | Event::CardDeclined(_)
        | Event::CardClosed(_)
        | Event::CardReopened(_)
        | Event::CardSplit(_)
        | Event::CardTaken(_)
        | Event::CardHandedBack(_)
        | Event::CardAssigned(_)
        | Event::CardOwnerSet(_)
        | Event::NoteAdded(_)
        | Event::TagAdded(_)
        | Event::TagRemoved(_)
        | Event::LinkAdded(_)
        | Event::LinkRemoved(_)
        | Event::FileAttached(_)
        | Event::CheckSet(_)
        | Event::CheckWaived(_)
        | Event::ProofGiven(_)
        | Event::ConsultAsked(_)
        | Event::ConsultUnanswered(_)
        | Event::HandoverGiven(_)
        | Event::TurnStarted(_)
        | Event::AttemptLost(_)
        | Event::TurnStopping(_)
        | Event::TurnEnded(_)
        | Event::CardHandedOn(_)
        | Event::PullOpened(_)
        | Event::PullMerged(_)
        | Event::PullClosed(_)
        | Event::AttemptClaimed(_)
        | Event::AttemptStarted(_)
        | Event::EffectFailed(_)
        | Event::GrantGiven(_)
        | Event::GrantRevoked(_)
        | Event::OrgCreated(_)
        | Event::PolicyChanged(_)
        | Event::IdentityBound(_)
        | Event::IdentityUnbound(_)
        | Event::TokenEnded(_)
        | Event::InstallationBound(_)
        | Event::OrgPaused(_)
        | Event::OrgResumed(_) => {}
    }
}
