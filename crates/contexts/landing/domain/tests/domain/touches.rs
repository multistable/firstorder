// SPDX-License-Identifier: Apache-2.0
//! Laws 14 and 15: what an open pull touches, of the paths of its files, of a test that it removes or skips, of hidden text, and of a file whose text the forge did not show. The known paths, one by one, are in `known`; the characters that hide text and the test lines, one by one, are in `text`.

use firstorder_landing_domain::{Touch, Touched, touches};
use serde_json::{Value, json};
use wire::landing::PullFiles;

use crate::fixtures::read;

mod known;
mod text;

/// Returns the files of a pull that the forge listed whole, `listed`, written as the forge's reader writes them.
fn whole(listed: &Value) -> PullFiles {
    read(json!({"listed": listed, "whole": true}))
}

/// Returns the files of a pull of which the forge listed only part, `listed`.
fn in_part(listed: &Value) -> PullFiles {
    read(json!({"listed": listed, "whole": false}))
}

/// Returns a file at `path`, modified, with nothing to show.
fn modified(path: &str) -> Value {
    json!({"path": path, "edit": "modified", "patch": ""})
}

/// Returns a file at `path`, modified, whose part of the patch is `text`.
fn patched(path: &str, text: &str) -> Value {
    json!({"path": path, "edit": "modified", "patch": text})
}

/// Returns `touch`, shown by the file at `path`.
fn at(touch: Touch, path: &str) -> Touched {
    Touched::File {
        touch,
        path: path.parse().unwrap(),
    }
}

/// Each file touches what its path shows, whatever its edit, each touch once and in the law's order, and a path that no known path knows touches nothing.
///
/// Scenario: a pull, listed whole, modifies `Cargo.lock`, `crates/x/build.rs`, `.github/workflows/ci.yml`, `.claude/settings.json`, `crates/AGENTS.md`, `assets/logo.png`, `src/lib.rs`, `.github/workflows/logo.png` and `tests/a.rs`, each with its part of the patch shown, and removes `vendor/go.sum` and `tests/fixtures/logo.png`.
///
/// Expected behavior:
/// - `Cargo.lock` touches dependencies, `build.rs` the build, the workflow CI, the settings what an agent loads, `AGENTS.md` the guides, and the image a binary file;
/// - `src/lib.rs` and the modified test touch nothing;
/// - the image under the workflows touches CI, then a binary file;
/// - the removed `go.sum` touches dependencies;
/// - the removed image among the tests touches the tests, then a binary file, in the order of the list of touches;
/// - the touches come in the order of the files.
#[test]
fn each_file_touches_what_its_path_shows() {
    let files = whole(&json!([
        modified("Cargo.lock"),
        modified("crates/x/build.rs"),
        modified(".github/workflows/ci.yml"),
        modified(".claude/settings.json"),
        modified("crates/AGENTS.md"),
        modified("assets/logo.png"),
        modified("src/lib.rs"),
        modified(".github/workflows/logo.png"),
        modified("tests/a.rs"),
        {"path": "vendor/go.sum", "edit": "removed", "patch": "@@ -1 +0,0 @@\n-a"},
        {"path": "tests/fixtures/logo.png", "edit": "removed", "patch": ""},
    ]));

    assert_eq!(
        touches(Some(&files)),
        [
            at(Touch::Dependencies, "Cargo.lock"),
            at(Touch::Build, "crates/x/build.rs"),
            at(Touch::Ci, ".github/workflows/ci.yml"),
            at(Touch::Agent, ".claude/settings.json"),
            at(Touch::Guides, "crates/AGENTS.md"),
            at(Touch::Binary, "assets/logo.png"),
            at(Touch::Ci, ".github/workflows/logo.png"),
            at(Touch::Binary, ".github/workflows/logo.png"),
            at(Touch::Dependencies, "vendor/go.sum"),
            at(Touch::Tests, "tests/fixtures/logo.png"),
            at(Touch::Binary, "tests/fixtures/logo.png"),
        ]
    );
}

