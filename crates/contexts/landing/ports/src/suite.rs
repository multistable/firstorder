// SPDX-License-Identifier: Apache-2.0
//! The suite that every forge is held to, a stand-in among them: each clause is a function that a forge's tests call with what [`Forges`] gives them, and that asserts for them. It drives no runtime: the tests run each clause.

use std::future::Future;

use wire::Time;
use wire::landing::{ForgeFailure, PullFound, PullRef};

use crate::{Failed, Forge};

/// What a clause scripts a forge to answer of one pull.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Scripts {
    /// The pull, found, in whatever state the forge's tests choose.
    Found,
    /// No pull: the forge answers its question with this failure, missing where it does not hold the pull.
    Fails(ForgeFailure),
}

/// What a forge's tests hand each clause: a way to script the forge as the clause says.
pub trait Forges {
    /// The forge under test.
    type Forge: Forge;

    /// Returns the forge scripted to answer, of each pull of `script`, what it says, and no other pull, so that a pull outside `script` is missing.
    fn scripted(&self, script: &[(PullRef, Scripts)]) -> impl Future<Output = Self::Forge>;
}

/// Each pull is answered once, in the order asked: a pull found as itself found, and a pull that the forge does not hold as missing, which ends nothing, so that the pulls after it are answered.
///
/// The forge holds pull 1 found, no pull 2 and pull 3 found; pulls 3, 2 and 1 are asked in one call. It answers three answers: pull 3 found, pull 2 missing, and pull 1 found.
///
/// # Panics
///
/// Where the forge answers otherwise, as an assertion fails.
pub async fn each_pull_is_answered_once_in_the_order_asked_and_a_missing_one_ends_nothing(
    forges: &impl Forges,
) {
    let forge = forges
        .scripted(&[(pull(1), Scripts::Found), (pull(3), Scripts::Found)])
        .await;

    let answers = forge.read(&[pull(3), pull(2), pull(1)]).await;

    assert_eq!(
        found(&answers),
        [Ok(pull(3)), Err(ForgeFailure::Missing), Ok(pull(1))]
    );
}

/// Once the forge itself fails a question, each pull after it in the call is answered as that pull was, found or not, and each pull before it keeps its own answer.
///
/// For each failure that [`Failed::of`] says is the forge's own, limited until `until`, which the tests choose as a time that their forge can say: the forge holds pull 1 found, fails pull 2 with it, holds no pull 3, and holds pull 4 found; the four are asked in one call. It answers pull 1 found, and the failure for each of the other three.
///
/// # Panics
///
/// Where the forge answers otherwise, as an assertion fails.
pub async fn after_the_forges_own_failure_each_later_pull_is_answered_as_the_failed_one(
    forges: &impl Forges,
    until: Time,
) {
    let failures = [
        ForgeFailure::Refused,
        ForgeFailure::Limited { until },
        ForgeFailure::Unreachable,
        ForgeFailure::Unreadable,
    ];
    for failure in failures {
        assert!(Failed::of(&failure).is_some(), "{failure:?}");
        let forge = forges
            .scripted(&[
                (pull(1), Scripts::Found),
                (pull(2), Scripts::Fails(failure.clone())),
                (pull(4), Scripts::Found),
            ])
            .await;

        let answers = forge.read(&[pull(1), pull(2), pull(3), pull(4)]).await;

        assert_eq!(
            found(&answers),
            [
                Ok(pull(1)),
                Err(failure.clone()),
                Err(failure.clone()),
                Err(failure.clone()),
            ],
            "{failure:?}"
        );
    }
}

/// Returns the pull `multistable/firstorder#n`, which every clause asks, and which the stand-in is scripted with.
///
/// # Panics
///
/// Never: each such pull reads.
#[must_use]
#[expect(
    clippy::panic,
    reason = "a clause asserts for the test that calls it, and its pulls are written to read"
)]
pub fn pull(n: u32) -> PullRef {
    match format!("multistable/firstorder#{n}").parse() {
        Ok(pull) => pull,
        Err(refusal) => panic!("The pull numbered {n} does not read: {refusal:?}"),
    }
}

/// Returns `answers` with each pull found said by the pull alone, in whatever state the forge found it.
fn found(answers: &[Result<PullFound, ForgeFailure>]) -> Vec<Result<PullRef, ForgeFailure>> {
    answers
        .iter()
        .map(|answer| match answer {
            Ok(found) => Ok(found.pull.clone()),
            Err(failure) => Err(failure.clone()),
        })
        .collect()
}
