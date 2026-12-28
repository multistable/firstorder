// SPDX-License-Identifier: Apache-2.0
//! What each kind of session declares, pinned against the whole list of permissions by one golden file, whose lines are what board's table of commands gives each kind's turns.

use firstorder_access_domain::declares;
use serde_json::json;
use wire::access::{Kind, Permission};

/// Each kind declares exactly what the golden file says: its card and its board to read, what board's table of commands gives its turns, and, of the personal permissions, those alone that a turn asks by citing a person's words.
///
/// Scenario: for each of the two kinds, each permission of the published list that it declares is written, in the list's order, as the file writes a line, with `by_citing` where the permission is personal.
///
/// Expected behavior:
/// - the lines are those of `kinds.txt`, in its order: 14 of a build's and 12 of an investigation's.
#[test]
fn each_kind_declares_what_the_golden_file_says() {
    let golden: Vec<&str> = include_str!("kinds.txt")
        .lines()
        .filter(|line| !line.starts_with('#'))
        .collect();
    let mut declared = Vec::new();
    for kind in [Kind::Build, Kind::Investigate] {
        let holds = declares(kind);
        for permission in Permission::ALL
            .iter()
            .filter(|permission| holds.contains(permission))
        {
            let how = if permission.personal() {
                "by_citing"
            } else {
                "-"
            };
            let word = json!(kind);
            declared.push(format!("{} {permission} {how}", word.as_str().unwrap()));
        }
    }

    assert_eq!(golden.len(), 26);
    assert_eq!(declared, golden);
}