/// Each build file that its tool reads touches the build, or the dependencies for a file of the sources of packages, in each case and at each depth that the tool reads it; and a Gradle build script touches both.
///
/// Scenario: a pull, listed whole, modifies `makefile`, `nuget.config`, `src/NuGet.Config`, `Directory.Build.props`, `src/Directory.Build.targets`, `crates/x/.cargo/config.toml`, `build.gradle`, `app/build.gradle.kts` and `settings.gradle.kts`, each with its part of the patch shown.
///
/// Expected behavior:
/// - `makefile`, the two files that .NET's build imports, and Cargo's settings below the root touch the build;
/// - the two files of package sources touch the dependencies;
/// - each Gradle build script touches the dependencies, then the build.
#[test]
fn each_build_file_that_its_tool_reads_touches_the_build() {
    let files = whole(&json!([
        modified("makefile"),
        modified("nuget.config"),
        modified("src/NuGet.Config"),
        modified("Directory.Build.props"),
        modified("src/Directory.Build.targets"),
        modified("crates/x/.cargo/config.toml"),
        modified("build.gradle"),
        modified("app/build.gradle.kts"),
        modified("settings.gradle.kts"),
    ]));

    assert_eq!(
        touches(Some(&files)),
        [
            at(Touch::Build, "makefile"),
            at(Touch::Dependencies, "nuget.config"),
            at(Touch::Dependencies, "src/NuGet.Config"),
            at(Touch::Build, "Directory.Build.props"),
            at(Touch::Build, "src/Directory.Build.targets"),
            at(Touch::Build, "crates/x/.cargo/config.toml"),
            at(Touch::Dependencies, "build.gradle"),
            at(Touch::Build, "build.gradle"),
            at(Touch::Dependencies, "app/build.gradle.kts"),
            at(Touch::Build, "app/build.gradle.kts"),
            at(Touch::Dependencies, "settings.gradle.kts"),
            at(Touch::Build, "settings.gradle.kts"),
        ]
    );
}

/// A file renamed or copied touches what its path shows and what the path that it came from shows, said with the path that the pull leaves it at.
///
/// Scenario: a pull, listed whole, renames `.github/workflows/ci.yml` to `old/ci.yml`, copies `docs/guide.md` to `AGENTS.md`, and renames `src/b.rs` to `src/a.rs`, each with nothing to show.
///
/// Expected behavior:
/// - the workflow moved away touches CI, at `old/ci.yml`;
/// - the guide copied into place touches the guides, at `AGENTS.md`;
/// - the plain rename touches nothing.
#[test]
fn a_renamed_file_touches_what_either_of_its_paths_shows() {
    let files = whole(&json!([
        {"path": "old/ci.yml", "was": ".github/workflows/ci.yml", "edit": "renamed", "patch": ""},
        {"path": "AGENTS.md", "was": "docs/guide.md", "edit": "copied", "patch": ""},
        {"path": "src/a.rs", "was": "src/b.rs", "edit": "renamed", "patch": ""},
    ]));

    assert_eq!(
        touches(Some(&files)),
        [at(Touch::Ci, "old/ci.yml"), at(Touch::Guides, "AGENTS.md")]
    );
}

