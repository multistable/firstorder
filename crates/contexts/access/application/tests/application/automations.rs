// SPDX-License-Identifier: Apache-2.0
//! What an automation may do, by the one grant that it holds by being one: neither the check (of a permission) nor a grant's giving or revoking reads anything that the store keeps for it, and it gives a grant by it; and its making, with its token, by whoever runs the program.

use std::collections::BTreeMap;
use std::future::ready;

use access_domain::Hash;
use access_infrastructure::testing::{DatabaseRole, Empty};
use access_ports::suite::Stores as _;
use access_ports::{Found, FoundGrant, Organisation};
use firstorder_access_application::{
    Bearer, Email, Failure, Missing, Place, Refused, Resource, Step, Store, Target, Token,
    TokenType, Unmakeable, give, make_automation, permitted, revoke,
};
use wire::access::{
    At, Caller, GrantGiven, GrantId, GrantRevoked, Kind, OrganisationId, Permission, Role, Surface,
    TokenId,
};
use wire::board::ActorId;

use crate::given::{actor, organisation, ours};
use crate::people::{NOBODY, gave, kept, line, new, people, person};
use crate::permitted::{asker, reported_by};

/// A store in which nobody's grants can be read: each read of a member's fails, so that whoever is answered asked for none. It locks the grants, keeps one, answers a live one for any id, `engineer` at the organisation, and revokes it; and every other call of it fails as that read does.
struct Unread;

impl Store for Unread {
    type Unit = ();

    fn is_of(&self, organisation: &OrganisationId) -> bool {
        *organisation == ours()
    }

    fn lock_grants(&self, (): ()) -> impl Future<Output = Result<(), Failure>> + Send {
        ready(Ok(()))
    }

    fn grants(
        &self,
        (): (),
        _: ActorId,
    ) -> impl Future<Output = Result<((), Vec<GrantGiven>), Failure>> + Send {
        ready(Err(Failure::Lost))
    }

    fn grant(
        &self,
        (): (),
        id: GrantId,
    ) -> impl Future<Output = Result<((), FoundGrant), Failure>> + Send {
        let live = GrantGiven {
            grant: id,
            ..line(10, NOBODY, "engineer", At::Organisation)
        };
        ready(Ok(((), FoundGrant::Live(live))))
    }

    fn keep_grant(
        &self,
        (): (),
        _: &GrantGiven,
        _: ActorId,
    ) -> impl Future<Output = Result<(), Failure>> + Send {
        ready(Ok(()))
    }

    fn revoke_grant(
        &self,
        (): (),
        _: GrantId,
        _: ActorId,
    ) -> impl Future<Output = Result<(), Failure>> + Send {
        ready(Ok(()))
    }

    fn finish(&self, (): ()) -> impl Future<Output = Result<(), Failure>> + Send {
        ready(Err(Failure::Lost))
    }

    fn organisation(
        &self,
        (): (),
    ) -> impl Future<Output = Result<((), Organisation), Failure>> + Send {
        ready(Err(Failure::Lost))
    }

    fn member(&self, (): (), _: ActorId) -> impl Future<Output = Result<(), Failure>> + Send {
        ready(Err(Failure::Lost))
    }

    fn lock_tokens(&self, (): ()) -> impl Future<Output = Result<(), Failure>> + Send {
        ready(Err(Failure::Lost))
    }

    fn live(
        &self,
        (): (),
        _: &[Email],
    ) -> impl Future<Output = Result<((), bool), Failure>> + Send {
        ready(Err(Failure::Lost))
    }

    fn actor(
        &self,
        (): (),
        _: &Email,
        _: ActorId,
    ) -> impl Future<Output = Result<((), ActorId), Failure>> + Send {
        ready(Err(Failure::Lost))
    }

    fn platform(
        &self,
        (): (),
        _: ActorId,
    ) -> impl Future<Output = Result<((), ActorId), Failure>> + Send {
        ready(Err(Failure::Lost))
    }

    fn agent(
        &self,
        (): (),
        _: Kind,
        _: ActorId,
    ) -> impl Future<Output = Result<((), ActorId), Failure>> + Send {
        ready(Err(Failure::Lost))
    }

    fn keep_token(
        &self,
        (): (),
        _: &Hash,
        _: &Bearer,
    ) -> impl Future<Output = Result<((), TokenId), Failure>> + Send {
        ready(Err(Failure::Lost))
    }

    fn token(&self, _: &Hash) -> impl Future<Output = Result<Found, Failure>> + Send {
        ready(Err(Failure::Lost))
    }

    fn actors(
        &self,
        _: &[Email],
    ) -> impl Future<Output = Result<BTreeMap<Email, ActorId>, Failure>> + Send {
        ready(Err(Failure::Lost))
    }

