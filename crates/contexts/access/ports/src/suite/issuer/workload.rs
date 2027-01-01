// SPDX-License-Identifier: Apache-2.0
//! The clauses of asking the issuers of workloads: a token that its issuer signed says what the issuer wrote; nobody is asked for a token that says another issuer than the one that is to have signed it, or for one of an issuer that the cell does not name; and an issuer that is away and a token that is not believed are told apart.

use std::collections::BTreeSet;

use access_domain::sign_in::{Issuer, Subject};
use access_domain::workload::WorkloadClaims;

use crate::suite::given::{at, sure};
use crate::{Away, Untrusted, Unvouched, WorkloadIssuers};

/// What a clause scripts the one issuer that the cell names to do, whatever it is asked.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Vouches {
    /// It publishes the key that signs its tokens.
    Truly,
    /// It publishes another key under the id of the one that signs its tokens.
    Falsely,
    /// It answers nothing at all.
    Never,
}

/// What the tests of an adapter for [`WorkloadIssuers`] hand each clause: a way to script the one issuer that the cell names, to have a token signed, and to read how often the issuer was asked.
pub trait Vouching {
    /// The issuers under test.
    type Issuers: WorkloadIssuers;

    /// Returns the issuers of a cell that names one, which does what `script` says, and that one's name.
    fn naming(&self, script: Vouches) -> impl Future<Output = (Self::Issuers, Issuer)>;

    /// Returns a token that says `claims`, and that `issuer` gave it, signed by the key that signs the tokens of the issuer that is named.
    fn signed(&self, issuer: &Issuer, claims: &WorkloadClaims) -> String;

    /// Returns how many times the issuer that `issuers` names was asked anything.
    fn asked(&self, issuers: &Self::Issuers) -> impl Future<Output = usize>;
}

/// Returns the claims that the clauses have signed: of the subject `runner`, for two audiences, taken from the suite's time, issued a second later and ending an hour after that. An adapter's own tests take them too.
#[must_use]
pub fn claimed() -> WorkloadClaims {
    WorkloadClaims {
        subject: sure(Subject::read("runner"), "a subject"),
        audiences: BTreeSet::from(["one".to_owned(), "two".to_owned()]),
        begins: Some(at(0, 0)),
        issued: at(1, 0),
        ends: at(3601, 0),
    }
}

/// A token that the issuer signed says which workload shows it, and everything by which that is judged.
///
/// Scenario: the issuer that the cell names is asked of a token that it signed, for two audiences, which says when it begins; and of one that says no beginning.
///
/// Expected behavior:
/// - each is answered as the token says: its subject, both audiences and its times, with no beginning where it says none.
///
/// # Panics
///
/// Where the issuers do not do what the clause states, as an assertion does.
pub async fn an_issuers_token_says_which_workload_shows_it(vouching: &impl Vouching) {
    let (issuers, issuer) = vouching.naming(Vouches::Truly).await;
    let begun_unsaid = WorkloadClaims {
        begins: None,
        ..claimed()
    };

    for claims in [claimed(), begun_unsaid] {
        let token = vouching.signed(&issuer, &claims);
        assert_eq!(issuers.vouched(&issuer, &token).await, Ok(claims));
    }
}

/// Nobody is asked for a token that says that another issuer gave it than the one that is to have signed it, nor for one of an issuer that the cell does not name.
///
/// Scenario: a token of the issuer that the cell names is held to another issuer, which the cell does not name either; a token of that other is held to the one that is named; and then the token of the other to the other itself.
///
/// Expected behavior:
/// - the first two are `Elsewhere`, and the last is `Unnamed`;
/// - the issuer that is named was asked nothing.
///
/// # Panics
///
/// Where the issuers do not do what the clause states, as an assertion does.
pub async fn nobody_is_asked_for_a_token_of_another_issuer_or_of_one_not_named(
    vouching: &impl Vouching,
) {
    let (issuers, issuer) = vouching.naming(Vouches::Truly).await;
    let other = sure(Issuer::read("https://other.example"), "an issuer");
    let own = vouching.signed(&issuer, &claimed());
    let others = vouching.signed(&other, &claimed());

    let told = [
        issuers.vouched(&other, &own).await,
        issuers.vouched(&issuer, &others).await,
        issuers.vouched(&other, &others).await,
    ];

    let (elsewhere, unnamed) = (Err(Unvouched::Elsewhere), Err(Unvouched::Unnamed));
    assert_eq!(told, [elsewhere.clone(), elsewhere, unnamed]);
    assert_eq!(vouching.asked(&issuers).await, 0);
}

/// An issuer that is away and a token that another key than its own signed are two failures, so that no workload is refused for an issuer that cannot be asked.
///
/// Scenario: an issuer that answers nothing, and one that publishes another key under the id of the key that signed, are each asked of a token.
///
/// Expected behavior:
/// - the first is `Away`, unreachable, and the second `Untrusted`, for the signature.
///
/// # Panics
///
/// Where the issuers do not do what the clause states, as an assertion does.
pub async fn an_issuer_away_and_a_workloads_token_not_believed_are_told_apart(
    vouching: &impl Vouching,
) {
    let cases = [
        (Vouches::Never, Unvouched::Away(Away::Unreachable)),
        (Vouches::Falsely, Unvouched::Untrusted(Untrusted::Signature)),
    ];
    for (script, told) in cases {
        let (issuers, issuer) = vouching.naming(script).await;
        let token = vouching.signed(&issuer, &claimed());

        let vouched = issuers.vouched(&issuer, &token).await;

        assert_eq!(vouched, Err(told), "{script:?}");
    }
}
