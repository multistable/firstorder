// SPDX-License-Identifier: Apache-2.0
//! Whether a push to a branch starts a workflow, by the branches that the workflow names: each form of a pattern that the forge states, and each that is not judged.

use firstorder_landing_domain::workflows::{BranchFilter, BranchPattern, Reach};

use Reach::{NotJudged, NotReached, Reached};

/// Returns the patterns `texts`.
fn patterns(texts: &[&str]) -> Vec<BranchPattern> {
    texts
        .iter()
        .map(|text| BranchPattern::read(text).unwrap())
        .collect()
}

/// Returns whether a push to `branch` starts a workflow that names the branches of `texts` alone.
fn only(texts: &[&str], branch: &str) -> Reach {
    BranchFilter::Only(patterns(texts)).reaches(&branch.parse().unwrap())
}

/// Returns whether a push to `branch` starts a workflow that names every branch but those of `texts`.
fn all_but(texts: &[&str], branch: &str) -> Reach {
    BranchFilter::AllBut(patterns(texts)).reaches(&branch.parse().unwrap())
}

/// Each form of a pattern matches the whole name of a branch, as the forge states the form.
///
/// Scenario: each pattern beside a branch that it matches and one that it does not: a plain name; `*`, which stops at `/` and may stand for nothing; `**`, which does not stop; `?` and `+` after a letter and after brackets; brackets with letters and with ranges; a special character made plain by `\`; and `!` that does not open the pattern.
///
/// Expected behavior:
/// - a push to the first starts the workflow, and a push to the second does not.
#[test]
fn a_pattern_matches_the_whole_name_of_a_branch() {
    for (pattern, is, is_not) in [
        ("main", "main", "mainly"),
        ("main", "main", "the-main"),
        ("robots/*", "robots/mend", "robots/mend/the-door"),
        ("robots/**", "robots/mend/the-door", "people/mend"),
        ("*", "main", "robots/mend"),
        ("**", "robots/mend/the-door", ""),
        ("*mend", "mend", "mended"),
        ("**mend", "robots/mend", "robots/mended"),
        ("v2*", "v2", "v1"),
        ("mends?", "mend", "mendss"),
        ("mends?", "mends", "men"),
        ("mend+", "menddd", "men"),
        ("mend+", "mend", "mendx"),
        ("v[12].[0-9]+", "v2.10", "v3.1"),
        ("v[12].[0-9]+", "v1.0", "v1."),
        ("v[0-9]?", "v", "v10"),
        ("[a-cx]at", "bat", "dat"),
        ("[a-cx]at", "xat", "at"),
        (r"mend\*", "mend*", "mends"),
        (r"mend\[1\]", "mend[1]", "mend1"),
        ("mend!", "mend!", "mend"),
        ("robots/*/door", "robots/the/door", "robots/door"),
        ("a*b*c", "aXbYbZc", "aXbYbZ"),
    ] {
        assert_eq!(only(&[pattern], is), Reached, "{pattern} and {is}");
        if !is_not.is_empty() {
            assert_eq!(
                only(&[pattern], is_not),
                NotReached,
                "{pattern} and {is_not}"
            );
        }
    }
}

/// The last pattern that matches a branch decides, and one that opens with `!` takes away what those before it let in.
///
/// Scenario: the branch `robots/mend` against patterns that let it in and take it away, in either order; against patterns none of which matches it; and against the patterns that a workflow leaves out, one of which matches it and none.
///
/// Expected behavior:
/// - a pattern with `!` after one that lets it in keeps the branch out, and before it does not;
/// - a branch let in again after it was taken away is let in;
/// - where nothing matches, it is kept out;
/// - a branch that a pattern leaves out is kept out, and every other is let in.
#[test]
fn the_last_pattern_that_matches_decides() {
    let mend = "robots/mend";
    assert_eq!(only(&["**", "!robots/**"], mend), NotReached);
    assert_eq!(only(&["!robots/**", "**"], mend), Reached);
    assert_eq!(only(&["**", "!robots/**", "robots/mend"], mend), Reached);
    assert_eq!(only(&["**", "!people/**"], mend), Reached);
    assert_eq!(only(&["main", "people/**"], mend), NotReached);
    assert_eq!(all_but(&["main", "robots/**"], mend), NotReached);
    assert_eq!(all_but(&["main", "people/**"], mend), Reached);
}

