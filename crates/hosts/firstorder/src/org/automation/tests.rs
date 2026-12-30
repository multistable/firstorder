// SPDX-License-Identifier: Apache-2.0
//! `automation create` where its unit ends otherwise than kept, and the same line after it: held here since no caller can show it, as the program cannot be handed a store whose unit's end the test chooses.

use std::fs::{self, Permissions};
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};

use access_application::{Bearer, Store as _, Token};
use access_ports::Found;
use board_application::Failure;
use board_infrastructure::PostgresStore;
use cli::{Asked, Automating, FirstToken, Refused};
use pg::{Address, Bound, DatabaseRoles, TestDatabase};
use serde_json::{Value, json};
use wire::access::AutomationMade;
use wire::{Code, Credentials, Open};

use super::unfinished;
use crate::lossy::{Ends, Lossy};
use crate::refused::parts;
use crate::{org, tables};

/// The address of the server that each line names.
const SERVER: &str = "http://127.0.0.1:7171";

/// Returns the making of the automation `id` of `acme`, whose token goes to `file`.
fn automating(id: &str, file: &Path) -> Automating {
    Automating {
        organisation: "acme".parse().unwrap(),
        id: id.parse().unwrap(),
        first_token: FirstToken {
            file: file.to_owned(),
            server: SERVER.to_owned(),
        },
    }
}

/// A database of the program's tables that keeps `acme`, and a folder of its own, where the token of each automation goes to a file of the automation's id.
struct Place {
    /// The database.
    test: TestDatabase,
    /// The address that a refusal shows of it.
    shown: Address,
    /// The folder.
    folder: PathBuf,
}

impl Place {
    /// Makes the database, `acme` on it, whose first admin is Ada, and the folder, which is empty.
    async fn made() -> Self {
        let DatabaseRoles { callers, platform } = TestDatabase::ROLES;
        let test = TestDatabase::create_with(TestDatabase::TIMEOUTS, &[callers, platform])
            .await
            .unwrap();
        let shown = Address::read("postgresql://firstorder@localhost/firstorder").unwrap();
        tables::migrated(test.database(), TestDatabase::ROLES, &shown, "migrate")
            .await
            .unwrap();
        let asked = Asked {
            id: "acme".parse().unwrap(),
            admin: "ada@example.com".parse().unwrap(),
        };
        org::made(test.database(), &asked, &shown, "org create")
            .await
            .unwrap();
        let folder = std::env::temp_dir().join(format!("firstorder-automation-{}", test.name()));
        fs::create_dir_all(&folder).unwrap();
        Self {
            test,
            shown,
            folder,
        }
    }

    /// Returns `acme`'s part of the database, as the migrations' database role takes it.
    fn bound(&self) -> Bound {
        access_infrastructure::bound(self.test.database().clone(), &"acme".parse().unwrap())
    }

    /// Returns where the token of the automation `id` goes.
    fn file(&self, id: &str) -> PathBuf {
        self.folder.join(id)
    }

    /// Makes the automation `id` of `acme`, its token to its file, by the line that is the same each time, on the store that [`makes_to`](Self::makes_to) says.
    async fn makes(&self, id: &str, ends: Option<Ends>) -> Result<AutomationMade, Box<Refused>> {
        self.makes_to(id, &self.file(id), ends).await
    }

    /// Makes the automation `id` of `acme`, its token to `file`: on a board's store whose unit ends as `ends` says, or, where it says nothing, on the program's own.
    async fn makes_to(
        &self,
        id: &str,
        file: &Path,
        ends: Option<Ends>,
    ) -> Result<AutomationMade, Box<Refused>> {
        let automating = automating(id, file);
        let (bound, shown) = (self.bound(), &self.shown);
        match ends {
            None => super::made(bound, shown, &automating, PostgresStore::new).await,
            Some(ends) => {
                let lossy = |bound| Lossy {
                    store: PostgresStore::new(bound),
                    ends,
                };
                super::made(bound, shown, &automating, lossy).await
            }
        }
    }

