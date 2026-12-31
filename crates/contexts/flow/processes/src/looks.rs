// SPDX-License-Identifier: Apache-2.0
//! The engine's looks for the offers (of an attempt) that no engine signed: one under each lease that it claims, in each organisation where an engine has a place, before the beat reads which organisations have work.

use std::collections::VecDeque;
use std::num::NonZeroU16;

use flow_application::{Engine, Failure, InOrganisation as _, LeaseNumber, Looking};
use wire::access::OrganisationId;

use crate::holding::{Holding, Unrenewed};

/// The most organisations in which a beat looks for the offers (of an attempt) that no engine signed, each in a unit of a few short statements, which bounds how long the looks put off the beat's portions; the rest wait for the next beat.
pub const LOOKS_A_BEAT: NonZeroU16 = NonZeroU16::new(500).unwrap();

/// The organisations in which the engine has yet to look under the lease that it claimed last, which the loop keeps from one beat to the next. None as the engine starts, which has claimed no lease.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Looks {
    /// The lease under which the organisations are left, once they were read for it.
    lease: Option<LeaseNumber>,
    /// The organisations left, by ascending id, and after them those in which a look failed, in the order of their failures.
    left: VecDeque<OrganisationId>,
}

impl Looks {
    /// Looks in each organisation that is left under the lease that `holding` holds, at most [`LOOKS_A_BEAT`] of them and each once, and returns those in which a look failed, in order, with the failure: they are left for the next beat, after every other. The organisations are read as the lease is another than the last, and never again under it, since this engine makes each offer with its card due, for itself to sign.
    ///
    /// The lease is renewed before a look where it is due, as before anything that a beat takes up. The looks end where `holding` could not renew it, and where one finds the lease another's, which `holding` then says is gone, so that the beat takes up nothing more.
    ///
    /// # Errors
    ///
    /// The failure to read where an engine has a place, as it is: the next beat reads it.
    pub(crate) async fn look<E: Engine>(
        &mut self,
        engine: &E,
        holding: &mut Holding,
    ) -> Result<Vec<(OrganisationId, Failure)>, Failure> {
        // A renewal keeps the lease's number.
        let lease = holding.lease.number;
        if self.lease != Some(lease) {
            self.left = engine.organisations_followed().await?.into();
            self.lease = Some(lease);
        }
        let mut failed = Vec::new();
        for _ in 0..self.left.len().min(LOOKS_A_BEAT.get().into()) {
            if !holding.stands(engine).await {
                break;
            }
            let Some(organisation) = self.left.pop_front() else {
                break;
            };
            match look_in(engine, &organisation, lease).await {
                Ok(Looking::Looked) => {}
                Ok(Looking::Superseded) => {
                    holding.unrenewed = Some(Unrenewed::Gone);
                    break;
                }
                Err(failure) => {
                    self.left.push_back(organisation.clone());
                    failed.push((organisation, failure));
                }
            }
        }
        Ok(failed)
    }
}

/// Looks in `organisation` for the lease numbered `lease`.
///
/// # Errors
///
/// The failure to give the engine's parts in the organisation, or to look there, as it is.
async fn look_in<E: Engine>(
    engine: &E,
    organisation: &OrganisationId,
    lease: LeaseNumber,
) -> Result<Looking, Failure> {
    let within = engine.in_organisation(organisation).await?;
    within.make_unsigned_due(lease).await
}
