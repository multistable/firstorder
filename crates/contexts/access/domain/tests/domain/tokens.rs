// SPDX-License-Identifier: Apache-2.0
//! A token's text, which a caller shows, and its hash, which a store keeps.

use std::fmt::Write;

use firstorder_access_domain::{NotAToken, Token, TokenType};

/// Returns the 32 bytes 0 to 31, which the tests draw in place of random ones.
fn counted() -> [u8; 32] {
    let mut bytes = [0; 32];
    for (byte, n) in bytes.iter_mut().zip(0..) {
        *byte = n;
    }
    bytes
}

/// A token is `fo_`, its type, `_` and 43 characters of the URL-safe alphabet, and a text of any other form is not read as one.
///
/// Scenario: a laptop's token is made from the bytes 0 to 31 and read back from its text; then texts that miss a part, have a type that is none, or have 42 or 44 characters, or one outside the alphabet, are read.
///
/// Expected behavior:
/// - the token is written as `fo_laptop_` and the 43 characters of its bytes, and reads back as the same token, of the type `laptop`;
/// - each other text is `NotAToken`.
#[test]
fn a_token_is_its_type_and_43_characters() {
    let token = Token::made(TokenType::Laptop, &counted());
    let characters = "AAECAwQFBgcICQoLDA0ODxAREhMUFRYXGBkaGxwdHh8";
    let read = Token::read(token.written());
    let others = [
        format!("fo_laptop{characters}"),
        format!("laptop_{characters}"),
        format!("fo_phone_{characters}"),
        format!("fo_laptop_{}", characters.get(1..).unwrap()),
        format!("fo_laptop_{characters}A"),
        format!("fo_laptop_{}+", characters.get(1..).unwrap()),
    ];

    assert_eq!(token.written(), format!("fo_laptop_{characters}"));
    assert_eq!(read, Ok(token));
    assert_eq!(read.map(|token| token.r#type()), Ok(TokenType::Laptop));
    for other in others {
        assert_eq!(Token::read(&other), Err(NotAToken), "{other}");
    }
}

/// A token's hash is the sha256 of its text, the same for the token made and the token read.
///
/// Scenario: a laptop's token is made from the bytes 0 to 31, and another from 32 bytes of 7; the first is read back from its text.
///
/// Expected behavior:
/// - the first's hash is the sha256 of its text, in hexadecimal `abd9c433…7c7fc5`, and the token read has the same;
/// - the second's hash differs.
#[test]
fn a_tokens_hash_is_the_sha256_of_its_text() {
    let token = Token::made(TokenType::Laptop, &counted());
    let other = Token::made(TokenType::Laptop, &[7; 32]);
    let read = Token::read(token.written()).unwrap();
    let written = hexadecimal(token.hash().bytes());

    assert_eq!(
        written,
        "abd9c43367a202338836b73842858c85a1f88444ae62c31d7eed1288767c7fc5"
    );
    assert_eq!(read.hash(), token.hash());
    assert_ne!(other.hash(), token.hash());
}

/// A token's `Debug` writes its type, and none of its characters.
///
/// Scenario: a laptop's token made from the bytes 0 to 31 is written by `Debug`.
///
/// Expected behavior:
/// - it is `Token(fo_laptop_…)`.
#[test]
fn a_tokens_debug_writes_its_type_alone() {
    let token = Token::made(TokenType::Laptop, &counted());

    assert_eq!(format!("{token:?}"), "Token(fo_laptop_…)");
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
    assert_eq!(TokenType::Laptop.word(), "laptop");
    assert_eq!(TokenType::read("laptop"), Some(TokenType::Laptop));
    assert_eq!(TokenType::Laptop.lasts(), 2_592_000);
    assert_eq!(TokenType::read("phone"), None);
}

/// Returns `bytes` in hexadecimal, two digits to a byte.
fn hexadecimal(bytes: &[u8]) -> String {
    bytes.iter().fold(String::new(), |mut text, byte| {
        write!(text, "{byte:02x}").unwrap();
        text
    })
}
