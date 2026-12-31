// SPDX-License-Identifier: Apache-2.0
//! Performs an effect (an act owed outside), by its row's id: begins a try of it in one unit, calls the outside in none, and settles what came back in a second; and it writes the card's line of an effect whose tries have failed for an hour. Each kind states what it looks for, how it calls and what it records in a module of its own, `pulls` for the read of a card's pulls.

mod pulls;

use board_application::{Act, Card, Judging, Store, access, act, begin, finish, lines, lock, now};
use flow_domain::{EffectId, EffectKind, KeptEffect, Standing};
use flow_ports::{Attempts, Effects};
use landing_application::{Asking, Failed};
use wire::Time;
use wire::board::LinkAdded;
use wire::log::Event;

use crate::advance::{free, judged, unwritten};
use crate::{EngineParts, Failure};

pub(crate) use pulls::owe;
pub use pulls::{REST_SECONDS, rest_until};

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

/// The rest (of the forge): why an asking failed, and until when the forge is asked nothing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rest {
    /// Why the forge itself failed the asking.
    pub failed: Failed,
    /// When the rest ends.
    pub until: Time,
}

impl Rest {
    /// Returns the rest that an asking begins which the forge itself failed, `failed`, and which came back by `at`: it ends as [`rest_until`] says.
    fn after(failed: Failed, at: Time) -> Self {
        let until = rest_until(failed, at);
        Self { failed, until }
    }
}

/// What the first unit made of an effect.
enum Begun {
    /// A try of it began, for the links that its card's look found due a read.
    Tried(KeptEffect, Vec<LinkAdded>),
    /// None did, and this is the answer.
    Not(Performed),
}

/// Performs the effect of the row `id` on `parts`, those of its organisation. In one unit it looks at the card that owes the effect and keeps that a try of it began, with the try's number and its end, [`TRY_SECONDS`](flow_domain::TRY_SECONDS) on; then it calls the outside, in no unit; and in a second unit it keeps what came back, where the try is still the row's last and has not ended, with when the effect is due again. Each of the two reads the policy in force as the last kept, and judges by it whether the card owes the act, by one judgement of the kind's. The row is removed where the card owes it no more, by the first unit before the outside is asked, and by the second.
///
/// Each of the two takes its locks in one order: it reads the policy, which locks nothing, and locks the card and then the effect; the head of the organisation's log comes last, and only where a line is written. The first waits for no card that another unit holds, and the second waits. The row is read once before the first, in a unit of its own that locks nothing, for the card that it names.
///
/// Where the tries of the effect have failed for an hour, the unit that keeps a failure writes the card's line that says so, `effect.failed`, once for each time from which they fail: the second unit, of the try that it settles as failed; and the first, of the try before the one that it begins, where nothing settled that.
///
/// It may be called twice for one effect, at once or not: one try runs at a time, and a try whose program died ends by its row alone, so that the effect falls due by itself. It asks for no lease, since the row holds the try: a caller that has none may call it. It writes nothing of when the card is due: the line that a try writes makes the card due, as any line does.
///
/// It writes in `rest` the rest that a call which the outside itself failed begins, or none, once the call came back and before the second unit begins: so the caller has it whatever becomes of the try after that, a failure, a panic and a cut among them. The rest is reckoned from the time that the second unit reads; where that unit comes to read none, from the try's end, which no answer comes after, so that it is never too short.
///
/// Its caller gives it no longer than a try may take: what comes back later is kept nowhere. A caller that cuts it there answers [`Performed::Late`], as that says.
///
/// # Errors
///
/// [`Failure::Board`] where the board's store fails, or access's as the board's store words the same case, or the store keeps no policy, or one that does not read; [`Failure::HeadBusy`] where another unit holds the head of the organisation's log for longer than the lock is waited for, as a line is written on the card, which the first unit writes too, where it tells of the try before; [`Failure::Flow`] where the flow's store fails; and [`Failure::Refused`] where the board refuses a line, which it does with none here. Nothing of the unit is kept then, but where the connection went while the unit finished. A try that began stands until its end, which it failed at, and the effect is due again as any that failed; where none began, its caller keeps the failure with [`keep_untried`](crate::keep_untried).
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
    A: access::Store,
{
    let (tried, links) = match begun(parts, id).await? {
        Begun::Tried(tried, links) => (tried, links),
        Begun::Not(performed) => return Ok(performed),
    };
    let asking = parts.landing.read(&links).await;
    let failed = asking.failed().zip(tried.ends);
    *rest = failed.map(|(failed, ends)| Rest::after(failed, ends));
    settled(parts, &tried, &asking, rest).await
}

