// SPDX-License-Identifier: Apache-2.0
//! The made-up policy of the engine's tests and of `serve`'s own: a board of every role, which the first keep and the second serve, written once here and reached by both. The built program's tests serve the host's other made-up policy, of two boards, which `folder` of their `policy` writes to a folder.

use std::collections::BTreeMap;

use board_domain::ROLES;
use serde_json::json;

/// Returns the files of a policy of the board `fo`, a column for each role, of no type, whose people are the fewest that read, and whose two tags hold turns, as [`typed`] says.
pub(crate) fn policy() -> BTreeMap<String, String> {
    typed("{}")
}

/// Returns the files of a policy of the board `fo`, a column for each of the board's roles, named by the role as `board.toml` writes it, whose types are `types` as `board.toml` writes them, whose people are the fewest that read, and whose two tags, `paused` and `quarantined`, each hold the turns of a card that carries it.
pub(crate) fn typed(types: &str) -> BTreeMap<String, String> {
    let columns = ROLES
        .iter()
        .map(|role| {
            let role = json!(role);
            let role = role.as_str().unwrap();
            format!("{{ name = \"{role}\", role = \"{role}\" }}")
        })
        .collect::<Vec<_>>()
        .join(", ");
    let board = format!(
        "[[board]]\nid = \"fo\"\nprefix = \"FO\"\nreopen_within_days = 14\ncolumns = [{columns}]\ntypes = {types}\n"
    );
    let people = "person = []\n\n[working]\ndays = [\"monday\"]\nzone = \"Europe/London\"\n\n[reminders]\nunseen_after_hours = 24\n";
    BTreeMap::from([
        ("board.toml".to_owned(), board),
        ("people.toml".to_owned(), people.to_owned()),
        (
            "tags.toml".to_owned(),
            "[tag.paused]\nmeans = \"Paused.\"\nhold = { what = \"turns\" }\n\n[tag.quarantined]\nmeans = \"Quarantined.\"\nhold = { what = \"turns\" }\n".to_owned(),
        ),
    ])
}
