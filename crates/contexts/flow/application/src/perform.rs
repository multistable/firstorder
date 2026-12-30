// SPDX-License-Identifier: Apache-2.0
//! Performs an effect (an act owed outside), by its row's id: begins a try of it in one unit, calls the outside in none, and settles what came back in a second. Each kind states what it looks for, how it calls and what it records in a module of its own, `pulls` for the read of a card's pulls.

mod pulls;

use board_application::{Store, access, begin, finish, lock, now};
use flow_domain::{EffectId, EffectKind, KeptEffect, Standing};
use flow_ports::{Attempts, Effects};
use landing_application::{Asking, Failed};
use wire::Time;
use wire::board::LinkAdded;

use crate::advance::{free, judged};
use crate::{EngineParts, Failure};

pub(crate) use pulls::owe;
pub use pulls::{REST_SECONDS, rest_until};

/// What became of an effect that was performed. Its answers are these four, whatever its kind.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Performed {
    /// Nothing more is owed: the effect has no row, or none any more.
    Settled,
    /// It is owed again, and its next try may begin at `at`: its try did what it was to do and the effect comes round, or failed; or no try began, since the effect was not due, a try of it runs, or another unit held its card's lock.
    Again {
        /// When its next try may begin.
        at: Time,
        /// The rest of the outside that its try found or began, where the outside itself failed it.
        rest: Option<Rest>,
    },
    /// Its try came back once its time had gone: nothing of it was kept, and the effect is due.
    Late,
    /// A newer try of it began, or it was owed no more, before its try came back: nothing of it was kept.
    Overtaken,
}

/// The rest (of the forge): why an asking failed, and until when the forge is asked nothing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rest {
    /// Why the forge itself failed the asking.
    pub failed: Failed,
    /// When the rest ends.
    pub until: Time,
}

/// What the first unit made of an effect.
enum Begun {
    /// A try of it began, for the links that its card's look found due a read.
    Tried(KeptEffect, Vec<LinkAdded>),
    /// None did, and this is the answer.
    Not(Performed),
}

/// Performs the effect of the row `id` on `parts`, those of its organisation. In one unit it reads the effect, looks at its card and keeps that a try of it began, with the try's number and its end, [`TRY_SECONDS`](flow_domain::TRY_SECONDS) on; then it calls the outside, in no unit; and in a second unit, which reads the policy in force as the last kept, it keeps what came back, where the try is still the row's last and has not ended, with when the effect is due again. It removes the row where the look or the record finds nothing more to do.
///
/// It may be called twice for one effect, at once or not: one try runs at a time, and a try whose program died ends by its row alone, so that the effect falls due by itself. It asks for no lease, since the row holds the try: a caller that has none may call it. It writes nothing of when the card is due: the line that a try writes makes the card due, as any line does.
///
/// Its caller gives it no longer than a try may take: what comes back later is kept nowhere.
///
/// # Errors
///
/// [`Failure::Board`] where the board's store fails, or access's as the board's store words the same case, or the store keeps no policy, or one that does not read; [`Failure::HeadBusy`] where another unit holds the head of the organisation's log for longer than the lock is waited for, as a line is written on the card; [`Failure::Flow`] where the flow's store fails; and [`Failure::Refused`] where the board refuses a line, which it does with none here. Nothing of the unit is kept then, but where the connection went while the unit finished. A try that began stands until its end, and the effect falls due then.
pub async fn perform<B, F, T, E, A>(
    parts: &EngineParts<B, F, T, E, A>,
    id: EffectId,
) -> Result<Performed, Failure>
where
    B: Store,
    F: flow_ports::Store<Unit = B::Unit>,
    T: Attempts<Unit = B::Unit>,
    E: Effects<Unit = B::Unit>,
    A: access::Store,
{
    let (tried, links) = match begun(parts, id).await? {
        Begun::Tried(tried, links) => (tried, links),
        Begun::Not(performed) => return Ok(performed),
    };
    let asking = parts.landing.read(&links).await;
    settled(parts, &tried, &asking).await
}