    fn live_grants(&self) -> impl Future<Output = Result<Vec<GrantGiven>, Failure>> + Send {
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

/// An automation gives a grant and revokes one by the grant that it holds by being one, and the store is asked for none of its own; a person's are read for both.
///
/// Scenario: nobody's grants can be read. An automation gives the grant 10 of `engineer`, at the organisation, to the member who holds none, and revokes it; then a person does the same.
///
/// Expected behavior:
/// - the automation gives the grant and revokes it, each by the line that names it;
/// - each of the two is the store's failure for the person, since their grants are read.
#[tokio::test]
async fn an_automation_gives_and_revokes_a_grant_and_no_stored_grant_of_its_own_is_read() {
    let granted = new(10, "engineer", Place::Organisation);
    let mut met = Vec::new();
    for caller in [Caller::Automation { actor: actor(9) }, person(9)] {
        let given = give(&Unread, (), &caller, &ours(), &granted).await;
        let place = &granted.place;
        let revoked = revoke(&Unread, (), &caller, &ours(), granted.id, place).await;
        met.push((given, revoked));
    }

    let owed = line(10, NOBODY, "engineer", At::Organisation);
    let taken = GrantRevoked { grant: owed.grant };
    assert_eq!(
        met,
        [
            (Ok(Ok(((), owed))), Ok(Ok(((), taken)))),
            (Err(Failure::Lost), Err(Failure::Lost)),
        ]
    );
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

/// Makes the automation `id` as the actor numbered `n`, with a token written from 32 bytes that are each `n`, in a unit of its own, which is kept where the automation is made; and returns the token, or why there is none.
async fn makes(empty: &Empty, id: &str, n: u8) -> Result<Token, Unmakeable> {
    let store = empty.store_of(&ours());
    let unit = empty.begin_now(&ours()).await.unwrap();
    let id = id.parse().unwrap();
    let (unit, token) = make_automation(&store, unit, &ours(), &id, actor(n), &[n; 32])
        .await
        .unwrap()?;
    empty.finish(unit).await;
    Ok(token)
}

/// Returns the automation's token of the tests' organisation, whose 32 bytes are each `n`.
fn of_automation(n: u8) -> Token {
    Token::made(TokenType::Automation, &ours(), &[n; 32])
}

/// An automation is made with a token of its own, which the store keeps by its hash; a second of its id is not made, and keeps no token; and none is made in an organisation that is not there or was removed, which is told before an id that is taken.
///
/// Scenario: on an empty database, the automation `deploys` is made as the actor 7, in an organisation that is not there; the organisation is then kept, and `deploys` is made as the actor 8, and again as the actor 9; the three tokens are read; then the organisation is marked removed, and `deploys` is made as the actor 10, where both its refusals are true.
///
/// Expected behavior:
/// - the first and the last find no organisation, the second is made, with the automation's token that its bytes write, and the third finds the id taken;
/// - the second's token is live, the actor 8's, and neither of the others is kept.
#[tokio::test]
async fn an_automation_is_made_once_with_a_token_of_its_own() {
    let empty = Empty::create_as(DatabaseRole::Migrations).await.unwrap();
    let store = empty.store_of(&ours());

    let mut met = vec![makes(&empty, "deploys", 7).await];
    empty.members_in(&ours(), &[]).await;
    met.push(makes(&empty, "deploys", 8).await);
    met.push(makes(&empty, "deploys", 9).await);
    let mut found = Vec::new();
    for n in [7, 8, 9] {
        found.push(store.token(&of_automation(n).hash()).await.unwrap());
    }
    empty.removed(&ours()).await;
    met.push(makes(&empty, "deploys", 10).await);
    empty.remove().await.unwrap();

    assert_eq!(
        met,
        [
            Err(Unmakeable::NoOrganisation),
            Ok(of_automation(8)),
            Err(Unmakeable::Taken),
            Err(Unmakeable::NoOrganisation),
        ]
    );
    let live = Found::Live(Bearer::Automation(actor(8)));
    assert_eq!(found, [Found::NotKept, live, Found::NotKept]);
}

/// An automation is made by its own organisation's store alone, since its token's text names the organisation in which it is looked up.
///
/// Scenario: the tests' organisation is kept, and its store is asked for the automation `deploys` of `beta`.
///
/// Expected behavior:
/// - it is `Misused`, by a sentence that says so.
#[tokio::test]
async fn an_automation_of_another_organisation_than_the_stores_is_misused() {
    let empty = Empty::create_as(DatabaseRole::Migrations).await.unwrap();
    empty.members_in(&ours(), &[]).await;
    let store = empty.store_of(&ours());
    let unit = empty.begin_now(&ours()).await.unwrap();

    let id = "deploys".parse().unwrap();
    let beta = organisation("beta");
    let made = make_automation(&store, unit, &beta, &id, actor(1), &[1; 32]).await;
    empty.remove().await.unwrap();

    assert!(
        matches!(&made, Err(Failure::Misused(said)) if said.contains("in another organisation")),
        "the automation of another organisation was asked for"
    );
}
