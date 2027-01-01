// SPDX-License-Identifier: Apache-2.0
//! `org invite`: a member's code, written to its new file alone, by which they sign in for the first time; and whom it does not invite. Each sign-in here asks access's own use case, on the database that the command wrote to; one by a browser over HTTP is in `serve`, in `sign_in`.

use std::collections::{BTreeMap, BTreeSet};
use std::fs::{self, Permissions};
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};

use access_application::{NotAdmitted, NotSignedIn, SignIns as _, Store as _, admitted};
use access_domain::sign_in::{
    Binding, ClaimedAddress, Claims, Client, Draws, Expected, InvitationCode, Return, Subject, Use,
    ask,
};
use access_infrastructure::bound;
use access_ports::suite::{email, identity};
use board_infrastructure::PostgresStore;
use board_ports::Store as _;
use cli::LOG_VARIABLE;
use pg::TestDatabase;
use serde_json::{Value, json};
use wire::board::ActorId;

use super::first_token::file;
use super::{ACME, ORG_CREATE, ORG_INVITE, acme, answered, migrate};
use crate::running::{Running, program};
use crate::schema;
use crate::serve::{VARIABLE, fresh};

/// Returns a database of the program's tables on which `org create` made `acme`, whose first admin is Grace, for the test `name`; her actor; and an empty folder where that test's codes go.
pub(crate) async fn created(name: &str) -> (TestDatabase, ActorId, PathBuf) {
    let test = fresh().await;
    let (migrated, _) = migrate(&test, name, &[]);
    let (exit, made) = answered(&test, &ACME, ORG_CREATE);
    assert_eq!((migrated, exit), (Some(0), Some(0)), "{made}");
    let admin = serde_json::from_value(made["result"]["admin"].clone()).unwrap();
    let folder = file(name).parent().unwrap().to_owned();
    (test, admin, folder)
}

/// Runs `org invite` on `test` with `words` after its own, and `--code` and the file at `path` last.
pub(crate) fn invites(test: &TestDatabase, words: &[&str], path: &Path) -> (Option<i32>, Value) {
    let code = ["--code", path.to_str().unwrap()];
    let words = [["org", "invite"].as_slice(), words, &code].concat();
    answered(test, &words, ORG_INVITE)
}

/// Returns the code that the file at `path` holds, alone on its one line.
pub(crate) fn code(path: &Path) -> InvitationCode {
    let text = fs::read_to_string(path).unwrap();
    InvitationCode::read(text.strip_suffix('\n').unwrap()).unwrap()
}

/// Signs in to `acme` on `test` whoever the issuer knows by `subject` and says has Grace's address, who showed the code `shown` as they asked, where they showed one; keeps what that comes to; and returns who is signed in, or why nobody is. No test here signs anybody in twice with a code, nor twice with none, so whether one was shown tells their browsers' two secrets apart.
async fn signs_in(
    test: &TestDatabase,
    subject: &str,
    shown: Option<&InvitationCode>,
) -> Result<ActorId, NotSignedIn> {
    let organisation = bound(test.database().clone(), &acme());
    let access = access_infrastructure::PostgresStore::new(organisation.clone());
    let board = PostgresStore::new(organisation);
    let (unit, now) = access.now(board.begin().await.unwrap()).await.unwrap();

    let draws = Draws {
        state: [1; 32],
        secret: [2; 32],
        nonce: [3; 32],
        verifier: [4; 32],
    };
    let asked = ask(&acme(), shown, &draws, now);
    let back = Return {
        state: asked.state,
        secret: Some(asked.secret),
    };
    let returned = asked.request.returned(Use::Unused, &back, now).unwrap();
    let (issuer, client) = (identity(subject).issuer, Client::read("program").unwrap());
    let claims = Claims {
        issuer: issuer.clone(),
        subject: Subject::read(subject).unwrap(),
        audiences: BTreeSet::from([client.clone()]),
        authorised_party: None,
        issued: now,
        ends: now.plus_seconds(300),
        nonce: Some(asked.nonce),
        address: ClaimedAddress::Verified(email("grace@example.com")),
        stated: BTreeMap::new(),
    };
    let expected = Expected {
        issuer,
        client,
        required: Vec::new(),
    };
    let secret = [u8::from(shown.is_none()); 32];
    let judged = admitted(&access, unit, claims, &expected, &returned, &secret).await;
    let (unit, unkept) = judged.unwrap()?;
    let kept = unkept.keep(&access, unit).await.unwrap();
    Ok(kept.member())
}

