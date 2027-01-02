// SPDX-License-Identifier: Apache-2.0
//! Law 37, of a repository's workflows: the level of each warning, those that are no line of their own, and what is told where there is none.

use std::collections::BTreeSet;

use firstorder_landing_domain::EnvironmentName;
use firstorder_landing_domain::guards::{GuardsRead, OlderProtection, RulesRead, guard_lines};
use firstorder_landing_domain::workflows::{
    BranchFilter, CacheAccess, Checkout, CodeStart, FileFilter, Job, JobEnvironment, OutsiderStart,
    Secret, Start, TokenRights, Workflow, WorkflowRead, Workflows,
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

/// Returns `workflow`, in the file `name`.
fn named(name: &str, workflow: Workflow) -> Workflow {
    Workflow {
        path: path(&format!(".github/workflows/{name}")),
        ..workflow
    }
}

/// Returns a start by a comment, which anybody may write.
fn comment() -> Start {
    Start::Outsiders(OutsiderStart::Comment)
}

/// Returns a job that reads a secret.
fn reading() -> Job {
    Job {
        secrets: secrets(&["DEPLOY_KEY"]),
        ..job("deploy")
    }
}

/// Returns a workflow that a comment starts, which gives its one job, one that reads a secret, every right to write.
fn answering() -> Workflow {
    Workflow {
        token: TokenRights::WritesEverything,
        ..workflow(&[comment()], &[reading()])
    }
}

/// Returns the line that tells of [`answering`], in the file `build.yml`.
fn answering_line() -> GuardLine {
    GuardLine {
        level: LineLevel::Warn,
        says: "The workflow `.github/workflows/build.yml` starts on a comment on an issue or a pull request (`issue_comment`), and people who may not write to the repository can start it. Its run can be given the repository's secrets and a token that may write, whoever starts it.".to_owned(),
        mend: Some("Start it on `pull_request` where that will do, since by the forge's default a fork's pull request then gets no secret and a token that only reads; otherwise give it no secret, and `permissions` that only read.".to_owned()),
    }
}

/// A repository whose workflows give no line of their own is told by one that says how many there are and at which commit, and how many of them people who may not write to the repository can start and are given nothing, apart from those of which the first was not judged.
///
/// Scenario: a repository of no workflow; of one that a pull request starts; of one that a comment starts, and of one that a page of the wiki does; of two that a pull request starts; and of five, of which a comment starts two, one of them by the run of another workflow as well, and a page of the wiki a third.
///
/// Expected behavior:
/// - each is told by the one line below, at `ok`, which names the commit by its first seven characters.
#[test]
fn workflows_that_give_no_warning_are_counted_in_one_line() {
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
            "The one workflow of `acme/core`, at commit `1a2b3c4`, gave no warning. It can be started by people who may not write to the repository, and is given no secret and no token that may write.",
        ),
        (
            vec![quiet(wiki())],
            "The one workflow of `acme/core`, at commit `1a2b3c4`, gave no warning. It is given no secret and no token that may write, and whether people who may not write to the repository can start it was not judged.",
        ),
        (
            vec![quiet(PULL), quiet(PULL)],
            "The 2 workflows of `acme/core`, at commit `1a2b3c4`, gave no warning.",
        ),
        (
            vec![
                named("a.yml", quiet(PULL)),
                named("b.yml", quiet(comment())),
                named("c.yml", both),
                named("d.yml", quiet(wiki())),
                named("e.yml", quiet(PULL)),
            ],
            "The 5 workflows of `acme/core`, at commit `1a2b3c4`, gave no warning. Of them, 2 can be started by people who may not write to the repository, and are given no secret and no token that may write. Of them, 1 is given no secret and no token that may write, and whether people who may not write to the repository can start it was not judged.",
        ),
    ] {
        assert_eq!(of(&all), [well(said)], "{} workflows", all.len());
    }
}

