// SPDX-License-Identifier: Apache-2.0
//! What GitHub answered of three pulls of this repository, recorded, read as pulls as found and as a failure (of the forge).

use wire::landing::{Account, ForgeFailure, PullFound, PullState};

use crate::stand_in::{answering, path_of, pull, read, recorded};

/// A merged pull, an open one and one that GitHub does not hold are read as GitHub answered them, in the order asked, each asked once.
///
/// Scenario: the stand-in gives what GitHub answered of the pull 62 of this repository, merged; of the pull 18, open, which a bot opened; and of the pull 100000, which does not exist. They are asked in the order 18, 100000, 62.
///
/// Expected behavior:
/// - the pull 18 is found open, not a draft, at its latest commit `fdfb94b…`, from the branch that its bot named, in its own repository, by `dependabot[bot]` as a bot, with the text that it wrote;
/// - the pull 100000 is missing;
/// - the pull 62 is found merged, with the commit `58ad09e…` that its merge made, at its latest commit `e28725b…`, from `landing-forge` in its own repository, by `raufer` as a person, its text the one that opens with `## The task`;
/// - the stand-in was asked three times, once for each.
#[tokio::test]
async fn what_github_answered_is_read_as_pulls_as_found() {
    let server = answering(vec![
        (path_of(62), recorded("pull-62.json")),
        (path_of(18), recorded("pull-18.json")),
        (path_of(100_000), recorded("pull-100000.json")),
    ])
    .await;

    let answers = read(&server, &[pull(18), pull(100_000), pull(62)]).await;

    let [open, missing, merged] = answers.as_slice() else {
        panic!("three answers, not {answers:?}");
    };
    let open: &PullFound = open.as_ref().unwrap();
    assert_eq!(
        (
            &open.pull,
            &open.state,
            open.draft,
            open.latest.as_str(),
            open.branch.as_str(),
            open.fork
        ),
        (
            &pull(18),
            &PullState::Open,
            false,
            "fdfb94ba3911f83f8ba25cad5894e49e30c9dbe0",
            "dependabot/github_actions/github-actions-c14a7108fa",
            false
        )
    );
    assert_eq!(
        open.author,
        Account::Bot("dependabot[bot]".parse().unwrap())
    );
    assert!(
        open.text
            .starts_with("Bumps the github-actions group with 2 updates")
    );
    assert_eq!(missing, &Err(ForgeFailure::Missing));
    let merged = merged.as_ref().unwrap();
    assert_eq!(
        (
            &merged.pull,
            &merged.state,
            merged.draft,
            merged.latest.as_str(),
            merged.branch.as_str(),
            merged.fork
        ),
        (
            &pull(62),
            &PullState::Merged {
                commit: "58ad09eda46a0ed7073ed63e28a4ceda9604420a".parse().unwrap()
            },
            false,
            "e28725b928fba5eb4b9fa5b936b735b326580394",
            "landing-forge",
            false
        )
    );
    assert_eq!(merged.author, Account::Person("raufer".parse().unwrap()));
    assert!(
        merged
            .text
            .starts_with("## The task\n\nLanding will read a card's pull requests")
    );
    assert_eq!(server.received_requests().await.unwrap().len(), 3);
}