/// Returns where the binding of `member` stands on `test`.
pub(super) async fn standing(test: &TestDatabase, member: ActorId) -> Binding {
    let organisation = bound(test.database().clone(), &acme());
    let access = access_infrastructure::PostgresStore::new(organisation.clone());
    let unit = PostgresStore::new(organisation).begin().await.unwrap();
    let unit = access.lock_tokens(unit).await.unwrap();
    let (_, found) = access.of_member(unit, member).await.unwrap();
    found.unwrap().binding
}

/// `org invite` writes the code of an organisation's first admin to a new file of its user's alone, and to nothing that it prints or logs; and by that code, with their address, they sign in for the first time.
///
/// Scenario: `org invite acme` is run with a new file, with `FIRSTORDER_LOG` at `trace`, on a database that `org create` filled, and its two streams are kept whole; and then whoever has Grace's address signs in with what the file holds.
///
/// Expected behavior:
/// - it exits 0, and its last line, which the committed schema admits, answers `acme`, the first admin, her address in lower case, the file and the end of the invitation that the store keeps;
/// - the file is readable and writable by the user that it belongs to alone, and holds one line, the code of that invitation;
/// - standard error holds log lines, and neither stream holds the code;
/// - they are signed in as the first admin.
#[tokio::test]
async fn org_invite_writes_the_first_admins_code_to_a_file_alone() {
    let (test, admin, folder) = created("invited").await;
    let path = folder.join("code");
    let shown = path.to_str().unwrap();
    let mut command = program(&["org", "invite", "acme", "--code", shown]);
    command.env(LOG_VARIABLE, "trace");
    test.hand_to(&mut command, VARIABLE);

    let output = Running::spawn(&mut command).output();
    let mode = fs::metadata(&path).unwrap().permissions().mode() & 0o777;
    let code = code(&path);
    let stands = standing(&test, admin).await;
    let signed_in = signs_in(&test, "grace", Some(&code)).await;
    test.remove().await.unwrap();

    let [out, err] = [output.stdout, output.stderr].map(|text| String::from_utf8(text).unwrap());
    assert!(!err.is_empty(), "no log line was written");
    for (stream, text) in [("output", &out), ("error", &err)] {
        assert!(
            !text.contains(code.written()),
            "standard {stream} holds the code"
        );
    }
    let answer: Value = serde_json::from_str(&out).unwrap();
    assert_eq!(output.status.code(), Some(0), "{answer}");
    assert!(schema::admitted(ORG_INVITE, &answer), "{answer}");
    let kept = match stands {
        Binding::Invited(kept) => kept,
        Binding::Uninvited | Binding::Bound(_) => {
            panic!("the first admin is not invited: {stands:?}")
        }
    };
    assert_eq!(
        answer["result"],
        json!({
            "organisation": "acme",
            "member": admin,
            "address": "grace@example.com",
            "file": shown,
            "ends": kept.ends,
        })
    );
    assert_eq!((mode, kept.code), (0o600, code.digest()));
    assert_eq!(signed_in, Ok(admin));
}

/// Where a file was lost, the same line with another makes a new code, and the one before it signs nobody in from then on.
///
/// Scenario: `org invite acme` is run with a file; and again with another, with `--member` and Grace's address, in the case that she was made with; then whoever has her address signs in with the first code, and with the second.
///
/// Expected behavior:
/// - both runs exit 0, and answer the first admin;
/// - with the first code they are refused as `Code`; with the second they are signed in as the first admin.
#[tokio::test]
async fn a_code_made_again_ends_the_one_before_it() {
    let (test, admin, folder) = created("invited again").await;
    let [lost, new] = ["lost", "new"].map(|name| folder.join(name));

    let first = invites(&test, &["acme"], &lost);
    let words = ["acme", "--member", "Grace@Example.com"];
    let second = invites(&test, &words, &new);
    let mut met = Vec::new();
    for path in [&lost, &new] {
        met.push(signs_in(&test, "grace", Some(&code(path))).await);
    }
    test.remove().await.unwrap();

    for (exit, answer) in [first, second] {
        assert_eq!(
            (exit, &answer["result"]["member"]),
            (Some(0), &json!(admin)),
            "{answer}"
        );
    }
    assert_eq!(met, [Err(NotAdmitted::Code.into()), Ok(admin)]);
}

