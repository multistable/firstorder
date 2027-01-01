// SPDX-License-Identifier: Apache-2.0
//! The engine's loop: a beat each tick that it is handed, and sooner where work waits, until it is stopped, then its lease given back, and what a person reads of it.

use std::collections::BTreeSet;
use std::future::Future;
use std::pin::pin;

use flow_application::{
    Advanced, ArrivalNumber, Dropped, EffectKey, Engine, Failed, Failure, Performed, Taking,
};
use wire::access::OrganisationId;
use wire::board::{CardId, Seq};
use wire::landing::EventName;

use crate::beat::{
    Beat, FailedTaking, FailedTry, NotAdvanced, NotWorked, Tried, Worked, beat_after,
};
use crate::holding::Unrenewed;
use crate::looks::Looks;
use crate::portion::Rotation;
use crate::ticks::{Next, Ticks};

/// Why an organisation's next arrival was not taken.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum NotTaken {
    /// The taking failed so, or panicked, with why that was not kept, where it was to be and was not.
    Failed(FailedTaking),
    /// The arrival, of this number, is of a kind that this program does not know.
    UnknownKind(ArrivalNumber),
    /// The card of the arrival, of this number, holds a line that a newer program wrote.
    NewerLine(ArrivalNumber),
}

/// Why the try of an effect that a card owes did not do what it was to do.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum NotPerformed {
    /// The forge itself failed the reading of the card's pulls, so, and the engine reads no card's until its rest ends: once a rest, whatever became of the try after that, which is told after it.
    NotRead(Failed),
    /// It failed so, or panicked, with why that was not kept, where it was to be and was not: the effect is due again after as long as it has been failing, from the try's end where a try began.
    Failed(FailedTry),
    /// It came back once its time had gone, or did not by then: it failed at its end, and the effect is due again after as long as it has been failing, but where the unit that settled it was kept as the engine cut it.
    Late,
}

/// What the loop tells its caller, for a person to read.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Told {
    /// Another engine's lease stands, and this one stands by: told once each time it begins to.
    StandsBy,
    /// The organisation's next arrival was not taken: told once each beat that meets it, but where a policy was kept meanwhile, which nobody is told. It is tried again at the next beat, and the later ones wait behind it, unless the engine set it aside, which is told after it.
    NotTaken {
        /// The organisation.
        organisation: OrganisationId,
        /// Why it was not taken.
        why: NotTaken,
    },
    /// The engine set the organisation's arrival aside, since it failed to take it once too often, and goes on with the later ones: told once at most, after the failure, since a connection lost as the arrival is set aside may leave it so and untold. What the arrival told is not written on its card, so a person is to look at it, and the engine takes it again only where they have it do so, once what it failed for is mended. Where it told a claim, nothing has its card looked at when the claim would lapse, but where the engine kept a wait of the card since.
    SetAside {
        /// The organisation.
        organisation: OrganisationId,
        /// The arrival, by its number.
        arrival: ArrivalNumber,
    },
    /// The engine took so many deliveries (of the forge) of the organisation that name no pull, or are of an event that the program does not read, and that so bring no reading forward: told once each beat that took one. It is no failure, since the forge sends more than the engine acts by.
    NoPull {
        /// The organisation.
        organisation: OrganisationId,
        /// How many it took in the beat, never none.
        count: usize,
    },
    /// The engine took so many deliveries (of the forge) of the organisation whose bodies could not be read, and that so bring no reading forward: told once each beat that took one. Nothing takes one again, and a change that it told waits for the card's next reading, so that a person is to look at what the forge writes now.
    UnreadableDeliveries {
        /// The organisation.
        organisation: OrganisationId,
        /// How many it took in the beat, never none.
        count: usize,
        /// The name of the event of each, with the path of the field at fault, or with none where its body is no JSON object: each such pair once.
        deliveries: BTreeSet<(EventName, Option<&'static str>)>,
    },
    /// The engine followed the organisation's log past an unread line: told once at most, after the beat in which the engine goes past it, since a connection lost as the follow's unit finishes, or a beat that is cut after that unit at the program's stop or ended by a panic elsewhere in it, may leave it passed and untold. Its card, where it names one, is due from then on, and each advance of it fails and is told so, and so is each effect that it owes; one that names no card stops nothing. No later line mends it, so a person is to look at it.
    Unread {
        /// The organisation.
        organisation: OrganisationId,
        /// The line, by its number in the log.
        line: Seq,
        /// The card that it names, where it names one.
        card: Option<CardId>,
    },
    /// The advance of the organisation's card failed, or panicked: told each time, and the card is tried again, later the longer it has failed.
    NotAdvanced {
        /// The organisation.
        organisation: OrganisationId,
        /// The card.
        card: CardId,
        /// The failure, and what the engine kept of it.
        why: NotAdvanced,
    },
    /// The organisation's card was passed over, as it was to be advanced or an arrival of it taken, since another unit held its lock, or since the head of the organisation's log was busy as a card before it was advanced: told each time. It is no failure, and the card is met again at a later beat.
    PassedOver {
        /// The organisation.
        organisation: OrganisationId,
        /// The card.
        card: CardId,
    },
    /// The organisation's portion of a beat failed, as given, before the engine advanced any card of it, or as it read the effects due after them, or the look there for the offers (of an attempt) that no engine signed did: told each time, but a look's where the read of which organisations have work then fails, which is told alone. The other organisations' portions and looks went on, and the next beat tries again.
    NotWorked {
        /// The organisation.
        organisation: OrganisationId,
        /// The failure.
        failure: Failure,
    },
    /// The beat failed, as given, before any organisation's portion, or as it renewed its lease, after which it took up nothing more: told each time, and the next beat tries again.
    Failed(Failure),
    /// An effect that the organisation owes, by a card of it or a consent, was not performed: told each time. The card is due as it was.
    NotPerformed {
        /// The organisation.
        organisation: OrganisationId,
        /// The effect, by its key, which names who owes it.
        effect: EffectKey,
        /// Why it was not.
        why: NotPerformed,
    },
    /// The engine's lease was not given back as the loop ended, for the failure given: told once, the last that the loop tells. The loop does not try again, and another engine claims a lease once this one runs out.
    NotGivenBack(Failure),
}

