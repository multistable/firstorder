// SPDX-License-Identifier: Apache-2.0
//! `cargo xtask land <number>`: merges a pull request by squash at the one commit that it judged, or refuses with the move that clears each refusal.
//!
//! It is run from `main` as GitHub has it, so that the `land` that judges is `main`'s and never the change's own. It then holds the pull request to each of these, and says every one that fails:
//!
//! - it is open, against `main`, opened by an owner or a member of the repository or by Dependabot, and no draft;
//! - its description fills each section of `.github/pull_request_template.md`;
//! - it is not behind `main`; and, since its records are judged only on a head that holds `main`'s tip, a record counts for its head: a comment by an owner or a member, never edited, whose first line is `Accepted at` and a commit's full id, where that commit is the head, or where git's own merge of it with `main`, with no merge driver, no setting, replaced object or graft of the machine's, the user's or the caller's, and the attributes of `main`'s commit, gives the head's tree, with no conflict ([`git`]); two such for a change to a held path, each counting in either way;
//! - a change that Dependabot opens on a held path is approved on its head by an owner or a member;
//! - the newest check run named `ci-ok` on its head, by GitHub Actions, passed;
//! - no review thread is open;
//! - GitHub's own verdict on it, read last before the merge, is that it merges: `clean`, or `unstable`, where a check that `main` does not require has not passed: `ci-ok`, judged above, answers for the checks of `ci`, and no result of the workflow `semantic` holds a landing. So it merges through the rules of `main`, and never by a leave that the maintainer's account has past them.
//!
//! Each list is read whole, or the run exits 2. The merge names the head that was judged, so that it fails where the head moved, and its author's address: the signed-in account's no-reply one, as GitHub gives it, so that landing publishes no address that the account keeps to itself. The merge's message is the title, and each once, the trailers of the commits that [`words`] carries: those that the checks read, and those that say who wrote a commit. `--check` stops before the merge. All that it reads of the pull request is GitHub's, through `gh` ([`github`]), and never the checkout's: of git it asks only the objects of commits that GitHub named, which their ids fix ([`git`]).
//!
//! The order that judges no record on a head behind `main`, the rule of a record of an earlier commit, and the move of its refusal are from <https://github.com/multistable/kinegraph> at 5c02834e974e5facb296e7e423539c949ee75735, its `tools/xtask/src/land.rs`, by The kinegraph Authors.

mod git;
mod github;
pub(crate) mod remainder;
mod words;

use std::io::{self, Write};
use std::path::Path;

use super::within;
use crate::finding::{Failure, Finding, Form};
use crate::{hook, members, tool};

use self::github::{Pull, Said, list, read, short};
pub(crate) use self::words::full;
use self::words::{carried, recorded, unfilled};

/// The rule of every refusal.
const RULE: &str = "LAND-001";

/// The page that says how a change is made, where each refusal points.
const STEPS: &str = "CONTRIBUTING.md";

/// The template whose sections a description fills.
const TEMPLATE: &str = ".github/pull_request_template.md";

/// The account of Dependabot.
const DEPENDABOT: &str = "dependabot[bot]";

/// How an account that may open, accept and approve a change stands to the repository.
pub(super) const OURS: [&str; 2] = ["OWNER", "MEMBER"];

/// What `land` is asked.
pub(crate) struct Asked {
    /// The pull request's number.
    pub(crate) number: u64,
    /// Whether to stop before the merge.
    pub(crate) check: bool,
}

/// Lands the pull request, and returns the exit: 0 merged, or would be; 1 refused; 2 a tool failed.
pub(crate) fn run(asked: &Asked, out: &mut impl Write, err: &mut impl Write) -> io::Result<u8> {
    let root = members::root()
        .map_err(|why| Failure::new("xtask", &why, "run it in a checkout of the repository"));
    match root.and_then(|root| land(&root, asked)) {
        Ok(Ok(said)) => writeln!(out, "{said}").map(|()| 0),
        Ok(Err(refused)) => {
            for finding in &refused {
                writeln!(out, "{}", finding.print(Form::Text)?)?;
            }
            Ok(1)
        }
        Err(failure) => writeln!(err, "{}", failure.print(Form::Text)).map(|()| 2),
    }
}

