// SPDX-License-Identifier: Apache-2.0
//! Performs an effect (an act owed outside), by its row's id: begins a try of it in one unit, calls the outside in none, and settles what came back in a second. This is the same for every kind: the effect's row, the policy in force, the try's number and its end, and the two units. What is a kind's own it gives as a [`Kind`], in a module of its own, `pulls` for the read of a card's pulls and `binding` for the binding of an installation: whoever adds a kind gives it its case of [`EffectKey`], and writes that module and one arm of [`perform`].

mod binding;
mod kind;
mod pulls;

use access_application::Installations;
use board_application::{Store, access, begin, finish, now};
use flow_domain::{EffectId, EffectKey, KeptEffect, Standing};
use flow_ports::{Attempts, Effects};
use wire::Time;

use crate::advance::judged;
use crate::{EngineParts, Failure};

pub use kind::Rest;
pub(crate) use pulls::owe;
pub use pulls::{REST_SECONDS, rest_until};

use binding::BindInstallation;
use kind::Kind;
use pulls::ReadPulls;

/// What became of an effect that was performed. Its answers are these four, whatever its kind.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Performed {
    /// Nothing more is owed: the effect has no row, or none any more.
    Settled,
    /// It is owed again, and its next try may begin at `at`. Its try did what it was to do and the effect comes round, or failed; or its try came back and stands until its end, since a policy was kept after each of the two reads of the policy in force that its settling makes. Or no try began: the effect was not due, a try of it runs, another unit held its card's lock, or a policy was kept after each of the two such reads that its beginning makes.
    Again {
        /// When its next try may begin.
        at: Time,
    },
    /// Its try came back once its time had gone: nothing of it was kept, and it failed at its end, so that the effect is due again as any that failed. A caller that cuts a try at its end answers this too, and cannot know that nothing was kept: the unit that settles the try may have been kept as it was cut, and the row says which.
    Late,
    /// A newer try of it began, or it was owed no more, before its try came back: nothing of it was kept.
    Overtaken,
}

/// What the first unit made of an effect.
enum Begun<L> {
    /// A try of it began, for what the kind's look found.
    Tried(KeptEffect, L),
    /// None did, and this is the answer.
    Not(Performed),
}

