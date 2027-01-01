// SPDX-License-Identifier: Apache-2.0
//! What guards a repository, asked on GitHub's REST API, as law 38 of landing's page states: which branch is the default one, where it stands, the rules that are in force on it, of the repository and of its organisation, who may bypass each ruleset, the owners file, and the workflows. Each thing is asked once, and only where something of the answer hangs on it.
//!
//! GitHub answers what it will not show as it answers what is not there. So a folder or a file is taken for missing by a 404 alone, and only after GitHub showed the branch, which the same right opens; and whatever else it does not show, or shows in another form, is not read.

mod files;
mod owners;

use std::collections::{BTreeMap, BTreeSet};

use http::header::AUTHORIZATION;
use landing_domain::guards::{
    BranchRule, Bypass, GuardsRead, LaterPush, OlderProtection, OwnersAsked, PullRule, RuleAsks,
    RulesRead, TeamsAsked,
};
use landing_ports::Guards;
use outward::{Called, called};
use percent_encoding::{AsciiSet, NON_ALPHANUMERIC, utf8_percent_encode};
use serde::Deserialize;
use serde::de::DeserializeOwned;
use serde_json::Value;
use wire::landing::{BranchName, Commit, ForgeFailure, RepositoryName};

use crate::failure::{Unanswered, succeeded};
use crate::github::GitHub;
use crate::standing::MISSING;

use files::Files;

/// The most rules that GitHub gives in one answer. One that holds as many may leave others out, and is taken for a list that was not read.
const MOST_RULES: usize = 100;

/// What an address's path writes by its percent-encoding: all but letters, digits, `-`, `.`, `_`, `~` and the `/` that parts a path.
const ENCODED: &AsciiSet = &NON_ALPHANUMERIC
    .remove(b'-')
    .remove(b'.')
    .remove(b'_')
    .remove(b'~')
    .remove(b'/');

/// A repository, as GitHub gives it, of which its default branch alone is read.
#[derive(Deserialize)]
struct Repository {
    /// The name of its default branch.
    default_branch: BranchName,
}

/// A branch, as GitHub gives it.
#[derive(Deserialize)]
struct Branch {
    /// Its latest commit.
    commit: Head,
    /// Whether anything protects it.
    protected: Option<bool>,
    /// Its older protection.
    protection: Option<Protection>,
}

/// The latest commit of a branch.
#[derive(Deserialize)]
struct Head {
    /// Its id.
    sha: Commit,
}

/// A branch's older protection, of which GitHub shows to everybody no more than whether there is one.
#[derive(Deserialize)]
struct Protection {
    /// Whether there is one.
    enabled: Option<bool>,
}

/// A rule that is in force on a branch.
#[derive(Deserialize)]
struct Rule {
    /// Its sort.
    #[serde(rename = "type")]
    sort: String,
    /// What it asks, in the form of its sort.
    #[serde(default)]
    parameters: Value,
    /// The number of the ruleset that holds it.
    ruleset_id: Option<u64>,
}

/// What a rule asks of a pull request, as GitHub writes it. One that leaves a field out does not read.
#[derive(Deserialize)]
struct PullParameters {
    /// How many people have to approve it.
    required_approving_review_count: u32,
    /// Whether an owner of the code has to.
    require_code_owner_review: bool,
    /// Whether a later push takes an approval back.
    dismiss_stale_reviews_on_push: bool,
    /// Whether the last push needs an approval of its own.
    require_last_push_approval: bool,
    /// The teams that have to approve it, each for some files.
    required_reviewers: Option<Vec<TeamReview>>,
}

/// A team that has to approve a pull request that changes some files.
#[derive(Deserialize)]
struct TeamReview {
    /// The files, by their patterns.
    file_patterns: Vec<String>,
    /// How many of the team have to approve it.
    minimum_approvals: u32,
    /// Whose approval it is.
    reviewer: Reviewer,
}

/// Who has to approve a pull request by [`TeamReview`], of which no more is read than its sort. One of another sort than GitHub documents does not read, since it is not known to be a person's approval.
#[derive(Deserialize)]
#[serde(tag = "type")]
enum Reviewer {
    /// Somebody of a team.
    Team,
}

/// A ruleset, of which no more is read than whether the account that asks may bypass it.
#[derive(Deserialize)]
struct Ruleset {
    /// The word for it. GitHub leaves it out where it does not say.
    current_user_can_bypass: Option<String>,
}

