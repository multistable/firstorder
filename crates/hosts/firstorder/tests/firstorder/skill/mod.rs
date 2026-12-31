// SPDX-License-Identifier: Apache-2.0
//! `skill install`, run by the built program in folders of the tests' own: what it writes over, and what it leaves as it was.

use std::fs;
use std::os::unix::fs::symlink;
use std::path::{Path, PathBuf};

use serde_json::{Value, json};

use crate::running::{ended, program};
use crate::schema::admitted;

/// The schema of `skill install`, as the repository holds it.
const INSTALL: &str = include_str!("../../../../../../contracts/skill-install.json");

/// The schema of `skill show`, as the repository holds it.
const SHOW: &str = include_str!("../../../../../../contracts/skill-show.json");

/// The folder that the skill is written to, from a repository's root.
const FOLDER: &str = ".claude/skills/using-the-board";

/// The file that it is written to, from a repository's root.
const FILE: &str = ".claude/skills/using-the-board/SKILL.md";

/// The version of the program that the tests run, which stamps what it writes.
const VERSION: &str = env!("CARGO_PKG_VERSION");

/// A page as a program of version 0.0.9 wrote it. Its digest is worked out apart from the program, by `shasum -a 256` of the same page with an empty stamp, so that a program which takes digests another way knows none of the pages written before it, and fails here.
const OLDER: &str = "---\nname: using-the-board\nmetadata: {firstorder: \"0.0.9 61001080b1f6\"}\n---\n\nThe words of an older version.\n";

/// Returns a new folder of the test's own, named `name`, with nothing in it.
fn folder(name: &str) -> PathBuf {
    let folder = PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
        .join("firstorder-skill-install")
        .join(name);
    if folder.exists() {
        fs::remove_dir_all(&folder).unwrap();
    }
    fs::create_dir_all(&folder).unwrap();
    folder
}

/// Returns a new folder of the test's own, named `name`, that is a repository's root: it holds a `.git` and nothing else.
fn repository(name: &str) -> PathBuf {
    let root = folder(name);
    fs::create_dir(root.join(".git")).unwrap();
    root
}

/// Returns a repository's root, as [`repository`] makes one, that holds `page` as the skill's file.
fn holding(name: &str, page: &str) -> PathBuf {
    let root = repository(name);
    fs::create_dir_all(root.join(FOLDER)).unwrap();
    fs::write(root.join(FILE), page).unwrap();
    root
}

/// Runs `skill install` in `folder` to its end, and returns its exit status and its answer, which its contract admits.
fn installed(folder: &Path) -> (Option<i32>, Value) {
    let (exit, answer) = ended(program(&["skill", "install"]).current_dir(folder));
    assert!(admitted(INSTALL, &answer), "{answer}");
    (exit, answer)
}

/// Returns the skill's page as `skill show` gives it, whose answer its contract admits.
fn shown() -> String {
    let (_, answer) = ended(&mut program(&["skill", "show", "using-the-board"]));
    assert!(admitted(SHOW, &answer), "{answer}");
    answer["result"]["text"].as_str().unwrap().to_owned()
}

/// Returns what `skill install` answers where it wrote the page, in the place of one of the version `replaced` where one stood there.
fn written(replaced: Option<&str>) -> Value {
    let mut result = json!({"name": "using-the-board", "file": FILE, "version": VERSION});
    if let Some(replaced) = replaced {
        result["replaced"] = json!(replaced);
    }
    json!({
        "ok": true,
        "command": "firstorder skill install",
        "result": result,
        "next_actions": [],
    })
}

/// The skill is written where a repository holds none, byte for byte as `skill show` gives it, and written again over itself.
///
/// Scenario: in a folder that holds a `.git` alone, the program runs `skill install`, and then once more.
///
/// Expected behavior:
/// - each exits 0; the first says where it wrote which skill, of which version, and the second also that a page of the same version stood there;
/// - after each, the file holds what `skill show` gives.
#[test]
fn the_skill_is_written_where_none_stands_and_again_over_itself() {
    let root = repository("over nothing");
    let page = shown();

    let first = installed(&root);
    let first_page = fs::read_to_string(root.join(FILE)).unwrap();
    let second = installed(&root);
    let second_page = fs::read_to_string(root.join(FILE)).unwrap();

    assert_eq!(first, (Some(0), written(None)));
    assert_eq!(second, (Some(0), written(Some(VERSION))));
    assert_eq!(first_page, page);
    assert_eq!(second_page, page);
}

