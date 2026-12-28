// SPDX-License-Identifier: Apache-2.0
//! Judges what a checkout needs beside its files, and puts it in place: the pinned tools, git's hook, and the packages that each member's lock names. It names the pinned images, and asks nothing of Docker.

use std::fs::{self, File};
use std::io::{self, Write};
use std::os::unix::fs::{PermissionsExt as _, symlink};
use std::path::Path;
use std::process::Command;

use crate::UNJUDGED;
use crate::asked::Doctor;
use crate::checks::tree;
use crate::finding::{Failure, Finding, Form, sentence};
use crate::pins::{self, FILE, FOLDER, INSTALL, Tool};
use crate::tool::at_once;
use crate::{members, tool};

/// Installs what is asked for, writes what is not as it should be, and returns the exit: 2 for an install that failed, 1 for any finding, else 0.
pub(crate) fn run(asked: Doctor, out: &mut impl Write, err: &mut impl Write) -> io::Result<u8> {
    let root = match members::root() {
        Ok(root) => root,
        Err(refused) => return writeln!(err, "xtask: {}", sentence(&refused)).map(|()| UNJUDGED),
    };
    let tools = pins::tools(&root);
    let installed = tools.and_then(|tools| match asked {
        Doctor::Judge => Ok(tools),
        Doctor::Install => install(&root, &tools)
            .and_then(|()| hooked(&root))
            .and_then(|()| packages(&root))
            .map(|()| tools),
    });
    let tools = match installed {
        Ok(tools) => tools,
        Err(failure) => return writeln!(err, "{}", failure.print(Form::Text)).map(|()| UNJUDGED),
    };
    let found = lacking(&root);
    for finding in &found {
        writeln!(out, "{}", finding.print(Form::Text)?)?;
    }
    let held = tools
        .iter()
        .map(|tool| format!("{} {}", tool.name, tool.version));
    let held = held.collect::<Vec<_>>().join(", ");
    // An image is pulled by the run that starts its container, so it is named here and never looked for.
    // The file was read for the tools just above, and what is wrong with it was said there.
    let images = pins::images(&root).unwrap_or_default();
    let images = images
        .iter()
        .map(|image| format!("{} {}", image.name, image.version));
    let images = images.collect::<Vec<_>>().join(", ");
    let images = if images.is_empty() {
        String::new()
    } else {
        format!(". The pinned images, which `verify` pulls: {images}")
    };
    writeln!(
        err,
        "doctor: {} out of place. The pinned tools: {held}{images}",
        found.len()
    )?;
    Ok(u8::from(!found.is_empty()))
}

/// Returns a finding for each pinned tool that is not in place, and one where git does not run our hook.
pub(crate) fn lacking(root: &Path) -> Vec<Finding> {
    let finding = |path: &str, rule: &str, message: &str, fix: &str| Finding {
        path: path.to_owned(),
        line: 1,
        rule: rule.to_owned(),
        message: sentence(message),
        fix: sentence(fix),
    };
    // Where `tools.toml` cannot be read, `doctor` has said so before it asks this. `hook start`, which asks it too, says nothing of it, since `verify` and `doctor` say the fault.
    let tools = pins::tools(root).unwrap_or_default();
    let absent = tools.iter().filter_map(|tool| tool.absence(root));
    let mut found: Vec<Finding> = absent
        .map(|absence| finding(FILE, "PIN-001", &absence, INSTALL))
        .collect();
    if git(root, &["config", "--get", "core.hooksPath"]).as_deref() != Some(HOOKS) {
        let what = format!("git does not run `{HOOK}` before a push");
        found.push(finding(HOOK, "HOOK-001", &what, INSTALL));
    }
    for path in hookless(root) {
        let what = format!(
            "the worktree `{path}` of the clone has no `{HOOK}`, so a push from it runs no hook"
        );
        found.push(finding(
            HOOK,
            "HOOK-001",
            &what,
            "merge `main` there, or remove the worktree",
        ));
    }
    found
}

