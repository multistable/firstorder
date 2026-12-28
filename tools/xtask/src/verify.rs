// SPDX-License-Identifier: Apache-2.0
//! Runs the members' checks, and says what they found.
//!
//! A whole run runs every member's checks and the repository's, once; `--member` runs one member's, and `--repository` the repository's alone; `--fast` leaves out the checks that run tests, and `--tests` runs them alone. Only a whole run says which entry of `known.toml` covers less than it says.
//!
//! A run given crates (`--crates`) runs their tests alone ([`narrowed`]): nextest builds the workspace's tests as ever, and runs those of the crates given, by a filter for each, joined to the filter that the check has, and passes where they hold no test; a run given no crate is refused where a member that it checks runs nextest, so that a list of crates lost on its way never passes as a run. The build stays the workspace's, since cargo unifies the features of the dependencies over the crates that it is asked for, and a build of fewer would build again the dependencies that a build of the workspace kept. Every other check runs as it is, and so does one of nextest whose own filter names its package ([`narrows`]). The names are read against the workspace first, and a name of no crate of it is refused. The members run at once, and the commands of a member one after another, in the order of `members.toml`. Findings go to standard output. Standard error holds what else a person wants to know: what each command came to, each tool that failed, the server that tests took, and the sum.
//!
//! A run whose tests need a Postgres starts one beside the checks ([`postgres`]). A check that asks for a variable is left out where the caller has not set it to `yes` ([`unasked`]), and a note names it, so that it never passes in silence; such a run is not a whole one, whatever else it ran.

mod postgres;

use std::collections::BTreeSet;
use std::ffi::OsStr;
use std::io::{self, Write};
use std::path::{Component, Path, PathBuf};
use std::time::Instant;

use crate::UNJUDGED;
use crate::asked::Verify;
use crate::checks::workspace;
use crate::finding::{Failure, Finding, Form, sentence};
use crate::known::{self, Run};
use crate::members::{self, Check, Kind, Member};
use crate::pins;
use crate::registry;
use crate::reports::Report;
use crate::reports::Told;
use crate::tool::{self, Printed, Ran};

/// The program of nextest's run, as `members.toml` names it.
const NEXTEST: &str = "cargo-nextest";

/// The one value by which a caller asks for a check, in the variable that the check's `asks` names.
const YES: &str = "yes";

/// How many findings are printed in words.
const SHOWN: usize = 50;

/// The file that holds every finding of the last run, each as a JSON line, from the root.
const FINDINGS: &str = "target/xtask/findings.jsonl";

/// What one command came to.
struct Ended {
    /// Its member and its own name, such as `crates/clippy`.
    name: String,
    /// How many seconds it took.
    took: f64,
    /// What it found, and why it could not judge all, where it could not: a command can do both.
    judged: (Vec<Finding>, Option<Failure>),
}

