// SPDX-License-Identifier: Apache-2.0
//! What the policy in force calls an organisation and one of its people, for a caller who asks access who they are: the board keeps the policy, and access does not.

use access_application::{Called, Email, Names};
use board_ports::Store;
use wire::policy::Policy;

use super::sign_in::board_failed;
use crate::policy::kept_last;

/// The names that the policy in force gives, read of the board's store of one organisation: what access's use cases that tell a caller who they are take as their [`Names`].
#[derive(Clone, Debug)]
pub struct PolicyNames<S> {
    /// The board's store.
    pub board: S,
}

impl<S: Store> Names for PolicyNames<S> {
    /// Reads the policy kept last, whole, for this call alone.
    async fn called(&self, person: Option<&Email>) -> Result<Called, access_application::Failure> {
        let (_, policy) = kept_last(&self.board).await.map_err(board_failed)?;
        Ok(called(policy, person))
    }
}

/// Returns what `policy` calls its organisation, and the person whom it lists at `person`, in any case; it takes no name of anybody else out of the policy.
fn called(policy: Policy, person: Option<&Email>) -> Called {
    let mut people = policy.people.person.into_iter();
    let listed = person
        .and_then(|address| people.find(|listed| Email::read(&listed.email) == *address))
        .map(|listed| listed.name);
    Called {
        organisation: policy.settings.name,
        zone: policy.settings.zone,
        person: listed,
    }
}