/// Points git at our hooks, for every worktree of the clone.
///
/// Git finds the folder from the worktree that pushes, and runs no hook at all in one that has none. So this refuses while a worktree lacks the hook, and while setting it would switch off another that our own does not run.
fn hooked(root: &Path) -> Result<(), Failure> {
    let refused = |what: &str, fix: &str| Err(Failure::new("git", what, fix));
    let set = git(root, &["config", "--get", "core.hooksPath"]);
    match set.as_deref() {
        Some(HOOKS) => return Ok(()),
        Some(other) => {
            let what = format!("`core.hooksPath` names `{other}`, whose hooks would no longer run");
            return refused(
                &what,
                "unset it, where nothing needs them, and install again",
            );
        }
        None => {}
    }
    let folder = git(
        root,
        &["rev-parse", "--path-format=absolute", "--git-common-dir"],
    );
    let Some(folder) = folder else {
        return refused(
            "the checkout is no repository of git's",
            "run it in a clone",
        );
    };
    let hooks = Path::new(&folder).join("hooks");
    let there = |at: &Path| tree::there(at, &at.display().to_string());
    let unread = |error: io::Error| tool::unreadable(&hooks.display().to_string(), &error);
    let gone = [io::ErrorKind::NotFound, io::ErrorKind::NotADirectory];
    // A clone may have no such folder, or a file in its place, which holds no hook. One that cannot be read may hold a hook that git would no longer run.
    let listed = match fs::read_dir(&hooks) {
        Ok(listed) => listed.collect::<Result<Vec<_>, _>>().map_err(unread)?,
        Err(error) if gone.contains(&error.kind()) => Vec::new(),
        Err(error) => return Err(unread(error)),
    };
    let own = there(&hooks.join("pre-push.local"))?.is_some();
    let mut others = Vec::new();
    for file in listed {
        let name = file.file_name().to_string_lossy().into_owned();
        // Git runs a hook that is a file, or a link to one, and can be run: no folder, no dangling link and no other file.
        let runs = there(&file.path())?
            .is_some_and(|data| data.is_file() && data.permissions().mode() & 0o111 != 0);
        let stays =
            name.ends_with(".sample") || name == "pre-push.local" || (own && name == "pre-push");
        if runs && !stays {
            others.push(name);
        }
    }
    others.sort();
    if !others.is_empty() {
        let what = format!(
            "git would no longer run `{}` of `{}`",
            others.join("`, `"),
            hooks.display()
        );
        let fix = "this repository's hooks run one private hook, `pre-push.local`: put what it must run there, take the others away, and install again";
        return refused(&what, fix);
    }
    if let Some(path) = hookless(root).first() {
        let what =
            format!("the worktree `{path}` has no `{HOOK}`, so a push from it would run no hook");
        return refused(
            &what,
            "merge `main` there, or remove the worktree, and install again",
        );
    }
    match git(root, &["config", "core.hooksPath", HOOKS]) {
        Some(_) => Ok(()),
        None => refused(
            "`core.hooksPath` cannot be set",
            "see that the clone's `config` can be written to",
        ),
    }
}

/// Returns each worktree of the clone that has no `HOOK`. One whose folder cannot be read is among them: git, which runs the hook from there, could not read it either.
fn hookless(root: &Path) -> Vec<String> {
    let listed = git(root, &["worktree", "list", "--porcelain"]).unwrap_or_default();
    let trees = listed.split("\n\n").filter(|tree| {
        !tree
            .lines()
            .any(|line| line == "bare" || line.starts_with("prunable"))
    });
    let paths =
        trees.filter_map(|tree| tree.lines().find_map(|line| line.strip_prefix("worktree ")));
    paths
        .filter(|path| !Path::new(path).join(HOOK).is_file())
        .map(str::to_owned)
        .collect()
}

/// Returns what git says at `root`, or nothing where it fails.
fn git(root: &Path, words: &[&str]) -> Option<String> {
    let said = tool::git(root, words).ok()?;
    Some(String::from_utf8_lossy(&said).trim().to_owned())
}

/// The folder of git's hooks, from the root of each worktree.
const HOOKS: &str = "tools/hooks";

/// The one hook of git's that it holds.
const HOOK: &str = "tools/hooks/pre-push";

/// Installs each tool that is not held, all at once. Returns the first failure.
fn install(root: &Path, tools: &[Tool]) -> Result<(), Failure> {
    let put = |tool: &Tool| tool.absence(root).map_or(Ok(()), |_| put(root, tool));
    at_once(tools, put).into_iter().collect()
}

/// The name of a member's check that installs its packages from its lock as it is.
const PACKAGES: &str = "install";

