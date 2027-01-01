// SPDX-License-Identifier: Apache-2.0
//! The suite that every forge is held to, a stand-in among them: each clause is a function that a forge's tests call with what [`Forges`] gives them, and that asserts for them. It drives no runtime: the tests run each clause.

use std::fmt::Debug;
use std::future::Future;
use std::str::FromStr;

use wire::Time;
use wire::landing::{BranchName, ForgeFailure, Login, PullFound, PullRef};

use crate::{Failed, Forge};

/// What a clause scripts a forge to answer of one pull.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Scripts {
    /// The pull, found, in whatever state the forge's tests choose.
    Found,
    /// No pull: the forge answers its question with this failure, missing where it does not hold the pull.
    Fails(ForgeFailure),
}

impl Scripts {
    /// Returns what a question that is scripted so answers: `holds`, where the pull is found, or the failure.
    ///
    /// # Errors
    ///
    /// The failure that it is scripted to fail with.
    pub fn answer<T>(&self, holds: T) -> Result<T, ForgeFailure> {
        match self {
            Self::Found => Ok(holds),
            Self::Fails(failure) => Err(failure.clone()),
        }
    }
}

/// What a forge's tests hand each clause: a way to script the forge as the clause says.
pub trait Forges {
    /// The forge under test.
    type Forge: Forge;

    /// Returns the forge scripted to answer, of each pull of `script`, what it says, and no other pull, so that a pull outside `script` is missing.
    fn scripted(&self, script: &[(PullRef, Scripts)]) -> impl Future<Output = Self::Forge>;

    /// Returns the forge scripted to answer, as `scripts` says, each question of pull 1 that is not [`Forge::read`]'s: where it is found, the forge finds it alone from the branch `reminder`, says what stands on it, in whatever words the forge's tests choose, holds no other pull, and says that `ada` may write to its repository; where it fails, each of the three questions fails so.
    fn standing(&self, scripts: &Scripts) -> impl Future<Output = Self::Forge>;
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

/// The pulls of a branch, what stands on a pull and whether a person may write are each answered as the forge holds them, or fail as the forge failed, and no failure is answered as nothing; and what stands on a pull that the forge does not hold is missing, which is no failure of the forge's own.
///
/// The forge holds pull 1, from the branch `reminder`, and no pull 2, and `ada` may write to its repository: what stands on pull 2 is asked, and is missing; and the three are asked, and answered. Then, for each failure that [`Failed::of`] says is the forge's own, limited until `until`, which the tests choose as a time that their forge can say, the forge fails the three with it, and each is that failure.
///
/// # Panics
///
/// Where the forge answers otherwise, as an assertion fails.
pub async fn what_stands_on_a_pull_is_answered_or_is_the_forges_failure(
    forges: &impl Forges,
    until: Time,
) {
    let pull = pull(1);
    let (branch, person) = (named::<BranchName>("reminder"), named::<Login>("ada"));
    let failures = [
        ForgeFailure::Refused,
        ForgeFailure::Limited { until },
        ForgeFailure::Unreachable,
        ForgeFailure::Unreadable,
    ];
    let forge = forges.standing(&Scripts::Found).await;
    let not_held = forge.on(&self::pull(2)).await;
    assert_eq!(not_held, Err(ForgeFailure::Missing));
    let scripts = failures.map(Scripts::Fails).into_iter();
    for scripts in std::iter::once(Scripts::Found).chain(scripts) {
        let forge = forges.standing(&scripts).await;

        let pulls = forge.of_branch(&pull.repository, &branch).await;
        let on = forge.on(&pull).await;
        let may_write = forge.may_write(&pull.repository, &person).await;

        let pulls = pulls.map(|pulls| pulls.into_iter().map(|found| found.pull).collect());
        assert_eq!(pulls, scripts.answer(vec![pull.clone()]), "{scripts:?}");
        assert_eq!(on.map(|_| ()), scripts.answer(()), "{scripts:?}");
        assert_eq!(may_write, scripts.answer(true), "{scripts:?}");
    }
}

/// Returns the pull `multistable/firstorder#n`, which every clause asks, and which the stand-in is scripted with.
///
/// # Panics
///
/// Never: each such pull reads.
#[must_use]
pub fn pull(n: u32) -> PullRef {
    named(&format!("multistable/firstorder#{n}"))
}

/// Returns what the name `text` names, by which a clause asks the forge.
///
/// # Panics
///
/// Never: each name that a clause asks by reads.
#[expect(
    clippy::panic,
    reason = "a clause asserts for the test that calls it, and its names are written to read"
)]
fn named<T: FromStr<Err: Debug>>(text: &str) -> T {
    match text.parse() {
        Ok(name) => name,
        Err(refusal) => panic!("The name {text} does not read: {refusal:?}"),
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
