// SPDX-License-Identifier: Apache-2.0
//! Whose the account (of an installation) is, as law 36 of `docs/spec/landing.md` states it.

use firstorder_landing_domain::{
    AccountId, AccountSort, InstallationAccount, Membership, MembershipRole, MembershipState,
};

/// The number of the account that the tests ask about.
const ACCOUNT: u64 = 42;

/// Returns the account that the tests ask about, of the sort `sort`.
fn account(sort: AccountSort) -> InstallationAccount {
    InstallationAccount {
        id: AccountId::numbered(ACCOUNT),
        name: "made-up".parse().unwrap(),
        sort,
    }
}

/// A person's account is the own account of the person of its number, and nobody else's; and an organisation's is nobody's own.
///
/// Scenario: an account of each sort, numbered 42, is held to the persons whom the forge numbers 42 and 43.
///
/// Expected behavior:
/// - the person's account is the own account of the person 42, and not of the person 43;
/// - the organisation's is neither's.
#[test]
fn a_persons_account_is_their_own_and_an_organisations_is_nobodys() {
    let own = |sort, person| account(sort).is_own_of(AccountId::numbered(person));

    assert!(own(AccountSort::Person, ACCOUNT));
    assert!(!own(AccountSort::Person, 43));
    assert!(!own(AccountSort::Organisation, ACCOUNT));
    assert!(!own(AccountSort::Organisation, 43));
}

/// An organisation's account is owned by a membership of that organisation that stands and is an owner's, and by no other; and a person's is owned by none.
///
/// Scenario: an account of each sort, numbered 42, is held to every membership that there is of the organisations 42 and 43: one that stands and one that does not, each an owner's and a lesser one.
///
/// Expected behavior:
/// - of the sixteen, the organisation's account with the owner's membership of the organisation 42 that stands is owned, and no other.
#[test]
fn an_organisations_account_is_owned_by_its_active_owners_membership_alone() {
    let mut owned = Vec::new();
    for sort in [AccountSort::Person, AccountSort::Organisation] {
        for organisation in [ACCOUNT, 43] {
            for state in [MembershipState::Active, MembershipState::Inactive] {
                for role in [MembershipRole::Owner, MembershipRole::Lesser] {
                    let membership = Membership {
                        organisation: AccountId::numbered(organisation),
                        state,
                        role,
                    };
                    if account(sort).is_owned_by(membership) {
                        owned.push((sort, organisation, state, role));
                    }
                }
            }
        }
    }

    assert_eq!(
        owned,
        [(
            AccountSort::Organisation,
            ACCOUNT,
            MembershipState::Active,
            MembershipRole::Owner
        )]
    );
}
