// SPDX-License-Identifier: Apache-2.0
//! What a list of rules says of what holds each: the files that its entry states, or those that `gen` writes from its scopes.

use super::read;

/// A list of one rule, `ONE-001`, whose entry goes on with `more`.
fn list(more: &str) -> String {
    format!(
        "[ONE-001]\nrule = \"It holds.\"\nbecause = \"so\"\nfix = \"Do.\"\ncase = \"tools/semantic/ONE-001\"\n{more}"
    )
}

/// Returns what holds the one rule of the list that goes on with `more`.
fn held(more: &str) -> Vec<String> {
    let rules = read(&list(more)).map_err(|error| error.to_string());
    let [(_, entry)] = &rules.unwrap()[..] else {
        panic!("the list holds one rule");
    };
    entry.held.clone()
}

/// What holds a judged rule is the files that `gen` writes from its scopes, by their names.
///
/// Scenario: a list whose rule states the files that hold it; one whose rule has one scope; and one whose rule has two, each with a page.
///
/// Expected behavior:
/// - the first is held by the files that it states;
/// - the second is held by one file of perch's rules, named by the rule's id;
/// - the third is held by two, in the order of the scopes, each named by the id and its page's stem.
#[test]
fn a_judged_rule_is_held_by_the_files_written_from_its_scopes() {
    let scope = "[[ONE-001.judged]]\neach = \"test\"\nwhere = \"a\"\n";
    let paged = |page: &str| format!("{scope}context = \"docs/spec/{page}.md\"\n");

    assert_eq!(held("held = [\"b.rs\", \"a.rs\"]\n"), ["b.rs", "a.rs"]);
    assert_eq!(held(scope), [".perch/rules/ONE-001.yaml"]);
    assert_eq!(
        held(&(paged("flow") + &paged("board"))),
        [
            ".perch/rules/ONE-001.flow.yaml",
            ".perch/rules/ONE-001.board.yaml"
        ]
    );
}

/// An entry states what holds it in one way, files or scopes, and each scope has a file of its own.
///
/// Scenario: a list whose rule states both `held` and `judged`; one whose rule states neither; and one whose rule has two scopes with no page.
///
/// Expected behavior:
/// - each list is refused, by the rule's id, with what its entry states.
#[test]
fn an_entry_that_states_both_held_and_judged_or_neither_is_refused() {
    let refused = |more: &str| read(&list(more)).map(|_| ()).unwrap_err().to_string();
    let scope = "[[ONE-001.judged]]\neach = \"test\"\nwhere = \"a\"\n";

    let both = refused(&format!("held = [\"a.rs\"]\n{scope}"));
    let neither = refused("");
    let one_name = refused(&scope.repeat(2));

    let says = "`ONE-001` states both `held` and `judged`: a judged rule is held by the files that `gen` writes from its scopes, so its entry states `judged` alone";
    assert_eq!(both.trim_end(), says);
    let says = "`ONE-001` states neither `held` nor `judged`, so nothing holds it";
    assert_eq!(neither.trim_end(), says);
    let says = "two scopes of `ONE-001` have one name: where a rule has several, each states a `context` of its own, which names it";
    assert_eq!(one_name.trim_end(), says);
}

/// A judged rule is held by no lint, and each of its scopes is one that perch takes.
///
/// Scenario: a list whose judged rule names a lint in `shown`; one of whose two scopes, the second, is of each method and states what the model sees beside it; and the same two scopes with `sees` left out of the second.
///
/// Expected behavior:
/// - the first is refused, by the rule's id, since no lint holds a judged rule;
/// - the second is refused, by the rule's id, since perch refuses the two together, and it says why perch does;
/// - the third is read.
#[test]
fn a_judged_entry_that_names_a_lint_or_that_perch_refuses_is_refused() {
    let taken = |more: &str| {
        let rules = read(&list(more)).map(|_| ());
        rules.map_err(|error| error.to_string().trim_end().to_owned())
    };
    let scope = "[[ONE-001.judged]]\neach = \"file\"\nsees = \"calls\"\nwhere = \"a\"\ncontext = \"a.md\"\n[[ONE-001.judged]]\neach = \"method\"\nwhere = \"b\"\ncontext = \"b.md\"\n";

    let lint = taken(&format!("shown = [\"clippy/one\"]\n{scope}"));
    let sees = taken(&format!("{scope}sees = \"calls\"\n"));

    let says = "`ONE-001` states both `shown` and `judged`: `shown` names the lints that hold a rule, and no lint holds a judged one";
    assert_eq!(lint, Err(says.to_owned()));
    let says = "a scope of `ONE-001` states `sees` beside `each = \"method\"`, which perch refuses: it always shows a method with its callers and what it calls, so the scope states no `sees`";
    assert_eq!(sees, Err(says.to_owned()));
    assert_eq!(taken(scope), Ok(()));
}

/// A scope judges one of the things that perch knows, and shows beside it what perch can show: any other word is refused where the list is read, with no call to perch.
///
/// Scenario: a list whose judged rule has one scope, of each test, of each method and of each file, in turn, and one of each test that shows its calls; then the same with a word that is none in the place of each.
///
/// Expected behavior:
/// - each of the first four is read, and says its own word;
/// - each of the others is refused, with the word and those that it could be.
#[test]
fn a_scope_of_a_word_that_perch_does_not_know_is_refused() {
    let said = |scope: &str| {
        let scope = format!("[[ONE-001.judged]]\nwhere = \"a\"\n{scope}\n");
        let rules = read(&list(&scope)).map_err(|error| error.to_string());
        rules.map(|rules| rules[0].1.judged[0].said())
    };

    for word in ["test", "method", "file"] {
        let each = said(&format!("each = \"{word}\""));
        assert_eq!(each, Ok(format!("each {word} of `a`")));
    }
    let calls = said("each = \"test\"\nsees = \"calls\"");
    assert_eq!(calls, Ok("each test of `a`, with its calls".to_owned()));
    let each = said("each = \"tests\"").unwrap_err();
    let says = "unknown variant `tests`, expected one of `test`, `method`, `file`";
    assert!(each.contains(says), "{each}");
    let sees = said("each = \"test\"\nsees = \"call\"").unwrap_err();
    let says = "unknown variant `call`, expected `calls`";
    assert!(sees.contains(says), "{sees}");
}

/// A scope says what it judges, in perch's own words.
///
/// Scenario: a scope of files alone; one that sees what a test calls; one with a page; and one with both.
///
/// Expected behavior:
/// - each says each what, of which files, and what the model is shown beside it, where it is shown anything.
#[test]
fn a_scope_says_what_it_judges() {
    let said = |more: &str| {
        let scope = format!("[[ONE-001.judged]]\neach = \"test\"\nwhere = \"a/*.rs\"\n{more}");
        read(&list(&scope)).unwrap()[0].1.judged[0].said()
    };

    assert_eq!(said(""), "each test of `a/*.rs`");
    assert_eq!(
        said("sees = \"calls\"\n"),
        "each test of `a/*.rs`, with its calls"
    );
    assert_eq!(
        said("context = \"b.md\"\n"),
        "each test of `a/*.rs`, with `b.md`"
    );
    assert_eq!(
        said("sees = \"calls\"\ncontext = \"b.md\"\n"),
        "each test of `a/*.rs`, with its calls and `b.md`"
    );
}
