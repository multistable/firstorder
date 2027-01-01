// SPDX-License-Identifier: Apache-2.0
//! Law 37, of a repository's workflows: the level of each warning, those that are no line of their own, and what is told where there is none.

use std::collections::BTreeSet;

use firstorder_landing_domain::EnvironmentName;
use firstorder_landing_domain::guards::{GuardsRead, OlderProtection, RulesRead, guard_lines};
use firstorder_landing_domain::workflows::{
    CacheAccess, Checkout, CodeStart, Job, JobEnvironment, OutsiderStart, Secret, Start,
    TokenRights, Workflow, WorkflowRead, Workflows,
};
use wire::LineLevel;
use wire::landing::{BranchName, GuardLine};

use crate::workflows::{PULL, job, path, secrets, stated, workflow};

/// Returns what is told of the workflows `workflows` of `acme/core`: every line but the first, which tells of its branch.
fn told(workflows: Workflows) -> Vec<GuardLine> {
    let read = GuardsRead {
        branch: "main".parse().unwrap(),
        commit: "1a2b3c4d5e6f1a2b3c4d5e6f1a2b3c4d5e6f1a2b".parse().unwrap(),
        rules: RulesRead::NotRead,
        older: OlderProtection::None,
        workflows,
    };
    let repository = "acme/core".parse().unwrap();
    let mut told = guard_lines(&repository, &read, &BranchName::of_a_card());
    let branch = told.remove(0);
    assert!(branch.says.contains("`main`"), "{branch:?}");
    told
}

/// Returns what is told of a repository that has each of `all`, whose files were all read.
fn of(all: &[Workflow]) -> Vec<GuardLine> {
    let all = all.iter().cloned().map(WorkflowRead::Whole).collect();
    told(Workflows::Read(all))
}

/// Returns the line that says that all is well, `says`.
fn well(says: &str) -> GuardLine {
    GuardLine {
        level: LineLevel::Ok,
        says: says.to_owned(),
        mend: None,
    }
}

/// Returns a workflow of one job that is given nothing, which `start` starts.
fn quiet(start: Start) -> Workflow {
    workflow(&[start], &[job("test")])
}

/// A repository whose workflows give no line of their own is told by one that says how many there are and at which commit, and how many of them people who may not write to the repository can start, apart from those of which it was not judged.
///
/// Scenario: a repository of no workflow; of one that a pull request starts; of one that a comment starts, and of one that a page of the wiki does; of two that a pull request starts; and of five, of which a comment starts two, one of them by the run of another workflow as well, and a page of the wiki a third.
///
/// Expected behavior:
/// - each is told by the one line below, at `ok`, which names the commit by its first seven characters.
#[test]
fn workflows_that_give_no_warning_are_counted_in_one_line() {
    let comment = || Start::Outsiders(OutsiderStart::Comment);
    let wiki = || Start::Outsiders(OutsiderStart::WikiPage);
    let again = Start::Outsiders(OutsiderStart::RunOfAnother);
    let both = workflow(&[again, comment()], &[job("test")]);
    for (all, said) in [
        (vec![], "`acme/core` has no workflow, at commit `1a2b3c4`."),
        (
            vec![quiet(PULL)],
            "The one workflow of `acme/core`, at commit `1a2b3c4`, gave no warning.",
        ),
        (
            vec![quiet(comment())],
            "The one workflow of `acme/core`, at commit `1a2b3c4`, gave no warning. People who may not write to the repository can start it.",
        ),
        (
            vec![quiet(wiki())],
            "The one workflow of `acme/core`, at commit `1a2b3c4`, gave no warning. Whether people who may not write to the repository can start it was not judged.",
        ),
        (
            vec![quiet(PULL), quiet(PULL)],
            "The 2 workflows of `acme/core`, at commit `1a2b3c4`, gave no warning.",
        ),
        (
            vec![
                quiet(PULL),
                quiet(comment()),
                both,
                quiet(wiki()),
                quiet(PULL),
            ],
            "The 5 workflows of `acme/core`, at commit `1a2b3c4`, gave no warning. People who may not write to the repository can start 2 of them. Whether people who may not write to the repository can start 1 of them was not judged.",
        ),
    ] {
        assert_eq!(of(&all), [well(said)], "{} workflows", all.len());
    }
}

