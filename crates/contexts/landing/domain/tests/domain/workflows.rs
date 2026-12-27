// SPDX-License-Identifier: Apache-2.0
//! Laws 20 and 21: what a repository's workflows would hand to an agent's branch: each warning in a case that gives it and in the nearest one that does not, and what could not be judged. What they hand to people who may not write to the repository is in `outsiders`, the branches that a workflow names in `branches`, the order of the answer in `order`, and the sentences of a warning in `words`.

use std::collections::BTreeSet;

use firstorder_landing_domain::EnvironmentName;
use firstorder_landing_domain::workflows::{
    BranchFilter, BranchPattern, CacheAccess, FileFilter, Job, JobEnvironment, JobName, NotJudged,
    OutsiderStart, RightName, Secret, SecretName, Start, TokenRights, Unjudged, Warned, Warning,
    Warnings, Workflow, WorkflowRead, Workflows, Writes, warnings,
};
use wire::landing::{BranchName, FilePath};

mod branches;
mod order;
mod outsiders;
mod words;

/// The path of the workflow that most cases judge.
const BUILD: &str = ".github/workflows/build.yml";

/// A pull request, whatever files it changes.
const PULL: Start = Start::Pull(FileFilter::Every);

/// Returns a push to the branches that `filter` lets through, whatever files it changes.
fn push(filter: BranchFilter) -> Start {
    Start::Push(filter, FileFilter::Every)
}

/// Returns the agent's branch of every case.
fn branch() -> BranchName {
    "robots/mend-the-door".parse().unwrap()
}

/// Returns the path `text`.
fn path(text: &str) -> FilePath {
    text.parse().unwrap()
}

/// Returns the job's name `text`.
fn job_name(text: &str) -> JobName {
    JobName::read(text).unwrap()
}

/// Returns the secrets `names`, each by its name.
fn secrets(names: &[&str]) -> BTreeSet<Secret> {
    names
        .iter()
        .map(|name| Secret::Named(SecretName::read(name).unwrap()))
        .collect()
}

/// Returns the rights `names`.
fn rights(names: &[&str]) -> BTreeSet<RightName> {
    names
        .iter()
        .map(|name| RightName::read(name).unwrap())
        .collect()
}

/// Returns what a token may do that is given the rights to write `names`, and no other.
fn stated(names: &[&str]) -> TokenRights {
    TokenRights::Stated {
        writes: rights(names),
    }
}

/// Returns a push to the branch `main` alone.
fn to_main() -> Start {
    let main = BranchPattern::read("main").unwrap();
    push(BranchFilter::Only(vec![main]))
}

/// Returns the job `name`, which says nothing, is given no secret, and neither takes a pull request's code nor calls another workflow.
fn job(name: &str) -> Job {
    Job {
        name: job_name(name),
        token: TokenRights::NotSaid,
        cache: CacheAccess::NotSaid,
        environment: JobEnvironment::NotSaid,
        secrets: BTreeSet::new(),
        takes_pull: false,
        calls: false,
    }
}

/// Returns the workflow [`BUILD`], which `starts` start and which holds `jobs`: its token may write nothing, and it says nothing of the cache. By itself it is warned of nothing that an agent's branch reaches.
fn workflow(starts: &[Start], jobs: &[Job]) -> Workflow {
    Workflow {
        path: path(BUILD),
        starts: starts.to_vec(),
        token: stated(&[]),
        cache: CacheAccess::NotSaid,
        jobs: jobs.to_vec(),
    }
}

/// Returns what is warned of the repository whose one workflow is `workflow`, and what of it was not judged.
fn judged(workflow: Workflow) -> (Vec<Warned>, Vec<NotJudged>) {
    given(&[WorkflowRead::Whole(workflow)])
}