/// Begins a try of the effect of the row `id`, in a unit that holds the policy in force, where one may begin and the look at its card finds that the card owes the act; where it owes it no more, the unit removes the row. Where nothing settled the try before it, that one failed at its end, and the unit writes the card's line of that failure where one is owed, as the first that can.
///
/// # Errors
///
/// As [`perform`] fails in its first unit.
async fn begun<B, F, T, E, A, S>(
    parts: &EngineParts<B, F, T, E, A, S>,
    id: EffectId,
) -> Result<Begun, Failure>
where
    B: Store,
    E: Effects<Unit = B::Unit>,
    A: access::Store,
{
    let (board, effects) = (&parts.board, &parts.effects);
    let unit = begin(board).await.map_err(Failure::Board)?;
    let (unit, owed) = effects.effect(unit, id).await.map_err(Failure::Flow)?;
    let Some(owed) = owed else {
        return Ok(Begun::Not(Performed::Settled));
    };
    // The policy is read outside any unit, and this one has only read.
    drop(unit);
    let judged = judged(board, &parts.access).await;
    let Some((judging, unit)) = judged.map_err(Failure::Board)? else {
        return Ok(Begun::Not(Performed::Again { at: owed.next() }));
    };
    let Some((unit, read)) = free(board, unit, owed.card).await.map_err(Failure::Board)? else {
        return Ok(Begun::Not(Performed::Again { at: owed.next() }));
    };
    let locked = effects.lock_effect(unit, owed.card, owed.kind).await;
    let (unit, kept) = locked.map_err(Failure::Flow)?;
    let Some(effect) = kept.filter(|kept| kept.id == id) else {
        return Ok(Begun::Not(Performed::Settled));
    };
    let (unit, at) = now(board, unit).await.map_err(Failure::Board)?;
    let tried = match effect.tried(at) {
        Ok(tried) => tried,
        Err(next) => return Ok(Begun::Not(Performed::Again { at: next })),
    };
    let (unit, look) = match effect.kind {
        EffectKind::ReadPulls => pulls::look(board, unit, &judging, read).await?,
    };
    let (kept, begun) = match look {
        None => {
            let removed = effects.remove_effect(unit, &effect).await;
            (removed, Begun::Not(Performed::Settled))
        }
        Some(look) => {
            let unit = match effect.ends {
                Some(ended) => tell(parts, unit, &judging, &look.card, &tried, ended).await?,
                None => unit,
            };
            let kept = effects.keep_effect(unit, &tried).await;
            (kept, Begun::Tried(tried, look.links))
        }
    };
    let unit = kept.map_err(Failure::Flow)?;
    finish(board, unit).await.map_err(Failure::Board)?;
    Ok(begun)
}

/// Settles `tried`, the try that began, with what it brought back, `asking`, in a unit of its own, where it still stands. It reckons again `rest`, the rest that the asking began, once it read the unit's time, whether or not the try stands.
///
/// # Errors
///
/// As [`perform`] fails in its second unit.
async fn settled<B, F, T, E, A, S>(
    parts: &EngineParts<B, F, T, E, A, S>,
    tried: &KeptEffect,
    asking: &Asking,
    rest: &mut Option<Rest>,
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
        return Ok(Performed::Again { at: tried.next() });
    };
    let locked = lock(board, unit, tried.card).await;
    let (unit, read) = locked.map_err(Failure::Board)?;
    let locked = effects.lock_effect(unit, tried.card, tried.kind).await;
    let (unit, kept) = locked.map_err(Failure::Flow)?;
    let (unit, at) = now(board, unit).await.map_err(Failure::Board)?;
    if let Some(began) = rest {
        *began = Rest::after(began.failed, at);
    }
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
        rests: rest.map(|began| began.until),
        at,
    };
    let (unit, next) = recording.keep(unit, read).await?;
    let (kept, performed) = match next {
        None => {
            let removed = effects.remove_effect(unit, tried).await;
            (removed, Performed::Settled)
        }
        Some((held, effect)) => {
            let unit = tell(parts, unit, &judging, &held, &effect, at).await?;
            let kept = effects.keep_effect(unit, &effect).await;
            (kept, Performed::Again { at: effect.next() })
        }
    };
    let unit = kept.map_err(Failure::Flow)?;
    finish(board, unit).await.map_err(Failure::Board)?;
    Ok(performed)
}

/// Writes in `unit`, by the platform's actor, the line (of the log) that the failure at `failed` of a try of `effect` owes `card`, as [`KeptEffect::told`] says, where the card's log does not hold it already, so that each time from which an effect fails is told once. `effect` is as that failure leaves it, and `card` as the unit's last act on it left it. The log is read only where a line is owed.
///
/// # Errors
///
/// [`Failure::HeadBusy`] where another unit holds the head of the organisation's log for longer than the lock is waited for; [`Failure::Board`] where the board's store fails; and [`Failure::Refused`] where the board refuses the line, which it never does.
async fn tell<B: Store, F, T, E, A, S>(
    parts: &EngineParts<B, F, T, E, A, S>,
    unit: B::Unit,
    judging: &Judging,
    card: &Card,
    effect: &KeptEffect,
    failed: Time,
) -> Result<B::Unit, Failure> {
    let Some(line) = effect.told(failed) else {
        return Ok(unit);
    };
    let board = &parts.board;
    let (unit, entries) = lines(board, unit, card.id).await.map_err(Failure::Board)?;
    let told = Event::EffectFailed(line.clone());
    if entries.iter().any(|entry| entry.event == told) {
        return Ok(unit);
    }
    let telling = Act::EffectFailed {
        card,
        failed: &line,
        actor: parts.actor,
    };
    let acted = act(board, unit, judging, telling).await;
    let (unit, acted) = acted.map_err(unwritten)?;
    acted.map_err(Failure::Refused)?;
    Ok(unit)
}