/// A warning is told as a warning where the workflow's file shows the risk, and as not known where what decides it was not read, in the sentences that the warning has.
///
/// Scenario: a repository of one workflow that gives one warning, in turn: an outsider's comment starts a job that takes a pull request's code, and one that fills the cache; and a pull request starts one whose token may write everything, one that may write `packages`, one whose token is not said, and a job that reads a secret, that hands one on, and that reads one in an environment.
///
/// Expected behavior:
/// - each is told by one line, and nothing is told as well;
/// - the code, the cache, the two tokens that write and the secret are at `warn`; the token that is not said, the secret that is handed on and the one in an environment are at `not_known`, and the call of another workflow is a line beside the one that hands on;
/// - the line says what is so and what it lets a branch do, and then what mends it.
#[test]
fn each_warning_is_told_at_its_level() {
    let comment = Start::Outsiders(OutsiderStart::Comment);
    let token = |token: TokenRights| Workflow {
        token,
        ..quiet(PULL)
    };
    let reading = Job {
        secrets: secrets(&["DEPLOY_KEY"]),
        ..job("test")
    };
    let handing = Job {
        calls: true,
        secrets: BTreeSet::from([Secret::HandedOn]),
        ..job("test")
    };
    let inside = Job {
        environment: JobEnvironment::Named(EnvironmentName::read("production").unwrap()),
        ..reading.clone()
    };
    let code = Job {
        checkout: Checkout::Pull,
        ..job("test")
    };
    let filling = Job {
        cache: CacheAccess::Filled,
        ..job("test")
    };
    let (warn, not_known) = (LineLevel::Warn, LineLevel::NotKnown);
    for (one, levels) in [
        (
            workflow(std::slice::from_ref(&comment), &[code]),
            vec![warn],
        ),
        (workflow(&[comment], &[filling]), vec![warn]),
        (token(TokenRights::WritesEverything), vec![warn]),
        (token(stated(&["packages"])), vec![warn]),
        (token(stated(&["contents", "packages"])), vec![warn]),
        (token(TokenRights::NotSaid), vec![not_known]),
        (
            workflow(&[PULL], std::slice::from_ref(&reading)),
            vec![warn],
        ),
        (workflow(&[PULL], &[handing]), vec![not_known, not_known]),
        (workflow(&[PULL], &[inside]), vec![not_known]),
    ] {
        let told = of(std::slice::from_ref(&one));
        let at: Vec<LineLevel> = told.iter().map(|line| line.level).collect();
        assert_eq!(at, levels, "{told:?}");
    }

    assert_eq!(
        of(&[workflow(&[PULL], &[reading])]),
        [GuardLine {
            level: LineLevel::Warn,
            says: "The job `test` of the workflow `.github/workflows/build.yml` reads the secret `DEPLOY_KEY`, and names no environment. An agent's branch starts the workflow, so code of that branch that the workflow runs can read what the job reads.".to_owned(),
            mend: Some("Keep the secret in an environment whose rules let in your default branch alone, and in no other place, and name that environment in the job that uses it; or start the workflow on your default branch alone. What the job's steps run was not judged: where none of them runs the branch's own code, there is nothing to change.".to_owned()),
        }]
    );
}

/// A token that may write a repository's contents and nothing else is no line, since an agent holds that right without the workflow.
///
/// Scenario: a repository of one workflow that a pull request starts, whose token may write `contents` alone.
///
/// Expected behavior:
/// - it is told by the one line that says that it gave no warning.
#[test]
fn a_token_that_writes_contents_alone_gives_an_agent_nothing_new() {
    let one = Workflow {
        token: stated(&["contents"]),
        ..quiet(PULL)
    };

    assert_eq!(
        of(&[one]),
        [well(
            "The one workflow of `acme/core`, at commit `1a2b3c4`, gave no warning."
        )]
    );
}

/// What was not shown, not read or not judged of the workflows is said at `not_known`, and nothing then says that they are well.
///
/// Scenario: a repository whose workflows were not shown; one of two workflows, of which one gives no warning and the other was not read; and one of one workflow whose job reads a secret, started by hand.
///
/// Expected behavior:
/// - the first is told by the line below;
/// - of the second, the file that was not read is the one line, by its path;
/// - of the third, that it was not judged whose code the run has is the one line.
#[test]
fn what_was_not_read_of_the_workflows_is_never_told_as_well() {
    let reading = Job {
        secrets: secrets(&["DEPLOY_KEY"]),
        ..job("deploy")
    };
    let by_hand = workflow(&[Start::OfCode(CodeStart::ByHand)], &[reading]);
    let unread = WorkflowRead::Unread(path(".github/workflows/release.yml"));
    let not_known = |says: &str, mend: Option<&str>| GuardLine {
        level: LineLevel::NotKnown,
        says: says.to_owned(),
        mend: mend.map(str::to_owned),
    };

    assert_eq!(
        told(Workflows::NotRead),
        [not_known(
            "What the workflows of `acme/core` give to an agent's branch is not known: GitHub did not show them. This is no sign that all is well.",
            Some(
                "Ask with a token that may read the repository's contents, or look at each file of `.github/workflows`."
            )
        )]
    );
    assert_eq!(
        told(Workflows::Read(vec![
            WorkflowRead::Whole(quiet(PULL)),
            unread
        ])),
        [not_known(
            "The workflow `.github/workflows/release.yml` could not be read, so nothing is known of what it gives to a branch.",
            None
        )]
    );
    assert_eq!(
        of(&[by_hand]),
        [not_known(
            "The workflow `.github/workflows/build.yml` starts on a run by hand, with the code of the branch that is picked (`workflow_dispatch`). Its file does not say whose code that is, so whether it is an agent's was not judged; where it is, the run may be given a secret, or a token that may write.",
            None
        )]
    );
}