/// Returns what was merged, or each refusal.
fn land(root: &Path, asked: &Asked) -> Result<Result<String, Vec<Finding>>, Failure> {
    let main = match checkout(root)? {
        Ok(main) => main,
        Err(refused) => return Ok(Err(vec![refused])),
    };
    let number = asked.number;
    let pull: Pull = read(root, &format!("repos/{{owner}}/{{repo}}/pulls/{number}"))?;
    let files: Vec<serde_json::Value> = list(
        root,
        &format!("repos/{{owner}}/{{repo}}/pulls/{number}/files"),
    )?;
    if files.len() != pull.changed_files {
        return Err(short(
            "the files that it changes",
            files.len(),
            pull.changed_files,
        ));
    }
    let judging = hook::held(root, "mend it on `main`")?;
    // A moved file owes both its places.
    let names = files.iter().flat_map(|file| {
        ["filename", "previous_filename"]
            .into_iter()
            .filter_map(|key| file.get(key)?.as_str())
    });
    let touches = names
        .into_iter()
        .any(|file| judging.iter().any(|path| within(file, path)));
    let mut refused = whose(root, &pull, number);
    let reach = if touches { Reach::Held } else { Reach::Other };
    // A record of an earlier commit is judged against `main`'s tip, so records are judged only on a head that holds it.
    match behind(root, number, &pull.head.sha)? {
        Some(behind) => refused.push(behind),
        None => refused.extend(accepted(root, &pull, &main, number, reach)?),
    }
    refused.extend(approval(root, &pull, number, reach)?);
    refused.extend(current(root, number, &pull.head.sha)?);
    if !refused.is_empty() {
        return Ok(Err(refused));
    }
    if let Some(refused) = verdict(root, number)? {
        return Ok(Err(vec![refused]));
    }
    let head = &pull.head.sha;
    let commits: Vec<serde_json::Value> = list(
        root,
        &format!("repos/{{owner}}/{{repo}}/pulls/{number}/commits"),
    )?;
    if commits.len() != pull.commits {
        return Err(short("its commits", commits.len(), pull.commits));
    }
    if asked.check {
        return Ok(Ok(format!("land: #{number} would merge at `{head}`.")));
    }
    let messages = commits
        .iter()
        .filter_map(|commit| commit.pointer("/commit/message")?.as_str());
    let body = carried(messages);
    let email = github::noreply(root)?;
    let merged = github::merge(
        root,
        &pull,
        &format!("{} (#{number})", pull.title),
        &body,
        &email,
    )?;
    // GitHub's answer may hold no commit, as `null`, though the merge went through.
    let commit = match merged.as_str() {
        "" | "null" => "GitHub's answer names no commit, so its commit was not read".to_owned(),
        merged => format!("as `{merged}`"),
    };
    Ok(Ok(format!("land: #{number} merged at `{head}`, {commit}.")))
}

/// Returns a refusal for each way in which the pull request is not one that lands: closed, against another branch, opened by an account of no owner or member, a draft, or with a section of the template left empty.
fn whose(root: &Path, pull: &Pull, number: u64) -> Vec<Finding> {
    let mut refused = Vec::new();
    let ours = OURS.contains(&pull.author_association.as_str());
    if pull.state != "open" || pull.base.name != "main" {
        let what = format!(
            "#{number} is {}, against `{}`, and lands only open and against `main`.",
            pull.state, pull.base.name
        );
        refused.push(refusal(&what, "Open it against `main`."));
    }
    if !ours && pull.user.login != DEPENDABOT {
        let what = format!(
            "#{number} was opened by `{}`, who is no owner or member of the repository.",
            pull.user.login
        );
        refused.push(refusal(
            &what,
            "Have the maintainer read it, and open it again from the project's own account.",
        ));
    }
    if pull.draft {
        refused.push(refusal(
            &format!("#{number} is a draft."),
            "Mark it ready for review.",
        ));
    }
    // Dependabot's description is its own, and fills no template.
    let template = if pull.user.login == DEPENDABOT {
        String::new()
    } else {
        // A template that cannot be read asks for no section.
        std::fs::read_to_string(root.join(TEMPLATE)).unwrap_or_default()
    };
    for section in unfilled(&template, pull.body.as_deref().unwrap_or_default()) {
        let what = format!(
            "The description of #{number} leaves the section `{section}` of the template empty."
        );
        refused.push(refusal(&what, "Say it there, in the description."));
    }
    refused
}