/// Runs each member's check [`PACKAGES`], with the pinned tools first on `PATH`: so the store of packages holds what each lock names, and a check or a test that installs offline finds it there. Returns the first failure.
///
/// Where no member owes that check, it runs nothing, and asks for no tool: a repository without members, or whose `members.toml` cannot be read or is not of its form, has no packages to put in place, and `verify` names what is wrong with the file.
fn packages(root: &Path) -> Result<(), Failure> {
    let listed = members::all(root).unwrap_or_default();
    let installs: Vec<(String, &members::Check)> = listed
        .iter()
        .flat_map(|(member, listed)| {
            let installs = listed.check.iter().filter(|(name, _)| name == PACKAGES);
            installs.map(move |(name, check)| (format!("{member}/{name}"), check))
        })
        .collect();
    if installs.is_empty() {
        return Ok(());
    }
    let path = pins::path(root, &[])?;
    for (named, check) in installs {
        let words: Vec<&str> = check.run.split_whitespace().collect();
        let Some((program, words)) = words.split_first() else {
            continue;
        };
        let mut command = Command::new(program);
        command.args(words).current_dir(root).env("PATH", &path);
        let fix = format!(
            "run `{}` and read what it says, then {INSTALL} again",
            check.run
        );
        said(&named, &mut command, &fix)?;
    }
    Ok(())
}

/// Puts one tool in its place. It works in a folder of this run's own, and each thing that reads as installed comes to its place in one move: so a run that is cut off leaves nothing half done, and two at once do not meet.
fn put(root: &Path, tool: &Tool) -> Result<(), Failure> {
    let (name, folder, bin) = (&tool.name, root.join(FOLDER), pins::bin(root));
    let own = folder.join(format!("new-{name}-{}", std::process::id()));
    let (kept, files, link) = (
        folder.join(&tool.sha256),
        own.join("files"),
        own.join("link"),
    );
    let is_kept = || {
        let is_there = kept.join(&tool.program).is_file();
        is_there && tool.unlike(&kept).is_ok_and(|unlike| unlike.is_none())
    };
    let unwritten = |error| unwritable(name, &error);
    let steps = || {
        let made = fs::create_dir_all(&files).and_then(|()| fs::create_dir_all(&bin));
        made.map_err(unwritten)?;
        if !is_kept() {
            fetch(tool, &own.join("archive"), &files)?;
            // What stands there is not the pinned program any longer.
            if kept.exists() && !is_kept() {
                fs::remove_dir_all(&kept).map_err(unwritten)?;
            }
            let moved = fs::rename(&files, &kept);
            // Another run may have been first, with the same bytes.
            moved
                .or_else(|error| if is_kept() { Ok(()) } else { Err(error) })
                .map_err(unwritten)?;
        }
        let linked = symlink(tool.target(), &link);
        linked
            .and_then(|()| fs::rename(&link, bin.join(name)))
            .map_err(unwritten)
    };
    let ended = steps();
    // Nothing reads what is left of it.
    let _ = fs::remove_dir_all(&own);
    ended
}

/// Returns the failure of the tool `name`, whose files [`FOLDER`] cannot take.
fn unwritable(name: &str, error: &io::Error) -> Failure {
    let fix = format!("delete `{FOLDER}`, and {INSTALL}");
    Failure::new(
        name,
        &format!("`{FOLDER}` cannot be written: {error}"),
        &fix,
    )
}

/// Fetches a tool's archive, and takes its program out into `files`, or the program's folder where the row gives its digest, where their bytes are the pinned ones.
fn fetch(tool: &Tool, archive: &Path, files: &Path) -> Result<(), Failure> {
    let Tool {
        name, url, sha256, ..
    } = tool;
    let again = format!("see that `{url}` can be read, and {INSTALL} again");
    let mut curl = Command::new("curl");
    let curl = curl.args([
        "--fail",
        "--silent",
        "--show-error",
        "--location",
        "--proto-redir",
        "=https",
    ]);
    let curl = curl.args([
        "--retry",
        "3",
        "--connect-timeout",
        "20",
        "--max-time",
        "600",
        "--output",
    ]);
    said(name, curl.arg(archive).arg(url), &again)?;
    let unsummed = |why: String| Failure::new(name, &why, "install what prints a SHA-256");
    let sum_of = pins::sum(archive).map_err(unsummed)?;
    if sum_of != *sha256 {
        let what = format!("the SHA-256 of `{url}` is {sum_of}, and `{FILE}` pins {sha256}");
        let fix = "use nothing from that address before you know what changed there";
        return Err(Failure::new(name, &what, fix));
    }
    // Nothing is taken out but what `tools.toml` says, to its own path in `files`: no other entry
    // of the archive is written, whatever path the archive gives it.
    match tool.whole() {
        Some((folder, _)) => whole(tool, archive, files, folder)?,
        None => alone(tool, archive, files)?,
    }
    let unlike = tool.unlike(files).map_err(unsummed)?;
    unlike.map_or(Ok(()), |what| Err(unpinned(name, &what)))
}

/// Returns the failure of the tool `name`, whose archive is the pinned one and does not hold what the row says.
fn unpinned(name: &str, what: &str) -> Failure {
    Failure::new(name, what, &format!("correct `{FILE}`"))
}