/// A member who signed in is bound, and is given no other code while they are.
///
/// Scenario: `org invite acme` is run, and whoever has Grace's address signs in by the code; then it is run again with another file; and last the same person signs in with no code.
///
/// Expected behavior:
/// - the second run exits 2, refused `usage`, saying that she signed in before and is bound, with a fix that says who unbinds her first and names no command, and the organisation in its details;
/// - it makes no file, and she is bound to her identity, and signed in by it, as before.
#[tokio::test]
async fn a_bound_member_is_given_no_other_code() {
    let (test, admin, folder) = created("invited bound").await;
    let [used, refused] = ["used", "refused"].map(|name| folder.join(name));

    let (first, _) = invites(&test, &["acme"], &used);
    let signed_in = signs_in(&test, "grace", Some(&code(&used))).await;
    let (exit, answer) = invites(&test, &["acme"], &refused);
    let stands = standing(&test, admin).await;
    let again = signs_in(&test, "grace", None).await;
    test.remove().await.unwrap();

    assert_eq!((first, signed_in), (Some(0), Ok(admin)));
    assert_eq!(
        (exit, &answer["error"]["code"]),
        (Some(2), &json!("usage")),
        "{answer}"
    );
    assert_eq!(
        answer["error"]["message"],
        "The first admin of the organisation `acme` is not invited: they signed in before, and are bound to the identity that they sign in by, so that a code is of no use to them."
    );
    assert_eq!(answer["error"]["details"]["organisation"], "acme");
    assert_eq!(
        answer["fix"],
        "Have them sign in as they did before. Where they cannot, as where they lost that identity, an admin of the organisation unbinds their sign-in first, and only then can they be invited again."
    );
    assert!(!refused.exists(), "a file is made");
    assert_eq!(stands, Binding::Bound(identity("grace")));
    assert_eq!(again, Ok(admin));
}

/// `org invite` naming a file that exists is refused, leaves the file as it was, and leaves the code before it good.
///
/// Scenario: `org invite acme` is run with a new file; then with a file that holds a line already; and then whoever has Grace's address signs in with the first code.
///
/// Expected behavior:
/// - the second run exits 2, refused `usage`, saying that the file exists already, that nobody is invited, and that a run that was cut short may have left a code there that opens nothing, with a fix that says when a code there is handed on, and names `--code`, and the database, the organisation and the file in its details;
/// - that file holds its line alone;
/// - they are signed in as the first admin.
#[tokio::test]
async fn a_file_that_exists_is_left_as_it_was_and_the_code_before_it_good() {
    let (test, admin, folder) = created("invited over").await;
    let [new, there] = ["new", "there"].map(|name| folder.join(name));
    fs::write(&there, "kept = true\n").unwrap();

    let (first, _) = invites(&test, &["acme"], &new);
    let (exit, answer) = invites(&test, &["acme"], &there);
    let held = fs::read_to_string(&there).unwrap();
    let signed_in = signs_in(&test, "grace", Some(&code(&new))).await;
    test.remove().await.unwrap();

    assert_eq!(held, "kept = true\n");
    assert_eq!(first, Some(0));
    assert_eq!(
        (exit, &answer["error"]["code"]),
        (Some(2), &json!("usage")),
        "{answer}"
    );
    assert_eq!(
        answer["error"]["message"],
        format!(
            "The file `{}` exists already, and the code goes to a new file alone, so nobody is invited, and a code made before is good for as long as it was. An earlier `org invite` that was cut short may have left that file, with a code in it that opens nothing.",
            there.display()
        )
    );
    assert_eq!(
        answer["fix"],
        "Hand on a code in that file only where the `org invite` that wrote it answered, and no later one made another; else give `--code` a file that does not exist."
    );
    let details = &answer["error"]["details"];
    let database = details["database"].as_str().unwrap();
    assert_eq!(
        details,
        &json!({"database": database, "organisation": "acme", "file": there.to_str().unwrap()})
    );
    assert_eq!(signed_in, Ok(admin));
}

