// SPDX-License-Identifier: Apache-2.0
//! The clause of the platform's actor: the install's one, which keeps the first id given for it, and which no address names.

use crate::Store;
use crate::suite::Stores;
use crate::suite::given::{actor, at, email, sure};

/// The platform's actor keeps the first id given for it, in its unit and in every later one, and the actor of an address is never the platform.
///
/// Scenario: a unit asks for the platform's actor with the id 1, then with the id 2, and is kept; a later unit asks for it with the id 3, then for the actor of `grace@example.com` with the id 4.
///
/// Expected behavior:
/// - the platform is the actor 1 each time;
/// - Grace is the actor 4, not the platform.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn the_platform_keeps_the_first_id_given_for_it<S: Stores>(stores: &S) {
    let store = stores.store();
    let unit = stores.begin(at(0, 0)).await;
    let (unit, first) = sure(store.platform(unit, actor(1)).await, "platform");
    let (unit, again) = sure(store.platform(unit, actor(2)).await, "platform");
    stores.finish(unit).await;
    let unit = stores.begin(at(1, 0)).await;
    let (unit, later) = sure(store.platform(unit, actor(3)).await, "platform");
    let (_, grace) = sure(
        store
            .actor(unit, &email("grace@example.com"), actor(4))
            .await,
        "actor",
    );

    assert_eq!([first, again, later], [actor(1); 3]);
    assert_eq!(grace, actor(4));
}