    /// Returns the text of the file of the automation `id`, none where there is no file.
    fn text(&self, id: &str) -> Option<String> {
        fs::read_to_string(self.file(id)).ok()
    }

    /// Returns what the store finds of the token that `text`, the text of a token's file, holds beside [`SERVER`].
    async fn found(&self, text: &str) -> Found {
        let credentials: Credentials = toml::from_str(text).unwrap();
        assert_eq!(credentials.url, SERVER);
        let token = Token::read(&credentials.token).unwrap();
        let access = access_infrastructure::PostgresStore::new(self.bound());
        access.token(&token.hash()).await.unwrap()
    }

    /// Removes the database and the folder.
    async fn removed(self) {
        fs::remove_dir_all(&self.folder).unwrap();
        self.test.remove().await.unwrap();
    }
}

/// A making whose answer was lost leaves the token's file, whether the database kept the automation or not, since the program cannot tell; and its refusal says so, and how to tell.
///
/// Scenario: `deploys` of `acme` is made where the board's store keeps the unit and then answers that the connection went; and `checks` where the store drops the unit and answers the same.
///
/// Expected behavior:
/// - each is refused `answer_lost`, saying that the making was sent and its answer lost, that the automation and its token may both have been kept, or neither, and that the file is left, with the database, the organisation, the automation and the file in its details;
/// - each fix says to run the same line again, and what each of the two refusals that it is then given means;
/// - each file is left, with the server's address and a token, which the refusal does not hold: the store finds that of `deploys` live, an automation's, and does not know that of `checks`.
#[tokio::test]
async fn a_lost_answer_leaves_the_file() {
    let place = Place::made().await;
    let mut met = Vec::new();
    for (id, ends) in [
        ("deploys", Ends::KeptThenLost),
        ("checks", Ends::DroppedThenLost),
    ] {
        let refused = place.makes(id, Some(ends)).await.unwrap_err();
        let text = place.text(id);
        let found = match &text {
            Some(text) => Some(place.found(text).await),
            None => None,
        };
        let file = place.file(id).display().to_string();
        met.push((id, file, parts(&refused), text, found));
    }
    let shown = place.shown.to_string();
    place.removed().await;

    let mut left = Vec::new();
    for (id, file, refused, text, found) in met {
        assert!(text.is_some(), "the file of `{id}` is gone");
        let expected = (
            Open::Known(Code::AnswerLost),
            format!(
                "The making of the automation `{id}` of the organisation `acme` was sent to the database at `{shown}`, and its answer was lost: the automation and its token may both have been kept, or neither, and which it was is not known. The file `{file}`, which holds that token, is left."
            ),
            format!(
                "Run the same line again, with that file where it is, once this machine reaches the database: it makes nothing, and says whether the automation is there. Refused `usage` for the file, it is not, and nothing was kept: remove the file, and run the line once more. Refused `already_exists`, it is: call the server with the token in `{file}`, which is the automation's own unless the server does not know it, as where another run has made the automation since, with another file."
            ),
            json!({"database": shown, "organisation": "acme", "automation": id, "file": file}),
        );
        assert_eq!(refused, expected);
        left.push(found);
    }
    assert!(
        matches!(
            left.as_slice(),
            [
                Some(Found::Live(Bearer::Automation(_))),
                Some(Found::NotKept)
            ]
        ),
        "{left:?}"
    );
}

/// The refusal of `deploys` of `acme`, which is made already, by the line whose token goes to `file`, on the database at `shown`, as [`parts`] reads it: it says how to tell whose the token in the file is, and never whose it is, since it looks in no file.
fn is_made(shown: &Address, file: &Path) -> (Open<Code>, String, String, Value) {
    let file = file.display().to_string();
    (
        Open::Known(Code::AlreadyExists),
        "The automation `deploys` of the organisation `acme` is there already, and an id is given once, so no other is made.".to_owned(),
        format!(
            "Where an earlier run that was to make it was refused `answer_lost`, or was cut short, that run may have made it: call the server with the token in the file that it wrote, which is `{file}` where it was this same line. Where it wrote none, or the server does not know that token, another run made the automation, and the file of that one holds its token. Where you have no file that holds its token, make the automation under another id."
        ),
        json!({"database": shown.to_string(), "organisation": "acme", "automation": "deploys", "file": file}),
    )
}

