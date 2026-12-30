// SPDX-License-Identifier: Apache-2.0
//! `migrate`: a database brought to the program's tables, and the organisations of a file made on it.
//!
//! This leaf reads the file, and refuses it whole, with each of its problems, before anything connects.

use std::collections::BTreeSet;
use std::fs;

use serde::Deserialize;
use serde_json::Value;
use wire::access::{Migrated, OrganisationId};
use wire::{Code, Effect, Envelope, Level, Location, Problem, Problems, capital};

use super::operate::{Asked, Granted};
use crate::answers::{Answer, Program, misread};
use crate::commands::Command;
use crate::database::{DATABASE_LOGIN, answered};
use crate::refused::Refused;
use crate::words::{Flag, Form, Given, Places, Unread};

/// A database brought to the program's tables, and its organisations made.
pub const MIGRATE: Command = Command {
    words: "migrate",
    says: "Bring the tables of the database that `--database` or `FIRSTORDER_DATABASE` names to the program's shape, granting what each may do to the two database roles that `--callers-role` and `--platform-role` name; then make each organisation of the file of `--organisations`, a list of JSON, each with its `id` and its first admin's address, `admin`, that the database does not keep; and say which it made and which were kept already. With `--database-login token` it logs in there by a token in the place of a password, which it signs with the identity that the cloud gives its workload.",
    effect: Effect::Writes,
    reversible: false,
    external: false,
    level: Level::Three,
    examples: &[
        "migrate --callers-role front --platform-role engine",
        "migrate --callers-role front --platform-role engine --organisations organisations.json --database postgresql://db.example/firstorder",
    ],
    given: "and `--callers-role` and `--platform-role`, each with a database role's name",
    form: Form {
        places: Places::These(&[]),
        flags: &[
            Flag::valued("--callers-role").required(),
            Flag::valued("--platform-role").required(),
            Flag::valued("--organisations"),
            Flag::valued("--database").withheld(),
            DATABASE_LOGIN,
        ],
        either: None,
    },
    run: |program, given, _, _| Answer::of(&answer(program, given)),
};

/// What to do about a file of organisations that does not read.
const MEND: &str = "Write in the file a list of JSON, each organisation an object of its `id` and its `admin`, the email address of its first admin, and of nothing else, each id once; then run `migrate` again.";

/// One organisation of the file, as it is written.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Listed {
    /// Its id.
    id: String,
    /// Its first admin's address.
    admin: String,
}

/// Answers `migrate` with what its form read of the words after its own: the organisations that it made and those that were kept already, or the refusal that says why it stopped.
fn answer(program: &Program<'_>, given: &Given<'_>) -> Envelope<Migrated> {
    let Some(callers) = given.value("--callers-role") else {
        return misread(&MIGRATE, &Unread::Missing("--callers-role"));
    };
    let Some(platform) = given.value("--platform-role") else {
        return misread(&MIGRATE, &Unread::Missing("--platform-role"));
    };
    let asked = match given.value("--organisations").map_or(Ok(Vec::new()), read) {
        Ok(asked) => asked,
        Err(refused) => return refused.envelope(&MIGRATE, MIGRATE.args(given), None),
    };
    let granted = Granted { callers, platform };
    answered(
        &MIGRATE,
        program.database,
        given,
        |database| program.operate.migrate(database, granted, &asked),
        |_| Vec::new(),
    )
}

/// Returns the organisations that the file `file` lists, in its order.
///
/// # Errors
///
/// `usage` where the file cannot be read as text; `invalid`, with each problem in its details, where it holds no list of JSON, or an entry of it is no organisation or names an id that an entry before it names.
fn read(file: &str) -> Result<Vec<Asked>, Box<Refused>> {
    let text = fs::read_to_string(file).map_err(|error| {
        Refused::usage(
            &format!("The file of `--organisations`, `{file}`, cannot be read: {error}."),
            "Give `--organisations` a file that this user may read, or leave it out to make no organisation.",
        )
    })?;
    let invalid = |first: &Problem, rest: &[Problem]| {
        let refusal = Problems::refusal(Code::Invalid, "list of organisations", first, rest);
        Refused::of(refusal, MEND)
    };
    let Ok(entries) = serde_json::from_str::<Vec<Value>>(&text) else {
        let whole = Problem::at(Location::Whole, "The file holds no list of JSON.");
        return Err(invalid(&whole, &[]));
    };
    let mut asked: Vec<Asked> = Vec::new();
    let mut ids: BTreeSet<OrganisationId> = BTreeSet::new();
    let mut problems = Vec::new();
    for (at, entry) in entries.into_iter().enumerate() {
        match organisation(&at.to_string(), entry) {
            Ok(organisation) if ids.insert(organisation.id.clone()) => asked.push(organisation),
            Ok(organisation) => problems.push(Problem::at(
                Location::value(&[&at.to_string(), "id"]),
                &format!(
                    "An entry before this one names the organisation `{}`.",
                    organisation.id
                ),
            )),
            Err(problem) => problems.push(problem),
        }
    }
    match problems.split_first() {
        None => Ok(asked),
        Some((first, rest)) => Err(invalid(first, rest)),
    }
}

/// Returns the organisation that `entry`, at `at` in the file's list, writes.
///
/// # Errors
///
/// The first problem of the entry, where it is.
fn organisation(at: &str, entry: Value) -> Result<Asked, Problem> {
    let Listed { id, admin } = serde_json::from_value(entry).map_err(|error| {
        let why = format!("{}.", capital(&error.to_string()));
        Problem::at(Location::value(&[at]), &why)
    })?;
    let id = id.parse().map_err(|refusal: wire::Refusal| {
        Problem::at(Location::value(&[at, "id"]), &refusal.to_string())
    })?;
    let admin = admin.parse().map_err(|refusal: wire::Refusal| {
        Problem::at(Location::value(&[at, "admin"]), &refusal.to_string())
    })?;
    Ok(Asked { id, admin })
}