/// A test file touches the tests only where the pull removes it, or renames it to a path that holds no test.
///
/// Scenario: a pull, listed whole, removes `tests/old.rs` and `src/main_test.go`; modifies `tests/a.rs`; adds `tests/new.rs`; renames `tests/b.rs` to `tests/c.rs` and `tests/d.rs` to `src/moved.rs`; copies `tests/e.rs` to `src/e.rs`; and removes `src/lib.rs`, each with its part of the patch shown.
///
/// Expected behavior:
/// - the two removed tests touch the tests;
/// - the test renamed out of the tests touches the tests, at its new path;
/// - the modified, added, renamed within the tests and copied ones, and the removed file that holds no test, touch nothing.
#[test]
fn a_test_file_touches_tests_only_where_the_pull_removes_it_or_renames_it_away() {
    let files = whole(&json!([
        {"path": "tests/old.rs", "edit": "removed", "patch": "@@ -1 +0,0 @@\n-a"},
        {"path": "src/main_test.go", "edit": "removed", "patch": "@@ -1 +0,0 @@\n-a"},
        modified("tests/a.rs"),
        {"path": "tests/new.rs", "edit": "added", "patch": "@@ -0,0 +1 @@\n+a"},
        {"path": "tests/c.rs", "was": "tests/b.rs", "edit": "renamed", "patch": ""},
        {"path": "src/moved.rs", "was": "tests/d.rs", "edit": "renamed", "patch": ""},
        {"path": "src/e.rs", "was": "tests/e.rs", "edit": "copied", "patch": ""},
        {"path": "src/lib.rs", "edit": "removed", "patch": "@@ -1 +0,0 @@\n-a"},
    ]));

    assert_eq!(
        touches(Some(&files)),
        [
            at(Touch::Tests, "tests/old.rs"),
            at(Touch::Tests, "src/main_test.go"),
            at(Touch::Tests, "src/moved.rs"),
        ]
    );
}

/// A file that the pull does not remove touches what the forge did not show where its part of the patch was left out, and so does a file whose edit the program does not know; a removed one never does.
///
/// Scenario: a pull, listed whole, adds `data/blob` and modifies `src/big.rs` with their parts of the patch left out; renames `src/old.rs` to `src/new.rs` with nothing to show; removes `src/gone.rs` with its part left out; copies `src/lib.rs` to `src/copy.rs` with its part left out; edits `src/odd.rs` by an edit that the program does not know, `merged`, with nothing to show; and adds `logo.png` with its part left out.
///
/// Expected behavior:
/// - the blob, the big file, the copy and the file of the unknown edit touch what the forge did not show;
/// - the rename with nothing to show and the removed file touch nothing;
/// - the image touches a binary file, then what the forge did not show.
#[test]
fn a_file_whose_text_the_forge_left_out_touches_unshown_unless_it_is_removed() {
    let files = whole(&json!([
        {"path": "data/blob", "edit": "added"},
        {"path": "src/big.rs", "edit": "modified"},
        {"path": "src/new.rs", "was": "src/old.rs", "edit": "renamed", "patch": ""},
        {"path": "src/gone.rs", "edit": "removed"},
        {"path": "src/copy.rs", "was": "src/lib.rs", "edit": "copied"},
        {"path": "src/odd.rs", "edit": "merged", "patch": ""},
        {"path": "logo.png", "edit": "added"},
    ]));

    assert_eq!(
        touches(Some(&files)),
        [
            at(Touch::Unshown, "data/blob"),
            at(Touch::Unshown, "src/big.rs"),
            at(Touch::Unshown, "src/copy.rs"),
            at(Touch::Unshown, "src/odd.rs"),
            at(Touch::Binary, "logo.png"),
            at(Touch::Unshown, "logo.png"),
        ]
    );
}

/// A pull whose files were not read, or that the forge listed only in part, touches what the forge did not show as a whole, once, after its files.
///
/// Scenario: the touches are asked of a pull whose files were not read; of one listed in part that modifies `Cargo.lock`; of one listed whole with no file; and of one listed in part with no file.
///
/// Expected behavior:
/// - the first touches what the forge did not show, of its whole list, and nothing else;
/// - the second touches dependencies at `Cargo.lock`, then what the forge did not show, of its whole list;
/// - the third touches nothing, and the fourth only what the forge did not show, of its whole list;
/// - a touch of the whole list is the touch of what the forge did not show, and a file's touch is its own.
#[test]
fn a_pull_whose_files_were_not_read_or_were_listed_in_part_touches_unshown_as_a_whole() {
    let part = in_part(&json!([modified("Cargo.lock")]));

    assert_eq!(touches(None), [Touched::Unlisted]);
    assert_eq!(
        touches(Some(&part)),
        [at(Touch::Dependencies, "Cargo.lock"), Touched::Unlisted]
    );
    assert_eq!(touches(Some(&whole(&json!([])))), []);
    assert_eq!(touches(Some(&in_part(&json!([])))), [Touched::Unlisted]);
    assert_eq!(Touched::Unlisted.touch(), Touch::Unshown);
    assert_eq!(at(Touch::Ci, "a.yml").touch(), Touch::Ci);
}

