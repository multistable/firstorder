// SPDX-License-Identifier: Apache-2.0
//! The work order of an attempt that the engine offers, filled as far as the program knows its parts: it clones no repository and goes on from no earlier conversation, since nothing yet says which, or saves one.

use std::num::NonZeroU32;

use board_application::{Card, Judging, in_effect};
use flow_domain::{Begin, Running, TURN_MINUTES};
use wire::access::{Kind, OrganisationId};
use wire::flow::{
    AttemptRef, ConversationStart, Occasion, OrderLimits, OrderSession, OrderVersion,
    SessionNumber, TagRunner, WorkOrder,
};
use wire::object::Id;
use wire::policy::Runner;
use wire::{Open, Time};

/// How long, in seconds, an attempt may be started from its work order once the order is written: a day.
pub(super) const STARTS_WITHIN_SECONDS: u32 = 86_400;

/// An attempt to offer, as its work order says it, and since when its turn has asked.
pub(super) struct Offered {
    /// The attempt.
    pub(super) attempt: AttemptRef,
    /// The session that its turn runs in.
    pub(super) session: SessionNumber,
    /// That session's kind.
    pub(super) kind: Open<Kind>,
    /// Why its turn began.
    pub(super) occasion: Open<Occasion>,
    /// What is left of its turn's limit, in whole minutes, and one at least.
    pub(super) minutes: NonZeroU32,
    /// When its turn asked, which its offer is ordered by and its work order does not say.
    pub(super) asked: Time,
}

impl Offered {
    /// Returns `attempt`, the first of the turn `begin`, which asked at `asked` and has its whole limit left.
    pub(super) fn first(attempt: AttemptRef, begin: &Begin, asked: Time) -> Self {
        Self {
            attempt,
            session: begin.session,
            kind: begin.kind.into(),
            occasion: begin.occasion.into(),
            minutes: whole_minutes(i64::from(TURN_MINUTES)),
            asked,
        }
    }

    /// Returns `attempt`, the next of the turn `running`, whose session is of `kind`, at `at`: what is left of the turn's limit runs from its first claim, and is all of it while no pool has claimed one.
    pub(super) fn next(attempt: AttemptRef, running: &Running, kind: Open<Kind>, at: Time) -> Self {
        let left = running.limit().map_or(i64::from(TURN_MINUTES), |limit| {
            limit.seconds_since(at) / 60
        });
        Self {
            attempt,
            session: running.session,
            kind,
            occasion: running.occasion.clone(),
            minutes: whole_minutes(left),
            asked: running.asked,
        }
    }
}

/// Returns `minutes`, or one where it is less.
fn whole_minutes(minutes: i64) -> NonZeroU32 {
    let minutes = u32::try_from(minutes).ok();
    minutes.and_then(NonZeroU32::new).unwrap_or(NonZeroU32::MIN)
}

/// Returns the work order of `offered`, an attempt of `card` in the organisation `org`, offered at `at` to the pool `pool` under the policy of `judging`.
pub(super) fn work_order(
    org: OrganisationId,
    pool: Id,
    card: &Card,
    judging: &Judging,
    offered: Offered,
    at: Time,
) -> WorkOrder {
    let Offered {
        attempt,
        session,
        kind,
        occasion,
        minutes,
        asked: _,
    } = offered;
    WorkOrder {
        v: OrderVersion::WRITTEN,
        org,
        pool,
        card: attempt.card,
        turn: attempt.turn,
        attempt: attempt.attempt,
        kind,
        opening: opening(&occasion).to_owned(),
        why: occasion,
        session: OrderSession {
            number: session,
            start: ConversationStart::New,
            from: None,
        },
        repositories: Vec::new(),
        runner: runner(card, judging),
        limits: OrderLimits { minutes },
        not_after: at.plus_seconds(STARTS_WITHIN_SECONDS),
    }
}

/// Returns the platform's sentence for why a turn of `occasion` began. Each of the turn's attempts is told it, one after the turn's own hand-over among them, and so is a turn that is begun again for an earlier one's occasion, so it says what stays so of each.
const fn opening(occasion: &Open<Occasion>) -> &'static str {
    match occasion {
        Open::Known(Occasion::First) => "The card's first turn of its kind begins.",
        Open::Known(Occasion::Declined) => {
            "A person declined the card, and its reporter is to be told."
        }
        Open::Known(Occasion::Reopened) => "The card was opened again.",
        Open::Known(Occasion::News) => "News came on the card.",
        // The question is a build's words: the card holds it as such, and no order does.
        Open::Known(Occasion::Consulted) => {
            "A build of the card asked an investigation a question, by a consult. While that consult stands on the card, a hand-over answers it, and no comment does."
        }
        Open::Known(Occasion::Unanswered) => {
            "A question that a build of the card asked went unanswered: the card's consults say which."
        }
        // The answer is an investigation's words, which may be held: the card shows whoever may
        // read them, and no order holds any.
        Open::Known(Occasion::Answered) => {
            "An investigation answered a question that a build of the card asked, in the comment that its consult names. Where that comment shows no words, they are private, and what a person passed on of them, if anything, stands in a comment of that person's own."
        }
        Open::Unknown(_) => "The card's turn goes on.",
    }
}

/// Returns how the turns of `card` run, as the runner (of a tag) of its tags in effect under `judging` says: the tags of one card disagree over none, so the first is every one's. Where no tag says, each part is absent, and the turn runs on no fake model.
fn runner(card: &Card, judging: &Judging) -> TagRunner {
    let said = in_effect(card.tags.values(), &judging.tags)
        .find_map(|(_, declared)| declared.runner.clone());
    match said {
        Some(Runner {
            model,
            fallback,
            effort,
            steps,
            fake,
            runs_as: _,
        }) => TagRunner {
            model,
            fallback,
            effort,
            steps,
            fake,
        },
        None => TagRunner {
            model: None,
            fallback: None,
            effort: None,
            steps: None,
            fake: false,
        },
    }
}
