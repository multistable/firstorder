// SPDX-License-Identifier: Apache-2.0
//! `cargo xtask land <number>`: merges a pull request by squash at the one commit that it judged, or refuses with the move that clears each refusal.
//!
//! It is run from `main` as GitHub has it, so that the `land` that judges is `main`'s and never the change's own. It then holds the pull request to each of these, and says every one that fails:
//!
//! - it is open, against `main`, opened by an owner or a member of the repository or by Dependabot, and no draft;
//! - its description fills each section of `.github/pull_request_template.md`;
//! - a record names its head: a comment by an owner or a member, never edited, whose first line is `Accepted at` and the head's full id; two such for a change to a held path;
//! - a change that Dependabot opens on a held path is approved on its head by an owner or a member;
//! - `ci-ok` passed on its head, in the run that started last;
//! - it is not behind `main`, and no review thread is open.
//!
//! The merge's message is the title, and the trailers that the commits say: `Test-Change`, `Known-Finding` and `Co-Authored-By`. It merges through the rules of `main`, never past them. `--check` stops before the merge. All that it reads of the pull request is GitHub's, through `gh` ([`github`]), and never the checkout's.

mod github;

use std::io::{self, Write};
use std::path::Path;

use crate::finding::{Failure, Finding, Form};
use crate::{hook, members, tool};

use self::github::{Pull, Said, gh, list, read};

/// The rule of every refusal.
const RULE: &str = "LAND-001";

/// The page that says how a change is made, where each refusal points.
const STEPS: &str = "CONTRIBUTING.md";

/// The template whose sections a description fills.
const TEMPLATE: &str = ".github/pull_request_template.md";

/// The account of Dependabot.
const DEPENDABOT: &str = "dependabot[bot]";

/// How an account that may open, accept and approve a change stands to the repository.
const OURS: [&str; 2] = ["OWNER", "MEMBER"];

/// The trailers of the commits that the merge's message carries.
const CARRIED: [&str; 5] = [
    "Test-Change:",
    "Known-Finding:",
    "Co-Authored-By:",
    "Signed-off-by:",
    "Assisted-by:",
];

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
    if let Some(refused) = checkout(root)? {
        return Ok(Err(vec![refused]));
    }
    let number = asked.number;
    let pull: Pull = read(root, &format!("repos/{{owner}}/{{repo}}/pulls/{number}"))?;
    let files: Vec<serde_json::Value> = list(
        root,
        &format!("repos/{{owner}}/{{repo}}/pulls/{number}/files"),
    )?;
    let judging =
        hook::held(root).map_err(|why| Failure::new("xtask", &why, "mend it on `main`"))?;
    let within = |file: &str, path: &str| file == path || file.starts_with(&format!("{path}/"));
    let names = files
        .iter()
        .filter_map(|file| file.get("filename")?.as_str());
    let touches = names
        .into_iter()
        .any(|file| judging.iter().any(|path| within(file, path)));
    let mut refused = whose(root, &pull, number);
    let reach = if touches { Reach::Held } else { Reach::Other };
    refused.extend(accepted(root, &pull, number, reach)?);
    refused.extend(current(root, number, &pull.head.sha)?);
    if !refused.is_empty() {
        return Ok(Err(refused));
    }
    let head = &pull.head.sha;
    if asked.check {
        return Ok(Ok(format!("land: #{number} would merge at `{head}`.")));
    }
    let message = carried(root, number)?;
    let title = format!("commit_title={} (#{number})", pull.title);
    let path = format!("repos/{{owner}}/{{repo}}/pulls/{number}/merge");
    let (sha, message) = (format!("sha={head}"), format!("commit_message={message}"));
    let words = [
        "api",
        "-X",
        "PUT",
        &path,
        "-f",
        "merge_method=squash",
        "-f",
        &sha,
        "-f",
        &title,
        "-f",
        &message,
        "--jq",
        ".sha",
    ];
    let merged = gh(root, &words)?;
    Ok(Ok(format!(
        "land: #{number} merged at `{head}` as `{}`.",
        merged.trim()
    )))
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
    let template = std::fs::read_to_string(root.join(TEMPLATE)).unwrap_or_default();
    for section in unfilled(&template, pull.body.as_deref().unwrap_or_default()) {
        let what = format!(
            "The description of #{number} leaves the section `{section}` of the template empty."
        );
        refused.push(refusal(&what, "Say it there, in the description."));
    }
    refused
}

