// SPDX-License-Identifier: Apache-2.0
//! The names that a pull as read is written in, as each is read from text, and the schema of the one that a line of the log carries.

use firstorder_wire::Code;
use firstorder_wire::landing::{BranchName, Commit, PullNumber, RepositoryName, RepositoryNumber};
use serde_json::{Value, json};

use crate::contracts::{DEV_READ, EVENTS, REPOSITORIES, admits, definition, schema, validator};

/// A repository is named `owner/name`: two parts, neither empty, with no space and no other `/`; a pull's number is never 0.
///
/// Scenario: a repository's name is read from `multistable/firstorder`, and from `firstorder`, `multistable/firstorder/main`, `/firstorder`, `multistable/`, `multi stable/firstorder` and the empty text; a pull's number is read from 1 and from 0.
///
/// Expected behavior:
/// - `multistable/firstorder` is read as written, and each other name is refused with `bad_ref`, from text and from JSON;
/// - the number 1 is read, and 0 is refused.
#[test]
fn a_repository_is_an_owner_and_a_name() {
    assert_eq!(
        "multistable/firstorder"
            .parse::<RepositoryName>()
            .unwrap()
            .as_str(),
        "multistable/firstorder"
    );
    for name in [
        "firstorder",
        "multistable/firstorder/main",
        "/firstorder",
        "multistable/",
        "multi stable/firstorder",
        "",
    ] {
        assert_eq!(
            name.parse::<RepositoryName>().unwrap_err().code(),
            Code::BadRef,
            "{name}"
        );
        assert!(serde_json::from_value::<RepositoryName>(json!(name)).is_err());
    }
    assert_eq!(
        serde_json::from_value::<PullNumber>(json!(1))
            .unwrap()
            .get(),
        1
    );
    assert!(serde_json::from_value::<PullNumber>(json!(0)).is_err());
}

/// A repository's number is a whole number from 1 that every reader of JSON holds exactly, and the contract admits what the type reads.
///
/// Scenario: a number is read from 1 and from 2^53 − 1, and from 0, 2^53, -1, 1.5 and the text `1`; and the definition `RepositoryNumber` of the repositories' contract is asked of each.
///
/// Expected behavior:
/// - the first two are read, admitted and written as they were;
/// - each other is refused by both.
#[test]
fn a_repositorys_number_is_one_that_every_reader_holds_exactly() {
    let contract = definition(&schema(REPOSITORIES), "RepositoryNumber");
    let read = |value: &Value| serde_json::from_value::<RepositoryNumber>(value.clone());

    for number in [1, 9_007_199_254_740_991_u64] {
        let value = json!(number);
        assert_eq!(read(&value).unwrap().to_string(), number.to_string());
        assert_eq!(serde_json::to_value(read(&value).unwrap()).unwrap(), value);
        assert!(admits(&contract, &value), "{value}");
    }
    for value in [
        json!(0),
        json!(9_007_199_254_740_992_u64),
        json!(-1),
        json!(1.5),
        json!("1"),
    ] {
        assert!(read(&value).is_err(), "{value}");
        assert!(!admits(&contract, &value), "{value}");
    }
}

/// A card's branch is named `fo/` and the card's key, as it is written: a person reads the card in it, and it is one name in every repository.
///
/// Scenario: the branch of card `FO-12`, and of card `OPS-3`, is asked for; and then the one that stands for any card's.
///
/// Expected behavior:
/// - they are `fo/FO-12` and `fo/OPS-3`, the key's capitals kept;
/// - the one that stands for any card's is that of `FO-1`.
#[test]
fn a_cards_branch_is_named_by_its_key() {
    let branch = |key: &str| BranchName::of_card(&key.parse().unwrap()).to_string();

    assert_eq!(branch("FO-12"), "fo/FO-12");
    assert_eq!(branch("OPS-3"), "fo/OPS-3");
    assert_eq!(BranchName::of_a_card().to_string(), branch("FO-1"));
}