/// A page that a program of another version wrote gives way to this program's.
///
/// Scenario: a repository holds a page of other words that a program of version 0.0.9 stamped, and the program runs `skill install` there.
///
/// Expected behavior:
/// - it exits 0, and says that a page of version 0.0.9 stood there;
/// - the file holds what `skill show` gives.
#[test]
fn a_page_of_another_version_gives_way() {
    let root = holding("over an older", OLDER);

    let answered = installed(&root);

    assert_eq!(answered, (Some(0), written(Some("0.0.9"))));
    assert_eq!(fs::read_to_string(root.join(FILE)).unwrap(), shown());
}

/// A page that somebody changed, or that no program wrote, is refused and left as it was.
///
/// Scenario: a repository holds, in turn, this program's page with a line more at its end, a page of version 0.0.9 with one word changed, one whose stamp is empty, and one with no stamp; the program runs `skill install` over each.
///
/// Expected behavior:
/// - each is refused `usage`, exits 2, names the file in its details, and says whom to ask before the page goes;
/// - the file holds what it held.
#[test]
fn a_page_that_somebody_changed_is_left_as_it_was() {
    let pages = [
        format!("{}\nRun our own checks too.\n", shown()),
        OLDER.replace("older", "elder"),
        OLDER.replace("0.0.9 61001080b1f6", ""),
        "---\nname: using-the-board\n---\n\nOur own words.\n".to_owned(),
    ];

    for page in pages {
        let root = holding("over a changed one", &page);

        let (exit, answer) = installed(&root);

        assert_eq!(answer["error"]["code"], "usage", "{answer}");
        assert_eq!(
            answer["error"]["message"],
            format!(
                "`{FILE}` holds a page that was changed since a program wrote it, or that no program wrote."
            )
        );
        assert_eq!(answer["error"]["details"], json!({"file": FILE}));
        assert_eq!(
            answer["fix"],
            "Compare it with what `skill show using-the-board` gives, and ask whoever changed it whether it may go; only then move it elsewhere, and run `skill install` again."
        );
        assert_eq!(exit, Some(2));
        assert_eq!(fs::read_to_string(root.join(FILE)).unwrap(), page);
    }
}

/// The skill is written at a repository's root alone, where every agent that works in the repository finds it.
///
/// Scenario: the program runs `skill install` in a folder that holds no `.git`, and in a folder below a repository's root.
///
/// Expected behavior:
/// - each is refused `usage`, exits 2, and says where to run it;
/// - nothing is written in either.
#[test]
fn a_folder_that_is_no_repositorys_root_is_refused() {
    let below = repository("below a root").join("docs");
    fs::create_dir(&below).unwrap();

    for folder in [folder("no repository"), below] {
        let (exit, answer) = installed(&folder);

        assert_eq!(answer["error"]["code"], "usage", "{answer}");
        assert_eq!(
            answer["error"]["message"],
            "This folder is no repository's root: it holds no `.git`."
        );
        assert_eq!(
            answer["fix"],
            "Run `skill install` at the root of the repository that the agent works in."
        );
        assert_eq!(exit, Some(2));
        assert_eq!(fs::read_dir(&folder).unwrap().count(), 0);
    }
}

/// A file that the program cannot read, or cannot make, is refused with what the system says, and nothing is written elsewhere in its place.
///
/// Scenario: the program runs `skill install` in three repositories: in the first `.claude` is a file; in the second the skill's file holds the byte 0xE9, which is no UTF-8; and in the third it is a link to a file that is not there.
///
/// Expected behavior:
/// - each is refused `usage`, exits 2, names the file in its details, and says first that it cannot be read or written;
/// - the first two files hold what they held, and the file that the link names is not made.
#[test]
fn a_file_that_cannot_be_read_or_made_is_refused_with_what_the_system_says() {
    let barred = repository("no folder can be made");
    fs::write(barred.join(".claude"), "Ours.\n").unwrap();
    let no_text = holding("no text", "");
    fs::write(no_text.join(FILE), [0xE9]).unwrap();
    let linked = repository("a link to nothing");
    fs::create_dir_all(linked.join(FOLDER)).unwrap();
    symlink(linked.join("elsewhere.md"), linked.join(FILE)).unwrap();

    for root in [&barred, &no_text, &linked] {
        let (exit, answer) = installed(root);

        let message = answer["error"]["message"].as_str().unwrap();
        assert_eq!(answer["error"]["code"], "usage", "{answer}");
        assert!(
            message.starts_with(&format!("`{FILE}` cannot be read or written: ")),
            "{message}"
        );
        assert_eq!(answer["error"]["details"], json!({"file": FILE}));
        assert_eq!(exit, Some(2));
    }

    assert_eq!(fs::read(barred.join(".claude")).unwrap(), b"Ours.\n");
    assert_eq!(fs::read(no_text.join(FILE)).unwrap(), [0xE9]);
    assert!(!linked.join("elsewhere.md").exists());
}