/// Beats for `engine` once each tick of `ticks`, and sooner where work waits, until `stop` ends, and tells `tell` what a person reads of each beat. It beats at the first tick whenever the stop comes, so that an engine beats once, however soon its program is stopped; before each later beat it waits for the next tick, which a stop cuts short. While the engine has its lease, the loop asks once a second of that wait which organisations have work, by the read that opens a beat, and begins the next beat once one has, but for those in which a beat since the last tick finished nothing; and it begins the one after a full beat at once. It asks nothing where the engine stands by or its beat failed. It counts the beats that failed, one after another, and each renewal of the lease writes how many there were. A stop ends the loop after the beat in flight, and before the next. Then, as its last act, the engine gives back the lease that its last beat left it, so that another engine claims one at once; one that has none, as where it stands by, gives none back. A give-back that fails is told, and not tried again: another engine then claims a lease once this one runs out.
pub async fn run<E: Engine>(
    engine: &E,
    ticks: &mut impl Ticks,
    stop: impl Future<Output = ()>,
    mut tell: impl FnMut(Told),
) {
    let mut stop = pin!(stop);
    let mut mine = None;
    let mut failed_beats = 0;
    let mut looks = Looks::default();
    let mut rest = None;
    let mut rotation = Rotation::default();
    let mut standing_by = false;
    let mut quiet = BTreeSet::new();
    ticks.tick().await;
    loop {
        let beaten = beat_after(
            engine,
            &mut mine,
            &mut failed_beats,
            &mut looks,
            &mut rest,
            &mut rotation,
        )
        .await;
        failed_beats = counted(failed_beats, &beaten);
        let next = Next::after(&beaten, &mut quiet);
        match beaten {
            Ok(Beat::StandsBy) => {
                if !standing_by {
                    standing_by = true;
                    tell(Told::StandsBy);
                }
            }
            Ok(Beat::Held {
                lease: _,
                worked,
                unrenewed,
            }) => {
                standing_by = false;
                for (organisation, did) in worked {
                    tell_work(&organisation, did, &mut tell);
                }
                match unrenewed {
                    Some(Unrenewed::Failed(failure)) => tell(Told::Failed(failure)),
                    // The next beat claims a lease, or tells that the engine stands by.
                    Some(Unrenewed::Gone) | None => {}
                }
            }
            Err(failure) => tell(Told::Failed(failure)),
        }
        tokio::select! {
            biased;
            () = &mut stop => break,
            () = next.comes(engine, ticks, rest, &mut quiet) => {}
        }
    }
    if let Some(number) = mine
        && let Err(failure) = engine.give_back(number).await
    {
        tell(Told::NotGivenBack(failure));
    }
}

/// Returns how many beats have failed, one after another, once a beat that `before` such came before has answered `beaten`: one more where it failed, as [`Told::Failed`] tells it, and none where it did not.
fn counted(before: u32, beaten: &Result<Beat, Failure>) -> u32 {
    match beaten {
        Err(_)
        | Ok(Beat::Held {
            lease: _,
            worked: _,
            unrenewed: Some(Unrenewed::Failed(_)),
        }) => before.saturating_add(1),
        Ok(
            Beat::StandsBy
            | Beat::Held {
                lease: _,
                worked: _,
                unrenewed: Some(Unrenewed::Gone) | None,
            },
        ) => 0,
    }
}

