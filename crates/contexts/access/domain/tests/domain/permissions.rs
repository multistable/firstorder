// SPDX-License-Identifier: Apache-2.0
//! The published list of permissions against access's own data: what it says a relation may give is what the table of relations gives.

use std::collections::BTreeSet;

use firstorder_access_domain::Relation;
use wire::access::Permission;

/// A permission is published as given by a relation exactly where some relation gives it, so that the list and the table of relations say one thing.
///
/// Scenario: the permissions that the list says a relation may give are compared with those that any relation of the table gives.
///
/// Expected behavior:
/// - both are `card.read`, `card.comment`, `card.answer`, `card.verdict`, `card.signoff`, `card.withdraw` and `plan.sign`.
#[test]
fn a_permission_is_given_by_a_relation_where_the_list_says_so() {
    let said: BTreeSet<Permission> = Permission::ALL
        .iter()
        .copied()
        .filter(|permission| permission.by_relation())
        .collect();
    let given: BTreeSet<Permission> = Relation::ALL
        .iter()
        .flat_map(|relation| relation.gives())
        .collect();
    let expected = BTreeSet::from([
        Permission::CardRead,
        Permission::CardComment,
        Permission::CardAnswer,
        Permission::CardVerdict,
        Permission::CardSignoff,
        Permission::CardWithdraw,
        Permission::PlanSign,
    ]);

    assert_eq!(said, expected);
    assert_eq!(given, expected);
}
