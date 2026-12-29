// SPDX-License-Identifier: Apache-2.0
//! What a database holds before a test's program serves on it, brought there as whoever runs a deployment brings it: the tables, by `migrate`, and the organisation `local`, by `org create`; and a policy kept with no command, as a test asks for one that no command keeps.

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use board_infrastructure::PostgresStore;
use pg::{DatabaseRoles, TestDatabase};
use wire::Credentials;

use super::first_token::SERVER;
use super::{MIGRATE, ORG_CREATE, answered};
use crate::serve::{LOCAL, local};

/// Brings `test`, which [`fresh`](crate::serve::fresh) made, to the program's tables by `migrate`, with no organisation.
pub(crate) fn migrated(test: &TestDatabase) {
    let DatabaseRoles { callers, platform } = TestDatabase::ROLES;
    let roles = ["--callers-role", callers, "--platform-role", platform];
    let (exit, answer) = answered(test, &[&["migrate"], roles.as_slice()].concat(), MIGRATE);
    assert_eq!(exit, Some(0), "{answer}");
}

/// Brings `test` to the program's tables, as [`migrated`] does, and makes `local` there by `org create`, with Grace as its first admin and the policy of the folder `policy`, which is its number 2, after the default.
pub(crate) fn made(test: &TestDatabase, policy: &Path) {
    made_with(test, policy, &[]);
}

/// Makes `local` on `test` as [`made`] does, with Grace's first token, which goes to `file`; returns the token's text.
pub(crate) fn made_with_token(test: &TestDatabase, policy: &Path, file: &Path) -> String {
    let token = ["--first-token", file.to_str().unwrap(), "--server", SERVER];
    made_with(test, policy, &token);
    let credentials: Credentials = toml::from_str(&fs::read_to_string(file).unwrap()).unwrap();
    credentials.token
}

/// Makes `local` on `test` as [`made`] does, by a line that ends with `more`.
fn made_with(test: &TestDatabase, policy: &Path, more: &[&str]) {
    migrated(test);
    let policy = policy.to_str().unwrap();
    let line = [
        "org",
        "create",
        LOCAL,
        "--admin",
        "grace@example.com",
        "--policy",
        policy,
    ];
    let (exit, answer) = answered(test, &[line.as_slice(), more].concat(), ORG_CREATE);
    assert_eq!(exit, Some(0), "{answer}");
}

/// Keeps the files of the folder `policy` under the id `local` on `test`, which is of the program's tables, whether that organisation is there or not; returns the policy's number.
pub(crate) async fn policy_kept(test: &TestDatabase, policy: &Path) -> u32 {
    let board = PostgresStore::new(local(test));
    let kept = board_application::keep_policy_files(&board, &files(policy)).await;
    kept.unwrap().get().get()
}

/// Returns the text of each file of the folder at `path`, under its name.
pub(crate) fn files(path: &Path) -> BTreeMap<String, String> {
    fs::read_dir(path)
        .unwrap()
        .map(|entry| {
            let entry = entry.unwrap();
            let text = fs::read_to_string(entry.path()).unwrap();
            (entry.file_name().into_string().unwrap(), text)
        })
        .collect()
}
