// SPDX-License-Identifier: Apache-2.0
//! What the policy in force calls its organisation and one of its people, for access, which tells a caller who they are.

use std::collections::BTreeMap;

use access_application::{Called, Email, Failure, Names as _};
use board_infrastructure::testing::Empty;
use firstorder_board_application::{PolicyNames, keep_policy_files};

use crate::given::files;

/// Two people, the first with a capital in their address.
const PEOPLE: &str = "\
[[person]]\nemail = \"Fay@Example.com\"\nname = \"Fay\"\nrole = \"engineer\"\n\n\
[[person]]\nemail = \"gil@example.com\"\nname = \"Gil\"\nrole = \"reporter\"\n";

/// Returns the files of a policy that lists [`PEOPLE`], and whose settings are `settings`.
fn listing(settings: &str) -> BTreeMap<String, String> {
    let mut files = files(&["main"]);
    files.insert("people.toml".to_owned(), PEOPLE.to_owned());
    files.insert("settings.toml".to_owned(), settings.to_owned());
    files
}

/// Returns the address `text`, as access keeps it.
fn address(text: &str) -> Email {
    Email::read(&text.parse().unwrap())
}

/// The policy kept last gives the name of the person who is asked for, by their address in any case, and of nobody else; and the organisation's name and zone where its settings write them.
///
/// Scenario: a store keeps a policy that lists Fay and Gil and writes a name and a zone; it is asked for Fay by her address in small letters, for somebody whom it does not list, and for nobody. Then it keeps one that lists the same and writes neither, and is asked for Gil.
///
/// Expected behavior:
/// - the first answer names Fay, and the two after it name no person, each with the organisation's name and zone;
/// - the last names Gil, and has neither the name nor the zone.
#[tokio::test]
async fn the_policy_names_whoever_is_asked_for_and_nobody_else() {
    let empty = Empty::create().await.unwrap();
    let names = PolicyNames {
        board: empty.store(),
    };
    let written = listing("name = \"Main Works\"\nzone = \"Europe/London\"\n");
    keep_policy_files(&empty.store(), &written).await.unwrap();

    let (fay, guest, gil) = (
        address("fay@example.com"),
        address("hal@example.com"),
        address("gil@example.com"),
    );
    let mut called = Vec::new();
    for person in [Some(&fay), Some(&guest), None] {
        called.push(names.called(person).await.unwrap());
    }
    keep_policy_files(&empty.store(), &listing(""))
        .await
        .unwrap();
    let later = names.called(Some(&gil)).await.unwrap();
    empty.remove().await.unwrap();

    let expected = [Some("Fay"), None, None].map(|person| Called {
        organisation: Some("Main Works".to_owned()),
        zone: Some("Europe/London".to_owned()),
        person: person.map(str::to_owned),
    });
    assert_eq!(called, expected);
    assert_eq!(
        later,
        Called {
            organisation: None,
            zone: None,
            person: Some("Gil".to_owned()),
        }
    );
}

/// A store that keeps no policy names nobody, and fails by the board's own code, whose store it is.
///
/// Scenario: a store that keeps no policy is asked what it calls its organisation.
///
/// Expected behavior:
/// - it fails as the store of another context than access, by the code `board_corrupt`, in the board's sentence.
#[tokio::test]
async fn a_store_with_no_policy_names_nobody() {
    let empty = Empty::create().await.unwrap();
    let names = PolicyNames {
        board: empty.store(),
    };

    let called = names.called(None).await;
    empty.remove().await.unwrap();

    let boards = Failure::AnotherStore {
        code: "board_corrupt",
        sentence: "The store keeps no policy, which the making of an organisation keeps."
            .to_owned(),
    };
    assert_eq!(called, Err(boards));
}