/// Returns what is warned of the repository whose workflows, as read, are `read`, and what of them was not judged.
fn given(read: &[WorkflowRead]) -> (Vec<Warned>, Vec<NotJudged>) {
    match warnings(&Workflows::Read(read.to_vec()), &branch()) {
        Warnings::NotRead => panic!("the workflows were read"),
        Warnings::Given {
            warnings,
            not_judged,
        } => (warnings, not_judged),
    }
}

/// Returns `warning` of the workflow [`BUILD`], at the job `job` where one is named.
fn at(job: Option<&str>, warning: Warning) -> Warned {
    Warned {
        path: path(BUILD),
        job: job.map(job_name),
        warning,
    }
}

/// Returns what was not judged of the workflow [`BUILD`]: `what`.
fn unjudged(what: Unjudged) -> NotJudged {
    NotJudged {
        path: path(BUILD),
        what,
    }
}

/// Workflows that were not read are not those of a repository that has none, and a file that did not read is said, and never passes as one with nothing to warn of.
///
/// Scenario: a repository whose workflows were not read; one that has none; and one with a file that did not read beside a workflow that is warned of.
///
/// Expected behavior:
/// - the first is answered as not read;
/// - the second has no warning, and nothing that was not judged;
/// - the third has the warning of its one workflow, and the other file as not judged at all.
#[test]
fn what_was_not_read_is_never_answered_as_well() {
    let warned = Workflow {
        token: TokenRights::NotSaid,
        ..workflow(&[PULL], &[job("test")])
    };
    let broken = WorkflowRead::Unread(path(".github/workflows/broken.yml"));

    assert_eq!(warnings(&Workflows::NotRead, &branch()), Warnings::NotRead);
    assert_eq!(given(&[]), (Vec::new(), Vec::new()));
    assert_eq!(
        given(&[broken, WorkflowRead::Whole(warned)]),
        (
            vec![at(None, Warning::TokenNotSaid)],
            vec![NotJudged {
                path: path(".github/workflows/broken.yml"),
                what: Unjudged::Whole,
            }]
        )
    );
}

/// An agent's branch starts a workflow by a push that its filter lets through, by a pull request and by being made, and by nothing else.
///
/// Scenario: a workflow whose one job reads the secret `DEPLOY_KEY`, started in turn by a push to any branch, a pull request, a branch that was made, a push to `main` alone, a push of a tag alone, an outsider's comment, something else that the program knows, and nothing; and then by a push to `main` and a pull request together.
///
/// Expected behavior:
/// - by each of the first three, and by the two together, the secret is within the branch's reach;
/// - by each of the others it is not.
#[test]
fn an_agents_branch_starts_a_workflow_by_a_push_a_pull_request_or_its_creation() {
    let reading = Job {
        secrets: secrets(&["DEPLOY_KEY"]),
        ..job("deploy")
    };
    let secret = at(
        Some("deploy"),
        Warning::SecretReached(secrets(&["DEPLOY_KEY"])),
    );
    let reaches = |starts: &[Start]| {
        let (warned, not_judged) = judged(workflow(starts, std::slice::from_ref(&reading)));
        assert_eq!(not_judged, Vec::new(), "{starts:?}");
        warned.contains(&secret)
    };

    for starts in [
        vec![push(BranchFilter::Every)],
        vec![PULL],
        vec![Start::BranchMade],
        vec![to_main(), PULL],
        vec![PULL, to_main()],
    ] {
        assert!(reaches(&starts), "{starts:?}");
    }
    for starts in [
        vec![to_main()],
        vec![push(BranchFilter::NoBranch)],
        vec![Start::Outsiders(OutsiderStart::Comment)],
        vec![Start::Other],
        Vec::new(),
    ] {
        assert!(!reaches(&starts), "{starts:?}");
    }
}