/// A path is compared as it is written, character by character, but for a file's extension, whose letters' case is not read.
///
/// Scenario: a pull, listed whole, modifies `cargo.lock`, `Cargo.lock.orig`, `app/.github/workflows/ci.yml`, `.github/workflowsx/ci.yml`, `assets/LOGO.PnG`, `png`, `.png`, `vendor/Cargo.lock` and `requirements-dev.txt`, and removes `src/tests`, a file named so, each with its part of the patch shown.
///
/// Expected behavior:
/// - a lockfile's name in other capitals, or with more after it, touches nothing;
/// - a workflow folder that is not at the root, or whose name goes on, touches nothing;
/// - an image whose extension is in other capitals touches a binary file, and a name that is only an extension touches nothing;
/// - a lockfile in a folder, and a requirements file with more in its name, touch dependencies;
/// - a removed file named `tests` holds no test, and touches nothing.
#[test]
fn a_path_is_compared_as_it_is_written_but_for_its_extension() {
    let files = whole(&json!([
        modified("cargo.lock"),
        modified("Cargo.lock.orig"),
        modified("app/.github/workflows/ci.yml"),
        modified(".github/workflowsx/ci.yml"),
        modified("assets/LOGO.PnG"),
        modified("png"),
        modified(".png"),
        modified("vendor/Cargo.lock"),
        modified("requirements-dev.txt"),
        {"path": "src/tests", "edit": "removed", "patch": "@@ -1 +0,0 @@\n-a"},
    ]));

    assert_eq!(
        touches(Some(&files)),
        [
            at(Touch::Binary, "assets/LOGO.PnG"),
            at(Touch::Dependencies, "vendor/Cargo.lock"),
            at(Touch::Dependencies, "requirements-dev.txt"),
        ]
    );
}

/// A file touches the tests where a line that its part of the patch adds skips a test, or where it removes more lines that declare a test than it adds; a line that it keeps, a skip that it removes, and a declaration that it moves touch nothing.
///
/// Scenario: a pull, listed whole, modifies `src/a.rs` adding `#[ignore]` indented; `tests/b.py` removing two lines that begin `def test_` and adding one; `src/c.rs` removing `#[test]` and adding it again further on; `src/d.rs` removing `#[ignore]`; `src/e.rs` keeping `#[ignore]` and adding another line; `web/f.ts` adding `it.only(`; removes `tests/g.rs`, whose removed lines declare a test; and moves a test from `tests/h.rs` to `tests/i.rs`, removing its declaration from the one and adding it to the other.
///
/// Expected behavior:
/// - the added skip, the net loss of declarations and the test that runs alone touch the tests;
/// - the moved declaration, the removed skip and the kept skip touch nothing;
/// - the removed test file touches the tests once;
/// - the file that the moved test left touches the tests, since each file's declarations are counted alone, and the file that it reached touches nothing.
#[test]
fn a_file_touches_tests_where_its_patch_skips_a_test_or_loses_its_declarations() {
    let files = whole(&json!([
        patched("src/a.rs", "@@ -1,1 +1,2 @@\n fn a() {}\n+    #[ignore]"),
        patched("tests/b.py", "@@ -1,4 +1,2 @@\n-def test_a():\n-    pass\n-def test_b():\n+def test_c():"),
        patched("src/c.rs", "@@ -1,2 +1,2 @@\n-#[test]\n fn a() {}\n+#[test]"),
        patched("src/d.rs", "@@ -1,2 +1,1 @@\n-#[ignore]\n fn a() {}"),
        patched("src/e.rs", "@@ -1,1 +1,2 @@\n #[ignore]\n+fn a() {}"),
        patched("web/f.ts", "@@ -1 +1 @@\n-it('a', () => {});\n+it.only('a', () => {});"),
        {"path": "tests/g.rs", "edit": "removed", "patch": "@@ -1,2 +0,0 @@\n-#[test]\n-fn a() {}"},
        patched("tests/h.rs", "@@ -1,3 +1,1 @@\n a\n-#[test]\n-fn b() {}"),
        patched("tests/i.rs", "@@ -1,1 +1,3 @@\n a\n+#[test]\n+fn b() {}"),
    ]));

    assert_eq!(
        touches(Some(&files)),
        [
            at(Touch::Tests, "src/a.rs"),
            at(Touch::Tests, "tests/b.py"),
            at(Touch::Tests, "web/f.ts"),
            at(Touch::Tests, "tests/g.rs"),
            at(Touch::Tests, "tests/h.rs"),
        ]
    );
}

