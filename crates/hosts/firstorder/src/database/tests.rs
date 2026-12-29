// SPDX-License-Identifier: Apache-2.0
//! The organisation that `up` makes, as the stores that are built for it are bound to it.

use pg::TestDatabase;
use wire::access::OrganisationId;

use super::local;

/// The program binds the database that it builds the stores of the organisation that `up` makes from to one organisation, `local`, whose id is a key, and each transaction of it sets that key.
///
/// Scenario: an empty test database is bound as `up` and `doctor --replay` bind theirs, and a transaction of it is begun.
///
/// Expected behavior:
/// - the bound database's key is `local`, which reads as an organisation's id;
/// - the transaction says that it set the key `local`.
#[tokio::test]
async fn the_stores_are_bound_to_the_one_organisation() {
    let test = TestDatabase::create(TestDatabase::TIMEOUTS).await.unwrap();

    let bound = local(test.database()).unwrap();
    let transaction = bound.begin().await.unwrap();
    let set = transaction.key().map(|key| key.as_str().to_owned());
    drop(transaction);
    test.remove().await.unwrap();

    assert_eq!(bound.key().as_str(), "local");
    assert!(bound.key().as_str().parse::<OrganisationId>().is_ok());
    assert_eq!(set.as_deref(), Some("local"));
}