/// Returns a refusal where the head has fewer records than it owes, two for a change that `touches` a held path, and where Dependabot's change to a held path has no code owner's approval of its head.
fn accepted(root: &Path, pull: &Pull, number: u64, reach: Reach) -> Result<Vec<Finding>, Failure> {
    let head = pull.head.sha.as_str();
    let mut refused = Vec::new();
    let comments: Vec<Said> = list(
        root,
        &format!("repos/{{owner}}/{{repo}}/issues/{number}/comments"),
    )?;
    let records = comments.iter().filter(|said| accepts(said, head)).count();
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
        let fix = format!(
            "Read the change at that commit, and post a comment whose first line is `Accepted at {head}`."
        );
        refused.push(refusal(&what, &fix));
    }
    if pull.user.login == DEPENDABOT && reach == Reach::Held {
        let reviews: Vec<Said> = list(
            root,
            &format!("repos/{{owner}}/{{repo}}/pulls/{number}/reviews"),
        )?;
        let approved = |said: &Said| {
            let ours = OURS.contains(&said.author_association.as_str());
            ours && said.state.as_deref() == Some("APPROVED")
                && said.commit_id.as_deref() == Some(head)
        };
        if !reviews.iter().any(approved) {
            let what = format!(
                "#{number}, which Dependabot opened, changes a held path, and no code owner approved its head."
            );
            refused.push(refusal(
                &what,
                "The maintainer approves it on GitHub, on its head.",
            ));
        }
    }
    Ok(refused)
}

/// Returns a refusal where `ci-ok` did not pass on the head in its last run, where the head is behind `main`, and where a review thread is open.
fn current(root: &Path, number: u64, head: &str) -> Result<Vec<Finding>, Failure> {
    let mut refused = Vec::new();
    let runs: serde_json::Value = read(
        root,
        &format!("repos/{{owner}}/{{repo}}/commits/{head}/check-runs?check_name=ci-ok"),
    )?;
    let started = |one: &&serde_json::Value| {
        one.get("started_at")
            .and_then(serde_json::Value::as_str)
            .unwrap_or_default()
            .to_owned()
    };
    let runs = runs.get("check_runs").and_then(serde_json::Value::as_array);
    let ended = runs
        .and_then(|runs| runs.iter().max_by_key(started))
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
    let compared: serde_json::Value = read(
        root,
        &format!("repos/{{owner}}/{{repo}}/compare/main...{head}"),
    )?;
    let behind = compared
        .get("behind_by")
        .and_then(serde_json::Value::as_u64)
        .unwrap_or(u64::MAX);
    if behind > 0 {
        let what = format!("#{number} is {behind} commits behind `main`.");
        refused.push(refusal(
            &what,
            "Merge `main` into the branch, and push: it is never rebased.",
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

/// Returns a refusal where the checkout is not `main` as GitHub has it, clean.
fn checkout(root: &Path) -> Result<Option<Finding>, Failure> {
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
    let fits = branch == "main" && here == main && !dirty;
    Ok((!fits).then(|| refusal(&format!("`land` judges from `main` as GitHub has it, at `{main}`; this checkout is on `{branch}` at `{here}`{}.", if dirty { ", with changes" } else { "" }), "Switch to `main`, pull it, and run `land` from there.")))
}

/// Whether `said` is a record that accepts `head`: by an owner or a member, never edited, its first line `Accepted at` and the head's full id, alone or in a code span.
fn accepts(said: &Said, head: &str) -> bool {
    let ours = OURS.contains(&said.author_association.as_str());
    let unedited = said.created_at == said.updated_at;
    let first = said
        .body
        .as_deref()
        .unwrap_or_default()
        .lines()
        .next()
        .unwrap_or_default();
    let named = first
        .strip_prefix("Accepted at ")
        .and_then(|rest| rest.split_whitespace().next())
        .map(|id| id.trim_matches('`'));
    ours && unedited && named == Some(head)
}

/// Returns each section of `template`, by its heading, that `body` leaves empty or does not hold.
fn unfilled(template: &str, body: &str) -> Vec<String> {
    let headings = template.lines().filter(|line| line.starts_with("## "));
    let filled = |heading: &str| {
        let Some(at) = body.lines().position(|line| line.trim() == heading) else {
            return false;
        };
        let below = body
            .lines()
            .skip(at + 1)
            .take_while(|line| !line.starts_with("## "));
        below
            .map(str::trim)
            .any(|line| !line.is_empty() && !line.starts_with("<!--"))
    };
    headings
        .filter(|heading| !filled(heading))
        .map(|heading| heading.trim_start_matches("## ").to_owned())
        .collect()
}

/// Returns the trailers that the pull request's commits say, each once, in their order.
fn carried(root: &Path, number: u64) -> Result<String, Failure> {
    let commits: Vec<serde_json::Value> = list(
        root,
        &format!("repos/{{owner}}/{{repo}}/pulls/{number}/commits"),
    )?;
    let mut said: Vec<String> = Vec::new();
    for commit in &commits {
        let message = commit
            .pointer("/commit/message")
            .and_then(serde_json::Value::as_str)
            .unwrap_or_default();
        for line in message
            .lines()
            .filter(|line| CARRIED.iter().any(|key| line.starts_with(key)))
        {
            if !said.iter().any(|one| one == line) {
                said.push(line.to_owned());
            }
        }
    }
    Ok(said.join("\n"))
}