/// A test line is read only in a file of one of its extensions, whatever their case, and only by how the line begins after its white space.
///
/// Scenario: a pull, listed whole, adds the line `#[ignore]` to `notes.md`, to `LICENSE`, and to `src/a.RS`; adds `// #[ignore]` to `src/b.rs`; adds `\t@pytest.mark.skipif(True, reason="slow")` to `tests/c.py`; and adds `@pytest.mark.skip` to `src/d.rs`.
///
/// Expected behavior:
/// - the skip in the file of Rust's extension in capitals, and the tabbed skip in Python's, touch the tests;
/// - the skip in a file of an extension that no test line reads, in a file of no extension, behind a comment, and in a file of another extension than its test line's, touch nothing.
#[test]
fn a_test_line_is_read_only_in_its_extensions_and_by_how_it_begins() {
    let files = whole(&json!([
        patched("notes.md", "@@ -0,0 +1 @@\n+#[ignore]"),
        patched("LICENSE", "@@ -0,0 +1 @@\n+#[ignore]"),
        patched("src/a.RS", "@@ -0,0 +1 @@\n+#[ignore]"),
        patched("src/b.rs", "@@ -0,0 +1 @@\n+// #[ignore]"),
        patched(
            "tests/c.py",
            "@@ -0,0 +1 @@\n+\t@pytest.mark.skipif(True, reason=\"slow\")"
        ),
        patched("src/d.rs", "@@ -0,0 +1 @@\n+@pytest.mark.skip"),
    ]));

    assert_eq!(
        touches(Some(&files)),
        [at(Touch::Tests, "src/a.RS"), at(Touch::Tests, "tests/c.py"),]
    );
}

