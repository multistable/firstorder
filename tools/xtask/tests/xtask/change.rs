// SPDX-License-Identifier: Apache-2.0
//! What a change may not do in silence: weaken a test, add to the known findings, or take from a published shape, whether written inline or by a reference.

use std::fs;
use std::path::Path;

use crate::tree::Tree;

/// A file with two tests, as rustfmt lays them out.
const TESTS: &str = "#[test]
fn one_holds() {
    assert_eq!(1, 1);
    assert!(true);
}

mod inner {
    #[test]
    #[should_panic(expected = \"two\")]
    fn two_panics() {
        panic!(\"two\");
    }
}
";

/// A published schema.
const SCHEMA: &str = r##"{
  "type": "object",
  "description": "What it is.",
  "properties": {
    "name": { "type": "string" },
    "kind": { "$ref": "#/$defs/Kind" }
  },
  "required": ["name", "kind"],
  "additionalProperties": false,
  "$defs": {
    "Kind": {
      "type": "string",
      "description": "A kind. Known values: `a`: One. `b`: Two.",
      "examples": ["a", "b"],
      "x-known-values": { "a": "One.", "b": "Two." }
    }
  }
}
"##;

/// The schema's `Kind`, as it is written there.
const KIND: &str = r#""Kind": {
      "type": "string",
      "description": "A kind. Known values: `a`: One. `b`: Two.",
      "examples": ["a", "b"],
      "x-known-values": { "a": "One.", "b": "Two." }
    }"#;

/// Returns a repository whose `origin/main` holds these files, on a branch of its own.
fn branch(name: &str, files: &[(&str, &str)]) -> Tree {
    let tree = Tree::new(name, "");
    tree.write(".gitignore", "/global\n/target\n");
    // The pinned tools, and what ast-grep reads beside its rules.
    let here = Path::new(env!("CARGO_MANIFEST_DIR"));
    for file in ["tools.toml", "patterns/asserts.yml"] {
        tree.write(
            &format!("tools/xtask/{file}"),
            &fs::read_to_string(here.join(file)).unwrap(),
        );
    }
    tree.write("sgconfig.yml", "utilDirs: [tools/xtask/patterns]\n");
    tree.tools();
    for (path, text) in files {
        tree.write(path, text);
    }
    tree.run("git init --quiet --initial-branch work");
    commit(&tree, "all");
    tree.run("git update-ref refs/remotes/origin/main HEAD");
    tree
}

/// Commits all that is there, with `message`.
fn commit(tree: &Tree, message: &str) {
    tree.write("target/message", message);
    tree.run("git add --all -- :!target");
    let said = tree.run("git commit --quiet --allow-empty --file target/message");
    assert_eq!(said.exit, Some(0), "{}", said.err);
}

/// A test that a change removes, skips its assertions or loosens is a finding until a commit says why, and one that only moves is none.
///
/// Scenario: on a branch, the file of two tests loses an assertion of the one and the mark that the other panics; then it is deleted; then it stands in another file. The deletion is then said in a trailer, first with no reason, and then with one for each test.
///
/// Expected behavior:
/// - the first two name each test, and say what to write, and committing the change does not clear them;
/// - the move is no finding;
/// - a trailer with no reason clears nothing, and one with a reason clears its test.
#[test]
fn a_weakened_test_is_a_finding_until_a_commit_says_why() {
    let tree = branch("weakened", &[("src/a.rs", TESTS)]);
    let found = || {
        let said = tree.xtask("tests");
        let names = said.out.lines().map(|line| {
            assert!(line.starts_with("[TEST-016] src/a.rs:"), "{line}");
            line.split('`').nth(1).unwrap().to_owned()
        });
        (said.exit, names.collect::<Vec<_>>())
    };
    let both = vec!["one_holds".to_owned(), "two_panics".to_owned()];
    assert_eq!(found(), (Some(0), Vec::new()));

    let loose = TESTS.replace("    assert!(true);\n", "");
    let loose = loose.replace("    #[should_panic(expected = \"two\")]\n", "");
    tree.write("src/a.rs", &loose);
    assert_eq!(found(), (Some(1), both.clone()));
    commit(&tree, "loosen");
    assert_eq!(found(), (Some(1), both.clone()));

    tree.run("rm src/a.rs");
    assert_eq!(found(), (Some(1), both.clone()));
    tree.write("src/b.rs", TESTS);
    assert_eq!(found(), (Some(0), Vec::new()));
    tree.run("rm src/b.rs");

    commit(&tree, "delete\n\nTest-Change: src/a.rs::one_holds\n");
    assert_eq!(found(), (Some(1), both.clone()));
    let one = "more\n\nTest-Change: src/a.rs::one_holds it held nothing\n";
    commit(&tree, one);
    assert_eq!(found(), (Some(1), vec!["two_panics".to_owned()]));
    commit(&tree, &one.replace("one_holds", "two_panics"));
    assert_eq!(found(), (Some(0), Vec::new()));
}

