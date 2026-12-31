// SPDX-License-Identifier: Apache-2.0
//! The entries of `repositories.toml`: what one leaves out stays left out, the keys that it takes, and the id under which a repository is an object.

use firstorder_wire::object::{Id, RepositorySpec};
use firstorder_wire::policy::{Merge, Repositories, RepositoryEntry};
use serde_json::json;

use super::REPOSITORIES;

/// Returns the repositories that `text` lists.
fn read(text: &str) -> Repositories {
    toml::from_str(text).unwrap()
}

/// Returns the message of the refusal of `text` as a repositories file, and the text that it points at.
fn refused(text: &str) -> (String, &str) {
    let refusal = toml::from_str::<Repositories>(text).unwrap_err();
    let at = text.get(refusal.span().unwrap()).unwrap();
    (refusal.message().to_owned(), at)
}

/// What an entry leaves out is kept as left out, so that nobody takes what the file does not say for a value: what a repository requires, above all, is not said, and is never an empty list.
///
/// Scenario: a file lists a repository by its name alone, one that requires `[]`, and one that gives each key.
///
/// Expected behavior:
/// - the first says its name and nothing else, and merges directly;
/// - the second says that it requires no status;
/// - the third is read with each key, its id beside its spec.
#[test]
fn what_an_entry_leaves_out_stays_left_out() {
    let read = read(
        "[[repository]]\nname = \"acme/core\"\n\n[[repository]]\nname = \"acme/docs\"\nrequired = []\n\n[[repository]]\nid = \"infra\"\nforge_id = 870214563\nname = \"acme/infrastructure\"\nrequired = [\"plan\"]\nmerge = \"queue\"\napplied_by = \"apply/\"\n",
    );

    let named = |name: &str| RepositorySpec {
        forge_id: None,
        name: name.parse().unwrap(),
        required: None,
        merge: None,
        applied_by: None,
    };
    let expected = [
        RepositoryEntry {
            id: None,
            spec: named("acme/core"),
        },
        RepositoryEntry {
            id: None,
            spec: RepositorySpec {
                required: Some(Vec::new()),
                ..named("acme/docs")
            },
        },
        RepositoryEntry {
            id: Some("infra".parse().unwrap()),
            spec: RepositorySpec {
                forge_id: Some(870_214_563.try_into().unwrap()),
                name: "acme/infrastructure".parse().unwrap(),
                required: Some(vec!["plan".parse().unwrap()]),
                merge: Some(Merge::Queue),
                applied_by: Some("apply/".parse().unwrap()),
            },
        },
    ];
    assert_eq!(read.repository, expected);
    assert_eq!(read.repository[0].spec.merges(), Merge::Direct);
    assert_eq!(read.repository[2].spec.merges(), Merge::Queue);
}

/// An entry says each key of a repository once and by its own name, whatever it leaves out, and is refused where it is wrong.
///
/// Scenario: an entry is read with `colour`, which no repository has; with no name; with the id `Core`, which is no slug; with the number 0; and with a `merge` of `rebase`.
///
/// Expected behavior:
/// - the first is refused at the key, by its name;
/// - the second is refused for want of its name;
/// - each other is refused at its value.
#[test]
fn an_entry_takes_its_own_keys_alone() {
    let named = |line: &str| format!("[[repository]]\nname = \"acme/core\"\n{line}\n");

    let (unknown, key) = refused("[[repository]]\nname = \"acme/core\"\ncolour = \"red\"\n");
    let (missing, _) = refused("[[repository]]\nrequired = []\n");

    assert!(unknown.contains("unknown field `colour`"), "{unknown}");
    assert_eq!(key, "colour");
    assert_eq!(missing, "missing field `name`");
    for (line, value) in [
        ("id = \"Core\"", "\"Core\""),
        ("forge_id = 0", "0"),
        ("merge = \"rebase\"", "\"rebase\""),
    ] {
        let text = named(line);
        let (_, at) = refused(&text);
        assert_eq!(at, value, "{line}");
    }
}

/// A repository is an object under the id that its entry gives, or else under its name's second part where that is a slug, so that an entry written before there were ids has one; an entry of which no id is known is no object, and of two entries of one id the first is.
///
/// Scenario: the ids are asked for of the file that the tests hold, which gives none; then of a file that lists `acme/core`, `other/core` with the id `other-core`, `acme/Infrastructure.live` with no id, `third/core` with none, and `fourth/site`, with none.
///
/// Expected behavior:
/// - the first file's are `firstorder`, `infrastructure` and `site`;
/// - the second's are `core`, which is `acme/core`, `other-core`, which is `other/core`, and `site`.
#[test]
fn a_repositorys_id_is_the_one_given_or_its_names_second_part() {
    let names = |file: Repositories| -> Vec<(String, String)> {
        file.by_id()
            .into_iter()
            .map(|(id, spec): (Id, RepositorySpec)| (id.to_string(), spec.name.to_string()))
            .collect()
    };
    let pairs = |pairs: &[(&str, &str)]| -> Vec<(String, String)> {
        pairs
            .iter()
            .map(|(id, name)| ((*id).to_owned(), (*name).to_owned()))
            .collect()
    };
    let listed = [
        "acme/core",
        "other/core",
        "acme/Infrastructure.live",
        "third/core",
        "fourth/site",
    ]
    .map(|name| match name {
        "other/core" => json!({"name": name, "id": "other-core"}),
        _ => json!({"name": name}),
    });

    assert_eq!(
        names(read(REPOSITORIES)),
        pairs(&[
            ("firstorder", "multistable/firstorder"),
            ("infrastructure", "multistable/infrastructure"),
            ("site", "multistable/site"),
        ])
    );
    assert_eq!(
        names(serde_json::from_value(json!({"repository": listed})).unwrap()),
        pairs(&[
            ("core", "acme/core"),
            ("other-core", "other/core"),
            ("site", "fourth/site"),
        ])
    );
}