/// Runs the checks that are asked for, writes what they found, and returns the exit: 2 for any tool that failed, else 1 for any finding, else 0.
pub(crate) fn run(asked: &Verify, out: &mut impl Write, err: &mut impl Write) -> io::Result<u8> {
    let (mut members, chosen, root) = match read(asked) {
        Ok(Ok(read)) => read,
        Ok(Err(refused)) => {
            return writeln!(err, "xtask: {}", sentence(&refused)).map(|()| UNJUDGED);
        }
        Err(failure) => return writeln!(err, "{}", failure.print(asked.form)).map(|()| UNJUDGED),
    };
    let unasked = unasked(&mut members, asked);
    for left_out in &unasked {
        writeln!(err, "note: {left_out}")?;
    }
    // A member that owes none of these checks is not said to have been checked.
    members.retain(|(_, of)| !owed(of, asked, chosen.as_ref()).is_empty());
    if members.is_empty() {
        let why = "nothing was checked: `members.toml` lists no check of what was asked for, or `--fast` or a variable that is not `yes` leaves it out";
        return writeln!(err, "xtask: {}", sentence(why)).map(|()| UNJUDGED);
    }
    let names: Vec<&str> = members.iter().map(|(name, _)| name.as_str()).collect();
    let path = match tool::end_with_this().and_then(|()| pins::path(&root, &names)) {
        Ok(path) => path,
        Err(failure) => return writeln!(err, "{}", failure.print(asked.form)).map(|()| UNJUDGED),
    };
    // Read before any command runs. Rust's tests build the tool again, and Linux no longer says where a running program came from once another file stands in its place.
    let own = std::env::current_exe().unwrap_or_else(|_| "xtask".into());
    let testing = testing(&members, asked);
    let ((ended, (server, removal)), took) = timed(|| {
        let starting = postgres::Starting::new((&root, &path), &testing);
        let run = |(name, of): &(String, Member)| {
            let checks = owed(of, asked, chosen.as_ref());
            commands((&root, &path, &own), name, &checks, &starting)
        };
        let ended = tool::at_once(&members, run).into_iter().flatten();
        (ended.collect::<Vec<_>>(), starting.ended((&root, &path)))
    });
    let commands = ended.len();
    let (mut findings, mut failures) = noted(ended, err)?;
    if let Some(server) = server {
        writeln!(err, "note: {server}")?;
    }
    failures.extend(removal);
    // The checks that a server that could not be had keeps from running fail as one tool.
    let mut seen = BTreeSet::new();
    failures.retain(|failure| seen.insert(failure.print(Form::Text)));
    let all = !asked.fast && !asked.tests && asked.crates.is_none() && unasked.is_empty();
    let whole = all && asked.member.is_none() && !asked.repository && failures.is_empty();
    let run = if whole { Run::Whole } else { Run::Part };
    if let Err(failure) = known::settle(&root, &mut findings, run) {
        failures.push(failure);
    }
    // Of the checks that meet one fault, the first in the file's order says what to do.
    findings.sort_by(|a, b| a.fault().cmp(&b.fault()));
    findings.dedup_by(|b, a| a.fault() == b.fault());
    let all = findings.len();
    if let Err(error) = keep(&root, &findings) {
        writeln!(err, "note: `{FINDINGS}` cannot be written: {error}")?;
    }
    if asked.form == Form::Text {
        findings.truncate(SHOWN);
    }
    for finding in &findings {
        writeln!(out, "{}", finding.print(asked.form)?)?;
    }
    if let more @ 1.. = all - findings.len() {
        writeln!(err, "note: {more} more; `--format json` prints every one")?;
    }
    for failure in &failures {
        writeln!(err, "{}", failure.print(asked.form))?;
    }
    let found = count(all, "finding");
    let failed = count(failures.len(), "failed tool");
    let commands = count(commands, "command");
    let (of, kinds) = (names.join(", "), if asked.fast { FAST } else { "checks" });
    writeln!(
        err,
        "verify: {found} and {failed} in {commands}, the {kinds} of {of}, {took:.1} s"
    )?;
    // A tool that failed leaves its checks unjudged, whatever the others found.
    Ok(match (findings.is_empty(), failures.is_empty()) {
        (_, false) => UNJUDGED,
        (false, true) => 1,
        (true, true) => 0,
    })
}

/// What the summary line of a run with `--fast` says that it ran: the checks that run no test, since a lint is the workspace's own alone.
const FAST: &str = "checks that run no test,";

/// Says on `err` what each command came to, and returns its findings and its failures. A fault is counted once, at the first command that meets it, so that the counts add up to the lines printed.
fn noted(ended: Vec<Ended>, err: &mut impl Write) -> io::Result<(Vec<Finding>, Vec<Failure>)> {
    let (mut findings, mut failures) = (Vec::new(), Vec::new());
    let mut seen = BTreeSet::new();
    for Ended { name, took, judged } in ended {
        let (found, failed) = judged;
        let (own, met): (Vec<Finding>, Vec<Finding>) = found.into_iter().partition(|one| {
            seen.insert((
                one.path.clone(),
                one.line,
                one.rule.clone(),
                one.message.clone(),
            ))
        });
        let others = match met.len() {
            0 => String::new(),
            many => format!(
                ", and {} that it met once more or that a check above meets",
                count(many, "other")
            ),
        };
        let came_to = match (&failed, own.is_empty() && met.is_empty()) {
            (Some(_), true) => "a failed tool".to_owned(),
            (Some(_), false) => {
                format!("{}{others}, and a failed tool", count(own.len(), "finding"))
            }
            (None, _) => format!("{}{others}", count(own.len(), "finding")),
        };
        // A tool can name one fault, and stop at another that no reader knows.
        let more = if own.is_empty() {
            String::new()
        } else {
            format!("; `{}` may hold more", tool::log(&name))
        };
        writeln!(err, "note: {name}: {came_to}, {took:.1} s{more}")?;
        findings.extend(own);
        failures.extend(failed);
    }
    Ok((findings, failures))
}