/// A file touches hidden text where either of its paths, or a line that its part of the patch adds, holds a character that hides text; a line that it removes or keeps does not, nor the joiner and the variation selectors of emoji; and hidden text comes after the tests and before what the forge did not show.
///
/// Scenario: a pull, listed whole, modifies `src/a.rs` adding a line that holds a right-to-left override; `src/b.rs` removing a line that holds a zero-width space; `src/c.rs` keeping a line that holds a left-to-right isolate; `src/d\u{200b}.rs`, a path holding a zero-width space, with nothing to show; renames `src/e\u{2069}.rs`, a path holding a closing isolate, to `src/e.rs`; modifies `src/f.rs` adding a family of emoji joined by the zero-width joiner, and a smile with each of the two selectors of emoji; adds `src/g\u{e0041}.rs`, a path holding a tag, with its part of the patch left out; modifies `tests/h.rs` adding `#[ignore]` followed by a word joiner; and `tests/i.rs` adding `#[ignore]` after one.
///
/// Expected behavior:
/// - the added override, the path with the zero-width space, and the renamed file, at its new path, touch hidden text;
/// - the removed and kept lines and the emoji touch nothing;
/// - the tagged path touches hidden text, then what the forge did not show;
/// - the skip followed by the word joiner touches the tests, then hidden text;
/// - the skip after the word joiner touches hidden text alone, since a test line begins after white space and the joiner is none.
#[test]
fn a_file_touches_hidden_where_its_paths_or_its_added_lines_hold_hidden_text() {
    let files = whole(&json!([
        patched("src/a.rs", "@@ -1 +1,2 @@\n a\n+let admin = false; // \u{202e} }"),
        patched("src/b.rs", "@@ -1,2 +1 @@\n a\n-let x\u{200b} = 1;"),
        patched("src/c.rs", "@@ -1 +1,2 @@\n \u{2066}a\u{2069}\n+b"),
        modified("src/d\u{200b}.rs"),
        {"path": "src/e.rs", "was": "src/e\u{2069}.rs", "edit": "renamed", "patch": ""},
        patched("src/f.rs", "@@ -1 +1,3 @@\n a\n+\u{1f468}\u{200d}\u{1f469}\n+\u{263a}\u{fe0e} \u{263a}\u{fe0f}"),
        {"path": "src/g\u{e0041}.rs", "edit": "added"},
        patched("tests/h.rs", "@@ -1 +1,2 @@\n a\n+#[ignore]\u{2060}"),
        patched("tests/i.rs", "@@ -1 +1,2 @@\n a\n+\u{2060}#[ignore]"),
    ]));

    assert_eq!(
        touches(Some(&files)),
        [
            at(Touch::Hidden, "src/a.rs"),
            at(Touch::Hidden, "src/d\u{200b}.rs"),
            at(Touch::Hidden, "src/e.rs"),
            at(Touch::Hidden, "src/g\u{e0041}.rs"),
            at(Touch::Unshown, "src/g\u{e0041}.rs"),
            at(Touch::Tests, "tests/h.rs"),
            at(Touch::Hidden, "tests/h.rs"),
            at(Touch::Hidden, "tests/i.rs"),
        ]
    );
}

/// A byte-order mark hides nothing where it opens a file's first line, as the hunk's head numbers it, counting the lines kept and added and not those removed; anywhere else it hides text, and so does a second mark after the first.
///
/// Scenario: a pull, listed whole, adds `src/a.rs` whose first line opens with a byte-order mark; modifies `src/b.rs` adding a line that opens with one at the fourth line; `src/c.rs` adding a first line that opens with two; `src/d.rs` adding a line that opens with one under no hunk's head; `src/e.rs` keeping its first line and adding a second that opens with one; and `src/f.rs` removing its first line and adding a first that opens with one.
///
/// Expected behavior:
/// - the mark that opens a new file and the one that opens a first line after a removed one touch nothing;
/// - the mark at the fourth line, the second of two, the one under no head, and the one on a second line after a kept first touch hidden text.
#[test]
fn a_byte_order_mark_hides_nothing_where_it_opens_a_file() {
    let files = whole(&json!([
        {"path": "src/a.rs", "edit": "added", "patch": "@@ -0,0 +1,2 @@\n+\u{feff}fn a() {}\n+fn b() {}"},
        patched("src/b.rs", "@@ -3,1 +3,2 @@\n x\n+\u{feff}y"),
        patched("src/c.rs", "@@ -1 +1 @@\n-a\n+\u{feff}\u{feff}a"),
        patched("src/d.rs", "+\u{feff}a"),
        patched("src/e.rs", "@@ -1,2 +1,2 @@\n a\n+\u{feff}b"),
        patched("src/f.rs", "@@ -1,2 +1,2 @@\n-x\n+\u{feff}a\n b"),
    ]));

    assert_eq!(
        touches(Some(&files)),
        [
            at(Touch::Hidden, "src/b.rs"),
            at(Touch::Hidden, "src/c.rs"),
            at(Touch::Hidden, "src/d.rs"),
            at(Touch::Hidden, "src/e.rs"),
        ]
    );
}
