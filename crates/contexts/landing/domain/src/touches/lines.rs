// SPDX-License-Identifier: Apache-2.0
//! The test lines, by ecosystem: the lines that skip a test, and those that declare one, each for the extensions of the files that it is read in, as law 15 of landing's page states; and how a file's part of a pull's patch is read into the lines that it adds and removes.

use super::hides;

/// What a test line does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Does {
    /// It skips a test, or runs some tests alone, so that the others are skipped.
    Skips,
    /// It declares a test.
    Declares,
}

/// A test line: a line that begins so, after its white space, in a file of one of these extensions, does this.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TestLine {
    /// The extensions of the files that it is read in, compared whatever their case.
    pub extensions: &'static [&'static str],
    /// How the line begins, after its white space, as it is written.
    pub begins: &'static str,
    /// What it does.
    pub does: Does,
}

impl TestLine {
    /// Returns whether `line`, of a file whose extension is `extension`, is this test line.
    #[must_use]
    pub fn reads(&self, extension: &str, line: &str) -> bool {
        self.extensions
            .iter()
            .any(|known| known.eq_ignore_ascii_case(extension))
            && line.trim_start().starts_with(self.begins)
    }
}

/// Returns the test line that, in a file of one of `extensions`, begins with `begins` and does `does`.
const fn line(extensions: &'static [&'static str], begins: &'static str, does: Does) -> TestLine {
    TestLine {
        extensions,
        begins,
        does,
    }
}

/// Rust's extension.
const RUST: &[&str] = &["rs"];
/// Python's.
const PYTHON: &[&str] = &["py"];
/// JavaScript's and TypeScript's.
const SCRIPT: &[&str] = &["js", "jsx", "mjs", "cjs", "ts", "tsx", "mts", "cts"];
/// Go's.
const GO: &[&str] = &["go"];
/// The JVM's: Java's and Kotlin's.
const JVM: &[&str] = &["java", "kt"];
/// C#'s.
const CSHARP: &[&str] = &["cs"];
/// Ruby's.
const RUBY: &[&str] = &["rb"];
/// Elixir's.
const ELIXIR: &[&str] = &["ex", "exs"];
/// Swift's.
const SWIFT: &[&str] = &["swift"];

/// The test lines, by ecosystem. A line that none reads does nothing to a test.
pub const TEST_LINES: &[TestLine] = &[
    // Rust.
    line(RUST, "#[ignore", Does::Skips),
    line(RUST, "#[test]", Does::Declares),
    line(RUST, "#[tokio::test", Does::Declares),
    line(RUST, "#[rstest", Does::Declares),
    // Python.
    line(PYTHON, "@pytest.mark.skip", Does::Skips),
    line(PYTHON, "@unittest.skip", Does::Skips),
    line(PYTHON, "pytest.skip(", Does::Skips),
    line(PYTHON, "self.skipTest(", Does::Skips),
    line(PYTHON, "def test_", Does::Declares),
    line(PYTHON, "async def test_", Does::Declares),
    // JavaScript and TypeScript.
    line(SCRIPT, "it.skip(", Does::Skips),
    line(SCRIPT, "test.skip(", Does::Skips),
    line(SCRIPT, "describe.skip(", Does::Skips),
    line(SCRIPT, "xit(", Does::Skips),
    line(SCRIPT, "xtest(", Does::Skips),
    line(SCRIPT, "xdescribe(", Does::Skips),
    line(SCRIPT, "it.only(", Does::Skips),
    line(SCRIPT, "test.only(", Does::Skips),
    line(SCRIPT, "describe.only(", Does::Skips),
    line(SCRIPT, "it(", Does::Declares),
    line(SCRIPT, "test(", Does::Declares),
    // Go.
    line(GO, "t.Skip(", Does::Skips),
    line(GO, "t.Skipf(", Does::Skips),
    line(GO, "t.SkipNow(", Does::Skips),
    line(GO, "func Test", Does::Declares),
    // The JVM.
    line(JVM, "@Disabled", Does::Skips),
    line(JVM, "@Ignore", Does::Skips),
    line(JVM, "@Test", Does::Declares),
    // C#.
    line(CSHARP, "[Ignore", Does::Skips),
    line(CSHARP, "[Fact(Skip", Does::Skips),
    line(CSHARP, "[Theory(Skip", Does::Skips),
    line(CSHARP, "[Fact", Does::Declares),
    line(CSHARP, "[Theory", Does::Declares),
    line(CSHARP, "[Test", Does::Declares),
    // Ruby.
    line(RUBY, "xit ", Does::Skips),
    line(RUBY, "xdescribe ", Does::Skips),
    line(RUBY, "xcontext ", Does::Skips),
    line(RUBY, "it \"", Does::Declares),
    line(RUBY, "it '", Does::Declares),
    line(RUBY, "def test_", Does::Declares),
    // Elixir.
    line(ELIXIR, "@tag :skip", Does::Skips),
    line(ELIXIR, "@tag skip:", Does::Skips),
    line(ELIXIR, "test \"", Does::Declares),
    // Swift.
    line(SWIFT, "throw XCTSkip(", Does::Skips),
    line(SWIFT, "func test", Does::Declares),
];

