// SPDX-License-Identifier: Apache-2.0
//! What an automation may do, by the one grant that it holds by being one: the check (of a permission) reads nothing that the store keeps for it, and it gives a grant by it.

use std::collections::BTreeMap;
use std::future::ready;

use access_ports::FoundGrant;
use access_ports::suite::Stores as _;
use firstorder_access_application::{
    Failure, Grants, Missing, Place, Refused, Resource, Step, Target, permitted,
};
use wire::access::{At, Caller, GrantGiven, OrganisationId, Permission, Role, Surface};
use wire::board::ActorId;

use crate::given::{actor, ours};
use crate::people::{NOBODY, gave, kept, line, new, people};
use crate::permitted::{asker, reported_by};

/// Grants that no read reaches: each read of them fails, so that whoever is answered asked for none.
struct Unread;

impl Grants<()> for Unread {
    fn is_of(&self, organisation: &OrganisationId) -> bool {
        *organisation == ours()
    }

    fn grants(
        &self,
        (): (),
        _: ActorId,
    ) -> impl Future<Output = Result<((), Vec<GrantGiven>), Failure>> + Send {
        ready(Err(Failure::Lost))
    }
}

/// Asks whether `caller`, whom the policy does not list, may do `permission` on `resource`, where no grant can be read.
async fn asked(
    caller: &Caller,
    permission: Permission,
    resource: &Resource,
) -> Result<Result<(), Refused>, Failure> {
    let (acme, unlisted) = (ours(), BTreeMap::new());
    let asker = asker(&acme, caller, &unlisted);
    permitted(&Unread, (), &asker, &[permission], resource)
        .await
        .map(|((), answer)| answer)
}

/// An automation's one grant, `admin` at the organisation, is implied by its being one: no grant is read for it, and what its credential does not hold is refused at the ceiling all the same.
///
/// Scenario: no grant can be read, and the policy lists nobody. An automation asks to change the organisation's settings, to read its secrets, and to read a card; then a person asks to change the settings.
///
/// Expected behavior:
/// - the automation may do the first two, and is refused the card's read at the step `ceiling`, which asks no one for a grant;
/// - the person's is the store's failure, since their grants are read.
#[tokio::test]
async fn an_automations_grant_is_implied_and_no_stored_grant_is_read() {
    let automation = Caller::Automation { actor: actor(9) };
    let person = Caller::Person {
        actor: actor(9),
        role: Role::Owner,
        surface: Surface::Page,
    };
    let organisation = Resource {
        organisation: ours(),
        target: Target::Organisation,
    };

    let writes = asked(&automation, Permission::SettingsManage, &organisation).await;
    let reads = asked(&automation, Permission::SecretRead, &organisation).await;
    let card = asked(&automation, Permission::CardRead, &reported_by(9)).await;
    let persons = asked(&person, Permission::SettingsManage, &organisation).await;

    assert_eq!((writes, reads), (Ok(Ok(())), Ok(Ok(()))));
    let refused = Refused {
        step: Step::Ceiling,
        permission: Permission::CardRead,
        missing: Missing::Ceiling,
        ask: Vec::new(),
    };
    assert_eq!(card, Ok(Err(refused)));
    assert_eq!(persons, Err(Failure::Lost));
}

/// An automation gives a grant by the one that it holds by being one, though the store keeps none of its own.
///
/// Scenario: beside the tests' five people, the automation's actor 9 is kept by hand, with no grant; it gives the grant 10 of `engineer`, at the organisation, to the member who holds none.
///
/// Expected behavior:
/// - the grant is given, by the line that names it;
/// - the store then keeps it.
#[tokio::test]
async fn an_automation_gives_a_grant_by_the_one_that_it_holds_by_being_one() {
    let empty = people().await;
    empty.automation_in(&ours(), actor(9)).await;
    let automation = Caller::Automation { actor: actor(9) };

    let given = gave(
        &empty,
        &automation,
        &new(10, "engineer", Place::Organisation),
    )
    .await;
    let found = kept(&empty, 10).await;
    empty.remove().await.unwrap();

    let owed = line(10, NOBODY, "engineer", At::Organisation);
    assert_eq!(given, Ok(owed.clone()));
    assert_eq!(found, FoundGrant::Live(owed));
}
