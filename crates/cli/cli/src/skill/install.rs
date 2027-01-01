// SPDX-License-Identifier: Apache-2.0
//! `skill install`: the skill that the program carries, written into the repository that the command runs in, where an agent at work there finds it, and never over a page that somebody changed.

use std::fs::{self, File};
use std::io::{self, ErrorKind, Write as _};
use std::path::Path;

use serde_json::{Map, Value};
use wire::{Effect, Envelope, Level, SkillInstalled};

use super::carried::{NAME, page, version_of};
use crate::Refused;
use crate::answers::Answer;
use crate::commands::Command;
use crate::words::Form;

/// The skill written into a repository. No command takes it out again, or puts back the page that it took the place of.
pub(crate) const SKILL_INSTALL: Command = Command {
    words: "skill install",
    says: "Write the skill that the program carries, the page for an agent that you want to work by it, into the repository whose root this runs in, as `.claude/skills/using-the-board/SKILL.md`, where an agent finds it, and give the file, and the version of the page that stood there, where one did. It takes the place of a page that a program wrote, of this version or another, and never of one that was changed since or that no program wrote, which is refused and left as it was. It commits nothing.",
    effect: Effect::Writes,
    reversible: false,
    external: false,
    level: Level::One,
    examples: &["skill install"],
    given: "and nothing after it",
    form: Form::NOTHING,
    run: |program, _, _, _| Answer::of(&answer(program.version)),
};

/// The skill's folder, from a repository's root.
const FOLDER: &str = ".claude/skills/using-the-board";

/// The file that holds the skill's page, from a repository's root.
const FILE: &str = ".claude/skills/using-the-board/SKILL.md";

/// Answers `skill install`: what it wrote, as the program of `version` writes it, or the refusal that says why it wrote nothing.
fn answer(version: &str) -> Envelope<SkillInstalled> {
    match installed(version) {
        Ok(installed) => Envelope::answered(&SKILL_INSTALL.line(), installed, Vec::new()),
        Err(refused) => refused.envelope(&SKILL_INSTALL, Map::new(), None),
    }
}

/// Writes the skill's page, as the program of `version` writes it, into the repository whose root is the working folder, and returns what it wrote and what stood there.
///
/// # Errors
///
/// `usage`, where the working folder is no repository's root, where a link leads the skill's file out of it, where the page that stands there is none that a program wrote or was changed since, or where the system reads or writes no file there; the file is left as it was, but where the system failed as it was written.
fn installed(version: &str) -> Result<SkillInstalled, Box<Refused>> {
    if !Path::new(".git").exists() {
        return Err(Refused::usage(
            "This folder is no repository's root: it holds no `.git`.",
            "Run `skill install` at the root of the repository that the agent works in.",
        ));
    }
    if leads_out().map_err(|error| failed(&error))? {
        return Err(elsewhere());
    }
    let replaced = match fs::read_to_string(FILE) {
        Ok(text) => Some(version_of(&text).ok_or_else(changed)?.to_owned()),
        Err(error) if error.kind() == ErrorKind::NotFound => None,
        Err(error) => return Err(failed(&error)),
    };
    let page = page(version);
    let wrote = match replaced {
        Some(_) => fs::write(FILE, page),
        None => new(&page),
    };
    wrote.map_err(|error| failed(&error))?;
    Ok(SkillInstalled {
        name: NAME.to_owned(),
        file: FILE.to_owned(),
        version: version.to_owned(),
        replaced,
    })
}

/// Returns whether a link leads the skill's file out of the working folder: whether the nearest part of its path that stands there, with every link followed, is none of that folder's. What does not stand yet is made below that part, so it lies where the part does; a link that leads nowhere is no part that stands, and the system makes nothing through one.
///
/// # Errors
///
/// What the system says of a part of the path that it does not follow, but that nothing stands there.
fn leads_out() -> io::Result<bool> {
    let root = fs::canonicalize(".")?;
    for part in root.join(FILE).ancestors() {
        match fs::canonicalize(part) {
            Err(error) if error.kind() == ErrorKind::NotFound => {}
            stands => return Ok(!stands?.starts_with(&root)),
        }
    }
    Ok(false)
}

/// Writes `page` to the skill's file, which it makes, with each folder above it that is not there; a file that came to stand there meanwhile is not written over.
///
/// # Errors
///
/// What the system says of a folder that it does not make, or of a file that it does not make or write.
fn new(page: &str) -> io::Result<()> {
    fs::create_dir_all(FOLDER)?;
    File::create_new(FILE)?.write_all(page.as_bytes())
}

/// Returns the refusal of a file that a link leads out of the repository, where another repository, or a person's own agent, may read it.
fn elsewhere() -> Box<Refused> {
    let message = format!(
        "`{FILE}` lies outside this repository: it, or a folder above it, is a link that leads out."
    );
    Refused::usage(
        &message,
        "Ask whoever made the link whether a file or a folder of the repository's own may take its place; only then put one there, and run `skill install` again.",
    )
    .told([("file", Value::from(FILE))])
}

/// Returns the refusal of a page that stands there and is not the program's to write over. Its fix asks nobody to delete it, since it may be a person's work.
fn changed() -> Box<Refused> {
    let message = format!(
        "`{FILE}` holds a page that was changed since a program wrote it, or that no program wrote."
    );
    Refused::usage(
        &message,
        "Compare it with what `skill show using-the-board` gives, and ask whoever changed it whether it may go; only then move it elsewhere, and run `skill install` again.",
    )
    .told([("file", Value::from(FILE))])
}

/// Returns the refusal of what the system could not do, as `error` says it.
fn failed(error: &io::Error) -> Box<Refused> {
    let message = format!("`{FILE}` cannot be read or written: {error}.");
    let fix = format!(
        "See that `{FOLDER}` is a folder that you may write in, and that what `SKILL.md` holds there, if anything, is text that you may read; then run `skill install` again."
    );
    Refused::usage(&message, &fix).told([("file", Value::from(FILE))])
}