/// A workflow that people who may not write to the repository can start is a line of its own where it is given a secret or a token that may write, since an agent can start it too, by a comment or a pull request of its own; and where nobody says what its token may do, that is not known.
///
/// Scenario: a repository whose one workflow a comment starts: with a secret and every right to write; with the secret alone; with the secret in an environment, and where the token is not said; with the right to write `contents` alone, which an agent holds and those people do not; with no secret and a token that is not said; with a right to write at the one of two jobs alone; and with every right to write, where its one job says that it has none.
///
/// Expected behavior:
/// - the first is told by the one line below, whole;
/// - each that is given a secret or a right to write is told by one line, at `warn`, and the one whose token is not said by one at `not_known`;
/// - the last is given nothing, and is counted in the one line that says that all is well.
#[test]
fn a_workflow_that_outsiders_start_is_a_line_where_it_is_given_something() {
    let of_token = |token: TokenRights, jobs: &[Job]| Workflow {
        token,
        ..workflow(&[comment()], jobs)
    };
    let inside = Job {
        environment: JobEnvironment::Named(EnvironmentName::read("production").unwrap()),
        ..reading()
    };
    let of_job = |token: TokenRights| Job {
        token,
        ..job("label")
    };
    let writes = TokenRights::WritesEverything;
    let (none, not_said) = (stated(&[]), TokenRights::NotSaid);

    assert_eq!(of(&[answering()]), [answering_line()]);
    for (one, level) in [
        (of_token(none.clone(), &[reading()]), LineLevel::Warn),
        (of_token(not_said.clone(), &[inside]), LineLevel::Warn),
        (
            of_token(stated(&["contents"]), &[job("test")]),
            LineLevel::Warn,
        ),
        (of_token(not_said, &[job("test")]), LineLevel::NotKnown),
        (
            of_token(none.clone(), &[job("test"), of_job(stated(&["issues"]))]),
            LineLevel::Warn,
        ),
        (of_token(writes, &[of_job(none)]), LineLevel::Ok),
    ] {
        let told = of(std::slice::from_ref(&one));
        let at: Vec<LineLevel> = told.iter().map(|line| line.level).collect();
        assert_eq!(at, [level], "{one:?}: {told:?}");
    }
}

/// How many workflows people who may not write to the repository can start, and are given nothing, is told beside other lines too, so that no such workflow is passed over where another one is warned of.
///
/// Scenario: a repository of two workflows, of which a comment starts one that is given a secret and every right to write, and a person one that reads a secret; the same with three more that are given nothing, of which a comment starts two and a page of the wiki the third; and a repository of one workflow that a comment starts, that is given nothing and that takes a pull request's code.
///
/// Expected behavior:
/// - the first is told by a line of each of its two, the one that a comment starts at `warn`, and by no count;
/// - the second by the same two, and then by the count below, at `ok`;
/// - the third by the code that it takes, at `warn`, and then by the count.
#[test]
fn what_outsiders_start_is_told_beside_other_lines_too() {
    let by_hand = workflow(&[Start::OfCode(CodeStart::ByHand)], &[reading()]);
    let two = [answering(), named("by-hand.yml", by_hand)];
    let wiki = Start::Outsiders(OutsiderStart::WikiPage);
    let mut five = two.to_vec();
    five.extend([
        named("greet.yml", quiet(comment())),
        named("label.yml", quiet(comment())),
        named("wiki.yml", quiet(wiki)),
    ]);
    let code = Job {
        checkout: Checkout::Pull,
        ..job("test")
    };

    let of_two = of(&two);
    let of_five = of(&five);
    let of_code = of(&[workflow(&[comment()], &[code])]);

    assert_eq!(of_two.len(), 2, "{of_two:?}");
    assert_eq!(of_two[0], answering_line());
    assert_eq!(of_two[1].level, LineLevel::NotKnown);
    assert!(of_two[1].says.contains("by-hand.yml"), "{of_two:?}");
    assert_eq!(of_five[..2], of_two);
    assert_eq!(
        of_five[2..],
        [well(
            "`acme/core` has 5 workflows, at commit `1a2b3c4`. Of them, 2 can be started by people who may not write to the repository, and are given no secret and no token that may write. Of them, 1 is given no secret and no token that may write, and whether people who may not write to the repository can start it was not judged."
        )]
    );
    assert_eq!(of_code[0].level, LineLevel::Warn);
    assert_eq!(
        of_code[1..],
        [well(
            "`acme/core` has one workflow, at commit `1a2b3c4`. It can be started by people who may not write to the repository, and is given no secret and no token that may write."
        )]
    );
}

