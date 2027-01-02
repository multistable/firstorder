// SPDX-License-Identifier: Apache-2.0
//! The one stand-in for the forge, which the tests of landing and of the parts above it build [`Landing`](crate::Landing) over, and the pulls that they script it with. It keeps the forge's port, as its suite holds every forge to. And the one for the forge's exchange (of a code), which they build [`AppExchange`](crate::AppExchange) over; and the one for what an installation covers, which they build [`AppTokens`](crate::AppTokens) over.

use std::collections::{BTreeMap, VecDeque};
use std::sync::{Arc, Mutex, PoisonError};

use landing_domain::{
    AskedRepository, CoveredRepository, ForgeRights, ForgeToken, InstallationId, OnPull, Said,
    TokenRepositories,
};
use landing_ports::{
    Exchange, Failed, Forge, ForgeCode, ForgeTokens, Owned, Uncovered, Unminted, Unowned,
    Unreadable, Unrevoked,
};
use wire::Time;
use wire::landing::{
    Account, BranchName, EventName, ForgeFailure, Login, PullFound, PullRef, PullState,
    RepositoryName,
};

/// The pull `multistable/firstorder#n`, which the suite asks too.
pub use landing_ports::suite::pull;

/// A stand-in forge, scripted by its test: it answers each pull as scripted, missing where it is not, and keeps each asking, in order; once it answers a pull with a failure of its own, it answers each pull after it in the call as that pull was, as the port says. It answers what stands on a pull as scripted, missing where it is not; the pulls of a branch as scripted, none where they are not; and whether a person may write as scripted, and that they may not where they are not, keeping whom it was asked of. Each of the three answers fails where it is scripted to, late, short or cut off among the ways, as [`Amiss`] says. It reads the body of a delivery as scripted, whatever its event, and no other. A clone keeps the same askings.
#[derive(Clone, Debug, Default)]
pub struct Scripted {
    /// What it answers of each pull.
    answers: BTreeMap<PullRef, Result<PullFound, ForgeFailure>>,
    /// The pulls of each branch.
    branches: BTreeMap<(RepositoryName, BranchName), Result<Vec<PullFound>, ForgeFailure>>,
    /// What stands on each pull.
    stands: BTreeMap<PullRef, Result<OnPull, ForgeFailure>>,
    /// Whether each person may write to each repository.
    writes: BTreeMap<(RepositoryName, Login), Result<bool, ForgeFailure>>,
    /// What the delivery of each body says.
    told: BTreeMap<String, Said>,
    /// The pulls of each asking, in order.
    asked: Arc<Mutex<Vec<Vec<PullRef>>>>,
    /// The people of whom it was asked whether they may write, in order, each with the repository.
    people: Arc<Mutex<Vec<(RepositoryName, Login)>>>,
}

/// How an answer of the forge goes amiss on its way, where the forge itself says nothing of it. A closed set: the failure (of the forge) that each is read as is the one that the adapter's own tests hold GitHub's answers to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Amiss {
    /// It did not come whole in time.
    Late,
    /// It came whole, and holds less than was asked.
    Short,
    /// It broke off before its end.
    CutOff,
}

impl From<Amiss> for ForgeFailure {
    fn from(amiss: Amiss) -> Self {
        match amiss {
            Amiss::Late | Amiss::CutOff => Self::Unreachable,
            Amiss::Short => Self::Unreadable,
        }
    }
}

impl Scripted {
    /// Returns the forge scripted with `answers`, each the answer of its pull.
    #[must_use]
    pub fn new(
        answers: impl IntoIterator<Item = (PullRef, Result<PullFound, ForgeFailure>)>,
    ) -> Self {
        Self {
            answers: answers.into_iter().collect(),
            ..Self::default()
        }
    }

    /// Scripts the forge to answer `pull` with `answer`, in place of what it answered.
    pub fn script(&mut self, pull: PullRef, answer: Result<PullFound, ForgeFailure>) {
        self.answers.insert(pull, answer);
    }

    /// Scripts the forge to answer `answer` for the pulls that were opened from `branch` of `repository`, in place of what it answered.
    pub fn script_branch(
        &mut self,
        repository: RepositoryName,
        branch: BranchName,
        answer: Result<Vec<PullFound>, ForgeFailure>,
    ) {
        self.branches.insert((repository, branch), answer);
    }