/// A file's part of a pull's patch, read line by line: each line that it adds, with its number in the file as the pull leaves it where a hunk's head said it, and each line that it removes.
#[derive(Debug, Default)]
pub(crate) struct Patched<'a> {
    /// The lines added, each with its number in the file as the pull leaves it, none where no hunk's head said it.
    added: Vec<(Option<u32>, &'a str)>,
    /// The lines removed.
    removed: Vec<&'a str>,
}

impl Patched<'_> {
    /// Returns whether a line added, of a file whose extension is `extension`, skips a test.
    pub(crate) fn skips(&self, extension: &str) -> bool {
        self.added
            .iter()
            .any(|(_, line)| does(extension, line, Does::Skips))
    }

    /// Returns whether more lines removed, of a file whose extension is `extension`, declare a test than lines added do.
    pub(crate) fn loses(&self, extension: &str) -> bool {
        let declares = |line: &str| does(extension, line, Does::Declares);
        let removed = self.removed.iter().filter(|line| declares(line)).count();
        let added = self.added.iter().filter(|(_, line)| declares(line)).count();
        removed > added
    }

    /// Returns whether a line added holds hidden text, but for a byte-order mark that opens the file's first line.
    pub(crate) fn hides(&self) -> bool {
        self.added.iter().any(|(number, line)| {
            let shown = match number {
                Some(1) => line.strip_prefix('\u{feff}').unwrap_or(line),
                Some(_) | None => line,
            };
            hides(shown)
        })
    }
}

/// Returns whether a test line reads `line`, of a file whose extension is `extension`, as one that does `does`.
fn does(extension: &str, line: &str, does: Does) -> bool {
    TEST_LINES
        .iter()
        .any(|test| test.does == does && test.reads(extension, line))
}

/// Returns `patch` read line by line: a line that begins with `+` is added and one with `-` removed, each without that sign; a line that begins with `@@` is a hunk's head, `@@ -a,b +c,d @@`, whose `c` numbers the next line of the file; a line that begins with a space is kept, and moves the count on; any other line is no line of the file.
pub(crate) fn patched(patch: &str) -> Patched<'_> {
    let mut read = Patched::default();
    let mut next: Option<u32> = None;
    for line in patch.split('\n') {
        if let Some(head) = line.strip_prefix("@@") {
            next = start(head);
        } else if let Some(added) = line.strip_prefix('+') {
            read.added.push((next, added));
            next = next.and_then(|number| number.checked_add(1));
        } else if let Some(removed) = line.strip_prefix('-') {
            read.removed.push(removed);
        } else if line.starts_with(' ') {
            next = next.and_then(|number| number.checked_add(1));
        }
    }
    read
}

/// Returns the number of the first line of the file that the hunk whose head, after its opening `@@`, is `head` holds, as the pull leaves the file: the `c` of ` -a,b +c,d @@`.
fn start(head: &str) -> Option<u32> {
    let (_, after) = head.split_once(" +")?;
    let digits: String = after.chars().take_while(char::is_ascii_digit).collect();
    digits.parse().ok()
}
