// SPDX-License-Identifier: Apache-2.0
//! The answers to a coding session's hooks, which `.claude/settings.json` names: what it is told as it starts, the commands and the edits that it is refused, and the checks that it owes as it stops.
//!
//! The harness gives one JSON object on standard input, and reads one on standard output, or none where there is nothing to say. The hooks, and what they refuse, are ordy's <https://github.com/multistable/ordy>, at a4f19c041f1d625e6ce92c22afe5995732b6aee3, written anew here. A hook stands between an agent and a slip. It is no wall: what guards `main` is the repository's own rules.

mod shell;
mod words;

use std::io::{self, Read as _, Write};
use std::path::Path;
use std::process::Command;

use serde::Deserialize;
use serde_json::{Value, json};

use crate::asked::Verify;
use crate::finding::Form;
use crate::{doctor, members, verify};

/// The file that lists the files that judge a change, from the root.
const DOOR: &str = "tools/xtask/door.toml";

/// How many seconds the checks of a stop may take together. The harness ends the hook at 120.
const STOP: u64 = 100;

/// The modes of a session in which nobody is shown a prompt.
const UNATTENDED: [&str; 2] = ["dontAsk", "bypassPermissions"];

/// What a hook is called about.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Hook {
    /// A session starts, or goes on after its context was cut.
    Start,
    /// A shell command is about to run.
    Shell,
    /// A file is about to be written.
    Edit,
    /// The session's turn ends.
    Stop,
}

/// What the harness gives.
#[derive(Deserialize)]
struct Given {
    /// The folder where the session stands.
    cwd: String,
    /// How the session asks for leave.
    #[serde(default)]
    permission_mode: String,
    /// Whether the turn went on once already because a stop was answered.
    #[serde(default)]
    stop_hook_active: bool,
    /// The words that the tool is called with.
    #[serde(default)]
    tool_input: Value,
}

/// The whole of [`DOOR`].
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Door {
    /// The files and the folders that judge a change, from the root.
    held: Vec<String>,
}

/// Answers the hook, and returns the exit, which is always 0: what is printed carries the decision. An input that cannot be read is refused where a guard reads it.
pub(crate) fn run(hook: Hook, out: &mut impl Write) -> io::Result<u8> {
    let mut input = String::new();
    let read = io::stdin().read_to_string(&mut input);
    let given = read
        .map_err(|error| error.to_string())
        .and_then(|_| serde_json::from_str::<Given>(&input).map_err(|error| error.to_string()));
    let answer = match (hook, given) {
        (Hook::Start, _) => Some(told("SessionStart", &started())),
        (Hook::Stop, Ok(given)) if given.stop_hook_active => None,
        (Hook::Stop, _) => stopped()?,
        (Hook::Shell, Ok(given)) => match given.tool_input.get("command").and_then(Value::as_str) {
            Some(line) => shell::judge(line, Path::new(&given.cwd)).map(|why| refused(&why)),
            None => Some(refused("The call holds no `command`. Make it again.")),
        },
        (Hook::Edit, Ok(given)) => edited(&given).map(|why| refused(&why)),
        (Hook::Shell | Hook::Edit, Err(why)) => Some(refused(&format!(
            "The guard cannot read the call: {why}. Make it again."
        ))),
    };
    answer.map_or(Ok(()), |answer| writeln!(out, "{answer}"))?;
    Ok(0)
}

/// Returns the answer that refuses a call, and says why.
fn refused(why: &str) -> Value {
    json!({ "hookSpecificOutput": {
        "hookEventName": "PreToolUse",
        "permissionDecision": "deny",
        "permissionDecisionReason": why,
    } })
}

/// Returns the answer that tells the agent `text`.
fn told(event: &str, text: &str) -> Value {
    json!({ "hookSpecificOutput": { "hookEventName": event, "additionalContext": text } })
}