/// A warning is told as a warning where the workflow's file shows the risk, and as not known where what decides it was not read or not judged, in the sentences that the warning has.
///
/// Scenario: a repository of one workflow that gives one warning, in turn: an outsider's comment starts a job that takes a pull request's code, and one that fills the cache; and a pull request starts one whose token may write everything, one that may write `packages`, one whose token is not said, and a job that reads a secret, that hands one on, and that reads one in an environment.
///
/// Expected behavior:
/// - each is told by one line, and the two that a comment starts, which are given nothing, by the count of such workflows after it, at `ok`; nothing else is told as well;
/// - the code, the cache, the two tokens that write and the secret are at `warn`; the token that is not said, the secret that is handed on and the one in an environment are at `not_known`, and the call of another workflow is a line beside the one that hands on;
/// - the line says what is so and what it lets a branch do, and then what mends it.
#[test]
fn each_warning_is_told_at_its_level() {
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
    let (warn, not_known, ok) = (LineLevel::Warn, LineLevel::NotKnown, LineLevel::Ok);
    for (one, levels) in [
        (workflow(&[comment()], &[code]), vec![warn, ok]),
        (workflow(&[comment()], &[filling]), vec![warn, ok]),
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
/// - of the second, the file that was not read is the one line, by its path, with what to look at in it;
/// - of the third, that it was not judged whose code the run has is the one line, with what to look at.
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
            "What the workflows of `acme/core` give to an agent's branch is not known: they could not be read. This is no sign that all is well.",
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
            Some(
                "Look at the file by hand: a run that an agent's branch or somebody from outside can start should be given no secret, and no token that may write."
            )
        )]
    );
    assert_eq!(
        of(&[by_hand]),
        [not_known(
            "The workflow `.github/workflows/build.yml` starts on a run by hand, with the code of the branch that is picked (`workflow_dispatch`). Its file does not say whose code that is, so whether it is an agent's was not judged; where it is, the run may be given a secret, or a token that may write.",
            Some(
                "Look at who or what makes that start. Where it can run an agent's branch, keep each secret in an environment whose rules let in only branches and tags that no agent makes, and leave only rights to read in `permissions`. Where it never does, there is nothing to change."
            )
        )]
    );
}

/// Each thing of a workflow that was not judged says what to look at by hand, but for the files that start it: the warnings that it speaks of say that.
///
/// Scenario: a repository of one workflow, of which one thing is not judged: the branches that a push starts it for, which did not read, where its job reads a secret; what a job checks out that a comment starts; what a workflow does that a job calls; and, where its job reads a secret, the files that a pull request has to change to start it.
///
/// Expected behavior:
/// - each of the first three is one line at `not_known`, with the mend below;
/// - so is the last, with none.
#[test]
fn what_was_not_judged_of_a_workflow_says_what_to_look_at() {
    let unread = Start::Push(BranchFilter::Unread, FileFilter::Every);
    let narrowed = Start::Pull(FileFilter::Narrowed);
    let worked_out = Job {
        checkout: Checkout::WorkedOut,
        ..job("test")
    };
    let calling = Job {
        calls: true,
        ..job("release")
    };
    for (one, look) in [
        (
            workflow(&[unread], &[reading()]),
            Some(
                "Look at the branches that it names and at those that it leaves out: a push to an agent's branch, which is named as `fo/FO-1` is, should not start it.",
            ),
        ),
        (
            workflow(&[comment()], &[worked_out]),
            Some("Look at what the job checks out: it should never be the code of a pull request."),
        ),
        (
            workflow(&[PULL], &[calling]),
            Some("Look at the workflow that it calls: it can use whatever it is given here."),
        ),
        (workflow(&[narrowed], &[reading()]), None),
    ] {
        let told = of(std::slice::from_ref(&one));
        let not_known = told.iter().filter(|line| line.level == LineLevel::NotKnown);
        let looks: Vec<Option<&str>> = not_known.map(|line| line.mend.as_deref()).collect();
        assert_eq!(looks, [look], "{told:?}");
    }
}