/// A token that may write is warned of where it is given, at the workflow or at a job, and a job's own word takes the place of its workflow's.
///
/// Scenario: a workflow that a pull request starts, with two jobs: its token may write `contents` and `id-token` and one job says nothing; both jobs state that theirs may write nothing; the workflow's may write nothing and one job's may write `packages`; the workflow's may write everything; one job's may; and the first of these again, started by a push to `main` alone.
///
/// Expected behavior:
/// - rights to write that a job takes from its workflow are warned of once, at the workflow, with each right;
/// - where each job states its own, the workflow's word is warned of no more;
/// - a job's own right to write is warned of at the job;
/// - every right to write is warned of as every one;
/// - none is warned of where no agent's branch starts the workflow.
#[test]
fn a_token_that_writes_is_warned_of_where_it_is_given() {
    let writes = |token: &TokenRights, test: &TokenRights, starts: &[Start]| {
        let jobs = [
            Job {
                token: test.clone(),
                ..job("test")
            },
            Job {
                token: stated(&[]),
                ..job("lint")
            },
        ];
        judged(Workflow {
            token: token.clone(),
            ..workflow(starts, &jobs)
        })
        .0
    };
    let (none, said) = (stated(&[]), TokenRights::NotSaid);
    let two = stated(&["id-token", "contents"]);
    let these = |names: &[&str]| Warning::TokenWrites(Writes::These(rights(names)));
    let everything = Warning::TokenWrites(Writes::Everything);

    assert_eq!(
        writes(&two, &said, &[PULL]),
        vec![at(None, these(&["contents", "id-token"]))]
    );
    assert_eq!(writes(&two, &none, &[PULL]), Vec::new());
    assert_eq!(
        writes(&none, &stated(&["packages"]), &[PULL]),
        vec![at(Some("test"), these(&["packages"]))]
    );
    assert_eq!(
        writes(&TokenRights::WritesEverything, &said, &[PULL]),
        vec![at(None, everything.clone())]
    );
    assert_eq!(
        writes(&none, &TokenRights::WritesEverything, &[PULL]),
        vec![at(Some("test"), everything)]
    );
    assert_eq!(writes(&two, &said, &[to_main()]), Vec::new());
}

/// A token whose rights nobody states is warned of, and never passes as one that only reads.
///
/// Scenario: a workflow that a pull request starts and that does not say what its token may do, with one job that does not say either beside one that states that its token may write nothing; with both jobs stating so; and with the workflow stating so and neither job saying.
///
/// Expected behavior:
/// - the first is warned of, once, at the workflow;
/// - neither of the others is.
#[test]
fn a_token_that_is_not_said_never_passes_as_one_that_reads() {
    let reads = |name: &str| Job {
        token: stated(&[]),
        ..job(name)
    };
    let unsaid = |jobs: &[Job]| {
        judged(Workflow {
            token: TokenRights::NotSaid,
            ..workflow(&[PULL], jobs)
        })
        .0
    };

    assert_eq!(
        unsaid(&[job("test"), reads("lint")]),
        vec![at(None, Warning::TokenNotSaid)]
    );
    assert_eq!(unsaid(&[reads("test"), reads("lint")]), Vec::new());
    assert_eq!(
        judged(workflow(&[PULL], &[job("test"), job("lint")])).0,
        Vec::new()
    );
}

/// A secret is within an agent's branch's reach where a job is given it and names no environment, and where a job names one, what is said is that the environment's rules were not read.
///
/// Scenario: a workflow that a pull request starts, whose job is given two secrets by name, one by a name that is worked out, every secret, and every secret to hand on, all with no environment; the same in the environment `production`; the same in one that is worked out; and a job that names `production` and is given none.
///
/// Expected behavior:
/// - with no environment, one warning at the job holds all of them;
/// - in an environment, the warning is that its rules were not read, with its name where it is known, and never that the branch reaches the secrets;
/// - a job that is given no secret is warned of nothing.
#[test]
fn a_secret_is_reached_where_no_environment_is_named() {
    let mut all = secrets(&["DEPLOY_KEY", "SIGNING_KEY"]);
    all.extend([Secret::WorkedOut, Secret::Every, Secret::HandedOn]);
    let production = EnvironmentName::read("production");
    let warned = |environment: JobEnvironment, secrets: &BTreeSet<Secret>| {
        let deploy = Job {
            environment,
            secrets: secrets.clone(),
            ..job("deploy")
        };
        judged(workflow(&[PULL], &[deploy])).0
    };
    let unread = |environment: Option<EnvironmentName>| {
        let secrets = all.clone();
        vec![at(
            Some("deploy"),
            Warning::EnvironmentNotRead {
                environment,
                secrets,
            },
        )]
    };
    let named = || JobEnvironment::Named(production.clone().unwrap());

    assert_eq!(
        warned(JobEnvironment::NotSaid, &all),
        vec![at(Some("deploy"), Warning::SecretReached(all.clone()))]
    );
    assert_eq!(warned(named(), &all), unread(production.clone()));
    assert_eq!(warned(JobEnvironment::WorkedOut, &all), unread(None));
    assert_eq!(warned(named(), &BTreeSet::new()), Vec::new());
}