/// What a run is made of: the groups of checks that it was asked for, the crates whose tests it was given, where it was, and the repository's root.
type Read = (Vec<(String, Member)>, Option<Chosen>, PathBuf);

/// Returns what the run that `asked` asks for is made of, or why its words name nothing here; or the failure of a `members.toml` that cannot be read or is not of its form.
fn read(asked: &Verify) -> Result<Result<Read, String>, Failure> {
    let root = match members::root() {
        Ok(root) => root,
        Err(why) => return Ok(Err(why)),
    };
    let members = match chosen(&root, asked)? {
        Ok(members) => members,
        Err(why) => return Ok(Err(why)),
    };
    let crates = asked.crates.as_deref();
    let crates = crates.map(|names| Chosen::of(&root, names, &members));
    Ok(crates.transpose().map(|crates| (members, crates, root)))
}

/// Returns the groups of checks that `asked` names: one member's; the repository's; or every member's and the repository's. Where it names a member that is none, it returns why it is refused.
fn chosen(root: &Path, asked: &Verify) -> Result<Result<Vec<(String, Member)>, String>, Failure> {
    let mut members = if asked.repository {
        Vec::new()
    } else {
        members::all(root)?
    };
    let Some(one) = asked.member.as_deref() else {
        members.extend(members::repository(root)?);
        return Ok(Ok(members));
    };
    let names: Vec<String> = members
        .iter()
        .map(|(name, _)| format!("`{name}`"))
        .collect();
    members.retain(|(name, _)| name == one);
    Ok(if members.is_empty() {
        let names = names.join(", ");
        Err(format!("`{one}` is no member: the members are {names}"))
    } else {
        Ok(members)
    })
}

/// Writes every finding as a JSON line, again at each run, so that what a rule catches can be counted.
fn keep(root: &Path, findings: &[Finding]) -> io::Result<()> {
    let mut lines = String::new();
    for finding in findings {
        lines += &(finding.print(Form::Json)? + "\n");
    }
    std::fs::create_dir_all(root.join("target/xtask"))?;
    std::fs::write(root.join(FINDINGS), lines)
}

/// The crates whose tests a run is given, by their packages' names, read against the workspace.
struct Chosen(Vec<String>);

impl Chosen {
    /// Returns the crates `names` for a run of `members`, or why they cannot be read: the workspace cannot be listed, or has no crate of a name, or they are none where a member runs nextest ([`Self::none_for`]).
    fn of(root: &Path, names: &[String], members: &[(String, Member)]) -> Result<Self, String> {
        let crates = workspace::crates(root).map_err(|failure| failure.print(Form::Text))?;
        if let Some(stray) = names
            .iter()
            .find(|name| crates.iter().all(|one| one.name != **name))
        {
            return Err(format!(
                "`--crates` names `{stray}`, which is no crate of the workspace"
            ));
        }
        let chosen = Self(names.to_vec());
        match chosen.none_for(members) {
            Some(refused) => Err(refused),
            None => Ok(chosen),
        }
    }

    /// Returns why these crates are refused to `members`, where they are none and a member runs nextest's tests, which would then run none: a list of crates that was lost on its way must not pass as a run.
    fn none_for(&self, members: &[(String, Member)]) -> Option<String> {
        if !self.0.is_empty() {
            return None;
        }
        let nextest = |check: &Check| check.kind == Kind::Test && narrows(&check.run);
        let mut running = members
            .iter()
            .filter(|(_, of)| of.check.iter().any(|(_, check)| nextest(check)));
        let (name, _) = running.next()?;
        Some(format!(
            "`--crates` names no crate, so the tests of `{name}`, which nextest runs, would run none: name each crate whose tests are owed, as `ci plan` prints them, or `*` for every crate's"
        ))
    }
}

/// Returns whether `asked` takes the checks of the kind `kind`.
fn takes(asked: &Verify, kind: Kind) -> bool {
    match kind {
        Kind::Lint => !asked.tests,
        Kind::Test => !asked.fast,
    }
}

/// Takes out of `members` each check that asks for a variable which is not [`YES`], and returns what to say of each that the run would otherwise have run.
fn unasked(members: &mut [(String, Member)], asked: &Verify) -> Vec<String> {
    let mut left_out = Vec::new();
    for (member, of) in members {
        of.check.retain(|(own, check)| {
            let unasked = |asks: &&String| std::env::var_os(asks).is_none_or(|set| set != YES);
            let Some(asks) = check.asks.as_ref().filter(unasked) else {
                return true;
            };
            if takes(asked, check.kind) {
                left_out.push(format!(
                    "`{member}/{own}` did not run: it asks for `{asks}={YES}`, any other value is as unset, and `members.toml` says why; set it so to run the check"
                ));
            }
            false
        });
    }
    left_out
}

