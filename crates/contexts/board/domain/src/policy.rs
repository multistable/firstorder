// SPDX-License-Identifier: Apache-2.0
//! The board's judgements of a policy, as law 18 states them: what the board refuses in the policy itself, said as its problems.
//!
//! It is pure: the policy comes as a value, and nothing here asks a store for it. Whoever checks a policy refuses it by `wire::policy::refusal` of the problems, beside those of the reading and of the other contexts.

use wire::policy::{Board, Location, Policy, PolicyFile, Problem};

/// A key of a board that names it, with what a card reads it for.
struct Naming {
    /// The key, as `board.toml` writes it.
    key: &'static str,
    /// The board's name under the key.
    name: fn(&Board) -> &str,
    /// Why two boards may not share it.
    because: &'static str,
}

/// The keys that name a board, in the order of the keys in `board.toml`.
const NAMINGS: [Naming; 2] = [
    Naming {
        key: "id",
        name: |board| board.id.as_str(),
        because: "a card names its board by its id",
    },
    Naming {
        key: "prefix",
        name: |board| board.prefix.as_str(),
        because: "a card's key opens with its board's prefix",
    },
];

/// Returns what the board refuses in `policy`, as its problems: a board whose id or prefix an earlier board has, at the later entry, one problem for each key that repeats, in the order of the entries and then of the keys. Empty where the policy names each board once.
#[must_use]
pub fn problems(policy: &Policy) -> Vec<Problem> {
    let boards = &policy.boards.board;
    boards
        .iter()
        .enumerate()
        .flat_map(|(index, board)| {
            let earlier = boards.get(..index).unwrap_or_default();
            NAMINGS.iter().filter_map(move |naming| {
                let name = (naming.name)(board);
                earlier
                    .iter()
                    .any(|other| (naming.name)(other) == name)
                    .then(|| {
                        let location = Location::value(&["board", &index.to_string(), naming.key]);
                        let message = format!(
                            "Two boards have the {} `{name}`, and {}.",
                            naming.key, naming.because
                        );
                        Problem::new(PolicyFile::Board.name(), location, &message)
                    })
            })
        })
        .collect()
}