/// Performs the effect of the row `id` on `parts`, those of its organisation. In one unit it looks at the card, or the consent, that owes the effect and keeps that a try of it began, with the try's number and its end, [`TRY_SECONDS`](flow_domain::TRY_SECONDS) on; then it calls the outside, in no unit; and in a second unit it keeps what came back, where the try is still the row's last and has not ended, with when the effect is due again. Each of the two reads the policy in force as the last kept, and judges by it whether the act is owed, by one judgement of the kind's. The row is removed where the act is owed no more, by the first unit before the outside is asked, and by the second.
///
/// Each of the two takes its locks in one order: it reads the policy, which locks nothing, and locks who owes the effect and then the effect; the head of the organisation's log comes last, and only where a line is written. The first waits for no card that another unit holds, and the second waits. The row is read once before the first, in a unit of its own that locks nothing, for its key: its kind and who owes it. A consent that was kept an hour ago or more ends before the first too, in a unit of its own that reads no policy, and the forge is not asked.
///
/// An act that cannot be done twice is not tried again after a try that nothing settled, which may have done it: the first unit then ends what owes it. So the code of a consent is sent once at the most.
///
/// Where the tries of an effect that a card owes have failed for an hour, the unit that keeps a failure writes the card's line that says so, `effect.failed`, once for each time from which they fail: the second unit, of the try that it settles as failed; and the first, of the try before the one that it begins, where nothing settled that.
///
/// It may be called twice for one effect, at once or not: one try runs at a time, and a try whose program died ends by its row alone, so that the effect falls due by itself. It asks for no lease, since the row holds the try: a caller that has none may call it. It writes nothing of when the card is due: the line that a try writes makes the card due, as any line does.
///
/// It writes in `rest` the rest that a call which the outside itself failed begins, or none, once the call came back and before the second unit begins: so the caller has it whatever becomes of the try after that, a failure, a panic and a cut among them. The rest is reckoned from the time that the second unit reads; where that unit comes to read none, from the try's end, which no answer comes after, so that it is never too short.
///
/// Its caller gives it no longer than a try may take: what comes back later is kept nowhere. A caller that cuts it there answers [`Performed::Late`], as that says.
///
/// # Errors
///
/// [`Failure::Board`] where the board's store fails, or access's, by access's, as the policy is read, own code, in a unit of the board's, or the store keeps no policy, or one that does not read; [`Failure::Access`] where access's store fails as a consent is read, bound by or ended; [`Failure::HeadBusy`] where another unit holds the head of the organisation's log for longer than the lock is waited for, as a line is written, which the first unit writes too, where it tells of the try before; [`Failure::Flow`] where the flow's store fails; and [`Failure::Refused`] where the board refuses a line, which it does with none here. Nothing of the unit is kept then, but where the connection went while the unit finished. A try that began stands until its end, which it failed at, and the effect is due again as any that failed; where none began, its caller keeps the failure with [`keep_untried`](crate::keep_untried).
pub async fn perform<B, F, T, E, A, S>(
    parts: &EngineParts<B, F, T, E, A, S>,
    id: EffectId,
    rest: &mut Option<Rest>,
) -> Result<Performed, Failure>
where
    B: Store,
    F: flow_ports::Store<Unit = B::Unit>,
    T: Attempts<Unit = B::Unit>,
    E: Effects<Unit = B::Unit>,
    A: Installations<Unit = B::Unit>,
{
    let unit = begin(&parts.board).await.map_err(Failure::Board)?;
    let owed = parts.effects.effect(unit, id).await;
    let (unit, owed) = owed.map_err(Failure::Flow)?;
    // The policy is read outside any unit, and this one has only read.
    drop(unit);
    let Some(owed) = owed else {
        return Ok(Performed::Settled);
    };
    match owed.key {
        EffectKey::ReadPulls(card) => {
            let kind = ReadPulls::over(parts, card);
            perform_as(parts, &kind, &owed, rest).await
        }
        // It is boxed, so that the future of a card's reading, of which there are many more, stays as small as it was.
        EffectKey::BindInstallation(consent) => {
            if Box::pin(binding::aged(parts, consent, &owed)).await? {
                return Ok(Performed::Settled);
            }
            let kind = BindInstallation::over(parts, consent);
            Box::pin(perform_as(parts, &kind, &owed, rest)).await
        }
    }
}

/// Performs `owed`, an effect as its row was read with nothing locked, by `kind`, its kind for who owes it, as [`perform`] says.
///
/// # Errors
///
/// As [`perform`] fails.
async fn perform_as<B, F, T, E, A, S, K>(
    parts: &EngineParts<B, F, T, E, A, S>,
    kind: &K,
    owed: &KeptEffect,
    rest: &mut Option<Rest>,
) -> Result<Performed, Failure>
where
    B: Store,
    E: Effects<Unit = B::Unit>,
    A: access::Store,
    K: Kind<Unit = B::Unit>,
{
    let (tried, look) = match begun(parts, kind, owed).await? {
        Begun::Tried(tried, look) => (tried, look),
        Begun::Not(performed) => return Ok(performed),
    };
    let answer = kind.call(look).await;
    *rest = tried.ends.and_then(|ends| K::rest(&answer, ends));
    settled(parts, kind, &tried, &answer, rest).await
}