/// A filter that names no branch lets none through, and one that is not there lets each through.
///
/// Scenario: the branch `robots/mend` against a workflow that names no branches, one that names tags alone, and one whose branches did not read.
///
/// Expected behavior:
/// - the first is started, the second is not, and the third is not judged.
#[test]
fn a_filter_that_is_not_there_lets_every_branch_through() {
    let mend = "robots/mend".parse().unwrap();
    assert_eq!(BranchFilter::Every.reaches(&mend), Reached);
    assert_eq!(BranchFilter::NoBranch.reaches(&mend), NotReached);
    assert_eq!(BranchFilter::Unread.reaches(&mend), NotJudged);
}

/// A pattern of no form that the forge states is not judged, wherever it stands in the list, and an empty one is none.
///
/// Scenario: the branch `robots/mend` against each such pattern, alone, and after and before one that matches every branch: a `?` or a `+` that opens it, or that follows `*`, `**`, `**/` or another; three `*` or more in a row, alone, before `/` and at the end; brackets that do not close, hold nothing, hold another character, or hold a range that is turned round or runs across kinds; a bracket that was not opened; a `\` at the end or before a plain letter; an expression; and `!` alone. Then the empty text.
///
/// Expected behavior:
/// - each is not judged, in each of the three lists, and nor is it in a list of the branches that a workflow leaves out;
/// - the empty text is read as no pattern.
#[test]
fn a_pattern_of_no_known_form_is_not_judged() {
    for pattern in [
        "?mend",
        "+mend",
        "robots/*?",
        "robots/**+",
        "robots/mend?+",
        "**/?",
        "robots/**/+",
        "***",
        "***/mend",
        "robots/****",
        "robots/[mend",
        "robots/[]",
        "robots/[m_]end",
        "robots/[z-a]end",
        "robots/[a-Z]end",
        "robots/[a-9]end",
        "robots/[a-]end",
        "robots/]mend",
        "robots/mend\\",
        r"robots/\mend",
        "${{ github.ref_name }}",
        "!",
    ] {
        for list in [vec![pattern], vec!["**", pattern], vec![pattern, "**"]] {
            assert_eq!(only(&list, "robots/mend"), NotJudged, "{list:?}");
            assert_eq!(all_but(&list, "robots/mend"), NotJudged, "{list:?}");
        }
    }
    assert_eq!(BranchPattern::read(""), None);
}

/// A list that the forge states no answer for is not judged.
///
/// Scenario: the branch `robots/mend` against a list whose every pattern opens with `!`, an empty one, and lists of the branches that a workflow leaves out that hold a pattern with `!` or nothing.
///
/// Expected behavior:
/// - none is judged.
#[test]
fn a_list_that_only_takes_away_is_not_judged() {
    let mend = "robots/mend";
    assert_eq!(only(&["!main"], mend), NotJudged);
    assert_eq!(only(&[], mend), NotJudged);
    assert_eq!(all_but(&["main", "!robots/**"], mend), NotJudged);
    assert_eq!(all_but(&[], mend), NotJudged);
}