/// An assertion is counted from the code, an attribute that can skip a test or let it pass owes the trailer, and so does a planted fault that is taken away.
///
/// Scenario: on a branch, an assertion becomes a comment; then text in a string; then the file stands as it was, under a `cfg` on its test, with `#[should_panic]` added to it, and then under a `cfg` on its module; under an inner `cfg` at the head of the file, in two forms; and a planted fault is deleted.
///
/// Expected behavior:
/// - each names the test, or the planted file, as a finding.
#[test]
fn a_test_that_is_commented_out_gated_or_unplanted_is_found() {
    let planted = "tools/xtask/planted/rust/TEST-017/main.rs";
    let tree = branch(
        "hidden",
        &[("src/a.rs", TESTS), (planted, "fn main() {}\n")],
    );
    let found = |text: &str| {
        tree.write("src/a.rs", text);
        let said = tree.xtask("tests");
        let names = said
            .out
            .lines()
            .map(|line| line.split('`').nth(1).unwrap_or(line).to_owned());
        names.collect::<Vec<_>>()
    };
    let one = vec!["one_holds".to_owned()];
    let both_names = || vec!["one_holds".to_owned(), "two_panics".to_owned()];
    assert_eq!(
        found(&TESTS.replace("    assert!(true);", "    // assert!(true);")),
        one
    );
    assert_eq!(
        found(&TESTS.replace("    assert!(true);", "    let _ = \"assert!(\";")),
        one
    );
    let gated = "#[cfg(all(unix, not(unix)))]\n#[test]\nfn one_holds";
    assert_eq!(found(&TESTS.replace("#[test]\nfn one_holds", gated)), one);
    let panics = "#[test]\n#[should_panic]\nfn one_holds";
    assert_eq!(found(&TESTS.replace("#[test]\nfn one_holds", panics)), one);
    let two = vec!["two_panics".to_owned()];
    assert_eq!(
        found(&TESTS.replace("mod inner", "#[cfg(any())]\nmod inner")),
        two
    );
    for head in ["#![cfg(target_os = \"none\")]\n", "#![cfg(any())]\n"] {
        assert_eq!(found(&(head.to_owned() + TESTS)), both_names());
    }
    tree.run(&format!("rm {planted}"));
    assert_eq!(found(TESTS), vec![planted.to_owned()]);
}

/// A published shape may gain, and may not lose.
///
/// Scenario: a schema is changed in one way at a time: a field is added, and a known value with its example and its sentence, and a known value's sentence is changed; then a field is taken away, one is given another type, one is no longer always there, a known value is taken away, other fields are let in; and then the file is deleted.
///
/// Expected behavior:
/// - what is added is no finding;
/// - each of the others is one or more, and they say what is lost.
#[test]
fn a_published_shape_only_grows() {
    let path = "contracts/a.json";
    let tree = branch("grown", &[(path, SCHEMA)]);
    let more = SCHEMA
        .replace("\"b\": \"Two.\"", "\"b\": \"Second.\", \"c\": \"Three.\"")
        .replace("[\"a\", \"b\"]", "[\"a\", \"b\", \"c\"]")
        .replace("`b`: Two.", "`b`: Second. `c`: Three.")
        .replace(
            "\"name\": {",
            "\"more\": { \"type\": \"string\" }, \"name\": {",
        );
    assert_ne!(more, SCHEMA);
    tree.write(path, &more);
    let grown = tree.xtask("schemas");
    assert_eq!((grown.exit, grown.out.as_str()), (Some(0), ""));

    let losses = [
        (
            "  \"additionalProperties\": false,\n",
            "",
            "the shape no longer says `additionalProperties`",
        ),
        (
            "    \"name\": { \"type\": \"string\" },\n",
            "",
            "the shape, `name` is gone",
        ),
        (
            "\"name\": { \"type\": \"string\" }",
            "\"name\": { \"type\": \"integer\" }",
            "said `type` of `\"string\"`, and says `\"integer\"`",
        ),
        (
            "[\"name\", \"kind\"]",
            "[\"kind\"]",
            "the shape may now lack \"name\"",
        ),
        (
            ", \"b\": \"Two.\"",
            "",
            "the shape, `Kind` no longer knows the value `b`",
        ),
    ];
    for (right, wrong, why) in losses {
        assert!(SCHEMA.contains(right), "{right}");
        tree.write(path, &SCHEMA.replace(right, wrong));

        let said = tree.xtask("schemas");

        assert_eq!(said.exit, Some(1), "{}", said.err);
        assert!(said.out.starts_with("[OUT-003] contracts/a.json:1: "));
        assert!(said.out.contains(why), "{}", said.out);
    }
    tree.run("rm contracts/a.json");
    assert_eq!(tree.xtask("schemas").exit, Some(1));
}

