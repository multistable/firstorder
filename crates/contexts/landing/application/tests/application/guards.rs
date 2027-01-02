// SPDX-License-Identifier: Apache-2.0
//! What is told of several repositories' guards, against law 39 of `docs/spec/landing.md`: what one repository's failure, and what the forge's own, leave of the others.

use std::collections::BTreeMap;
use std::future::ready;
use std::sync::Mutex;

use firstorder_landing_application::guards;
use landing_domain::guards::{GuardsRead, OlderProtection, RulesRead};
use landing_domain::workflows::Workflows;
use landing_ports::Guards;
use serde_json::json;
use wire::LineLevel;
use wire::landing::{ForgeFailure, RepositoryName};

/// A stand-in for the forge that fails for the repositories that it holds, each by its failure, shows of every other a default branch of no rule, and keeps each name that it was asked for.
struct Failing {
    /// The failure of each repository that has one.
    fails: BTreeMap<RepositoryName, ForgeFailure>,
    /// The repositories that it was asked for, in order.
    asked: Mutex<Vec<RepositoryName>>,
}

impl Guards for Failing {
    fn guards_of(
        &self,
        repository: &RepositoryName,
    ) -> impl Future<Output = Result<GuardsRead, ForgeFailure>> + Send {
        self.asked.lock().unwrap().push(repository.clone());
        ready(match self.fails.get(repository) {
            Some(failure) => Err(failure.clone()),
            None => Ok(GuardsRead {
                branch: "main".parse().unwrap(),
                commit: "4b825dc642cb6eb9a060e54bf8d69288fbee4904".parse().unwrap(),
                rules: RulesRead::Read(Vec::new()),
                older: OlderProtection::None,
                workflows: Workflows::Read(Vec::new()),
            }),
        })
    }
}

/// What is told of one repository, as these tests compare it: the level of each of its lines, of which the first is of its branch, or its failure.
type Levels = Result<Vec<LineLevel>, ForgeFailure>;

/// Returns what is told of `acme/one`, `acme/two` and `acme/three`, in that order, of a forge that fails for `acme/two` by `failure`, and the repositories that it was asked for.
async fn told(failure: ForgeFailure) -> (Vec<Levels>, Vec<String>) {
    let named: [RepositoryName; 3] =
        ["acme/one", "acme/two", "acme/three"].map(|name| name.parse().unwrap());
    let forge = Failing {
        fails: BTreeMap::from([(named[1].clone(), failure)]),
        asked: Mutex::new(Vec::new()),
    };
    let told = guards(&forge, &named).await;
    let levels = told.into_iter().zip(&named).map(|(told, name)| {
        let lines = told?;
        let of_it = format!("`{name}`");
        assert!(lines.iter().all(|line| line.says.contains(&of_it)));
        Ok(lines.iter().map(|line| line.level).collect())
    });
    let levels = levels.collect();
    let asked = forge.asked.lock().unwrap();
    (levels, asked.iter().map(ToString::to_string).collect())
}

/// What is told of a repository whose branch anybody may push to, and that has no workflow.
const READ: [LineLevel; 2] = [LineLevel::Warn, LineLevel::Ok];

/// A repository that the forge does not show is its own answer, and hides neither the one before it nor the one after it.
///
/// Scenario: three repositories are asked for, of which the forge does not show the second.
///
/// Expected behavior:
/// - the first and the third are each told by their own lines, and the second is missing, in the order asked;
/// - the forge was asked for each, once.
#[tokio::test]
async fn a_repository_that_the_forge_does_not_show_hides_no_other() {
    let (told, asked) = told(ForgeFailure::Missing).await;

    assert_eq!(
        told,
        [
            Ok(READ.to_vec()),
            Err(ForgeFailure::Missing),
            Ok(READ.to_vec())
        ]
    );
    assert_eq!(asked, ["acme/one", "acme/two", "acme/three"]);
}

/// A failure of the forge itself ends the asking: each repository after it is answered by the same failure, and none of them is left out, or told as well.
///
/// Scenario: three repositories are asked for, and at the second the forge refuses the token, limits the account until a time, does not answer, or answers in a form that is not read, in turn.
///
/// Expected behavior:
/// - the first is told by its own lines, and the second and the third by the failure;
/// - the forge was not asked for the third.
#[tokio::test]
async fn a_failure_of_the_forge_is_each_later_repositorys_too() {
    let until = serde_json::from_value(json!("2027-01-01T12:00:00Z")).unwrap();
    for failure in [
        ForgeFailure::Refused,
        ForgeFailure::Limited { until },
        ForgeFailure::Unreachable,
        ForgeFailure::Unreadable,
    ] {
        let (told, asked) = told(failure.clone()).await;

        assert_eq!(
            told,
            [Ok(READ.to_vec()), Err(failure.clone()), Err(failure)]
        );
        assert_eq!(asked, ["acme/one", "acme/two"]);
    }
}