/// The token of a run is no secret of the repository, in any case of letters, and a secret is one whatever case names it.
///
/// Scenario: the names `GITHUB_TOKEN` and `github_token`; `deploy_key` and `DEPLOY_KEY`; and names of no secret's form: an empty one, one that opens with a digit, and one with a hyphen.
///
/// Expected behavior:
/// - neither spelling of the run's token is read as a secret;
/// - both spellings of the other are the one secret, `DEPLOY_KEY`;
/// - a name of another form is none.
#[test]
fn the_token_of_a_run_is_no_secret() {
    for name in ["GITHUB_TOKEN", "github_token", "", "9_LIVES", "DEPLOY-KEY"] {
        assert_eq!(SecretName::read(name), None, "{name}");
    }
    let small = SecretName::read("deploy_key").unwrap();
    assert_eq!(small.as_str(), "DEPLOY_KEY");
    assert_eq!(SecretName::read("DEPLOY_KEY"), Some(small));
}

/// A job's name and a right's are of the form that the forge states, so that a sentence that quotes one holds nothing else.
///
/// Scenario: the job's names `_test-1` and `Test`, and an empty one, one that opens with a digit, and one with a backtick; and the rights `id-token`, and an empty one, one in capitals and one with a space.
///
/// Expected behavior:
/// - each of the first two and the first right are read as they are written;
/// - none of the others is read.
#[test]
fn a_name_of_another_form_is_not_read() {
    for name in ["_test-1", "Test"] {
        assert_eq!(job_name(name).as_str(), name);
    }
    for name in ["", "1test", "te`st"] {
        assert_eq!(JobName::read(name), None, "{name}");
    }
    assert_eq!(RightName::read("id-token").unwrap().as_str(), "id-token");
    for name in ["", "Contents", "id token"] {
        assert_eq!(RightName::read(name), None, "{name}");
    }
}

/// Branches that a workflow names in a way that cannot be judged are said wherever something hangs on them, and are never taken for a filter that keeps the branch out.
///
/// Scenario: a workflow whose job reads a secret, started by a push to branches that did not read; the same with a timer starting it too, before the push and after it; the same with a pull request in the timer's place; and the same push starting a workflow with nothing to warn of.
///
/// Expected behavior:
/// - the first gives no warning, and says that whether a branch starts it was not judged;
/// - with the timer, whichever comes first, it is answered the same;
/// - with the pull request, whichever comes first, the secret is warned of and nothing is left unjudged;
/// - where nothing hangs on it, nothing is said.
#[test]
fn branches_that_cannot_be_judged_are_said_where_a_warning_hangs_on_them() {
    let reading = [Job {
        secrets: secrets(&["DEPLOY_KEY"]),
        ..job("deploy")
    }];
    let unread = push(BranchFilter::Unread);
    let reached = at(
        Some("deploy"),
        Warning::SecretReached(secrets(&["DEPLOY_KEY"])),
    );

    for starts in [
        vec![unread.clone()],
        vec![Start::Other, unread.clone()],
        vec![unread.clone(), Start::Other],
    ] {
        assert_eq!(
            judged(workflow(&starts, &reading)),
            (Vec::new(), vec![unjudged(Unjudged::Branches)]),
            "{starts:?}"
        );
    }
    for starts in [[PULL, unread.clone()], [unread.clone(), PULL]] {
        assert_eq!(
            judged(workflow(&starts, &reading)),
            (vec![reached.clone()], Vec::new()),
            "{starts:?}"
        );
    }
    assert_eq!(
        judged(workflow(&[unread], &[job("test")])),
        (Vec::new(), Vec::new())
    );
}