/// A published type requires no field that it did not, and a new type requires what it likes.
///
/// Scenario: each change starts again from its own `main`. A schema whose type requires `name` and `kind` gains, each alone: a field `note`, optional; a new type of `$defs` that requires its own field; and the field `note`, required. A schema whose `note` is optional makes it required. A schema whose object type `Text` of `$defs` has no `required` gains one.
///
/// Expected behavior:
/// - the optional field and the new type are no finding;
/// - each of the others is one finding of `OUT-003`, which says that a writer of the older shape writes what this one refuses, names the field, and says to add it as optional or as a new type.
#[test]
fn a_published_type_requires_no_more() {
    let path = "contracts/a.json";
    let tree = branch("required", &[(path, SCHEMA)]);
    let note = "\"note\": { \"type\": \"string\" }, \"name\": {";
    let added = SCHEMA.replace("\"name\": {", note);
    let new_type =
        "\"$defs\": {\n    \"Note\": { \"type\": \"object\", \"required\": [\"text\"] },";
    let accepted = [added.clone(), SCHEMA.replace("\"$defs\": {", new_type)];
    for schema in accepted {
        assert_ne!(schema, SCHEMA);
        tree.write(path, &schema);
        let said = tree.xtask("schemas");
        assert_eq!((said.exit, said.out.as_str()), (Some(0), ""), "{schema}");
    }

    let requires = |base: &str, name: &str, schema: &str, why: &str| {
        let tree = branch(name, &[(path, base)]);
        tree.write(path, schema);
        let said = tree.xtask("schemas");
        assert_eq!(said.exit, Some(1), "{}", said.err);
        let opening = "[OUT-003] contracts/a.json:1: A program that writes the older shape writes what this one refuses: ";
        assert!(
            said.out.starts_with(opening)
                && said.out.lines().count() == 1
                && said.out.contains(why)
                && said
                    .out
                    .contains("a new field as optional, or a new type under another name"),
            "{}",
            said.out
        );
    };
    let both = "[\"name\", \"kind\"]";
    let with_note = "[\"name\", \"kind\", \"note\"]";
    // A new field that arrives required.
    requires(
        SCHEMA,
        "required-new",
        &added.replace(both, with_note),
        "the shape now requires `note`",
    );
    // A field that was optional and becomes required.
    requires(
        &added,
        "required-optional",
        &added.replace(both, with_note),
        "the shape now requires `note`",
    );
    // An object type that had no `required`, and gains one.
    let open = "\"Text\": { \"type\": \"object\", \"properties\": { \"text\": { \"type\": \"string\" } } },";
    let shut = "\"Text\": { \"type\": \"object\", \"properties\": { \"text\": { \"type\": \"string\" } }, \"required\": [\"text\"] },";
    let defs = "\"$defs\": {\n    ";
    let base = SCHEMA.replace(defs, &format!("{defs}{open}\n    "));
    requires(
        &base,
        "required-gained",
        &base.replace(open, shut),
        "the shape, `Text` now requires `text`",
    );
}