/// The same line after a lost answer makes nothing and says whether the automation is there: that it is made, with how to tell whether the token in the file is its own; or that nothing was kept, and that the file which this line left is to be removed. It leaves the file in each, and once that of the second is removed the line makes the automation.
///
/// Scenario: the answer is lost of the making of `deploys`, which was kept, and of `checks`, which was not; each is made again by the same line, on a store that loses nothing; and then the file of `checks` is removed, and it is made once more.
///
/// Expected behavior:
/// - the second `deploys` is refused `already_exists`, with a fix that says to call the server with the token in its file, which the store finds live, that automation's; the second `checks` is refused `usage`, saying that the organisation has none, with a fix that says to remove a file that this line left and run it again, and to leave one that another line wrote; each names the file in its details;
/// - each file is left as it was;
/// - the third `checks` is made, and its new file holds a token that is live, that automation's.
#[tokio::test]
async fn the_same_line_after_a_lost_answer_says_which_it_was_and_leaves_the_file() {
    let place = Place::made().await;
    let (mut met, mut texts) = (Vec::new(), Vec::new());
    for (id, ends) in [
        ("deploys", Ends::KeptThenLost),
        ("checks", Ends::DroppedThenLost),
    ] {
        let lost = place.makes(id, Some(ends)).await.unwrap_err();
        let before = place.text(id);
        let again = place.makes(id, None).await.unwrap_err();
        met.push((parts(&lost).0, parts(&again)));
        texts.push((before, place.text(id)));
    }
    fs::remove_file(place.file("checks")).ok();
    let made = place.makes("checks", None).await;
    let text = place.text("checks").unwrap();
    let found = place.found(&text).await;
    let its_own = place.found(&place.text("deploys").unwrap()).await;
    let is_made = is_made(&place.shown, &place.file("deploys"));
    let checks = place.file("checks").display().to_string();
    let shown = place.shown.to_string();
    place.removed().await;

    let is_not = (
        Open::Known(Code::Usage),
        format!(
            "The file `{checks}` exists already, and a first token goes to a new file alone, so no automation is made, and the organisation `acme` has none `checks`."
        ),
        "Where an earlier run of this same line, on the same database, wrote that file, and was then refused `answer_lost` or cut short, the token in it opens nothing: remove the file, and run the line again. Where another line wrote it, or you do not know which did, leave it as it is, since it may be the only copy of a token that is good, and give `--first-token` a file that does not exist.".to_owned(),
        json!({"database": shown, "organisation": "acme", "automation": "checks", "file": checks}),
    );
    let lost = || Open::Known(Code::AnswerLost);
    assert_eq!(met, [(lost(), is_made), (lost(), is_not)]);
    for (before, after) in texts {
        assert_eq!(before, after, "the second run changed the file");
    }
    assert!(
        matches!(its_own, Found::Live(Bearer::Automation(_))),
        "{its_own:?}"
    );
    let made = made.unwrap();
    assert_eq!(found, Found::Live(Bearer::Automation(made.actor)));
}

