// SPDX-License-Identifier: Apache-2.0
//! The five members of the tests' organisation, the grant that each holds, and what a test asks of them: a grant given or revoked in a unit of its own, and what the store then keeps.

use access_infrastructure::testing::Empty;
use access_ports::FoundGrant;
use access_ports::suite::{Stores, members};
use firstorder_access_application::{
    Board, NewGrant, NotGiven, NotRevoked, Place, Store, give, revoke,
};
use wire::access::{At, Caller, GrantGiven, GrantId, GrantRevoked, Role, Surface, To};

use crate::given::{actor, ours};

/// The person who holds `admin` at the organisation, by the grant 1.
pub(crate) const ADMIN: u8 = 1;

/// The person who holds `maintainer` at the board `factory`, by the grant 2.
pub(crate) const MAINTAINER: u8 = 2;

/// The person who holds `engineer` at the board `factory`, by the grant 3.
pub(crate) const ENGINEER: u8 = 3;

/// The person who holds `maintainer` at the organisation, by the grant 4.
pub(crate) const EVERY_BOARDS: u8 = 4;

/// The person who is a member and holds no grant.
pub(crate) const NOBODY: u8 = 5;

/// Returns the person numbered `n` at the page. The role that the policy gives them is a guest's, which no judgement of a grant reads.
pub(crate) fn person(n: u8) -> Caller {
    Caller::Person {
        actor: actor(n),
        role: Role::Guest,
        surface: Surface::Page,
    }
}

/// Returns the board `id`, closed to the organisation, as a place.
pub(crate) fn board(id: &str) -> Place {
    Place::Board(Board {
        id: id.parse().unwrap(),
        open: false,
    })
}

/// Returns the board `id` as a grant's line names it.
pub(crate) fn at(id: &str) -> At {
    At::Board(id.parse().unwrap())
}

/// Returns the grant numbered `n` of `role` at `place`, to give to the member who holds none.
pub(crate) fn new(n: u128, role: &str, place: Place) -> NewGrant {
    NewGrant {
        id: GrantId::numbered(n),
        member: actor(NOBODY),
        role: role.parse().unwrap(),
        place,
    }
}

/// Returns the line that gives the grant numbered `n` of `role` at `at` to the person numbered `member`.
pub(crate) fn line(n: u128, member: u8, role: &str, at: At) -> GrantGiven {
    GrantGiven {
        grant: GrantId::numbered(n),
        to: To::Member(actor(member)).into(),
        role: role.parse().unwrap(),
        at: at.into(),
    }
}

/// Keeps each of `grants` by hand, given by the administrator, in one unit.
pub(crate) async fn by_hand(empty: &Empty, grants: &[GrantGiven]) {
    let store = empty.store_of(&ours());
    let unit = empty.begin_now(&ours()).await.unwrap();
    let mut unit = store.lock_grants(unit).await.unwrap();
    for grant in grants {
        unit = store.keep_grant(unit, grant, actor(ADMIN)).await.unwrap();
    }
    empty.finish(unit).await;
}

/// Makes an empty database whose organisation has the five people above as its members, each with the grant that is theirs, kept by hand, and whose store runs as the callers' database role, which will run it in production.
pub(crate) async fn people() -> Empty {
    let empty = Empty::create().await.unwrap();
    let everyone = [ADMIN, MAINTAINER, ENGINEER, EVERY_BOARDS, NOBODY].map(actor);
    members(&empty, &ours(), &everyone).await;
    by_hand(
        &empty,
        &[
            line(1, ADMIN, "admin", At::Organisation),
            line(2, MAINTAINER, "maintainer", at("factory")),
            line(3, ENGINEER, "engineer", at("factory")),
            line(4, EVERY_BOARDS, "maintainer", At::Organisation),
        ],
    )
    .await;
    empty
}

/// Gives `new` by `caller` in a unit of its own, which is kept where the grant is given, and returns the line that is owed, or why there is none.
pub(crate) async fn gave(
    empty: &Empty,
    caller: &Caller,
    new: &NewGrant,
) -> Result<GrantGiven, NotGiven> {
    let store = empty.store_of(&ours());
    let unit = empty.begin_now(&ours()).await.unwrap();
    let (unit, given) = give(&store, unit, caller, &ours(), new).await.unwrap()?;
    empty.finish(unit).await;
    Ok(given)
}

/// Revokes the grant numbered `n`, asked at `place`, by `caller` in a unit of its own, which is kept where the grant is revoked, and returns the line that is owed, or why there is none.
pub(crate) async fn took(
    empty: &Empty,
    caller: &Caller,
    n: u128,
    place: &Place,
) -> Result<GrantRevoked, NotRevoked> {
    let store = empty.store_of(&ours());
    let unit = empty.begin_now(&ours()).await.unwrap();
    let id = GrantId::numbered(n);
    let (unit, revoked) = revoke(&store, unit, caller, &ours(), id, place)
        .await
        .unwrap()?;
    empty.finish(unit).await;
    Ok(revoked)
}

/// Returns what the store keeps of the grant numbered `n`.
pub(crate) async fn kept(empty: &Empty, n: u128) -> FoundGrant {
    let store = empty.store_of(&ours());
    let unit = empty.begin_now(&ours()).await.unwrap();
    store.grant(unit, GrantId::numbered(n)).await.unwrap().1
}