/// Returns the names of `members` that `asked` takes a check of the kind that runs tests of.
fn testing(members: &[(String, Member)], asked: &Verify) -> Vec<String> {
    let tests = |check: &Check| check.kind == Kind::Test && takes(asked, check.kind);
    let testing = members.iter();
    let testing = testing.filter(|(_, of)| of.check.iter().any(|(_, check)| tests(check)));
    testing.map(|(name, _)| name.clone()).collect()
}

/// Returns the checks of a member that are asked for, each with its words as this run runs them.
fn owed<'a>(
    of: &'a Member,
    asked: &Verify,
    chosen: Option<&Chosen>,
) -> Vec<(&'a str, &'a Check, String)> {
    let checks = of
        .check
        .iter()
        .filter(|(_, check)| takes(asked, check.kind));
    let worded = checks.map(|(name, check)| {
        let run = match (check.kind, chosen) {
            (Kind::Test, Some(chosen)) => narrowed(&check.run, chosen),
            (Kind::Test | Kind::Lint, _) => check.run.clone(),
        };
        (name.as_str(), check, run)
    });
    worded.collect()
}

/// Returns the words of the test check `run` for the crates `chosen` alone, which are never none where nextest runs ([`Chosen::none_for`]). Nextest's run takes a filter of each crate's tests, `-E package(=<crate>)`, joined to the filter of its own where it has one, since nextest runs a test that any one of its filters takes; and builds what it built; it passes where the crates hold no test, since each is a crate of the workspace, and a crate that holds none has none to fail. Another check runs as it is.
fn narrowed(run: &str, chosen: &Chosen) -> String {
    if !narrows(run) {
        return run.to_owned();
    }
    let own = filter(run);
    let run = own.map_or_else(
        || run.to_owned(),
        |own| run.replace(&format!(" -E {own}"), ""),
    );
    let and = own.map_or_else(String::new, |own| format!("&{own}"));
    let filters = chosen
        .0
        .iter()
        .map(|name| format!("-E package(={name}){and}"));
    format!(
        "{run} --no-tests=pass {}",
        filters.collect::<Vec<_>>().join(" ")
    )
}

/// Returns whether a run given crates runs the test check `run` for them alone: it is nextest's, and its own filter names no package that its tests are of, as `package(=xtask)&…` does.
fn narrows(run: &str) -> bool {
    let of_a_package = filter(run).is_some_and(|own| own.starts_with("package("));
    run.split_whitespace().next() == Some(NEXTEST) && !of_a_package
}

/// Returns the filter that the words of `run` give nextest, where they give one.
pub(crate) fn filter(run: &str) -> Option<&str> {
    let mut words = run.split_whitespace();
    words.by_ref().find(|word| *word == "-E")?;
    words.next()
}

/// Runs the commands `checks` of the member `member`, and returns what each came to. A test check takes the server that `starting` gives it, once that answers.
fn commands(
    place: (&Path, &OsStr, &Path),
    member: &str,
    checks: &[(&str, &Check, String)],
    starting: &postgres::Starting,
) -> Vec<Ended> {
    let mut all = Vec::new();
    for (own, check, run) in checks {
        let name = format!("{member}/{own}");
        let (judged, took) = timed(|| {
            let given = match check.kind {
                Kind::Test => starting.given(member),
                Kind::Lint => Ok(Vec::new()),
            };
            let hidden = starting.hidden();
            let ran = given.and_then(|given| {
                tool::run_with(place, &name, (run, &given, &hidden), check.limit)
            });
            let printed = match ran {
                Err(failure) => return (Vec::new(), Some(failure)),
                Ok(Ran::Content) => return (Vec::new(), None),
                Ok(Ran::Printed(printed)) => printed,
                Ok(Ran::Stopped(limit, last)) => {
                    let found = stopped((member, own), run, (limit, &last));
                    return (vec![found], None);
                }
            };
            let told = check.report.read(place.0, &printed).into_iter();
            let found: Vec<Finding> = told
                .map(|told| finding(place.0, (member, own), check, told))
                .collect();
            let failed = unjudged(check, &printed, &found);
            (found, failed)
        });
        all.push(Ended { name, took, judged });
    }
    all
}