/// Where another run made the automation after the first one's answer was lost, the first line again does not say that the token in its file is good, since it is not: it says how to tell, by the server, and where the good one is then.
///
/// Scenario: the answer is lost of the making of `deploys`, of which the database kept nothing; `deploys` is made by a line that names another file; and the first line is run again.
///
/// Expected behavior:
/// - the last is refused `already_exists`, by the words by which it is refused where the lost run made the automation: the token in its file may be the automation's, and where the server does not know it, another run made the automation, whose file holds the token;
/// - each file is left as it was: the store does not know the token of the first, and finds that of the other live, the automation's.
#[tokio::test]
async fn a_files_token_is_not_called_good_where_another_run_made_the_automation() {
    let place = Place::made().await;
    let other = place.file("other");

    let lost = place.makes("deploys", Some(Ends::DroppedThenLost)).await;
    let before = place.text("deploys").unwrap();
    let made = place.makes_to("deploys", &other, None).await;
    let good = place.text("other").unwrap();
    let again = place.makes("deploys", None).await;
    let left = [place.text("deploys"), place.text("other")];
    let found = [place.found(&before).await, place.found(&good).await];
    let is_made = is_made(&place.shown, &place.file("deploys"));
    place.removed().await;

    let (code, ..) = parts(&lost.unwrap_err());
    assert_eq!(code, Open::Known(Code::AnswerLost));
    assert_eq!(parts(&again.unwrap_err()), is_made);
    assert_eq!(left, [Some(before), Some(good)]);
    let its_own = Found::Live(Bearer::Automation(made.unwrap().actor));
    assert_eq!(found, [Found::NotKept, its_own]);
}

/// A making that the database refused to keep leaves no file, since it is known that nothing was kept, so that the same line makes the automation once the cause is gone.
///
/// Scenario: `deploys` of `acme` is made where the board's store drops the unit and answers that the database refused to keep it; and again, on a store that keeps it.
///
/// Expected behavior:
/// - the first is refused `bug`, naming the automation's making, and leaves no file;
/// - the second makes it, and its file holds its token.
#[tokio::test]
async fn an_automation_that_the_store_refused_to_keep_leaves_no_file() {
    let place = Place::made().await;

    let refused = place.makes("deploys", Some(Ends::Refused)).await;
    let is_left = place.file("deploys").exists();
    let made = place.makes("deploys", None).await;
    let text = place.text("deploys").unwrap();
    let found = place.found(&text).await;
    place.removed().await;

    let (code, message, _, _) = parts(&refused.unwrap_err());
    assert_eq!(code, Open::Known(Code::Bug));
    assert!(message.starts_with("The automation's making"), "{message}");
    assert!(!is_left, "a file is left");
    let made = made.unwrap();
    assert_eq!(found, Found::Live(Bearer::Automation(made.actor)));
}

/// Where the database refused to keep the unit, and the file cannot be removed, the refusal names the file and says that it holds what was not kept, so that nobody takes its token for a good one.
///
/// Scenario: the file of `deploys` is there, in a folder that is then shut to writes; and its unit ends with the database's refusal to keep it.
///
/// Expected behavior:
/// - it is refused `bug`, saying that the file, which it names, holds what was not kept and was not removed;
/// - the file is left.
#[test]
fn a_file_that_cannot_be_removed_is_told_as_what_was_not_kept() {
    let place = std::env::temp_dir().join(format!("firstorder-automation-{}", std::process::id()));
    fs::create_dir_all(&place).unwrap();
    let file = place.join("deploys");
    fs::write(&file, "").unwrap();
    let shown = Address::read("postgresql://firstorder@localhost/firstorder").unwrap();
    let corrupt = Failure::Corrupt("The database refused to keep the unit.".to_owned());

    fs::set_permissions(&place, Permissions::from_mode(0o500)).unwrap();
    let is_shut = fs::write(place.join("other"), "").is_err();
    let refused = unfinished(corrupt, &automating("deploys", &file), &shown);
    let is_left = file.exists();
    fs::set_permissions(&place, Permissions::from_mode(0o700)).unwrap();
    fs::remove_dir_all(&place).unwrap();

    assert!(
        is_shut,
        "this test's user writes in a folder of mode 0500, so the test cannot show a file that cannot be removed: run it as a user that the folder's mode binds"
    );
    let (code, message, _, _) = parts(&refused);
    assert_eq!(code, Open::Known(Code::Bug));
    let begins = format!(
        "The file `{}`, which holds what was not kept, was not removed: ",
        file.display()
    );
    assert!(message.starts_with(&begins), "{message}");
    assert!(is_left, "the file is gone");
}