/// What the forge leaves open of a pattern is judged only for a branch on which it makes no difference: whether `**/` stands for no folder too, and whether letters are told apart by their case.
///
/// Scenario: `**/mend`, `robots/**/mend`, `**/**`, `robots**/door` and `[a-z]**/x` against a branch with a folder at that place and one with none; `Robots/*` and `[A-Z]end` against a branch in the same letters of the other case, against one in the same case, and against one of other letters; `[a-z]end` against a branch that opens with a letter in upper case; and, with either in the pattern and the other in the branch, `ẞ` and `ß`, a letter outside ASCII in its two cases, `i` and `İ`, and `S` and `ß`, and `N` in the pattern and `ŉ` in the branch, of which the second has the first in a case that is more than one character, as its first or, of `ŉ`, as its last, and `ϴ` and `ϑ`, which only a third letter joins; `[a-z]` against `ſ`, `ı`, `ß` and `İ`, and `[A-Z]` against `ſ`, `ı`, `ß` and the sign of the kelvin, each of which has a letter of the brackets for one of its cases, or for a case of that; both, and `[0-9]`, against letters and a digit with none there; and `SS` against `ß`.
///
/// Expected behavior:
/// - with a folder, `**/` lets the branch in, wherever in the pattern it stands, and with none it is not judged;
/// - in the same case the branch is let in, in the other it is not judged, whichever of the two holds which letter and in brackets as out of them, and one of other letters is kept out;
/// - case is compared letter by letter, so that two letters are never one in another case;
/// - the same holds of a pattern that takes away, and of one that a later pattern would overrule.
#[test]
fn what_the_forge_leaves_open_is_not_judged_where_it_matters() {
    for (pattern, branch, reach) in [
        ("**/mend", "robots/mend", Reached),
        ("**/mend", "robots/the/mend", Reached),
        ("**/mend", "mend", NotJudged),
        ("**/mend", "robots", NotReached),
        ("robots/**/mend", "robots/the/mend", Reached),
        ("robots/**/mend", "robots/mend", NotJudged),
        ("robots/**/mend", "robotsmend", NotReached),
        ("**/**", "robots/mend", Reached),
        ("**/**", "mend", NotJudged),
        ("robots**/door", "robots/the/door", Reached),
        ("robots**/door", "robotsdoor", NotJudged),
        ("[a-z]**/x", "a/x", Reached),
        ("[a-z]**/x", "ax", NotJudged),
        ("Robots/*", "Robots/mend", Reached),
        ("Robots/*", "robots/mend", NotJudged),
        ("robots/*", "Robots/mend", NotJudged),
        ("Robots/*", "people/mend", NotReached),
        ("[A-Z]end", "Mend", Reached),
        ("[A-Z]end", "mend", NotJudged),
        ("[A-Z]end", "9end", NotReached),
        ("[a-z]end", "Mend", NotJudged),
        ("straẞe", "straẞe", Reached),
        ("straẞe", "straße", NotJudged),
        ("straße", "straẞe", NotJudged),
        ("i", "İ", NotJudged),
        ("İ", "i", NotJudged),
        ("S", "ß", NotJudged),
        ("ß", "S", NotJudged),
        ("N", "ŉ", NotJudged),
        ("ß", "é", NotReached),
        ("ϴ", "ϑ", NotJudged),
        ("ϑ", "ϴ", NotJudged),
        ("[a-z]", "ſ", NotJudged),
        ("[a-z]", "ı", NotJudged),
        ("[a-z]", "ß", NotJudged),
        ("[a-z]", "İ", NotJudged),
        ("[A-Z]", "ſ", NotJudged),
        ("[A-Z]", "ı", NotJudged),
        ("[A-Z]", "ß", NotJudged),
        ("[A-Z]", "\u{212a}", NotJudged),
        ("[a-z]", "é", NotReached),
        ("[A-Z]", "ϑ", NotReached),
        ("[a-j]", "\u{212a}", NotReached),
        ("[0-9]", "ß", NotReached),
        ("[a-z]", "5", NotReached),
        ("SS", "ß", NotReached),
    ] {
        assert_eq!(only(&[pattern], branch), reach, "{pattern} and {branch}");
    }
    assert_eq!(only(&["**", "!Robots/*"], "robots/mend"), NotJudged);
    assert_eq!(only(&["Robots/*", "**"], "robots/mend"), NotJudged);
}

/// A pattern of many wildcards is judged in no more work than its length times the name's.
///
/// Scenario: a pattern of a thousand `*`, each followed by `a`, and then `b`, against a branch of two thousand `a`, on which a matcher that goes back to try again would not end.
///
/// Expected behavior:
/// - the branch is kept out, and the test ends inside its time.
#[test]
fn a_pattern_of_many_wildcards_is_judged_in_its_time() {
    let pattern = format!("{}b", "*a".repeat(1000));
    assert_eq!(only(&[&pattern], &"a".repeat(2000)), NotReached);
}