/// A reference is read as what it names, in its own file or in another contract of the folder, so that a reference to an equal schema is no change.
///
/// Scenario: each change starts from a schema whose `Kind` is written inline. `Kind` becomes a reference to a `Kind` of another contract, the same, and then without the value `b`; then a reference to a contract that is not there, and one to a definition of its own file that is not there.
///
/// Expected behavior:
/// - the reference to the same schema is no finding;
/// - the one without `b` is refused as the same narrowing written inline is, word for word;
/// - each reference that names nothing is one finding, which names the reference.
#[test]
fn a_reference_is_compared_as_what_it_names() {
    let path = "contracts/a.json";
    let inline = KIND;
    let kinds = |kind: &str| format!("{{ \"$defs\": {{ {kind} }} }}\n");
    let referred =
        |to: &str| SCHEMA.replace(inline, &format!("\"Kind\": {{ \"$ref\": \"{to}\" }}"));
    let narrowed = inline.replace(", \"b\": \"Two.\"", "");
    let said = |schema: &str, kind: &str| {
        let tree = branch("referred", &[(path, SCHEMA)]);
        tree.write(path, schema);
        tree.write("contracts/kinds.json", &kinds(kind));
        let said = tree.xtask("schemas");
        (said.exit, said.out)
    };

    let same = said(&referred("kinds.json#/$defs/Kind"), inline);
    let fewer = said(&referred("kinds.json#/$defs/Kind"), &narrowed);
    let written = said(&SCHEMA.replace(inline, &narrowed), inline);
    let nowhere = said(&referred("gone.json"), inline);
    let unnamed = said(&referred("#/$defs/Gone"), inline);

    assert_eq!(same, (Some(0), String::new()));
    assert_eq!(fewer.0, Some(1));
    assert_eq!(fewer, written);
    assert!(
        fewer.1.contains("`Kind` no longer knows the value `b`"),
        "{}",
        fewer.1
    );
    for (reference, (exit, out)) in [("gone.json", nowhere), ("#/$defs/Gone", unnamed)] {
        let opening = "[OUT-003] contracts/a.json:1: A program that reads the older shape cannot read this one: the shape, `Kind` refers to ";
        assert_eq!(exit, Some(1), "{out}");
        let named = format!("`{reference}`, which names no schema");
        let one = out.starts_with(opening) && out.lines().count() == 1;
        assert!(one && out.contains(&named), "{out}");
    }
}

/// A keyword beside a reference to another contract, whose own references name no file, is not compared, since following the reference would read them in the other file.
///
/// Scenario: `Kind` becomes a reference to the same `Kind` of another contract with an `anyOf` beside it, whose reference names no file; then whose reference names its file.
///
/// Expected behavior:
/// - the first is one finding, which says that the check cannot compare the shape, names the place and the keyword, and says to write the keyword where its references are read in their own file;
/// - the second is none.
#[test]
fn a_reference_that_would_be_read_in_another_file_is_not_compared() {
    let path = "contracts/a.json";
    let inline = KIND;
    let said = |inner: &str| {
        let tree = branch("beside", &[(path, SCHEMA)]);
        let kind = format!(
            "\"Kind\": {{ \"$ref\": \"kinds.json#/$defs/Kind\", \"anyOf\": [{{ \"$ref\": \"{inner}\" }}] }}"
        );
        tree.write(path, &SCHEMA.replace(inline, &kind));
        tree.write(
            "contracts/kinds.json",
            &format!("{{ \"$defs\": {{ {inline} }} }}\n"),
        );
        let said = tree.xtask("schemas");
        (said.exit, said.out)
    };

    let (exit, out) = said("#/$defs/Kind");

    let opening = "[OUT-003] contracts/a.json:1: This check cannot compare the shape: the shape, `Kind` holds beside its reference `kinds.json#/$defs/Kind` a `anyOf` whose own references name no file";
    assert_eq!(exit, Some(1), "{out}");
    let one = out.starts_with(opening) && out.lines().count() == 1;
    let fix = "Write the keyword inside the schema that the reference names";
    assert!(one && out.contains(fix), "{out}");
    assert_eq!(said("kinds.json#/$defs/Kind"), (Some(0), String::new()));
}