/// Begins a try of the effect of the row `id`, in a unit of its own, where one may begin and its card's look finds something to do.
///
/// # Errors
///
/// As [`perform`] fails in its first unit.
async fn begun<B, F, T, E, A>(
    parts: &EngineParts<B, F, T, E, A>,
    id: EffectId,
) -> Result<Begun, Failure>
where
    B: Store,
    E: Effects<Unit = B::Unit>,
{
    let (board, effects) = (&parts.board, &parts.effects);
    let unit = begin(board).await.map_err(Failure::Board)?;
    let (unit, owed) = effects.effect(unit, id).await.map_err(Failure::Flow)?;
    let Some(owed) = owed else {
        return Ok(Begun::Not(Performed::Settled));
    };
    let Some((unit, read)) = free(board, unit, owed.card).await.map_err(Failure::Board)? else {
        return Ok(Begun::Not(again(owed.next())));
    };
    let locked = effects.lock_effect(unit, owed.card, owed.kind).await;
    let (unit, kept) = locked.map_err(Failure::Flow)?;
    let Some(effect) = kept.filter(|kept| kept.id == id) else {
        return Ok(Begun::Not(Performed::Settled));
    };
    let (unit, at) = now(board, unit).await.map_err(Failure::Board)?;
    let tried = match effect.tried(at) {
        Ok(tried) => tried,
        Err(next) => return Ok(Begun::Not(again(next))),
    };
    let (unit, links) = match effect.kind {
        EffectKind::ReadPulls => pulls::look(board, unit, effect.card, read).await?,
    };
    let (kept, begun) = if links.is_empty() {
        let removed = effects.remove_effect(unit, &effect).await;
        (removed, Begun::Not(Performed::Settled))
    } else {
        let kept = effects.keep_effect(unit, &tried).await;
        (kept, Begun::Tried(tried, links))
    };
    let unit = kept.map_err(Failure::Flow)?;
    finish(board, unit).await.map_err(Failure::Board)?;
    Ok(begun)
}

/// Settles `tried`, the try that began, with what it brought back, `asking`, in a unit of its own, where it still stands.
///
/// # Errors
///
/// As [`perform`] fails in its second unit.
async fn settled<B, F, T, E, A>(
    parts: &EngineParts<B, F, T, E, A>,
    tried: &KeptEffect,
    asking: &Asking,
) -> Result<Performed, Failure>
where
    B: Store,
    E: Effects<Unit = B::Unit>,
    A: access::Store,
{
    let (board, effects) = (&parts.board, &parts.effects);
    let judged = judged(board, &parts.access).await;
    let Some((judging, unit)) = judged.map_err(Failure::Board)? else {
        // A policy was kept after each of its reads: the try stands until its end.
        return Ok(again(tried.next()));
    };
    let locked = lock(board, unit, tried.card).await;
    let (unit, read) = locked.map_err(Failure::Board)?;
    let locked = effects.lock_effect(unit, tried.card, tried.kind).await;
    let (unit, kept) = locked.map_err(Failure::Flow)?;
    let (unit, at) = now(board, unit).await.map_err(Failure::Board)?;
    match tried.standing(kept.as_ref(), at) {
        Standing::Stands => {}
        Standing::Late => return Ok(Performed::Late),
        Standing::Overtaken => return Ok(Performed::Overtaken),
    }
    let recording = pulls::Recording {
        parts,
        judging: &judging,
        tried,
        asking,
        at,
    };
    let (unit, next) = recording.keep(unit, read).await?;
    let (kept, performed) = match next {
        None => {
            let removed = effects.remove_effect(unit, tried).await;
            (removed, Performed::Settled)
        }
        Some((effect, rest)) => {
            let kept = effects.keep_effect(unit, &effect).await;
            let at = effect.next();
            (kept, Performed::Again { at, rest })
        }
    };
    let unit = kept.map_err(Failure::Flow)?;
    finish(board, unit).await.map_err(Failure::Board)?;
    Ok(performed)
}

/// Returns the answer of an effect whose next try may begin at `at`, and of which nothing was kept.
const fn again(at: Time) -> Performed {
    Performed::Again { at, rest: None }
}
