// SPDX-License-Identifier: Apache-2.0
//! Reads cargo: the messages of rustc, clippy and rustdoc, cargo's own lints, and the tests that fail.
//!
//! What a message becomes is from <https://github.com/multistable/munus> at 5ab447bd31afb14566779abdb615758c324d802e, by The munus Authors.

use serde_json::Value;

use super::{Told, number, place};

/// How the help opens that says nothing of the fix: with an address, with a guide, or with how to suppress the lint.
const NO_FIX: [&str; 3] = [
    "for further information",
    "The following guide",
    "to override `-D ",
];

/// Returns each fault that cargo, or what it ran, named.
pub(super) fn read(stdout: &str, stderr: &str) -> Vec<Told> {
    let messages = stdout.lines().filter_map(message);
    let lints = stderr.split("error: ").filter_map(lint);
    let tests = stdout.split("\n---- ").filter_map(block);
    let tests = tests.chain(stdout.lines().filter_map(event));
    messages.chain(lints).chain(tests).collect()
}

/// Reads a compiler's error, one line of JSON. A warning is no fault: where it should be, the command denies it.
fn message(line: &str) -> Option<Told> {
    let said: Value = serde_json::from_str(line).ok()?;
    let message = said.get("message")?;
    let code = message.pointer("/code/code").and_then(Value::as_str);
    let primary = |span: &&Value| span["is_primary"] == true;
    let mut span = message["spans"].as_array()?.iter().find(primary);
    // A place inside a macro of another crate is said where our code calls it.
    while let Some(outside) = span.filter(|span| {
        span["file_name"]
            .as_str()
            .is_some_and(|file| file.starts_with('/'))
    }) {
        span = outside.pointer("/expansion/span");
    }
    let at = match span {
        Some(span) => (span["file_name"].as_str()?, number(&span["line_start"])?),
        // With neither a place nor a code, it is the sum of the others.
        None => (code.and(said.pointer("/target/src_path")?.as_str())?, 1),
    };
    let rule = match code.map(|code| code.split_once("::").ok_or(code)) {
        Some(Ok((tool, name))) => format!("{tool}/{name}"),
        Some(Err(name)) => format!("rustc/{name}"),
        None => "rustc".to_owned(),
    };
    let helps = message["children"].as_array()?.iter().filter_map(help);
    let (changes, says): (Vec<_>, Vec<_>) = helps.partition(|(_, how)| *how == How::Change);
    let fix = changes.into_iter().chain(says).map(|(fix, _)| fix).next();
    let said = message["message"].as_str()?;
    let fix = reason(&rule, message)
        .or(fix)
        .or_else(|| compiler(&rule, said));
    let told = Told::new(Some(rule), Some(at), said, fix.as_deref());
    (message["level"] == "error").then_some(told)
}

/// Returns, for a method, a type or a macro that the settings of clippy refuse, the reason that they give, which clippy says in a note of its own.
fn reason(rule: &str, message: &Value) -> Option<String> {
    if !rule.starts_with("clippy/disallowed_") {
        return None;
    }
    let notes = message["children"].as_array()?.iter();
    notes
        .filter(|child| {
            child["level"] == "note" && child["spans"].as_array().is_none_or(Vec::is_empty)
        })
        .filter_map(|child| child["message"].as_str())
        .find(|says| {
            !says.starts_with('`')
                && !says.starts_with("for further information")
                && !says.starts_with("requested on")
        })
        .map(str::to_owned)
}

/// Returns, for an error of the compiler's own that offers no help, what to do in its own words.
fn compiler(rule: &str, said: &str) -> Option<String> {
    let code = rule.strip_prefix("rustc/")?;
    let more = if code.starts_with('E') && code.len() == 5 {
        format!("; `rustc --explain {code}` says more")
    } else {
        String::new()
    };
    Some(format!(
        "Change the code so that the compiler no longer says: {said}{more}"
    ))
}

/// What a help gives.
#[derive(Clone, Copy, PartialEq, Eq)]
enum How {
    /// The code to write.
    Change,
    /// Words alone.
    Words,
}

/// Returns the help that says what to change, with the code that it suggests where that is one piece, and what it gives.
fn help(child: &Value) -> Option<(String, How)> {
    let says = child["message"].as_str()?;
    if child["level"] != "help" || NO_FIX.iter().any(|opening| says.starts_with(opening)) {
        return None;
    }
    let spans = child["spans"].as_array()?.iter();
    let mut pieces = spans.filter_map(|span| span["suggested_replacement"].as_str());
    Some(match (pieces.next(), pieces.next()) {
        (Some(one), None) if !says.contains(one) => {
            (format!("{says}: `{}`", one.trim()), How::Change)
        }
        (Some(_), _) => (says.to_owned(), How::Change),
        (None, _) => (says.to_owned(), How::Words),
    })
}

/// Reads an error of cargo's own, which is a lint where it names a manifest. Cargo names the lint on the first such error alone.
fn lint(block: &str) -> Option<Told> {
    let mut lines = block.lines().map(str::trim_start);
    let heading = lines.next()?;
    let after = |mark| lines.clone().find_map(|line| line.strip_prefix(mark));
    let name = after("= note: `cargo::").and_then(|note| note.split('`').next());
    let rule = name.map_or("cargo".to_owned(), |name| format!("cargo/{name}"));
    Some(Told::new(
        Some(rule),
        Some(place(after("--> ")?)?),
        heading,
        after("help: "),
    ))
}

/// Reads a test that failed as cargo says it: a block that opens with its name.
fn block(block: &str) -> Option<Told> {
    let (name, said) = block.split_once(" stdout ----\n")?;
    Some(test(name, said))
}

/// Reads a test that failed as nextest says it, one line of JSON: one that it ended at its limit has no words of its own.
fn event(line: &str) -> Option<Told> {
    let said: Value = serde_json::from_str(line).ok()?;
    let text = |key: &str| said.get(key).and_then(Value::as_str);
    if text("type") != Some("test") || text("event") != Some("failed") {
        return None;
    }
    let name = text("name")?.replace('$', " ");
    if text("reason") == Some("time limit exceeded") {
        let what = format!("the test `{name}` ran for its limit, and was ended");
        let fix = "wait on no real time: pass the clock in as a parameter, and do once the work that the test repeats";
        return Some(Told::new(
            Some("TEST-027".to_owned()),
            None,
            &what,
            Some(fix),
        ));
    }
    Some(test(&name, text("stdout").unwrap_or_default()))
}

/// Returns the fault of the test `name` that `said` this as it failed. An example in the documentation is named by its place.
fn test(name: &str, said: &str) -> Told {
    let example = name.trim_end_matches(')').split_once(" (line ");
    let example = example.and_then(|(of, line)| Some((of.split(" -").next()?, line.parse().ok()?)));
    let panicked = said.split_once(" panicked at ");
    let at = panicked.or_else(|| said.split_once(" as expected at "));
    let at = example.or_else(|| place(at?.1));
    let why = panicked.and_then(|(_, after)| after.split_once('\n'));
    let why = why.map_or(said, |(_, why)| why).trim_start().lines();
    let why = why.take_while(|line| !line.is_empty() && !line.starts_with("note: run"));
    Told::test(name, at, why)
}
