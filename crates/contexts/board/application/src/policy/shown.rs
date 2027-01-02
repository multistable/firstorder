// SPDX-License-Identifier: Apache-2.0
//! The policy in force as a door tells it: whole, as it was written, to whoever holds each permission that it asks.

use access_application::Grants;
use board_ports::{KeptPolicy, Store};
use wire::Refusal;
use wire::endpoints::WHOLE_POLICY;
use wire::policy::PolicyWhole;

use super::none_kept;
use crate::commit::Sender;
use crate::failed::read_failed;
use crate::judging::Judging;
use crate::objects::permitted;

/// Returns the policy that `store` kept last, of the organisation of `sender`: its number, and its files' texts as they were kept, none of them read or made again here, where `sender` holds at the organisation, under `judging`, each permission that the endpoint's row of the table asks, [`WHOLE_POLICY`].
///
/// # Errors
///
/// `not_permitted` with the first of the permissions that `sender` lacks, before anything of the policy is said; `busy` where a store did not answer in time or its connection went; `bug` where it keeps no policy, which the making of an organisation keeps.
pub async fn whole_policy<S: Store, A: Grants<S::Unit>>(
    store: &S,
    access: &A,
    judging: &Judging,
    sender: &Sender<'_>,
) -> Result<PolicyWhole, Box<Refusal>> {
    let asked = WHOLE_POLICY.asks.permissions();
    let unit = permitted(store, access, judging, sender, &asked).await?;
    let (unit, kept) = store.policy(unit).await.map_err(read_failed)?;
    drop(unit);
    let KeptPolicy { number, files } = kept.ok_or_else(none_kept).map_err(read_failed)?;
    Ok(PolicyWhole { number, files })
}

#[cfg(test)]
mod tests {
    //! That one permission of several is missed. No caller of this crate can show it, since no default role holds three of the four that the read asks and lacks the fourth.

    use std::collections::BTreeMap;
    use std::future::{Future, ready};
    use std::num::NonZeroU32;

    use access_application::{Failure, Grants, Target};
    use board_domain::MayRead;
    use wire::access::{Caller, GrantGiven, OrganisationId, Permission};
    use wire::board::{ActorId, PolicyNumber};
    use wire::endpoints::WHOLE_POLICY;
    use wire::policy::People;

    use crate::act::permitted::asking::Asking;
    use crate::commit::Sender;
    use crate::judging::Judging;

    /// Access's store of any organisation, in which nobody is given a grant.
    struct Ungranted;

    impl Grants<()> for Ungranted {
        fn is_of(&self, _: &OrganisationId) -> bool {
            true
        }

        fn grants(
            &self,
            unit: (),
            _: ActorId,
        ) -> impl Future<Output = Result<((), Vec<GrantGiven>), Failure>> + Send {
            ready(Ok((unit, Vec::new())))
        }
    }

    /// Whoever holds three of four permissions is refused by the name of the fourth, wherever in the list it stands.
    ///
    /// Scenario: an automation, whose credential holds each of the four permissions that the read of the whole policy asks, and does not hold `audit.read`, is asked for the four at its organisation; and then for the four with `audit.read` in the place of one of them, once for each.
    ///
    /// Expected behavior:
    /// - the four are given it;
    /// - each other list is refused it, for `audit.read`.
    #[tokio::test]
    async fn whoever_holds_three_of_four_permissions_is_refused_by_the_fourth() {
        let organisation = "acme".parse().unwrap();
        let caller = Caller::Automation {
            actor: ActorId::numbered(1),
        };
        let judging = Judging {
            policy: PolicyNumber::new(NonZeroU32::MIN),
            people: People { person: Vec::new() },
            has_repository: false,
            names: BTreeMap::new(),
            boards: Vec::new(),
            tags: BTreeMap::new(),
            engineers: Vec::new(),
            may_read: MayRead::OF_THE_PROGRAM,
            listed: BTreeMap::new(),
            roles: BTreeMap::new(),
            first_owner: None,
        };
        let asking = Asking {
            judging: &judging,
            sender: Sender {
                organisation: &organisation,
                caller: &caller,
            },
            own: None,
        };
        let without = |lacked: usize| {
            let mut asks = WHOLE_POLICY.asks.permissions();
            asks[lacked] = Permission::AuditRead;
            asks
        };
        let all = WHOLE_POLICY.asks.permissions();
        let lists = [all, without(0), without(1), without(2), without(3)];

        let mut missed = Vec::new();
        for permissions in &lists {
            let ((), judged) = asking
                .holds_each(&Ungranted, (), permissions, Target::Organisation)
                .await
                .unwrap();
            missed.push(judged.err().map(|refused| refused.permission));
        }

        let audit = Some(Permission::AuditRead);
        assert_eq!(missed, [None, audit, audit, audit, audit]);
    }
}