/// Returns what an agent is told as its session starts: where it is, what it owes, and what its checkout lacks.
fn started() -> String {
    let git = |words: &[&str]| {
        let said = Command::new("git").args(words).output().ok();
        let said = said.filter(|said| said.status.success());
        said.map(|said| String::from_utf8_lossy(&said.stdout).trim().to_owned())
    };
    let root = git(&["rev-parse", "--show-toplevel"]).unwrap_or_default();
    let mut text = match git(&["symbolic-ref", "--short", "HEAD"]).as_deref() {
        Some("main") => format!(
            "You are in `{root}`, on `main`, which takes a change by pull request alone. Make a branch before you change a file."
        ),
        Some(branch) => format!("You are in `{root}`, on the branch `{branch}`."),
        None => format!("You are in `{root}`, on no branch. Make one before you commit."),
    };
    text += " Read `CONTRIBUTING.md` before you change a file. `cargo xtask verify` judges a change, `cargo xtask explain <rule>` says what a finding asks for, and each turn ends with the checks that need no test.";
    for lacking in doctor::lacking(Path::new(&root)) {
        text = format!("{text} {} {}", lacking.message, lacking.fix);
    }
    text
}

/// Runs the checks that need no test, and returns what the agent is told of them: nothing where they found nothing.
fn stopped() -> io::Result<Option<Value>> {
    let asked = Verify {
        fast: true,
        member: None,
        form: Form::Text,
        within: Some(STOP),
    };
    let (mut out, mut err) = (Vec::new(), Vec::new());
    let exit = verify::run(&asked, &mut out, &mut err)?;
    let [out, err] = [out, err].map(|text| String::from_utf8_lossy(&text).into_owned());
    // A check that was cut off judged nothing, and names no fault of the change.
    let (cut, found): (Vec<&str>, Vec<&str>) =
        out.lines().partition(|line| line.starts_with("[limit] "));
    if !found.is_empty() {
        let found = found.join("\n");
        let reason = format!(
            "`cargo xtask verify --fast` found this. Mend it, and end the turn again:\n{found}"
        );
        return Ok(Some(json!({ "decision": "block", "reason": reason })));
    }
    if exit == 0 {
        return Ok(None);
    }
    let failed = err.lines().filter(|line| line.starts_with("tool `"));
    let why = cut.into_iter().chain(failed).collect::<Vec<_>>().join("\n");
    let text = format!(
        "Not every check ran at this stop. Run `cargo xtask verify --fast`, and see that it exits 0:\n{why}"
    );
    Ok(Some(told("Stop", &text)))
}

/// Returns why a write is refused: it is to a file that judges a change, and the session can ask nobody.
fn edited(given: &Given) -> Option<String> {
    if !UNATTENDED.contains(&given.permission_mode.as_str()) {
        return None;
    }
    let mut named = ["file_path", "notebook_path"].iter();
    let Some(path) = named.find_map(|key| given.tool_input.get(key).and_then(Value::as_str)) else {
        return Some("The call names no file. Make it again.".to_owned());
    };
    let root = match members::root() {
        Ok(root) => root,
        Err(why) => {
            return Some(format!(
                "The guard cannot tell whose file `{path}` is: {why}."
            ));
        }
    };
    let text = std::fs::read_to_string(root.join(DOOR)).map_err(|error| error.to_string());
    let door =
        text.and_then(|text| toml::from_str::<Door>(&text).map_err(|error| error.to_string()));
    let held = match door {
        Ok(door) => door.held,
        Err(why) => {
            return Some(format!(
                "The guard cannot read `{DOOR}`: {why}. Ask a person to mend it."
            ));
        }
    };
    let path = whole(&Path::new(&given.cwd).join(path));
    let file = path.strip_prefix(whole(&root)).ok()?;
    held.iter().any(|held| file.starts_with(held)).then(|| {
        let file = file.display();
        format!("`{file}` judges a change, and this session asks nobody for leave. Make this change in a session that a person attends.")
    })
}

/// Returns a path with its links followed, as far as it is there.
fn whole(path: &Path) -> std::path::PathBuf {
    let there = path
        .ancestors()
        .find_map(|above| Some((above, above.canonicalize().ok()?)));
    there.map_or_else(
        || path.to_owned(),
        |(above, real)| real.join(path.strip_prefix(above).unwrap_or(path)),
    )
}