    /// Scripts the forge to answer `answer` for what stands on `pull`, in place of what it answered.
    pub fn script_on(&mut self, pull: PullRef, answer: Result<OnPull, ForgeFailure>) {
        self.stands.insert(pull, answer);
    }

    /// Scripts the forge to answer `answer` for whether `person` may write to `repository`, in place of what it answered.
    pub fn script_may_write(
        &mut self,
        repository: RepositoryName,
        person: Login,
        answer: Result<bool, ForgeFailure>,
    ) {
        self.writes.insert((repository, person), answer);
    }

    /// Scripts the forge so that the delivery whose body is `body` says `said`, in place of what it said.
    pub fn script_delivery(&mut self, body: &str, said: Said) {
        self.told.insert(body.to_owned(), said);
    }

    /// Returns the pulls of each asking, in order.
    #[must_use]
    pub fn asked(&self) -> Vec<Vec<PullRef>> {
        self.asked
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }

    /// Returns the people of whom it was asked whether they may write, in order, each with the repository.
    #[must_use]
    pub fn people(&self) -> Vec<(RepositoryName, Login)> {
        self.people
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }
}

impl Forge for Scripted {
    fn read(
        &self,
        pulls: &[PullRef],
    ) -> impl Future<Output = Vec<Result<PullFound, ForgeFailure>>> + Send {
        self.asked
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .push(pulls.to_vec());
        let mut failed: Option<ForgeFailure> = None;
        let answers = pulls
            .iter()
            .map(|pull| {
                if let Some(failure) = &failed {
                    return Err(failure.clone());
                }
                let answer = self
                    .answers
                    .get(pull)
                    .cloned()
                    .unwrap_or(Err(ForgeFailure::Missing));
                if let Err(failure) = &answer
                    && Failed::of(failure).is_some()
                {
                    failed = Some(failure.clone());
                }
                answer
            })
            .collect();
        std::future::ready(answers)
    }

    fn of_branch(
        &self,
        repository: &RepositoryName,
        branch: &BranchName,
    ) -> impl Future<Output = Result<Vec<PullFound>, ForgeFailure>> + Send {
        let asked = (repository.clone(), branch.clone());
        let pulls = self.branches.get(&asked).cloned();
        std::future::ready(pulls.unwrap_or(Ok(Vec::new())))
    }

    fn on(&self, pull: &PullRef) -> impl Future<Output = Result<OnPull, ForgeFailure>> + Send {
        let stands = self.stands.get(pull).cloned();
        std::future::ready(stands.unwrap_or(Err(ForgeFailure::Missing)))
    }

    fn may_write(
        &self,
        repository: &RepositoryName,
        person: &Login,
    ) -> impl Future<Output = Result<bool, ForgeFailure>> + Send {
        let asked = (repository.clone(), person.clone());
        let answer = self.writes.get(&asked).cloned().unwrap_or(Ok(false));
        self.people
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .push(asked);
        std::future::ready(answer)
    }

    fn told(&self, _event: &EventName, body: &str) -> Result<Said, Unreadable> {
        self.told.get(body).cloned().ok_or(Unreadable::NoObject)
    }
}

/// What the stand-in answers of one code, the next answer first.
type InTurn = VecDeque<Result<Owned, Unowned>>;

/// A stand-in for the forge's exchange (of a code), scripted by its test: it answers each code in turn as scripted, and then that the code is lost, as the forge answers one that is spent and one that it never gave; and it keeps what it was asked, in order. A clone keeps the same script and the same askings.
#[derive(Clone, Debug, Default)]
pub struct ScriptedExchange {
    /// What it answers of each code.
    answers: Arc<Mutex<BTreeMap<String, InTurn>>>,
    /// The code and the installation of each asking, in order.
    asked: Arc<Mutex<Vec<(ForgeCode, InstallationId)>>>,
}