/// A change that means to alter a published shape says so, for the file, in a trailer of its own commits.
///
/// Scenario: a schema loses a known value; the change is committed with no trailer, then with a `Shape-Change` trailer for another file, then with one for this file that gives no reason, and then with one that gives a reason.
///
/// Expected behavior:
/// - with no trailer, with another file's and with one of no reason, the loss is a finding;
/// - with this file's and a reason, it is none.
#[test]
fn a_shape_changed_on_purpose_says_so() {
    let path = "contracts/a.json";
    let tree = branch("meant", &[(path, SCHEMA)]);
    tree.write(path, &SCHEMA.replace(", \"b\": \"Two.\"", ""));
    let exit = |message: &str| {
        commit(&tree, message);
        tree.xtask("schemas").exit
    };

    let silent = exit("narrow");
    let other = exit("narrow\n\nShape-Change: contracts/b.json no release holds it\n");
    let bare = exit("narrow\n\nShape-Change: contracts/a.json\n");
    let meant = exit("narrow\n\nShape-Change: contracts/a.json no release holds the older shape\n");

    assert_eq!(
        [silent, other, bare, meant],
        [Some(1), Some(1), Some(1), Some(0)]
    );
}

/// A change that cannot be compared with where it started is judged by nothing.
///
/// Scenario: both commands run in a repository that has no `origin/main`.
///
/// Expected behavior:
/// - each exits 2, with no finding, and says to fetch it.
#[test]
fn a_change_with_no_base_is_a_failed_tool() {
    let tree = branch("no-base", &[("src/a.rs", TESTS)]);
    tree.run("git update-ref -d refs/remotes/origin/main");
    for command in ["tests", "schemas"] {
        let said = tree.xtask(command);
        assert_eq!((said.exit, said.out.as_str()), (Some(2), ""));
        assert!(said.err.contains("Run `git fetch origin`"), "{}", said.err);
    }
}

/// A known finding is held back as long as the list names it, and the list only shrinks.
///
/// Scenario: a check names two files, and the list comes to know them one at a time: with no trailer, with a trailer, and then with one more than there are.
///
/// Expected behavior:
/// - a finding that the list names is not said, and the other one is;
/// - an entry that a change adds is a finding until a trailer says why;
/// - an entry that counts more than there are is one, unless a check was left out.
#[test]
fn the_known_findings_only_shrink() {
    let member = "[member.one]\nholds = \"\"\n[member.one.check.layout]\nrun = \"sh says.sh found.txt 1 1\"\nreport = \"files\"\nfix = \"mend it\"\n";
    let slow = "[member.one.check.slow]\nrun = \"true\"\nkind = \"test\"\nreport = \"files\"\nfix = \"x\"\n";
    let tree = branch(
        "known",
        &[
            ("found.txt", "a.txt\nb.txt\n"),
            ("a.txt", ""),
            ("b.txt", ""),
        ],
    );
    tree.write("members.toml", &(member.to_owned() + slow));
    let entry = |path: &str, count: usize| {
        format!(
            "[[known]]\nrule = \"layout\"\npath = \"{path}\"\ncount = {count}\nreason = \"it is old\"\n"
        )
    };
    let found = |line: &str| {
        let said = tree.xtask(line);
        let places = said
            .out
            .lines()
            .map(|line| line.split(": ").next().unwrap().to_owned());
        (said.exit, places.collect::<Vec<_>>())
    };
    let of = |places: &[&str]| {
        places
            .iter()
            .map(|&place| place.to_owned())
            .collect::<Vec<_>>()
    };

    tree.write("known.toml", &entry("a.txt", 1));
    let unsaid = of(&["[layout] b.txt:1", "[KNOWN-001] known.toml:1"]);
    assert_eq!(found("verify"), (Some(1), unsaid));
    commit(&tree, "know it\n\nKnown-Finding: layout a.txt it is old\n");
    assert_eq!(found("verify"), (Some(1), of(&["[layout] b.txt:1"])));

    tree.write("known.toml", &(entry("a.txt", 1) + &entry("b.txt", 1)));
    commit(
        &tree,
        "the other\n\nKnown-Finding: layout b.txt it is old\n",
    );
    assert_eq!(found("verify"), (Some(0), Vec::new()));

    tree.write("found.txt", "a.txt\n");
    assert_eq!(
        found("verify"),
        (Some(1), of(&["[KNOWN-001] known.toml:1"]))
    );
    assert_eq!(found("verify --fast"), (Some(0), Vec::new()));
}