/// A rule that guards a branch, before its ruleset and the owners file are asked for.
enum Guarding {
    /// Nobody may change the branch.
    Closed,
    /// A change comes by a pull request, which meets this.
    Pull(PullParameters),
}

impl Guards for GitHub {
    async fn guards_of(&self, repository: &RepositoryName) -> Result<GuardsRead, ForgeFailure> {
        let read = self.guards(repository).await;
        read.map_err(|unanswered| unanswered.failure())
    }
}

impl GitHub {
    /// Returns what GitHub shows of what guards `repository`, or why nothing of it is known.
    async fn guards(&self, repository: &RepositoryName) -> Result<GuardsRead, Unanswered> {
        let called = called!(GET, "/repos/{owner}/{repo}");
        let of: Repository = self.shape(repository, called, "").await?;
        let name = encoded(of.default_branch.as_str());
        let called = called!(GET, "/repos/{owner}/{repo}/branches/{branch}");
        let at = format!("branches/{name}");
        let branch: Branch = self.shape(repository, called, &at).await?;
        let older = branch.older();
        let files = Files::at(self, repository, &branch.commit.sha);
        let rules = self.rules(repository, &name, &files).await?;
        let workflows = files.workflows().await?;
        Ok(GuardsRead {
            branch: of.default_branch,
            commit: branch.commit.sha,
            rules,
            older,
            workflows,
        })
    }

    /// Returns the rules that guard the branch of `repository` whose name is written `name` in an address. Where one of them does not read, or the list may not be whole, none of them is read.
    async fn rules(
        &self,
        repository: &RepositoryName,
        name: &str,
        files: &Files<'_>,
    ) -> Result<RulesRead, Unanswered> {
        let called = called!(GET, "/repos/{owner}/{repo}/rules/branches/{branch}");
        let at = format!("rules/branches/{name}?per_page={MOST_RULES}");
        let listed: Option<Vec<Rule>> = shown(self.shape(repository, called, &at).await)?;
        let whole = listed.filter(|listed| listed.len() < MOST_RULES);
        let guarding: Option<Vec<(Guarding, Option<u64>)>> = whole.and_then(|listed| {
            let guarding = listed.into_iter().filter_map(Rule::guarding);
            guarding.collect::<Result<_, _>>().ok()
        });
        let Some(guarding) = guarding else {
            return Ok(RulesRead::NotRead);
        };
        let owned = guarding.iter().any(|(rule, _)| rule.asks_an_owner());
        let owners = if owned {
            OwnersAsked::Yes(files.owners().await?)
        } else {
            OwnersAsked::No
        };
        let (rulesets, unasked): (BTreeSet<u64>, Bypass) = if self.is_an_account() {
            let rulesets = guarding.iter().filter_map(|(_, id)| *id).collect();
            (rulesets, Bypass::NotShown)
        } else {
            (BTreeSet::new(), Bypass::NoAccount)
        };
        let mut bypasses: BTreeMap<u64, Bypass> = BTreeMap::new();
        for id in rulesets {
            bypasses.insert(id, self.bypass(repository, id).await?);
        }
        let rules = guarding.iter().map(|(rule, id)| {
            let shown = id.and_then(|id| bypasses.get(&id).copied());
            BranchRule {
                asks: rule.asks(&owners),
                bypass: shown.unwrap_or(unasked),
            }
        });
        Ok(RulesRead::Read(rules.collect()))
    }

    /// Returns whether an account asks, and not nobody: whether there is a token.
    fn is_an_account(&self) -> bool {
        self.headers.contains_key(AUTHORIZATION)
    }

    /// Returns whether the account that asks may bypass the ruleset `id` of `repository`. GitHub says that in a word of its own for that account, and who else may bypass it to no account that may not write the ruleset: so it is this word that is read, and one that is missing or not known is never taken for a no.
    async fn bypass(&self, repository: &RepositoryName, id: u64) -> Result<Bypass, Unanswered> {
        let called = called!(GET, "/repos/{owner}/{repo}/rulesets/{ruleset_id}");
        let at = format!("rulesets/{id}");
        let ruleset: Option<Ruleset> = shown(self.shape(repository, called, &at).await)?;
        let word = ruleset.and_then(|ruleset| ruleset.current_user_can_bypass);
        Ok(match word.as_deref() {
            Some("never") => Bypass::Never,
            Some("always" | "pull_requests_only" | "exempt") => Bypass::May,
            Some(_) | None => Bypass::NotShown,
        })
    }