/// Returns a refusal where the head, which holds `main`'s tip, has fewer records that count for it than it owes, two for a change that `touches` a held path. A record counts where it names the head, or a commit where git's own merge of it with `main`, the checkout's commit, gives the head's tree.
fn accepted(
    root: &Path,
    pull: &Pull,
    main: &str,
    number: u64,
    reach: Reach,
) -> Result<Option<Finding>, Failure> {
    let head = pull.head.sha.as_str();
    let comments: Vec<Said> = list(
        root,
        &format!("repos/{{owner}}/{{repo}}/issues/{number}/comments"),
    )?;
    let mut records = 0;
    let mut earlier = Vec::new();
    for read in comments.iter().filter_map(recorded) {
        if read == head || git::merged_alone(root, main, read, head)? {
            records += 1;
        } else if !earlier.contains(&read) {
            earlier.push(read);
        }
    }
    let owed = if reach == Reach::Held { 2 } else { 1 };
    if records < owed {
        let why = if reach == Reach::Held {
            ", since it changes a held path"
        } else {
            ""
        };
        let what = format!(
            "#{number} has {records} of the {owed} records that its head `{head}` owes{why}."
        );
        let remainders = earlier
            .iter()
            .map(|read| format!("`cargo xtask remainder {read} {head}`"))
            .collect::<Vec<_>>();
        let who = if remainders.is_empty() {
            "A reader".to_owned()
        } else {
            format!(
                "A reader whose record names an earlier commit reads the remainder of the head beside it, as this prints for each: {}. Any other reader",
                remainders.join(", ")
            )
        };
        let fix = format!(
            "Have the change read, and the reader says so in the conversation of the pull request, by `gh pr comment`, in a comment whose first line is `Accepted at {head}`, as `REVIEW.md` says. {who} reads the head whole."
        );
        return Ok(Some(refusal(&what, &fix)));
    }
    Ok(None)
}

/// Returns a refusal where Dependabot's change to a held path has no code owner's approval of its head.
fn approval(
    root: &Path,
    pull: &Pull,
    number: u64,
    reach: Reach,
) -> Result<Option<Finding>, Failure> {
    if pull.user.login != DEPENDABOT || reach != Reach::Held {
        return Ok(None);
    }
    let reviews: Vec<Said> = list(
        root,
        &format!("repos/{{owner}}/{{repo}}/pulls/{number}/reviews"),
    )?;
    let what = format!(
        "#{number}, which Dependabot opened, changes a held path, and no code owner approved its head."
    );
    let fix = "The maintainer approves it on GitHub, on its head.";
    Ok((!approved(&reviews, &pull.head.sha)).then(|| refusal(&what, fix)))
}

/// Whether a reviewer's last review that decides approves `head`: by an owner or a member, on that commit. A review that only comments decides nothing; an approval followed by the same reviewer's request for changes is none.
fn approved(reviews: &[Said], head: &str) -> bool {
    let login = |said: &Said| said.user.as_ref().map(|user| user.login.clone());
    let decides = |said: &&Said| {
        matches!(
            said.state.as_deref(),
            Some("APPROVED" | "CHANGES_REQUESTED" | "DISMISSED")
        )
    };
    let last = |said: &&Said| {
        !reviews
            .iter()
            .filter(decides)
            .skip_while(|one| !std::ptr::eq(*one, *said))
            .skip(1)
            .any(|later| login(later) == login(said))
    };
    reviews.iter().filter(decides).filter(last).any(|said| {
        OURS.contains(&said.author_association.as_str())
            && said.state.as_deref() == Some("APPROVED")
            && said.commit_id.as_deref() == Some(head)
    })
}

/// The tries of GitHub's verdict while it is still `unknown`: each read's round trip to GitHub is the wait, as nothing here sleeps.
const TRIES: usize = 5;

/// Returns a refusal where GitHub, read last before the merge, says that the pull request does not merge now; a verdict still unknown after a few tries fails as a tool that could not judge.
fn verdict(root: &Path, number: u64) -> Result<Option<Finding>, Failure> {
    for _ in 0..TRIES {
        let pull: Pull = read(root, &format!("repos/{{owner}}/{{repo}}/pulls/{number}"))?;
        let fix = match pull.mergeable_state.as_str() {
            "clean" | "unstable" | "has_hooks" => return Ok(None),
            "unknown" => continue,
            "blocked" => {
                "Read what the rules of `main` ask that it lacks, on the pull request's page, and give it."
            }
            "behind" => "Merge `main` into the branch, and push.",
            "dirty" => "Merge `main` into the branch, settle what conflicts, and push.",
            "draft" => "Mark it ready for review.",
            other => {
                return Err(Failure::new(
                    "gh",
                    &format!(
                        "GitHub says that #{number} is `{other}`, which `land` does not know."
                    ),
                    "Ask the maintainer.",
                ));
            }
        };
        let what = format!(
            "GitHub says that #{number} does not merge now: it is `{}`.",
            pull.mergeable_state
        );
        return Ok(Some(refusal(&what, fix)));
    }
    Err(Failure::new(
        "gh",
        &format!("GitHub did not say whether #{number} merges, after {TRIES} tries."),
        "Run `land` again in a minute.",
    ))
}