/// Takes the folder `folder` out of a tool's archive into `files`, with every file in it.
fn whole(tool: &Tool, archive: &Path, files: &Path, folder: &str) -> Result<(), Failure> {
    unpack(tool, archive, Taken::Folder(folder, files))?;
    pins::settle(&files.join(folder)).map_err(|why| unpinned(&tool.name, &why))
}

/// Takes the program of a tool's archive out into `files`, and nothing else.
fn alone(tool: &Tool, archive: &Path, files: &Path) -> Result<(), Failure> {
    let Tool { name, program, .. } = tool;
    let placed = files.join(program);
    let unwritten = |error| unwritable(name, &error);
    let made = placed.parent().map_or(Ok(()), fs::create_dir_all);
    let out = made
        .and_then(|()| File::create(&placed))
        .map_err(unwritten)?;
    let unpacker = unpack(tool, archive, Taken::Program(out))?;
    // An unpacker that ran and gave nothing (as `tar` gives of a link) was asked for what the
    // archive, the pinned one, does not hold.
    let gave = fs::metadata(&placed).map_err(unwritten)?.len();
    if gave == 0 {
        let what = format!("its archive holds no `{program}` that `{unpacker}` can take out");
        return Err(unpinned(name, &what));
    }
    fs::set_permissions(&placed, fs::Permissions::from_mode(0o755)).map_err(unwritten)
}

/// What an unpacker takes out of a tool's archive.
enum Taken<'a> {
    /// The bytes of its program, into this file.
    Program(File),
    /// The folder of this name, whole, into this other one.
    Folder(&'a str, &'a Path),
}

/// Takes `taken` out of a tool's archive, and returns the name of the unpacker that read it: `unzip` for an address that ends in `.zip`, and `tar` for any other.
fn unpack(tool: &Tool, archive: &Path, taken: Taken<'_>) -> Result<&'static str, Failure> {
    let Tool {
        name, url, program, ..
    } = tool;
    let zipped = Path::new(url)
        .extension()
        .is_some_and(|extension| extension.eq_ignore_ascii_case("zip"));
    let unpacker = if zipped { "unzip" } else { "tar" };
    let mut unpacking = Command::new(unpacker);
    // `unzip` takes no `--` after its archive: the table's reader refuses a program that it could
    // read as an option or a pattern.
    let entry = match taken {
        Taken::Program(out) => {
            let words = if zipped { "-p" } else { "-xzOf" };
            unpacking.arg(words).arg(archive);
            unpacking.args((!zipped).then_some("--")).arg(program);
            unpacking.stdout(out);
            program
        }
        Taken::Folder(folder, files) if zipped => {
            let within = format!("{folder}/*");
            unpacking.arg("-q").arg(archive).arg(within);
            unpacking.arg("-d").arg(files);
            folder
        }
        Taken::Folder(folder, files) => {
            unpacking.arg("-xzf").arg(archive).arg("-C").arg(files);
            unpacking.arg("--").arg(folder);
            folder
        }
    };
    let started = unpacking.output().map_err(|error| {
        let what = format!("`{unpacker}` did not start: {error}");
        let fix = format!("install `{unpacker}`, and {INSTALL} again");
        Failure::new(name, &what, &fix)
    })?;
    if started.status.success() {
        return Ok(unpacker);
    }
    // It says why in its own words, which may be of the row or of the machine.
    let why = String::from_utf8_lossy(&started.stderr);
    let last = why.lines().last().unwrap_or_default();
    let what = format!(
        "`{unpacker}` ended with {}, taking `{entry}` out of its archive: {last}",
        started.status
    );
    let fix = format!(
        "see that its archive holds `{entry}`, as `{FILE}` names it, and mend what `{unpacker}` says; then {INSTALL} again"
    );
    Err(Failure::new(name, &what, &fix))
}

/// Runs a command for the tool `name`, and returns what it printed, or its failure with the last line of its standard error.
fn said(name: &str, command: &mut Command, fix: &str) -> Result<String, Failure> {
    let program = command.get_program().to_string_lossy().into_owned();
    let fails = |what: &str| Failure::new(name, &format!("`{program}` {what}"), fix);
    let ended = command
        .output()
        .map_err(|error| fails(&format!("did not start: {error}")))?;
    let [says, why] =
        [&ended.stdout, &ended.stderr].map(|bytes| String::from_utf8_lossy(bytes).into_owned());
    let failed = || {
        fails(&format!(
            "ended with {}: {}",
            ended.status,
            why.lines().last().unwrap_or_default()
        ))
    };
    ended.status.success().then_some(says).ok_or_else(failed)
}