/// A file that cannot be made, in a folder that does not exist, is refused by the flag that named it, and nobody is invited.
///
/// Scenario: `org invite acme` is run with a file in a folder that does not exist.
///
/// Expected behavior:
/// - it exits 2, refused `usage`, saying that the file cannot be made, with a fix that asks for a new file for `--code`;
/// - the first admin is not invited.
#[tokio::test]
async fn a_file_that_cannot_be_made_is_refused_by_the_flag_that_named_it() {
    let (test, admin, folder) = created("invited nowhere").await;
    let path = folder.join("no-such-folder/code");

    let (exit, answer) = invites(&test, &["acme"], &path);
    let stands = standing(&test, admin).await;
    test.remove().await.unwrap();

    assert_eq!(
        (exit, &answer["error"]["code"]),
        (Some(2), &json!("usage")),
        "{answer}"
    );
    let message = answer["error"]["message"].as_str().unwrap();
    let begins = format!("The file `{}` cannot be made: ", path.display());
    assert!(message.starts_with(&begins), "{message}");
    assert_eq!(
        answer["fix"],
        "Give `--code` a new file in a folder that exists and that this user may write in."
    );
    assert_eq!(stands, Binding::Uninvited);
}

/// A code goes to a folder that can be synced alone: where it cannot, the file is removed, no new code is kept, and the one made before stands.
///
/// Scenario: `org invite acme` is run with a new file; then with another, in a folder of mode 0300, which its user may write in and not read; the test first sees that it cannot read that folder, and fails in words where it can, since the case could not then be shown; and then whoever has Grace's address signs in with the first code.
///
/// Expected behavior:
/// - the second run exits 2, refused `usage`, saying that the file is removed, that no new code is kept and that one made before is good, with a fix that names `--code`;
/// - the folder is left empty;
/// - they are signed in as the first admin.
#[tokio::test]
async fn a_folder_that_cannot_be_synced_takes_no_code_and_the_one_before_it_is_good() {
    let (test, admin, folder) = created("invited unread").await;
    let new = folder.join("new");
    // A folder of this run's own, since one that a run which was ended left shut cannot be
    // removed by the next.
    let shut = std::env::temp_dir().join(format!("firstorder-org-invite-{}", test.name()));
    fs::create_dir(&shut).unwrap();

    let (first, _) = invites(&test, &["acme"], &new);
    fs::set_permissions(&shut, Permissions::from_mode(0o300)).unwrap();
    let is_shut = fs::read_dir(&shut).is_err();
    let (exit, answer) = invites(&test, &["acme"], &shut.join("code"));
    fs::set_permissions(&shut, Permissions::from_mode(0o700)).unwrap();
    let left = fs::read_dir(&shut).unwrap().count();
    fs::remove_dir_all(&shut).unwrap();
    let signed_in = signs_in(&test, "grace", Some(&code(&new))).await;
    test.remove().await.unwrap();

    assert!(
        is_shut,
        "this test's user reads a folder of mode 0300, so the test cannot show a folder that cannot be read: run it as a user that the folder's mode binds"
    );
    assert_eq!(first, Some(0));
    assert_eq!(
        (exit, &answer["error"]["code"]),
        (Some(2), &json!("usage")),
        "{answer}"
    );
    let message = answer["error"]["message"].as_str().unwrap();
    assert!(
        message.ends_with("The file is removed, and no new code is kept: one made before is good for as long as it was."),
        "{message}"
    );
    assert_eq!(
        answer["fix"],
        "Give `--code` a new file in a folder that this user may read and write in."
    );
    assert_eq!(left, 0, "the folder is left empty");
    assert_eq!(signed_in, Ok(admin));
}

