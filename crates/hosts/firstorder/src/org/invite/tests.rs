// SPDX-License-Identifier: Apache-2.0
//! `org invite` where its unit ends otherwise than kept: held here since no caller can show it, as the program cannot be handed a store whose unit's end the test chooses.

use std::fs;
use std::path::Path;

use access_application::{SignIns as _, Store as _};
use access_domain::sign_in::Binding;
use board_infrastructure::PostgresStore;
use board_ports::Store as _;
use cli::{Asked, Inviting};
use pg::{Address, Bound, DatabaseRoles, TestDatabase};
use wire::{Code, Open};

use super::invited;
use crate::lossy::{Ends, Lossy};
use crate::org::made;
use crate::refused::parts;
use crate::tables;

/// Makes a database of the program's tables that keeps `acme`, whose first admin is Ada, and returns it, with the address that a refusal shows of it.
async fn kept() -> (TestDatabase, Address) {
    let DatabaseRoles { callers, platform } = TestDatabase::ROLES;
    let test = TestDatabase::create_with(TestDatabase::TIMEOUTS, &[callers, platform])
        .await
        .unwrap();
    let shown = Address::read("postgresql://firstorder@localhost/firstorder").unwrap();
    tables::migrated(test.database(), TestDatabase::ROLES, &shown, "migrate")
        .await
        .ok()
        .unwrap();
    let asked = Asked {
        id: "acme".parse().unwrap(),
        admin: "ada@example.com".parse().unwrap(),
    };
    let making = made(test.database(), &asked, &shown, "org create").await;
    making.ok().unwrap();
    (test, shown)
}

/// Returns the invitation of `acme`'s first admin, whose code goes to the file at `path`.
fn inviting(path: &Path) -> Inviting {
    Inviting {
        organisation: "acme".parse().unwrap(),
        member: None,
        file: path.to_owned(),
    }
}

/// Returns whether the first admin of `acme`, on `bound`, is invited, by the invitation that the store keeps.
async fn is_invited(bound: &Bound) -> bool {
    let access = access_infrastructure::PostgresStore::new(bound.clone());
    let admins = access_application::admins(&access).await.unwrap();
    let unit = PostgresStore::new(bound.clone()).begin().await.unwrap();
    let unit = access.lock_tokens(unit).await.unwrap();
    let (_, member) = access.of_member(unit, admins[0]).await.unwrap();
    match member.unwrap().binding {
        Binding::Invited(_) => true,
        Binding::Uninvited | Binding::Bound(_) => false,
    }
}

/// An invitation whose unit was not kept, or whose answer was lost, leaves no file, so that the same line makes another code: no code is left with whoever ran the command that may admit nobody.
///
/// Scenario: the first admin of `acme` is invited, by a code to a new file, where the board's store drops the unit and answers that the database refused to keep it; where it drops it and answers that the connection went; and where it keeps it and answers the same; and last where it keeps it and says so, to the same file.
///
/// Expected behavior:
/// - the first is refused `bug`, and the next two `away`;
/// - after each of the three no file is left, and the store keeps an invitation after the third alone;
/// - the last answers that file, which is there.
#[tokio::test]
async fn an_invitation_that_is_not_known_to_be_kept_leaves_no_file() {
    let (test, shown) = kept().await;
    let place = std::env::temp_dir().join(format!("firstorder-org-invite-{}", test.name()));
    fs::create_dir_all(&place).unwrap();
    let path = place.join("code");
    let bound = access_infrastructure::bound(test.database().clone(), &"acme".parse().unwrap());

    let mut met = Vec::new();
    for ends in [Ends::Refused, Ends::DroppedThenLost, Ends::KeptThenLost] {
        let lossy = |bound| Lossy {
            store: PostgresStore::new(bound),
            ends,
        };
        let refused = invited(bound.clone(), &shown, &inviting(&path), lossy).await;
        let (code, ..) = parts(&refused.err().unwrap());
        met.push((code, path.exists(), is_invited(&bound).await));
    }
    let asked = inviting(&path);
    let last = invited(bound.clone(), &shown, &asked, PostgresStore::new).await;
    let left = path.exists();
    fs::remove_dir_all(&place).unwrap();
    test.remove().await.unwrap();

    assert_eq!(
        met,
        [
            (Open::Known(Code::Bug), false, false),
            (Open::Known(Code::Away), false, false),
            (Open::Known(Code::Away), false, true),
        ]
    );
    assert_eq!(last.ok().unwrap().file, path.to_str().unwrap());
    assert!(left, "the file is there");
}