impl ScriptedExchange {
    /// Scripts the forge to answer the code `code` with each of `answers` in turn, in place of what it answered.
    pub fn script(&self, code: &str, answers: impl IntoIterator<Item = Result<Owned, Unowned>>) {
        self.answers
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .insert(code.to_owned(), answers.into_iter().collect());
    }

    /// Returns the code and the installation of each asking, in order.
    #[must_use]
    pub fn asked(&self) -> Vec<(ForgeCode, InstallationId)> {
        self.asked
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }
}

impl Exchange for ScriptedExchange {
    fn exchange(
        &self,
        code: &ForgeCode,
        installation: InstallationId,
    ) -> impl Future<Output = Result<Owned, Unowned>> + Send {
        self.asked
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .push((code.clone(), installation));
        let answer = self
            .answers
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .get_mut(code.reveal())
            .and_then(VecDeque::pop_front);
        std::future::ready(answer.unwrap_or(Err(Unowned::Lost)))
    }
}

/// What a [`ScriptedTokens`] was asked of a repository with: the installation, its account's name, the repository, and the time.
type AskedOf = (InstallationId, Login, AskedRepository, Time);

/// A stand-in for the forge as the program's app asks it, scripted by its test: it says whether an installation covers each repository as scripted, by the name or the number that it is asked by, and that it is not covered where it is not scripted; and it keeps what it was asked, in order. It compares a name letter by letter, and holds no owner against the account: a test of whoever asks looks at the account in what it was asked. It mints no token, as a forge that lets the app do nothing else, and takes each that it is to revoke for gone. A clone keeps the same script and the same askings.
#[derive(Clone, Debug, Default)]
pub struct ScriptedTokens {
    /// What it answers of each repository.
    answers: Arc<Mutex<BTreeMap<AskedRepository, Result<CoveredRepository, Uncovered>>>>,
    /// What it was asked of each repository with, in order.
    asked: Arc<Mutex<Vec<AskedOf>>>,
}

impl ScriptedTokens {
    /// Scripts the forge to answer `answer` where it is asked of `repository`, in place of what it answered.
    pub fn script(
        &self,
        repository: AskedRepository,
        answer: Result<CoveredRepository, Uncovered>,
    ) {
        self.answers
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .insert(repository, answer);
    }

    /// Returns what it was asked of each repository with, in order.
    #[must_use]
    pub fn asked(&self) -> Vec<AskedOf> {
        self.asked
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }
}

impl ForgeTokens for ScriptedTokens {
    fn mint(
        &self,
        _installation: InstallationId,
        _repositories: &TokenRepositories,
        _rights: ForgeRights,
        _at: Time,
    ) -> impl Future<Output = Result<ForgeToken, Unminted>> + Send {
        std::future::ready(Err(Unminted::NotGiven))
    }

    fn revoke(
        &self,
        _token: &ForgeToken,
        _at: Time,
    ) -> impl Future<Output = Result<(), Unrevoked>> + Send {
        std::future::ready(Ok(()))
    }

    fn covers(
        &self,
        installation: InstallationId,
        account: &Login,
        repository: &AskedRepository,
        at: Time,
    ) -> impl Future<Output = Result<CoveredRepository, Uncovered>> + Send {
        self.asked
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .push((installation, account.clone(), repository.clone(), at));
        let answer = self
            .answers
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .get(repository)
            .cloned();
        std::future::ready(answer.unwrap_or(Err(Uncovered::NotCovered)))
    }
}

/// Returns the pull numbered `n` as found in `state`: not a draft, from no fork, a person's, whose text names one card.
///
/// # Panics
///
/// Never: each of its names reads.
#[must_use]
#[expect(
    clippy::panic,
    reason = "a stand-in for tests, whose names are written to read"
)]
pub fn found(n: u32, state: PullState) -> PullFound {
    let (Ok(latest), Ok(branch), Ok(login)) = (
        "4b825dc642cb6eb9a060e54bf8d69288fbee4904".parse(),
        "reminder".parse(),
        "ada".parse(),
    ) else {
        panic!("A name of the found pull does not read.");
    };
    PullFound {
        pull: pull(n),
        state,
        draft: false,
        latest,
        branch,
        fork: false,
        author: Account::Person(login),
        text: "Card: FO-12".to_owned(),
    }
}