/// A commit is named by its id, forty lowercase hexadecimal digits, and by nothing else.
///
/// Scenario: a commit is read from forty lowercase hexadecimal digits; then from thirty-nine and from forty-one of them, from forty with one capital, from forty with one letter past `f`, and from the empty text.
///
/// Expected behavior:
/// - the forty digits are read as written;
/// - each other text is refused with `bad_ref`, from text and from JSON.
#[test]
fn a_commit_is_forty_lowercase_hexadecimal_digits() {
    let id = "4b825dc642cb6eb9a060e54bf8d69288fbee4904";

    assert_eq!(id.parse::<Commit>().unwrap().as_str(), id);
    for text in [
        id.trim_start_matches('4'),
        &format!("{id}0"),
        &id.replacen('b', "B", 1),
        &id.replacen('b', "g", 1),
        "",
    ] {
        assert_eq!(
            text.parse::<Commit>().unwrap_err().code(),
            Code::BadRef,
            "{text}"
        );
        assert!(serde_json::from_value::<Commit>(json!(text)).is_err());
    }
}

/// The texts that are a commit: forty lowercase hexadecimal digits.
const COMMITS: &[&str] = &[
    "4b825dc642cb6eb9a060e54bf8d69288fbee4904",
    "0000000000000000000000000000000000000000",
    "ffffffffffffffffffffffffffffffffffffffff",
];

/// The texts that are no commit: thirty-nine digits, forty-one, a capital, a letter past `f`, the empty text, a space before the digits or after them, a line feed after them, and a digit of another script among them.
const NO_COMMITS: &[&str] = &[
    "4b825dc642cb6eb9a060e54bf8d69288fbee490",
    "4b825dc642cb6eb9a060e54bf8d69288fbee49040",
    "4B825dc642cb6eb9a060e54bf8d69288fbee4904",
    "4g825dc642cb6eb9a060e54bf8d69288fbee4904",
    "",
    " 4b825dc642cb6eb9a060e54bf8d69288fbee4904",
    "4b825dc642cb6eb9a060e54bf8d69288fbee4904 ",
    "4b825dc642cb6eb9a060e54bf8d69288fbee4904\n",
    "\u{0664}b825dc642cb6eb9a060e54bf8d69288fbee4904",
];

/// The schema of a commit that the events' contract publishes admits each commit that the program reads, and no text that it refuses.
///
/// Scenario: the definition of a commit in the events' contract is asked of each of [`COMMITS`] and [`NO_COMMITS`], which the program reads and refuses, and of a number that is no text.
///
/// Expected behavior:
/// - the program reads each of [`COMMITS`], and the schema admits each;
/// - the program refuses each of [`NO_COMMITS`], and the schema admits none, nor the number.
#[test]
fn the_published_schema_of_a_commit_admits_the_commits_that_are_read() {
    let published = definition(&schema(EVENTS), "Commit");

    for &text in COMMITS {
        assert!(text.parse::<Commit>().is_ok(), "{text}");
        assert!(admits(&published, &json!(text)), "{text}");
    }
    for &text in NO_COMMITS {
        assert!(text.parse::<Commit>().is_err(), "{text:?}");
        assert!(!admits(&published, &json!(text)), "{text:?}");
    }
    assert!(!admits(&published, &json!(12)));
}

/// A repository's name is refused by its type and by its published pattern alike, so that the program writes no name that its contract refuses and refuses none that it admits.
///
/// Scenario: each name `own?er/firstorder`, with `?` each character of the Basic Multilingual Plane in turn, U+FEFF, U+0085 and U+00A0 among them, is read by the type and held to the definition `RepositoryName` of `dev read`'s contract.
///
/// Expected behavior:
/// - for each, the type reads it exactly where the contract admits it;
/// - U+FEFF, U+0085 and U+00A0 are refused by both, and `own-er/firstorder` is read by both.
#[test]
fn a_repositorys_name_is_refused_alike_by_its_type_and_its_contract() {
    let repository = validator(&definition(&schema(DEV_READ), "RepositoryName"));
    let both = |letter: char| {
        let name = format!("own{letter}er/firstorder");
        (
            name.parse::<RepositoryName>().is_ok(),
            repository.is_valid(&json!(name)),
        )
    };

    let apart: Vec<char> = (0..=0xffff_u32)
        .filter_map(char::from_u32)
        .filter(|letter| {
            let (read, admitted) = both(*letter);
            read != admitted
        })
        .collect();

    assert_eq!(apart, Vec::<char>::new());
    for space in ['\u{feff}', '\u{85}', '\u{a0}'] {
        assert_eq!(both(space), (false, false), "{space:?}");
    }
    assert_eq!(both('-'), (true, true));
}