/// Returns a refusal where `ci-ok` did not pass on the head in its last run, and where a review thread is open.
fn current(root: &Path, number: u64, head: &str) -> Result<Vec<Finding>, Failure> {
    let mut refused = Vec::new();
    let runs: serde_json::Value = read(
        root,
        &format!(
            "repos/{{owner}}/{{repo}}/commits/{head}/check-runs?check_name=ci-ok&per_page=100"
        ),
    )?;
    let all = runs
        .get("total_count")
        .and_then(serde_json::Value::as_u64)
        .unwrap_or_default();
    let started = |one: &&serde_json::Value| {
        one.get("started_at")
            .and_then(serde_json::Value::as_str)
            .unwrap_or_default()
            .to_owned()
    };
    let runs = runs
        .get("check_runs")
        .and_then(serde_json::Value::as_array)
        .cloned()
        .unwrap_or_default();
    if usize::try_from(all).unwrap_or(usize::MAX) != runs.len() {
        return Err(short(
            "the runs of `ci-ok`",
            runs.len(),
            usize::try_from(all).unwrap_or(usize::MAX),
        ));
    }
    // Only the runs of GitHub Actions count, as the rule of `main` counts them.
    let ours = |one: &&serde_json::Value| {
        one.get("name").and_then(serde_json::Value::as_str) == Some("ci-ok")
            && one.pointer("/app/slug").and_then(serde_json::Value::as_str)
                == Some("github-actions")
    };
    let ended = runs
        .iter()
        .filter(ours)
        .max_by_key(started)
        .and_then(|run| run.get("conclusion")?.as_str());
    if ended != Some("success") {
        let how = ended.map_or("it has not ended, or not run".to_owned(), |ended| {
            format!("it ended `{ended}`")
        });
        let what = format!("`ci-ok` did not pass on the head `{head}`: {how}.");
        refused.push(refusal(
            &what,
            "Wait for its run, or read the job that it names, mend it, and push.",
        ));
    }
    let threads = github::open_threads(root, number)?;
    if threads > 0 {
        refused.push(refusal(
            &format!("#{number} has {threads} review threads that are not resolved."),
            "Answer each, and resolve it.",
        ));
    }
    Ok(refused)
}

/// Returns a refusal where the head is behind `main`, as GitHub compares them: its records are judged once it holds `main`'s tip.
fn behind(root: &Path, number: u64, head: &str) -> Result<Option<Finding>, Failure> {
    let compared: serde_json::Value = read(
        root,
        &format!("repos/{{owner}}/{{repo}}/compare/main...{head}"),
    )?;
    let behind = compared
        .get("behind_by")
        .and_then(serde_json::Value::as_u64)
        .ok_or_else(|| {
            Failure::new(
                "gh",
                &format!("GitHub's comparison of `main` and `{head}` says no `behind_by`."),
                "Run `land` again.",
            )
        })?;
    let commits = if behind == 1 { "commit" } else { "commits" };
    let what = format!("#{number} is {behind} {commits} behind `main`.");
    let fix = "Merge `main` into the branch, and push: it is never rebased. Its records are judged once it holds `main`'s tip.";
    Ok((behind > 0).then(|| refusal(&what, fix)))
}

/// Whether a change touches a held path, whose landing owes more.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Reach {
    /// It changes a held path.
    Held,
    /// It changes none.
    Other,
}

/// Returns a refusal of `land`, with the move that clears it.
fn refusal(what: &str, fix: &str) -> Finding {
    Finding {
        path: STEPS.to_owned(),
        line: 1,
        rule: RULE.to_owned(),
        message: what.to_owned(),
        fix: fix.to_owned(),
    }
}

/// Returns `main`'s commit as GitHub has it, or a refusal where the checkout is not that commit, clean.
fn checkout(root: &Path) -> Result<Result<String, Finding>, Failure> {
    let git = |words: &[&str]| {
        tool::git(root, words).map(|said| String::from_utf8_lossy(&said).trim().to_owned())
    };
    let branch = git(&["symbolic-ref", "--short", "HEAD"]).unwrap_or_default();
    let here = git(&["rev-parse", "HEAD"]).unwrap_or_default();
    let dirty = git(&["status", "--porcelain", "--untracked-files=no"])
        .map_or(true, |said| !said.is_empty());
    let main: serde_json::Value = read(root, "repos/{owner}/{repo}/commits/main")?;
    let main = main
        .get("sha")
        .and_then(serde_json::Value::as_str)
        .unwrap_or_default();
    // Git gives the branch `main` to one worktree; another may stand detached at the same commit.
    let fits = (branch == "main" || branch.is_empty()) && here == main && !dirty;
    let on = if branch.is_empty() {
        "detached".to_owned()
    } else {
        format!("on `{branch}`")
    };
    let changes = if dirty { ", with changes" } else { "" };
    let what = format!(
        "`land` judges from `main` as GitHub has it, at `{main}`; this checkout is {on} at `{here}`{changes}."
    );
    let fix = "Run `land` from a clean checkout of that commit: on the branch `main`, pulled; or, in any worktree, detached at it, by `git fetch origin main` and `git switch --detach FETCH_HEAD`.";
    Ok(if fits {
        Ok(main.to_owned())
    } else {
        Err(refusal(&what, fix))
    })
}
