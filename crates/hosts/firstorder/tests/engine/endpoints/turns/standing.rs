// SPDX-License-Identifier: Apache-2.0
//! The stand-in for what a turn host asks and tells, which answers as a test has it, and says each thing that it was asked.

use std::future::ready;
use std::sync::mpsc::Sender;

use flow_application::{
    Acting, AttemptBearer, Failure, NoAttempt, NotLive, SignedAttempt, TurnCalls, Untold,
};
use serde_json::{Value, json};
use wire::access::OrganisationId;
use wire::board::{Committed, TurnCard};
use wire::flow::{Acknowledged, EndCall, ReportAnswer, ReportCall};
use wire::{Refusal, Sample as _, Time};

use super::NOW;

/// What the stand-in does.
#[derive(Clone)]
pub(super) enum Does {
    /// It answers the card of [`TurnCard::samples`], a command as [`Committed::samples`] says, and a report so that the attempt goes on, by a token anew.
    Answers,
    /// It says that the attempt is not live, for this reason, and answers a report so that the attempt stops.
    IsNotLive(NotLive),
    /// It says that the attempt is live, and refuses the card, or the command, so.
    Refuses(Box<Refusal>),
    /// It fails so before any attempt is asked for, as it reads the store's time.
    TellsNoTime(Failure),
    /// It fails so as the attempt is asked for.
    Fails(Failure),
}

/// What the turn hosts of one organisation ask, which says each thing that it was asked.
pub(super) struct Standing {
    /// The organisation.
    pub(super) organisation: OrganisationId,
    /// What it does.
    pub(super) does: Does,
    /// Where it says what it was asked.
    pub(super) asked: Sender<Value>,
}

impl TurnCalls for Standing {
    fn lasting(
        &self,
        signed: SignedAttempt,
    ) -> impl Future<Output = Result<Result<AttemptBearer, NoAttempt>, Failure>> + Send {
        let (org, attempt) = (&self.organisation, signed.attempt_ref());
        self.asked.send(json!([org, "lasting", attempt])).unwrap();
        ready(match &self.does {
            Does::TellsNoTime(failure) => Err(failure.clone()),
            Does::Answers | Does::IsNotLive(_) | Does::Refuses(_) | Does::Fails(_) => {
                Ok(signed.lasting(time(NOW)))
            }
        })
    }

    fn card(
        &self,
        bearer: &AttemptBearer,
    ) -> impl Future<Output = Result<Result<TurnCard, Untold>, Failure>> + Send {
        let org = &self.organisation;
        self.asked.send(json!([org, "card", bearer])).unwrap();
        ready(match &self.does {
            Does::Answers => Ok(Ok(TurnCard::samples().remove(0))),
            Does::IsNotLive(why) => Ok(Err(Untold::NotLive(*why))),
            Does::Refuses(refusal) => Ok(Err(Untold::Refused(refusal.clone()))),
            Does::TellsNoTime(failure) | Does::Fails(failure) => Err(failure.clone()),
        })
    }

    fn act(
        &self,
        bearer: &AttemptBearer,
        acting: &Acting,
    ) -> impl Future<Output = Result<Result<Committed, Untold>, Failure>> + Send {
        let Acting {
            command,
            key,
            expect,
        } = acting;
        let says = json!([
            self.organisation,
            "act",
            bearer,
            command,
            key.as_str(),
            expect
        ]);
        self.asked.send(says).unwrap();
        ready(match &self.does {
            Does::Answers => Ok(Ok(Committed::samples().remove(0))),
            Does::IsNotLive(why) => Ok(Err(Untold::NotLive(*why))),
            Does::Refuses(refusal) => Ok(Err(Untold::Refused(refusal.clone()))),
            Does::TellsNoTime(failure) | Does::Fails(failure) => Err(failure.clone()),
        })
    }

    fn report(
        &self,
        bearer: &AttemptBearer,
        call: ReportCall,
    ) -> impl Future<Output = Result<ReportAnswer, Failure>> + Send {
        let says = json!([self.organisation, "report", bearer, call]);
        self.asked.send(says).unwrap();
        let [_, anew, stop] = <[ReportAnswer; 3]>::try_from(ReportAnswer::samples()).unwrap();
        ready(match &self.does {
            Does::Answers | Does::Refuses(_) => Ok(anew),
            Does::IsNotLive(_) => Ok(stop),
            Does::TellsNoTime(failure) | Does::Fails(failure) => Err(failure.clone()),
        })
    }

    fn end(
        &self,
        bearer: &AttemptBearer,
        call: &EndCall,
    ) -> impl Future<Output = Result<Acknowledged, Failure>> + Send {
        let says = json!([self.organisation, "end", bearer, call]);
        self.asked.send(says).unwrap();
        ready(match &self.does {
            Does::Answers | Does::IsNotLive(_) | Does::Refuses(_) => Ok(Acknowledged::default()),
            Does::TellsNoTime(failure) | Does::Fails(failure) => Err(failure.clone()),
        })
    }
}

/// Returns the instant that `text` writes.
fn time(text: &str) -> Time {
    serde_json::from_value(json!(text)).unwrap()
}