/// Begins a try of the effect `owed`, in a unit that holds the policy in force, where one may begin and the kind's look finds that the act is owed; where it is owed no more, the unit removes the row. Where nothing settled the try before it, that one failed at its end: the kind says first what that leaves of who owes the act, and the unit writes the card's line of that failure where one is owed, as the first that can.
///
/// # Errors
///
/// As [`perform`] fails in its first unit.
async fn begun<B, F, T, E, A, S, K>(
    parts: &EngineParts<B, F, T, E, A, S>,
    kind: &K,
    owed: &KeptEffect,
) -> Result<Begun<K::Look>, Failure>
where
    B: Store,
    E: Effects<Unit = B::Unit>,
    A: access::Store,
    K: Kind<Unit = B::Unit>,
{
    let (board, effects) = (&parts.board, &parts.effects);
    let judged = judged(board, &parts.access).await;
    let Some((judging, unit)) = judged.map_err(Failure::Board)? else {
        return Ok(Begun::Not(Performed::Again { at: owed.next() }));
    };
    let Some((unit, held)) = kind.hold_if_free(unit).await? else {
        return Ok(Begun::Not(Performed::Again { at: owed.next() }));
    };
    let locked = effects.lock_effect(unit, owed.key).await;
    let (unit, kept) = locked.map_err(Failure::Flow)?;
    let Some(effect) = kept.filter(|kept| kept.id == owed.id) else {
        return Ok(Begun::Not(Performed::Settled));
    };
    let (unit, at) = now(board, unit).await.map_err(Failure::Board)?;
    let tried = match effect.tried(at) {
        Ok(tried) => tried,
        Err(next) => return Ok(Begun::Not(Performed::Again { at: next })),
    };
    let (unit, held) = match effect.ends {
        Some(_) => kind.unsettled(unit, held).await?,
        None => (unit, held),
    };
    let (unit, look) = kind.look(unit, &judging, held).await?;
    let (kept, begun) = match look {
        None => {
            let removed = effects.remove_effect(unit, &effect).await;
            (removed, Begun::Not(Performed::Settled))
        }
        Some(look) => {
            let unit = match effect.ends {
                Some(ended) => kind.tell(unit, &judging, &look, &tried, ended).await?,
                None => unit,
            };
            let kept = effects.keep_effect(unit, &tried).await;
            (kept, Begun::Tried(tried, look))
        }
    };
    let unit = kept.map_err(Failure::Flow)?;
    finish(board, unit).await.map_err(Failure::Board)?;
    Ok(begun)
}

/// Settles `tried`, the try that began, with what its call brought back, `answer`, in a unit of its own, where it still stands: by a look of the unit's own, under the policy that it holds, and by nothing that was found before the call; where that look finds that the act is owed no more, the unit records nothing and removes the row. It reckons again `rest`, the rest that the call began, once it read the unit's time, whether or not the try stands.
///
/// # Errors
///
/// As [`perform`] fails in its second unit.
async fn settled<B, F, T, E, A, S, K>(
    parts: &EngineParts<B, F, T, E, A, S>,
    kind: &K,
    tried: &KeptEffect,
    answer: &K::Answer,
    rest: &mut Option<Rest>,
) -> Result<Performed, Failure>
where
    B: Store,
    E: Effects<Unit = B::Unit>,
    A: access::Store,
    K: Kind<Unit = B::Unit>,
{
    let (board, effects) = (&parts.board, &parts.effects);
    let judged = judged(board, &parts.access).await;
    let Some((judging, unit)) = judged.map_err(Failure::Board)? else {
        // A policy was kept after each of its reads: the try stands until its end.
        return Ok(Performed::Again { at: tried.next() });
    };
    let (unit, held) = kind.hold(unit).await?;
    let locked = effects.lock_effect(unit, tried.key).await;
    let (unit, kept) = locked.map_err(Failure::Flow)?;
    let (unit, at) = now(board, unit).await.map_err(Failure::Board)?;
    *rest = K::rest(answer, at);
    match tried.standing(kept.as_ref(), at) {
        Standing::Stands => {}
        Standing::Late => return Ok(Performed::Late),
        Standing::Overtaken => return Ok(Performed::Overtaken),
    }
    let (unit, look) = kind.look(unit, &judging, held).await?;
    let (unit, next) = match look {
        None => (unit, None),
        Some(look) => kind.record(unit, &judging, look, tried, answer, at).await?,
    };
    let (kept, performed) = match next {
        None => {
            let removed = effects.remove_effect(unit, tried).await;
            (removed, Performed::Settled)
        }
        Some((look, effect)) => {
            let unit = kind.tell(unit, &judging, &look, &effect, at).await?;
            let kept = effects.keep_effect(unit, &effect).await;
            (kept, Performed::Again { at: effect.next() })
        }
    };
    let unit = kept.map_err(Failure::Flow)?;
    finish(board, unit).await.map_err(Failure::Board)?;
    Ok(performed)
}
