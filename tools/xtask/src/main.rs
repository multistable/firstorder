// SPDX-License-Identifier: Apache-2.0
//! The repository's own tool, run by `cargo xtask` and the name of one of its commands; `cargo xtask` alone lists them.
//!
//! `cargo xtask verify` is the one command that judges a change. It runs the checks that `members.toml` lists, reads what each tool prints, and says every fault in one form: the rule, the place, what is wrong and what to do. `cargo xtask explain` says why a rule holds and what to do, and `cargo xtask doctor` puts the tools that the checks run in the checkout's own folder.

mod asked;
mod checks;
mod ci;
mod doctor;
mod explain;
mod finding;
mod hook;
mod known;
mod members;
mod pins;
mod registry;
mod reports;
mod tool;
mod verify;

use std::io::{self, Write};
use std::path::Path;
use std::process::ExitCode;

use crate::asked::{Asked, COMMANDS, Gen};
use crate::checks::{
    charts, generate, grown, guides, map, modules, programs, queries, secrets, shape, weakened,
};
use crate::finding::{Failure, Finding, Form};

/// The exit of a run that could not judge: a tool failed, or the words ask for nothing.
const UNJUDGED: u8 = 2;

#[expect(
    clippy::disallowed_methods,
    reason = "this is the one place that writes the tool's output"
)]
fn main() -> ExitCode {
    // A word that is not Unicode is read with a stand-in, and so refused as a word that is not known.
    let words: Vec<String> = std::env::args_os()
        .skip(1)
        .map(|word| word.to_string_lossy().into_owned())
        .collect();
    // An error here is an output that cannot be written, and never a finding.
    run(&words, &mut io::stdout(), &mut io::stderr())
        .unwrap_or(UNJUDGED)
        .into()
}

/// Does what `words` ask for, and returns the exit.
fn run(words: &[String], out: &mut impl Write, err: &mut impl Write) -> io::Result<u8> {
    let asked = asked::read(words);
    let judges = match asked {
        Ok(Asked::List | Asked::Hook(_)) | Err(_) => false,
        Ok(_) => true,
    };
    let stray = || members::stray().filter(|_| judges);
    if let Some(stray) = stray() {
        return writeln!(err, "{}", stray.print(Form::Text)).map(|()| UNJUDGED);
    }
    match asked {
        Ok(Asked::List) => writeln!(out, "{COMMANDS}").map(|()| 0),
        Ok(Asked::Verify(asked)) => verify::run(&asked, out, err),
        Ok(Asked::Doctor(asked)) => doctor::run(asked, out, err),
        Ok(Asked::Map(form)) => judged(map::check, form, out, err),
        Ok(Asked::Shape(form)) => judged(shape::check, form, out, err),
        Ok(Asked::Guides(form)) => guided(form, out, err),
        Ok(Asked::Tests(form)) => judged(weakened::check, form, out, err),
        Ok(Asked::Schemas(form)) => judged(grown::check, form, out, err),
        Ok(Asked::Queries(form)) => judged(queries::check, form, out, err),
        Ok(Asked::Programs(form)) => judged(programs::check, form, out, err),
        Ok(Asked::Charts(asked, form)) => {
            judged(|root: &Path| charts::check(root, asked), form, out, err)
        }
        Ok(Asked::Rendered) => written(charts::write, out, err),
        Ok(Asked::Modules(asked, form)) => {
            judged(|root: &Path| modules::check(root, asked), form, out, err)
        }
        Ok(Asked::Gen(Gen::Check(form))) => judged(generate::check, form, out, err),
        Ok(Asked::Gen(Gen::Write)) => written(generate::write, out, err),
        Ok(Asked::Secrets(form)) => judged(secrets::check, form, out, err),
        Ok(Asked::Pushed(remote, commits)) => {
            let check = |root: &Path| secrets::pushed(root, &remote, &commits);
            judged(check, Form::Text, out, err)
        }
        Ok(Asked::Hook(hook)) => hook::run(hook, out),
        Ok(Asked::Ci(ci)) => ci::run(&ci, out, err),
        Ok(Asked::Land(asked)) => ci::land::run(&asked, out, err),
        Ok(Asked::Remainder(read, head)) => ci::land::remainder::run(&read, &head, out, err),
        Ok(Asked::Explain(rule)) => explain::run(rule.as_deref(), out, err),
        Err(refused) => {
            writeln!(err, "xtask: {refused}. The commands:\n{COMMANDS}").map(|()| UNJUDGED)
        }
    }
}

/// Runs `check` from the repository's root, prints each of its findings in `form`, and returns the exit: 2 for a tool that failed, 1 for any finding, else 0.
fn judged(
    check: impl FnOnce(&Path) -> Result<Vec<Finding>, Failure>,
    form: Form,
    out: &mut impl Write,
    err: &mut impl Write,
) -> io::Result<u8> {
    let root = members::root()
        .map_err(|why| Failure::new("xtask", &why, "run it in a checkout of the repository"));
    let found = match root.and_then(|root| check(&root)) {
        Ok(found) => found,
        Err(failure) => return writeln!(err, "{}", failure.print(form)).map(|()| UNJUDGED),
    };
    for finding in &found {
        writeln!(out, "{}", finding.print(form)?)?;
    }
    Ok(u8::from(!found.is_empty()))
}

/// Runs the check of the guides, and writes its findings, and beside them why the program's quoted lines were not judged where its reader failed. The exit is 2 for that failure, beside any finding, else 1 for any finding, else 0.
fn guided(form: Form, out: &mut impl Write, err: &mut impl Write) -> io::Result<u8> {
    let root = members::root()
        .map_err(|why| Failure::new("xtask", &why, "run it in a checkout of the repository"));
    let (found, failed) = match root.and_then(|root| guides::check(&root)) {
        Ok(judged) => judged,
        Err(failure) => return writeln!(err, "{}", failure.print(form)).map(|()| UNJUDGED),
    };
    for finding in &found {
        writeln!(out, "{}", finding.print(form)?)?;
    }
    if let Some(failure) = &failed {
        writeln!(err, "{}", failure.print(form))?;
    }
    Ok(match (found.is_empty(), failed.is_some()) {
        (_, true) => UNJUDGED,
        (false, false) => 1,
        (true, false) => 0,
    })
}

/// Writes the files that `writer` writes, from the repository's root, says which it wrote, and returns the exit.
fn written(
    writer: fn(&Path) -> Result<String, Failure>,
    out: &mut impl Write,
    err: &mut impl Write,
) -> io::Result<u8> {
    let mut files = String::new();
    let write = |root: &Path| {
        files = writer(root)?;
        Ok(Vec::new())
    };
    let exit = judged(write, Form::Text, out, err)?;
    write!(out, "{files}").map(|()| exit)
}