/// Tells `tell` what a person reads of what the engine did in `organisation` within a beat, `did`: how many deliveries it took that bring nothing forward, the arrival that was not taken, the one that was set aside, each unread line that the follow went past, each failed advance and each card passed over, in the order of the cards, and then of its effects what [`tell_performed`] says; or, after those arrivals and those lines, the failure that ended the organisation's portion.
fn tell_work(
    organisation: &OrganisationId,
    did: Result<Worked, NotWorked>,
    tell: &mut impl FnMut(Told),
) {
    let worked = match did {
        Ok(worked) => worked,
        Err(NotWorked {
            taken,
            set_aside,
            unread,
            failure,
        }) => {
            tell_taken(organisation, taken, set_aside, tell);
            tell_unread(organisation, unread, tell);
            tell(Told::NotWorked {
                organisation: organisation.clone(),
                failure,
            });
            return;
        }
    };
    tell_taken(organisation, worked.taken, worked.set_aside, tell);
    tell_unread(organisation, worked.followed.unread(), tell);
    for (card, answer) in worked.advanced {
        match answer {
            Err(why) => tell(Told::NotAdvanced {
                organisation: organisation.clone(),
                card,
                why,
            }),
            Ok(Advanced::PassedOver) => tell(Told::PassedOver {
                organisation: organisation.clone(),
                card,
            }),
            Ok(
                Advanced::Moved { to: _, why: _ }
                | Advanced::Waits { until: _ }
                | Advanced::Turned(_)
                | Advanced::Retired
                | Advanced::Left { step: _, why: _ }
                | Advanced::Newer { kind: _, v: _ }
                | Advanced::Unjudged
                | Advanced::Superseded
                | Advanced::Overtaken,
            ) => {}
        }
    }
    match worked.performed {
        Ok(performed) => tell_performed(organisation, performed, tell),
        Err(failure) => tell(Told::NotWorked {
            organisation: organisation.clone(),
            failure,
        }),
    }
}

/// Tells `tell` what a person reads of what became of the effects that the engine performed in `organisation`, `performed`: of each, first the failure of the forge that began its rest, where its try met one, and then that its try failed or was late, where it did.
fn tell_performed(
    organisation: &OrganisationId,
    performed: Vec<Tried>,
    tell: &mut impl FnMut(Told),
) {
    for Tried {
        effect,
        became,
        rest,
    } in performed
    {
        let not_read = rest.map(|began| NotPerformed::NotRead(began.failed));
        let failed = match became {
            Err(why) => Some(NotPerformed::Failed(why)),
            Ok(Performed::Late) => Some(NotPerformed::Late),
            Ok(Performed::Settled | Performed::Again { at: _ } | Performed::Overtaken) => None,
        };
        for why in not_read.into_iter().chain(failed) {
            tell(Told::NotPerformed {
                organisation: organisation.clone(),
                effect,
                why,
            });
        }
    }
}

/// Tells `tell` what a person reads of what the takings in `organisation` answered, `taken`: how many deliveries were taken that bring nothing forward, where there were any, since they came before; then the arrival that was not taken, or its card that was passed over; and then the arrival that was set aside, `set_aside`, where one was.
fn tell_taken(
    organisation: &OrganisationId,
    taken: Vec<Result<Taking, FailedTaking>>,
    set_aside: Option<ArrivalNumber>,
    tell: &mut impl FnMut(Told),
) {
    tell_dropped(organisation, &taken, tell);
    for took in taken {
        let organisation = organisation.clone();
        let why = match took {
            Err(failed) => NotTaken::Failed(failed),
            Ok(Taking::Unknown(arrival)) => NotTaken::UnknownKind(arrival),
            Ok(Taking::Newer(arrival)) => NotTaken::NewerLine(arrival),
            Ok(Taking::PassedOver(card)) => {
                tell(Told::PassedOver { organisation, card });
                continue;
            }
            Ok(
                Taking::Nothing
                | Taking::Taken(_)
                | Taking::Dropped(_)
                | Taking::Superseded
                | Taking::Overtaken,
            ) => {
                continue;
            }
        };
        tell(Told::NotTaken { organisation, why });
    }
    if let Some(arrival) = set_aside {
        tell(Told::SetAside {
            organisation: organisation.clone(),
            arrival,
        });
    }
}

/// Tells `tell` how many deliveries among `taken`, what the takings in `organisation` answered, bring no reading forward: those that name no pull first, and then those whose bodies could not be read, each where there were any.
fn tell_dropped(
    organisation: &OrganisationId,
    taken: &[Result<Taking, FailedTaking>],
    tell: &mut impl FnMut(Told),
) {
    let (mut no_pull, mut unreadable) = (0, Vec::new());
    for took in taken {
        if let Ok(Taking::Dropped(dropped)) = took {
            match dropped {
                Dropped::NoPull => no_pull += 1,
                Dropped::Unreadable { event, field } => {
                    unreadable.push((event.clone(), *field));
                }
            }
        }
    }
    if no_pull > 0 {
        tell(Told::NoPull {
            organisation: organisation.clone(),
            count: no_pull,
        });
    }
    if !unreadable.is_empty() {
        tell(Told::UnreadableDeliveries {
            organisation: organisation.clone(),
            count: unreadable.len(),
            deliveries: unreadable.into_iter().collect(),
        });
    }
}

/// Tells `tell` of each unread line that a follow of `organisation`'s log went past, `unread`, in the log's order.
fn tell_unread(
    organisation: &OrganisationId,
    unread: Vec<(Seq, Option<CardId>)>,
    tell: &mut impl FnMut(Told),
) {
    for (line, card) in unread {
        tell(Told::Unread {
            organisation: organisation.clone(),
            line,
            card,
        });
    }
}
