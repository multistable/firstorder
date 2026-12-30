// SPDX-License-Identifier: Apache-2.0
//! `org invite` where its unit ends otherwise than kept: held here since no caller can show it, as the program cannot be handed a store whose unit's end the test chooses.

use std::fs::{self, Permissions};
use std::os::unix::fs::PermissionsExt;
use std::path::Path;

use access_application::{SignIns as _, Store as _};
use access_domain::sign_in::{Binding, Digest, InvitationCode};
use board_application::Failure;
use board_infrastructure::PostgresStore;
use board_ports::Store as _;
use cli::{Asked, Inviting};
use pg::{Address, Bound, DatabaseRoles, TestDatabase};
use serde_json::{Value, json};
use wire::{Code, Open};

use super::{invited, unfinished};
use crate::lossy::{Ends, Lossy};
use crate::org::made;
use crate::refused::{parts, reason};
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

/// Returns the digest of the code that the store keeps, on `bound`, for the first admin of `acme`, who is invited.
async fn stands(bound: &Bound) -> Digest {
    let access = access_infrastructure::PostgresStore::new(bound.clone());
    let admins = access_application::admins(&access).await.unwrap();
    let unit = PostgresStore::new(bound.clone()).begin().await.unwrap();
    let unit = access.lock_tokens(unit).await.unwrap();
    let (_, member) = access.of_member(unit, admins[0]).await.unwrap();
    match member.unwrap().binding {
        Binding::Invited(invitation) => invitation.code,
        Binding::Uninvited | Binding::Bound(_) => panic!("the first admin is not invited"),
    }
}

/// Returns the digest of the code that the file at `path` holds, alone on its one line.
fn digest(path: &Path) -> Digest {
    let text = fs::read_to_string(path).unwrap();
    let code = InvitationCode::read(text.strip_suffix('\n').unwrap()).unwrap();
    code.digest()
}

/// Returns what each refusal of a lost answer says first, of `acme`'s first admin and the database at `shown`.
fn sent(shown: &Address) -> String {
    format!(
        "The first admin of the organisation `acme` may be invited, or not: the invitation was sent to the database at `{shown}`, and its answer was lost, so that it is not known whether it was kept."
    )
}

/// Returns the details of each refusal of a lost answer, where the code went to the file at `path`.
fn details(shown: &Address, path: &str) -> Value {
    json!({"database": shown.to_string(), "organisation": "acme", "file": path})
}

/// Says that the file of `asked`, which cannot be removed, since its folder, `place`, is shut to writes, is told as what it may hold: the code that is good, where the answer was lost, and what was not kept, where the database refused to keep the unit.
fn is_told_as_what_it_may_hold(place: &Path, asked: &Inviting, shown: &Address) {
    fs::set_permissions(place, Permissions::from_mode(0o500)).unwrap();
    let is_shut = fs::write(place.join("other"), "").is_err();
    let corrupt = Failure::Corrupt("The database refused to keep the unit.".to_owned());
    let [lost, refused] =
        [Failure::Lost, corrupt].map(|failure| parts(&unfinished(failure, asked, shown)));
    fs::set_permissions(place, Permissions::from_mode(0o700)).unwrap();

    assert!(
        is_shut,
        "this test's user writes in a folder of mode 0500, so the test cannot show a file that cannot be removed: run it as a user that the folder's mode binds"
    );
    let path = asked.file.to_str().unwrap();
    let (code, message, fix, told) = lost;
    assert_eq!(code, Open::Known(Code::Bug));
    let begins = format!(
        "{} The file `{path}`, which holds the new code, was not removed: ",
        sent(shown)
    );
    assert!(message.starts_with(&begins), "{message}");
    assert!(
        message.ends_with("That code may be the one that is good, and a code made before may open nothing from now on."),
        "{message}"
    );
    assert_eq!(
        fix,
        format!(
            "Run the same line again once this machine reaches the database, with another new file for `--code`, and hand on the code in that one: it alone is good from then on. Then remove `{path}` by hand."
        )
    );
    assert_eq!(told, details(shown, path));
    let (code, message, _, _) = refused;
    assert_eq!(code, Open::Known(Code::Bug));
    let begins = format!("The file `{path}`, which holds what was not kept, was not removed: ");
    assert!(message.starts_with(&begins), "{message}");
}