/// Returns why a command that printed could not judge all: where it found nothing (`found`), that it named no fault that can be read; and where this tool's own command ends in 2, which says that a tool failed beside its findings, the failure that it printed.
fn unjudged(check: &Check, printed: &Printed, found: &[Finding]) -> Option<Failure> {
    let ours = match check.report {
        Report::Own => true,
        Report::AstGrep
        | Report::Cargo
        | Report::CargoDeny
        | Report::Files
        | Report::Github
        | Report::Helm
        | Report::Kubeconform
        | Report::Pnpm
        | Report::Tsc
        | Report::Zizmor => false,
    };
    let own = ours && printed.code == Some(i32::from(UNJUDGED));
    if !own {
        return found.is_empty().then(|| printed.unread.clone());
    }
    let said = printed.stderr.lines().rev().find_map(Failure::said);
    Some(said.unwrap_or_else(|| printed.unread.clone()))
}

/// Returns the finding of a check that ran for its `limit` and was stopped, with the `last` lines that it printed.
fn stopped((member, name): (&str, &str), run: &str, (limit, last): (u64, &str)) -> Finding {
    let log = tool::log(&format!("{member}/{name}"));
    Finding {
        path: member.to_owned(),
        line: 1,
        rule: "limit".to_owned(),
        message: format!(
            "`{run}` ran for its limit of {limit} s, and was stopped. The last lines that it printed: {last}."
        ),
        fix: format!(
            "Read `{log}` for what waits without end, and correct it; raise the check's `limit` in `members.toml` only where it needs more time."
        ),
    }
}

/// Returns the finding of what a tool said: its place from the root, and the member's folder and the check's fix where the tool names none.
fn finding(root: &Path, (member, name): (&str, &str), check: &Check, told: Told) -> Finding {
    let (path, line) = match told.place {
        Some((path, line)) => (placed(root, check.at.as_deref(), &path), line.max(1)),
        None if member == members::REPOSITORY => (".".to_owned(), 1),
        None => (member.to_owned(), 1),
    };
    let rule = told.rule.unwrap_or_else(|| match check.kind {
        Kind::Lint => name.to_owned(),
        Kind::Test => "test".to_owned(),
    });
    let code = rule.split_once('/').map_or(&*rule, |(_, code)| code);
    let fix = told
        .fix
        .unwrap_or_else(|| check.fix.replace("{code}", code));
    // A finding that a rule of ours shows speaks in that rule's words, and the tool's stand beside them.
    let ours = registry::rules()
        .ok()
        .into_iter()
        .flatten()
        .find(|(_, entry)| entry.shows(&rule));
    let (message, fix) = match ours {
        Some((id, entry)) => (
            format!("{id}, which `{rule}` holds: {}", sentence(&told.message)),
            format!("{} `{rule}` says: {}", sentence(&entry.fix), sentence(&fix)),
        ),
        None => (told.message, fix),
    };
    let (message, fix) = (sentence(&message), sentence(&fix));
    Finding {
        path,
        line,
        rule,
        message,
        fix,
    }
}

/// Returns the path that a tool printed as it stands from the root. The tool gives it whole, or from the folder `at` of the root, or else from the root.
fn placed(root: &Path, at: Option<&str>, printed: &str) -> String {
    let from = at.map_or_else(|| root.to_path_buf(), |at| root.join(at));
    let mut whole = PathBuf::new();
    for part in from.join(printed).components() {
        if part == Component::ParentDir {
            whole.pop();
        } else {
            whole.push(part);
        }
    }
    let from_root = whole.strip_prefix(root).unwrap_or(&whole);
    from_root.to_string_lossy().replace('\\', "/")
}

/// Returns a number of things, in words.
fn count(number: usize, thing: &str) -> String {
    match number {
        0 => format!("no {thing}"),
        1 => format!("1 {thing}"),
        _ => format!("{number} {thing}s"),
    }
}

/// Does `work`, and returns how many seconds it took.
#[expect(
    clippy::disallowed_methods,
    reason = "the time is shown, and decides nothing"
)]
fn timed<T>(work: impl FnOnce() -> T) -> (T, f64) {
    let start = Instant::now();
    let done = work();
    (done, start.elapsed().as_secs_f64())
}

#[cfg(test)]
mod tests;
