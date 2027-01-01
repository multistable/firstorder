// SPDX-License-Identifier: Apache-2.0
//! A forge token (of an installation), as law 30 of `docs/spec/landing.md` states it: its rights by the kind of a session, how many repositories it opens, and what is taken for one and written of it.

use firstorder_landing_domain::{
    CardWrites, ForgeRights, ForgeToken, NotRepositories, RepositoryId, TokenRepositories,
};
use serde_json::json;
use wire::access::Kind;
use wire::{Open, Time};

/// Returns when the tests' tokens end: 31 December 2026, 13:00 UTC.
fn ends() -> Time {
    serde_json::from_value(json!("2026-12-31T13:00:00Z")).unwrap()
}

/// A token for a build writes, unless a tag of its card stops writes; and one for every other kind only reads, whatever the card's tags say, a kind that the program does not know among them.
///
/// Scenario: the rights of a token are asked for with each kind of session that the program knows and with one that it does not, on a card whose tags stop no writes, and on one of which a tag does.
///
/// Expected behavior:
/// - a build on the first card writes;
/// - a build on the second reads, and so does each other kind on either.
#[test]
fn a_build_writes_unless_a_tag_stops_writes_and_every_other_kind_reads() {
    let unknown = || Open::Unknown(json!("an_invented_kind"));

    for (kind, writes, rights) in [
        (
            Open::Known(Kind::Build),
            CardWrites::Let,
            ForgeRights::Writing,
        ),
        (
            Open::Known(Kind::Build),
            CardWrites::Stopped,
            ForgeRights::Reading,
        ),
        (
            Open::Known(Kind::Investigate),
            CardWrites::Let,
            ForgeRights::Reading,
        ),
        (
            Open::Known(Kind::Investigate),
            CardWrites::Stopped,
            ForgeRights::Reading,
        ),
        (unknown(), CardWrites::Let, ForgeRights::Reading),
        (unknown(), CardWrites::Stopped, ForgeRights::Reading),
    ] {
        assert_eq!(
            ForgeRights::of(&kind, writes),
            rights,
            "{kind:?} {writes:?}"
        );
    }
}

/// A token opens one repository at the least and 500 at the most, each once.
///
/// Scenario: the repositories of a token are made of none; of one; of three, one of them named twice and not from the lowest number; of 500; and of 501.
///
/// Expected behavior:
/// - none is refused as empty, and 501 as too many;
/// - the three are given back each once, from the lowest number, and one and 500 are taken.
#[test]
fn a_token_opens_from_one_to_500_repositories() {
    assert_eq!(opened(vec![]), Err(NotRepositories::Empty));
    assert_eq!(opened(vec![7]), Ok(vec![7]));
    assert_eq!(opened(vec![9, 2, 9, 4]), Ok(vec![2, 4, 9]));
    assert_eq!(opened((1..=500).collect()), Ok((1..=500).collect()));
    assert_eq!(opened((1..=501).collect()), Err(NotRepositories::TooMany));
}

/// Returns the numbers of the repositories that a token opens which is asked for with those numbered `numbers`, or why there is none.
fn opened(numbers: Vec<u64>) -> Result<Vec<u64>, NotRepositories> {
    let repositories = TokenRepositories::of(numbers.into_iter().map(RepositoryId::numbered))?;
    Ok(repositories.each().map(RepositoryId::get).collect())
}

/// A token's text is taken whole, however long it is, where it is of the visible characters of ASCII alone, and its `Debug` writes when it ends and nothing of it.
///
/// Scenario: a token is read of a made-up text of 40 characters, of one of 520 with two full stops in it, and of one of 100,000; then of the empty text, and of a made-up text with a space, a line feed, a carriage return, a control character or a letter that is not of ASCII in it.
///
/// Expected behavior:
/// - each of the first three is a token whose text is that text, to the last character, which ends when it was said to, and whose `Debug` is `ForgeToken { ends: 2026-12-31T13:00:00Z, .. }`;
/// - each other text is none.
#[test]
fn a_token_is_taken_whole_and_its_debug_writes_its_end_alone() {
    let older = "a".repeat(40);
    let newer = format!(
        "{}.{}.{}",
        "b".repeat(100),
        "c".repeat(200),
        "d".repeat(218)
    );
    for text in [older, newer, "e".repeat(100_000)] {
        let long = text.len();
        let token = ForgeToken::read(text.clone(), ends());

        let whole = token.as_ref().is_some_and(|token| token.reveal() == text);
        assert!(whole, "a text of {long} characters is no token, or is cut");
        assert_eq!(token.as_ref().map(ForgeToken::ends), Some(ends()));
        let written = format!("{token:?}") == "Some(ForgeToken { ends: 2026-12-31T13:00:00Z, .. })";
        assert!(
            written,
            "the `Debug` of one of {long} writes something else"
        );
    }
    for text in [
        "",
        "made up",
        "made\nup",
        "made-up\r",
        "made\u{7f}up",
        "madé-up",
    ] {
        assert_eq!(ForgeToken::read(text.to_owned(), ends()), None, "{text:?}");
    }
}