/// An invitation whose unit was not kept, or whose answer was lost, leaves no file, so that the same line makes another code. Where the answer was lost the refusal says so, since the new code may be kept, and gone with its file, and the one made before then opens nothing. A file that could not be removed is told as what it may hold.
///
/// Scenario: the first admin of `acme` is invited, by a code to a file; and again, by one to a new file, where the board's store drops the unit and answers that the database refused to keep it; where it drops it and answers that the connection went; and where it keeps it and answers the same; then where it keeps it and says so, to the same new file; and last, that file being there and its folder shut to writes, a unit ends with a lost answer, and one with the database's refusal to keep it.
///
/// Expected behavior:
/// - the first of the three is refused `bug`, and says nothing of a lost answer; the next two are refused `away`, with the reason `invitation_lost`, saying that it is not known whether the invitation was kept, that the file is removed and that a code made before may open nothing, with a fix that says to run the same line again and to hand on the code in the new file, and the organisation and the file in the details;
/// - after each of the three no file is left; the code made before is the one that the store keeps after the first two, and not after the third;
/// - the next answers that file, which holds the code that the store then keeps;
/// - the last two are refused `bug`: the first says that the answer was lost and that the code in the file may be good, with a fix that asks for another file; and the second says that the file holds what was not kept.
#[tokio::test]
async fn an_invitation_that_is_not_known_to_be_kept_leaves_no_file() {
    let (test, shown) = kept().await;
    let place = std::env::temp_dir().join(format!("firstorder-org-invite-{}", test.name()));
    fs::create_dir_all(&place).unwrap();
    let [before, path] = ["before", "code"].map(|name| place.join(name));
    let bound = access_infrastructure::bound(test.database().clone(), &"acme".parse().unwrap());
    let earlier = inviting(&before);
    let earlier = invited(bound.clone(), &shown, &earlier, PostgresStore::new).await;
    let asked = inviting(&path);

    let (mut met, mut reasons, mut left) = (Vec::new(), Vec::new(), Vec::new());
    for ends in [Ends::Refused, Ends::DroppedThenLost, Ends::KeptThenLost] {
        let lossy = |bound| Lossy {
            store: PostgresStore::new(bound),
            ends,
        };
        let refused = invited(bound.clone(), &shown, &asked, lossy).await;
        let refused = refused.err().unwrap();
        met.push(parts(&refused));
        reasons.push(reason(&refused));
        left.push((path.exists(), stands(&bound).await == digest(&before)));
    }
    let last = invited(bound.clone(), &shown, &asked, PostgresStore::new).await;
    let is_kept = stands(&bound).await == digest(&path);
    is_told_as_what_it_may_hold(&place, &asked, &shown);
    fs::remove_dir_all(&place).unwrap();
    test.remove().await.unwrap();

    assert!(earlier.is_ok(), "the code made before is not made");
    let file = path.to_str().unwrap();
    let away = (
        Open::Known(Code::Away),
        format!(
            "{} The file `{file}`, which held the new code, is removed, and a code made before may open nothing from now on.",
            sent(&shown)
        ),
        "Run the same line again once this machine reaches the database, and hand on the code in the new file: it alone is good from then on.".to_owned(),
        details(&shown, file),
    );
    let (code, message, _, _) = met.remove(0);
    assert_eq!(code, Open::Known(Code::Bug));
    assert!(!message.contains("answer was lost"), "{message}");
    assert_eq!(met, [away.clone(), away]);
    assert_eq!(
        Value::from(reasons),
        json!([null, "invitation_lost", "invitation_lost"])
    );
    assert_eq!(left, [(false, true), (false, true), (false, false)]);
    assert_eq!(last.ok().unwrap().file, file);
    assert!(is_kept, "the file does not hold the code that is kept");
}