/// Where a line names no member, the one invited is the organisation's first admin: of two who hold `admin` at it, the one who was given it first.
///
/// Scenario: Alan is kept by hand as a second member of `acme`, with a grant of `admin` at it that is a minute later than Grace's; and `org invite acme` is run with no `--member`.
///
/// Expected behavior:
/// - it exits 0, and answers Grace, with her address;
/// - Grace is invited, and Alan is not.
#[tokio::test]
async fn the_first_of_two_admins_is_the_one_invited() {
    let (test, admin, folder) = created("invited first").await;
    test.kept(
        "INSERT INTO actors (org, id, kind, email) VALUES
            ('acme', '00000000-0000-0000-0000-000000000001', 'person', 'alan@example.com');
        INSERT INTO members (org, actor) VALUES ('acme', '00000000-0000-0000-0000-000000000001');
        INSERT INTO grants (org, id, member, role, board, given_by, since)
            SELECT org, '00000000-0000-0000-0000-000000000001',
                '00000000-0000-0000-0000-000000000001', role, board, given_by,
                since + interval '1 minute'
            FROM grants WHERE org = 'acme' AND role = 'admin'",
    )
    .await
    .unwrap();
    let access = access_infrastructure::PostgresStore::new(bound(test.database().clone(), &acme()));
    let alan = ActorId::numbered(1);

    let admins = access_application::admins(&access).await.unwrap();
    let (exit, answer) = invites(&test, &["acme"], &folder.join("code"));
    let [first, second] = [standing(&test, admin).await, standing(&test, alan).await];
    test.remove().await.unwrap();

    assert_eq!(admins, [admin, alan], "both hold `admin`");
    assert_eq!(exit, Some(0), "{answer}");
    let result = &answer["result"];
    assert_eq!(
        (&result["member"], &result["address"]),
        (&json!(admin), &json!("grace@example.com"))
    );
    assert_ne!(first, Binding::Uninvited);
    assert_eq!(second, Binding::Uninvited);
}

/// Whoever is not found is not invited, and the refusal says what was not: the organisation, which is judged first, whether it was never made or was removed; and else its admin, or the member at the address.
///
/// Scenario: `org invite` is run for `beta`, which nobody made, and for it with `--member` and Alan's address, which is no member's; for `acme` with that address, and with no `--member` once the one grant of `admin` is revoked by hand; and for `acme` once it is marked removed by hand, so that the organisation and its admin are both not found.
///
/// Expected behavior:
/// - each run for `beta`, and the last for `acme`, exits 3, refused `no_organisation`, by the words and the fix of `automation create`, which say to run `org list`;
/// - each other exits 2, refused `usage`, saying that no member has the address, or the role `admin`, by a fix that names `--member` and no `org list`;
/// - each has the database and the organisation in its details;
/// - no file is made.
#[tokio::test]
async fn whoever_is_not_found_is_not_invited() {
    let (test, _, folder) = created("invited nobody").await;
    let path = folder.join("code");
    let no_member = |id| [id, "--member", "alan@example.com"];

    let mut met = vec![
        invites(&test, &["beta"], &path),
        invites(&test, &no_member("beta"), &path),
        invites(&test, &no_member("acme"), &path),
    ];
    for change in [
        "INSERT INTO revocations (org, id, revoked_by, at)
            SELECT org, id, given_by, since FROM grants WHERE org = 'acme' AND role = 'admin'",
        "UPDATE organisations SET removed = made WHERE id = 'acme'",
    ] {
        test.kept(change).await.unwrap();
        met.push(invites(&test, &["acme"], &path));
    }
    test.remove().await.unwrap();

    let told = met.into_iter().map(|(exit, answer)| {
        let error = &answer["error"];
        let database = error["details"]["database"].as_str().unwrap();
        let said = error["message"].as_str().unwrap();
        let said = said.replace(&format!("`{database}`"), "`DATABASE`");
        json!([
            exit,
            error["code"],
            error["details"]["organisation"],
            said,
            answer["fix"]
        ])
    });
    let nowhere = |id: &str| {
        let said = format!(
            "The database at `DATABASE` keeps no organisation `{id}`, or it was removed, so nobody is invited."
        );
        let fix = "Run `org list` on the same database, and name an organisation that it lists and does not say is removed.";
        json!([3, "no_organisation", id, said, fix])
    };
    let nobody = |why: &str, fix: &str| {
        let said = format!(
            "Nobody is invited: no member of the organisation `acme`, on the database at `DATABASE`, {why}."
        );
        json!([2, "usage", "acme", said, fix])
    };
    let owed = [
        nowhere("beta"),
        nowhere("beta"),
        nobody(
            "has the address `alan@example.com`",
            "Give `--member` the address of a member, or leave it out to invite its first admin.",
        ),
        nobody(
            "holds the role `admin`",
            "Name whom to invite by their address, in `--member`.",
        ),
        nowhere("acme"),
    ];
    assert_eq!(told.collect::<Vec<_>>(), owed);
    assert!(!path.exists(), "a file is made");
}
