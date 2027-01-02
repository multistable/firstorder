// SPDX-License-Identifier: Apache-2.0
//! What the forge is asked of a repository by, and whether it answered of that one, as law 40 of `docs/spec/landing.md` states both.

use firstorder_landing_domain::{AskedRepository, CoveredRepository, RepositoryId};
use wire::landing::RepositoryName;

/// Returns the repository's name that `text` writes.
fn name(text: &str) -> RepositoryName {
    text.parse().unwrap()
}

/// A repository is asked for by its number once one is kept, and by its name only until then.
///
/// Scenario: what the forge is asked of `octo-org/web` by is asked for with no number kept, and then with the number 42.
///
/// Expected behavior:
/// - with none kept it is that name, and with one it is the number 42.
#[test]
fn a_repository_is_asked_for_by_its_number_once_one_is_kept() {
    let web = name("octo-org/web");
    let id = RepositoryId::numbered(42);

    assert_eq!(
        AskedRepository::of(web.clone(), None),
        AskedRepository::Named(web.clone())
    );
    assert_eq!(
        AskedRepository::of(web, Some(id)),
        AskedRepository::Numbered(id)
    );
}

/// The repository that was asked for is known by its number, or by its whole name where it was asked for by that, and by no part of either.
///
/// Scenario: `octo-org/web` is asked for by its number, 42, and by its name, and each is held to what the forge may answer: that repository; the same one renamed, and under another owner; and another one that has its name, with the same case of its letters and with another.
///
/// Expected behavior:
/// - by its number, the repository 42 is the one, whatever it is called, and the repository 43 is not, though it has the name;
/// - by its name, one of that name and that owner is the one, whatever the case of the letters, and one of another name or of another owner is not.
#[test]
fn the_repository_asked_for_is_known_by_its_number_or_by_its_whole_name() {
    let numbered = AskedRepository::Numbered(RepositoryId::numbered(42));
    let named = AskedRepository::Named(name("octo-org/web"));

    for (id, now, by_number, by_name) in [
        (42, "octo-org/web", true, true),
        (42, "octo-org/site", true, false),
        (42, "hexa-org/web", true, false),
        (43, "octo-org/web", false, true),
        (43, "Octo-Org/Web", false, true),
    ] {
        let covered = CoveredRepository {
            id: RepositoryId::numbered(id),
            name: name(now),
            default_branch: "main".parse().unwrap(),
            private: true,
        };

        assert_eq!(numbered.is(&covered), by_number, "by number: {id} {now}");
        assert_eq!(named.is(&covered), by_name, "by name: {id} {now}");
    }
}