    /// Asks GitHub for `path` of `repository`, once, and returns what it answers, read as `T`; an empty `path` is the repository itself.
    async fn shape<T: DeserializeOwned>(
        &self,
        repository: &RepositoryName,
        called: Called,
        path: &str,
    ) -> Result<T, Unanswered> {
        let address = self.address(repository, path).ok_or(MISSING)?;
        read_as(&succeeded(self.get(called, address).await)?.body)
    }
}

impl Branch {
    /// Returns whether an older protection may guard the branch: GitHub says that none does by saying that nothing protects it, or that no older protection does.
    fn older(&self) -> OlderProtection {
        let enabled = self.protection.as_ref().and_then(|older| older.enabled);
        if self.protected == Some(false) || enabled == Some(false) {
            OlderProtection::None
        } else {
            OlderProtection::NotShown
        }
    }
}

impl Rule {
    /// Returns the rule, and its ruleset's number, where it guards the branch from an agent's change; none where it guards it from something else, as from being deleted.
    fn guarding(self) -> Option<Result<(Guarding, Option<u64>), serde_json::Error>> {
        let guarding = match self.sort.as_str() {
            "update" => Ok(Guarding::Closed),
            "pull_request" => serde_json::from_value(self.parameters).map(Guarding::Pull),
            _ => return None,
        };
        Some(guarding.map(|guarding| (guarding, self.ruleset_id)))
    }
}

impl Guarding {
    /// Returns whether the rule asks for the approval of an owner of the code.
    const fn asks_an_owner(&self) -> bool {
        match self {
            Self::Closed => false,
            Self::Pull(pull) => pull.require_code_owner_review,
        }
    }

    /// Returns what the rule asks, where `owners` holds what the owners file says for a rule that asks for an owner.
    fn asks(&self, owners: &OwnersAsked) -> RuleAsks {
        let pull = match self {
            Self::Closed => return RuleAsks::Nothing,
            Self::Pull(pull) => pull,
        };
        RuleAsks::Pull(PullRule {
            approvals: pull.required_approving_review_count,
            owners: if pull.require_code_owner_review {
                owners.clone()
            } else {
                OwnersAsked::No
            },
            teams: teams(pull.required_reviewers.as_deref().unwrap_or_default()),
            later_push: if pull.dismiss_stale_reviews_on_push {
                LaterPush::TakesItBack
            } else if pull.require_last_push_approval {
                LaterPush::AsksAnybody
            } else {
                LaterPush::KeepsIt
            },
        })
    }
}

/// Returns whether `reviews` ask for a named team's approval, and of every file: where the patterns of one say so plainly, by `**` or `**/*`, and take none back.
fn teams(reviews: &[TeamReview]) -> TeamsAsked {
    let asked = || {
        reviews.iter().filter(|review| match review.reviewer {
            Reviewer::Team => review.minimum_approvals > 0,
        })
    };
    let every = |review: &TeamReview| {
        let patterns = || review.file_patterns.iter().map(String::as_str);
        patterns().any(|pattern| ["**", "**/*"].contains(&pattern))
            && !patterns().any(|pattern| pattern.starts_with('!'))
    };
    if asked().any(every) {
        TeamsAsked::EveryPath
    } else if asked().next().is_some() {
        TeamsAsked::SomePaths
    } else {
        TeamsAsked::No
    }
}

/// Returns `text`, a branch's name or a file's path, as an address's path writes it.
fn encoded(text: &str) -> String {
    utf8_percent_encode(text, ENCODED).to_string()
}

/// Returns `body` read as `T`, or that it cannot be read.
fn read_as<T: DeserializeOwned>(body: &[u8]) -> Result<T, Unanswered> {
    serde_json::from_slice(body).map_err(|_| Unanswered::Failed(ForgeFailure::Unreadable))
}

/// Returns what `answer` holds of one thing of a repository that is known; none where GitHub did not show that thing, or showed it in a form that the adapter does not read.
///
/// # Errors
///
/// GitHub's own failure, after which nothing is asked.
fn shown<T>(answer: Result<T, Unanswered>) -> Result<Option<T>, Unanswered> {
    match answer {
        Ok(shown) => Ok(Some(shown)),
        Err(Unanswered::Failed(ForgeFailure::Missing | ForgeFailure::Unreadable)) => Ok(None),
        Err(
            failed @ (Unanswered::Limit(_)
            | Unanswered::Failed(
                ForgeFailure::Refused
                | ForgeFailure::Limited { until: _ }
                | ForgeFailure::Unreachable,
            )),
        ) => Err(failed),
    }
}