/// A workflow that a branch starts only by changing some files is warned of all the same, and it is said that which files those are was not judged.
///
/// Scenario: a workflow whose job reads a secret, started by a push to any branch and by a pull request, each narrowed by files; by each of these alone; by the one narrowed and the other not, either way round; by a push narrowed by files beside a push to `main` alone; and by a push to `main` alone that is narrowed by files; and the first two again, with nothing to warn of.
///
/// Expected behavior:
/// - where each start that the branch sets off is narrowed, the secret is warned of, and the files are said as not judged, once;
/// - where one is not, the secret is warned of and nothing is left unjudged;
/// - where the branch sets off none, or there is nothing to warn of, nothing is said.
#[test]
fn files_that_narrow_every_start_are_said_beside_the_warnings() {
    use FileFilter::Narrowed;
    let reading = [Job {
        secrets: secrets(&["DEPLOY_KEY"]),
        ..job("deploy")
    }];
    let reached = at(
        Some("deploy"),
        Warning::SecretReached(secrets(&["DEPLOY_KEY"])),
    );
    let pushed = Start::Push(BranchFilter::Every, Narrowed);
    let pulled = Start::Pull(Narrowed);
    let both = [pushed.clone(), pulled.clone()];
    let main = BranchPattern::read("main").unwrap();

    for starts in [
        both.to_vec(),
        vec![pushed.clone()],
        vec![pulled.clone()],
        vec![pushed.clone(), to_main()],
    ] {
        assert_eq!(
            judged(workflow(&starts, &reading)),
            (vec![reached.clone()], vec![unjudged(Unjudged::Files)]),
            "{starts:?}"
        );
    }
    for starts in [[pushed, PULL], [push(BranchFilter::Every), pulled]] {
        assert_eq!(
            judged(workflow(&starts, &reading)),
            (vec![reached.clone()], Vec::new()),
            "{starts:?}"
        );
    }
    let elsewhere = Start::Push(BranchFilter::Only(vec![main]), Narrowed);
    assert_eq!(
        judged(workflow(&[elsewhere], &reading)),
        (Vec::new(), Vec::new())
    );
    assert_eq!(
        judged(workflow(&both, &[job("test")])),
        (Vec::new(), Vec::new())
    );
}

/// A job that calls another workflow is said as not judged for what that one does, wherever a branch or an outsider may start it.
///
/// Scenario: a workflow with two jobs, one of which calls another workflow, started by a pull request, by an outsider's issue, by a push to branches that did not read, and by a push to `main` alone.
///
/// Expected behavior:
/// - by each of the first three, the job that calls is said, and the other is not;
/// - by the last, nothing is.
#[test]
fn what_a_called_workflow_does_is_said_as_not_judged() {
    let jobs = [
        Job {
            calls: true,
            ..job("release")
        },
        job("test"),
    ];
    let called = unjudged(Unjudged::Called(job_name("release")));

    for start in [
        PULL,
        Start::Outsiders(OutsiderStart::Issue),
        push(BranchFilter::Unread),
    ] {
        let (_, not_judged) = judged(workflow(std::slice::from_ref(&start), &jobs));
        assert_eq!(not_judged, vec![called.clone()], "{start:?}");
    }
    assert_eq!(
        judged(workflow(&[to_main()], &jobs)),
        (Vec::new(), Vec::new())
    );
}
