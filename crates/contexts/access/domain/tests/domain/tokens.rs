// SPDX-License-Identifier: Apache-2.0
//! A token's text, which a caller shows, which names its organisation and ends in its checksum, and of which a redaction leaves nothing; and its hash, which a store keeps.

use std::fmt::Write;

use firstorder_access_domain::token::{TYPES, lasts, type_of, word};
use firstorder_access_domain::{Bearer, NotAToken, Token, TokenEnding, TokenType};
use sessions::Rules;
use wire::Time;
use wire::access::OrganisationId;
use wire::board::ActorId;

use crate::checks::organisation;

/// Returns the 32 bytes 0 to 31, which the tests draw in place of random ones.
pub(crate) fn counted() -> [u8; 32] {
    let mut bytes = [0; 32];
    for (byte, n) in bytes.iter_mut().zip(0..) {
        *byte = n;
    }
    bytes
}

/// Returns the laptop's token of the organisation `acme` whose bytes are `random`.
fn of_acme(random: &[u8; 32]) -> Token {
    Token::made(TokenType::Laptop, &organisation("acme"), random)
}

/// A token is `fo_`, its type, `_`, its organisation, `_`, 43 characters of the URL-safe alphabet and 6 of a checksum, the first 4 bytes of the sha256 of all that precedes them; a text of any other form, or whose checksum is not that of what precedes it, is not read as one.
///
/// Scenario: a laptop's token of `acme` is made from the bytes 0 to 31 and read back from its text; then texts are read that miss a part; that have a type or an organisation that is none, each with the checksum of what precedes it, so that the part alone is wrong; that lack one of the 49 characters after the organisation, have one more, or have one outside the alphabet; that have 42 or 44 before the checksum of what precedes it, or one outside the alphabet; or that change one character of the checksum, of the random characters or of the organisation and keep the checksum. Every checksum that the test writes was worked out apart from the code, as the first 4 bytes of the sha256 of the text before it.
///
/// Expected behavior:
/// - the token is written as `fo_laptop_acme_`, the 43 characters of its bytes and the checksum `eDx5CQ`, and reads back as the same token, of the type `laptop` and of the organisation `acme`;
/// - each other text is `NotAToken`.
#[test]
fn a_token_is_its_type_its_organisation_its_characters_and_their_checksum() {
    let token = of_acme(&counted());
    let characters = "AAECAwQFBgcICQoLDA0ODxAREhMUFRYXGBkaGxwdHh8";
    let sum = "eDx5CQ";
    let read = Token::read(token.written());
    let others = [
        format!("fo_laptop{characters}{sum}"),
        format!("fo_laptop_acme{characters}{sum}"),
        format!("laptop_acme_{characters}{sum}"),
        format!("fo_phone_acme_{characters}KQuKEg"),
        format!("fo_laptop_Acme_{characters}I-XbmQ"),
        format!("fo_laptop_a_{characters}g5cJyw"),
        format!("fo_laptop_acme_{}{sum}", characters.get(1..).unwrap()),
        format!("fo_laptop_acme_{characters}{sum}A"),
        format!("fo_laptop_acme_{}+{sum}", characters.get(1..).unwrap()),
        format!("fo_laptop_acme_{}6Nt9yw", characters.get(1..).unwrap()),
        format!("fo_laptop_acme_{characters}AJXtwkg"),
        format!("fo_laptop_acme_{}+1nvdxA", characters.get(1..).unwrap()),
        format!("fo_laptop_acme_{characters}eDx5CR"),
        format!("fo_laptop_acme_B{}{sum}", characters.get(1..).unwrap()),
        format!("fo_laptop_acmf_{characters}{sum}"),
    ];

    assert_eq!(token.written(), format!("fo_laptop_acme_{characters}{sum}"));
    assert_eq!(read, Ok(token));
    assert_eq!(read.as_ref().map(Token::r#type), Ok(TokenType::Laptop));
    assert_eq!(
        read.as_ref().map(Token::organisation),
        Ok(&organisation("acme"))
    );
    for other in others {
        assert_eq!(Token::read(&other), Err(NotAToken), "{other}");
    }
}

/// A token's hash is the sha256 of its whole text, its checksum with it, the same for the token made and the token read.
///
/// Scenario: a laptop's token of `acme` is made from the bytes 0 to 31, another from 32 bytes of 7, and a third from the bytes 0 to 31 of the organisation `beta`; the first is read back from its text.
///
/// Expected behavior:
/// - the first's hash is the sha256 of its text, in hexadecimal `d5ca1108…39aee9`, worked out apart from the code, and the token read has the same;
/// - the second's hash differs, and so does the third's.
#[test]
fn a_tokens_hash_is_the_sha256_of_its_text() {
    let token = of_acme(&counted());
    let other = of_acme(&[7; 32]);
    let elsewhere = Token::made(TokenType::Laptop, &organisation("beta"), &counted());
    let read = Token::read(token.written()).unwrap();
    let written = hexadecimal(token.hash().bytes());

    assert_eq!(
        written,
        "d5ca11080ff1032eed71c70221a4d0d44639b7b0ccc967c7b14c0e3ce039aee9"
    );
    assert_eq!(read.hash(), token.hash());
    assert_ne!(other.hash(), token.hash());
    assert_ne!(elsewhere.hash(), token.hash());
}

/// A token's `Debug` writes its type, and none of its characters.
///
/// Scenario: a laptop's token made from the bytes 0 to 31 is written by `Debug`.
///
/// Expected behavior:
/// - it is `Token(fo_laptop_…)`.
#[test]
fn a_tokens_debug_writes_its_type_alone() {
    let token = of_acme(&counted());

    assert_eq!(format!("{token:?}"), "Token(fo_laptop_…)");
}

/// The binary's redaction leaves nothing of a token that `Token` makes, whatever its type and its organisation: the form that the redaction's rule states and the one that `Token` writes are two copies of one fact, and this compares them.
///
/// Scenario: for each type, and for the shortest id of an organisation, `local` and the longest, a token is made from the bytes 0 to 31, and another from 32 bytes of 239, whose characters are `7`, `-`, `_` and `v`; each is put between two words, whole and then with the 6 characters of its checksum cut off, and redacted. Then a text one character shorter than the shortest id is read as an id, and one a character longer than the longest.
///
/// Expected behavior:
/// - each text becomes the two words with `[redacted:firstorder-token]` between them;
/// - neither of the last two texts is an organisation's id, so no token names a shorter one or a longer.
#[test]
fn a_redaction_leaves_nothing_of_a_token() {
    let rules = Rules::binary();
    let longest = "a2345678901234567890123456789012345678-";
    let mut left: Vec<String> = Vec::new();

    for r#type in TYPES {
        for id in ["a1", "local", longest] {
            for random in [counted(), [239; 32]] {
                let token = Token::made(r#type, &organisation(id), &random);
                let whole = token.written();
                let cut = whole.get(..whole.len() - 6).unwrap();
                for text in [whole, cut] {
                    let redacted = rules.redact(&format!("before {text} after")).into_owned();
                    if redacted != "before [redacted:firstorder-token] after" {
                        left.push(format!("{} of {id}: {redacted}", word(r#type)));
                    }
                }
            }
        }
    }

    assert_eq!(left, Vec::<String>::new());
    for id in ["a", &format!("{longest}0")] {
        assert!(id.parse::<OrganisationId>().is_err(), "{id}");
    }
}

/// A laptop's token lasts 30 days, and each type reads back from its word.
///
/// Scenario: each type's word and life are asked, and a word that is no type's is read.
///
/// Expected behavior:
/// - a laptop's word is `laptop`, read back as the type, and it lasts 2,592,000 seconds;
/// - `phone` is no type.
#[test]
fn a_laptops_token_lasts_30_days() {
    assert_eq!(word(TokenType::Laptop), "laptop");
    assert_eq!(type_of("laptop"), Some(TokenType::Laptop));
    assert_eq!(lasts(TokenType::Laptop), 2_592_000);
    assert_eq!(type_of("phone"), None);
}

/// A pool's token lasts 90 days, says its type in its text, and each bearer shows a token of its own type.
///
/// Scenario: the type's word and life are asked; a pool's token of `acme` is made from the bytes 0 to 31 and read back from its text; and the type of each bearer's token is asked. The checksum that the test writes was worked out apart from the code, as the first 4 bytes of the sha256 of the text before it.
///
/// Expected behavior:
/// - a pool's word is `pool`, read back as the type, and it lasts 7,776,000 seconds;
/// - the token is written as `fo_pool_acme_`, the 43 characters of its bytes and the checksum, and reads back as a pool's;
/// - an actor's token is a laptop's, and a pool's a pool's.
#[test]
fn a_pools_token_lasts_90_days_and_says_its_type() {
    let token = Token::made(TokenType::Pool, &organisation("acme"), &counted());
    let read = Token::read(token.written());

    assert_eq!(word(TokenType::Pool), "pool");
    assert_eq!(type_of("pool"), Some(TokenType::Pool));
    assert_eq!(lasts(TokenType::Pool), 7_776_000);
    assert_eq!(
        token.written(),
        "fo_pool_acme_AAECAwQFBgcICQoLDA0ODxAREhMUFRYXGBkaGxwdHh8cDWH9w"
    );
    assert_eq!(read, Ok(token));
    assert_eq!(read.as_ref().map(Token::r#type), Ok(TokenType::Pool));
    assert_eq!(
        [
            Bearer::Laptop(ActorId::numbered(1)).r#type(),
            Bearer::Pool("main".parse().unwrap()).r#type(),
        ],
        [TokenType::Laptop, TokenType::Pool]
    );
}

/// An automation's token lasts 90 days, says its type in its text, and is shown by an automation's actor alone.
///
/// Scenario: the type's word and life are asked; an automation's token of `acme` is made from the bytes 0 to 31 and read back from its text; and the type of the token of an automation's actor is asked. The checksum that the test writes was worked out apart from the code, as the first 4 bytes of the sha256 of the text before it.
///
/// Expected behavior:
/// - an automation's word is `auto`, read back as the type, and it lasts 7,776,000 seconds;
/// - the token is written as `fo_auto_acme_`, the 43 characters of its bytes and the checksum, and reads back as an automation's;
/// - the token of an automation's actor is an automation's, and no laptop's.
#[test]
fn an_automations_token_lasts_90_days_and_says_its_type() {
    let token = Token::made(TokenType::Automation, &organisation("acme"), &counted());
    let read = Token::read(token.written());
    let bearer = Bearer::Automation(ActorId::numbered(1));

    assert_eq!(word(TokenType::Automation), "auto");
    assert_eq!(type_of("auto"), Some(TokenType::Automation));
    assert_eq!(lasts(TokenType::Automation), 7_776_000);
    assert_eq!(
        token.written(),
        "fo_auto_acme_AAECAwQFBgcICQoLDA0ODxAREhMUFRYXGBkaGxwdHh8UE40CA"
    );
    assert_eq!(read, Ok(token));
    assert_eq!(read.as_ref().map(Token::r#type), Ok(TokenType::Automation));
    assert_eq!(bearer.r#type(), TokenType::Automation);
}

/// A token that lasted as long as its type does ran out, and one that lasted less was ended sooner, each at its own end.
///
/// Scenario: a token of each type is made on 1 January 2027, at 00:00:00 UTC, and ends as its type has lasted, a second before, and a second after.
///
/// Expected behavior:
/// - a laptop's ran out on 31 January, and a pool's and an automation's on 1 April, at 00:00:00, and each ran out a second later too;
/// - each that ended a second before was ended sooner, then.
#[test]
fn a_token_that_ended_before_its_type_has_lasted_was_ended_sooner() {
    let time = |text: &str| -> Time { serde_json::from_value(text.into()).unwrap() };
    let made = time("2027-01-01T00:00:00Z");
    let lasted = [
        (TokenType::Laptop, time("2027-01-31T00:00:00Z")),
        (TokenType::Pool, time("2027-04-01T00:00:00Z")),
        (TokenType::Automation, time("2027-04-01T00:00:00Z")),
    ];

    for (r#type, end) in lasted {
        let [before, after] = [end.minus_seconds(1), end.plus_seconds(1)];
        let endings = [before, end, after].map(|ends| TokenEnding::of(r#type, made, ends));
        assert_eq!(
            endings,
            [
                TokenEnding::EndedSooner(before),
                TokenEnding::RanOut(end),
                TokenEnding::RanOut(after),
            ]
        );
    }
}

/// Returns `bytes` in hexadecimal, two digits to a byte.
pub(crate) fn hexadecimal(bytes: &[u8]) -> String {
    bytes.iter().fold(String::new(), |mut text, byte| {
        write!(text, "{byte:02x}").unwrap();
        text
    })
}
