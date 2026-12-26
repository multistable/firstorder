// SPDX-License-Identifier: Apache-2.0
//! The ids, the names, a card's key, a board's prefix, the priority and the revision that a command expects, as each is read from text, the schema of a card's key, and the numbers and the amount that a turn's events name, as each is made and read. A channel's id is read in `channels`, and the ids that are slugs are held alike in `slugs`.

#[cfg(test)]
mod channels;
#[cfg(test)]
pub(crate) mod slugs;

use std::collections::HashSet;
use std::num::{NonZeroU32, NonZeroU64};

use firstorder_wire::board::{
    CardId, CardKey, CommandKey, GREATEST_EXACT, LinkKind, Prefix, Priority, TagName,
};
use firstorder_wire::endpoints::revision;
use firstorder_wire::flow::{AttemptNumber, SessionNumber, TurnNumber, UsdMicros};
use firstorder_wire::{Code, Refusal};
use serde_json::{Value, json};

use crate::contracts::{COMMANDS, admits, definition, schema};

/// An id is read from a UUID, and from nothing else.
///
/// Scenario: a card's id is read from a UUID, and from a card's name in words; then each is read from JSON.
///
/// Expected behavior:
/// - the UUID is read, and written back as it was;
/// - the name is refused with `bad_ref` from text, and refused from JSON.
#[test]
fn an_id_is_read_from_a_uuid_alone() {
    let uuid = "6f9619ff-8b86-4011-b42d-00c04fc964ff";

    assert_eq!(uuid.parse::<CardId>().unwrap().to_string(), uuid);
    assert_eq!(
        "card twelve".parse::<CardId>().unwrap_err().code(),
        Code::BadRef
    );
    assert!(serde_json::from_value::<CardId>(json!(uuid)).is_ok());
    assert!(serde_json::from_value::<CardId>(json!("card twelve")).is_err());
}

/// An id goes to its UUID and back as itself, the UUID that its text writes.
///
/// Scenario: a card's id is read from a UUID's text; its UUID is taken, and an id is made from that UUID.
///
/// Expected behavior:
/// - the UUID writes the same text;
/// - the id made from it is the id read.
#[test]
fn an_id_goes_to_its_uuid_and_back_as_itself() {
    let text = "6f9619ff-8b86-4011-b42d-00c04fc964ff";
    let id = text.parse::<CardId>().unwrap();

    let uuid = id.as_uuid();

    assert_eq!(uuid.to_string(), text);
    assert_eq!(CardId::from_uuid(uuid), id);
}

/// An id numbered `n` is the UUID whose number is `n`, its bytes most significant first, and ids so made are ordered as their numbers.
///
/// Scenario: a card's id is numbered 42, written `0x2a`; ids are numbered 9, 10 and 16.
///
/// Expected behavior:
/// - the id numbered `0x2a` is written `00000000-0000-0000-0000-00000000002a`, and is read back from that text;
/// - it is the id of the 16 bytes of 42, most significant first;
/// - the id numbered 10 is written with the hex digit `a`, and 9, 10 and 16 are ordered as their numbers.
#[test]
fn an_id_numbered_n_is_the_uuid_whose_number_is_n() {
    let text = "00000000-0000-0000-0000-00000000002a";

    let id = CardId::numbered(0x2a);

    assert_eq!(id.to_string(), text);
    assert_eq!(text.parse::<CardId>().unwrap(), id);
    assert_eq!(
        CardId::of_bytes([0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 42]),
        id
    );
    assert_eq!(
        CardId::numbered(10).to_string(),
        "00000000-0000-0000-0000-00000000000a"
    );
    assert!(CardId::numbered(9) < CardId::numbered(10));
    assert!(CardId::numbered(10) < CardId::numbered(16));
}

/// A name is any text but the empty one.
///
/// Scenario: a tag's name is read from a text with a colon in it, and from the empty text; then each is read from JSON.
///
/// Expected behavior:
/// - the text is read as it is;
/// - the empty text is refused with `bad_ref` from text, and refused from JSON.
#[test]
fn a_name_is_any_text_but_the_empty_one() {
    assert_eq!(
        "channel:slack".parse::<TagName>().unwrap().as_str(),
        "channel:slack"
    );
    assert_eq!("".parse::<TagName>().unwrap_err().code(), Code::BadRef);
    assert!(serde_json::from_value::<TagName>(json!("channel:slack")).is_ok());
    assert!(serde_json::from_value::<TagName>(json!("")).is_err());
}

/// A command's key is 1 to 255 characters of visible ASCII, and nothing else.
///
/// Scenario: a key is read from one character, from 255 of them, from the visible ASCII's first and last, and then from the empty text, from 256 characters, from texts with a space, a tab or a letter past ASCII, and from a key that ends in a line feed.
///
/// Expected behavior:
/// - each of the first four is read, and written as it was;
/// - each of the others is refused `bad_key`, by the sentence that says what a key is.
#[test]
fn a_commands_key_is_1_to_255_characters_of_visible_ascii() {
    let longest = "k".repeat(255);
    let taken = ["k", longest.as_str(), "!", "~"];
    let longer = "k".repeat(256);
    let refused = ["", longer.as_str(), "a b", "a\tb", "café", "key\n"];

    for text in taken {
        let key = text.parse::<CommandKey>().unwrap();
        assert_eq!((key.as_str(), key.to_string().as_str()), (text, text));
    }
    for text in refused {
        assert_eq!(
            text.parse::<CommandKey>(),
            Err(Refusal::new(
                Code::BadKey,
                "A command's key is 1 to 255 characters of visible ASCII, from `!` to `~`."
            )),
            "{text:?}"
        );
    }
}

/// The one kind of link that a rule judges is `duplicate`, and any other kind is read as written.
///
/// Scenario: the kind of a link to the card that a card duplicates is asked for, and a kind that no rule judges is read from JSON.
///
/// Expected behavior:
/// - the kind is written `duplicate`;
/// - the other kind is read as written.
#[test]
fn a_duplicate_is_the_one_judged_kind_of_link() {
    assert_eq!(LinkKind::duplicate().as_str(), "duplicate");
    assert_eq!(
        serde_json::from_value::<LinkKind>(json!("thread"))
            .unwrap()
            .as_str(),
        "thread"
    );
}

/// The kind of a link to a pull request of the card, which landing reads for the card's log, is written `pull`.
///
/// Scenario: the kind of a link to a pull request of the card is asked for.
///
/// Expected behavior:
/// - the kind is written `pull`.
#[test]
fn a_link_to_a_pull_request_of_the_card_is_of_the_kind_pull() {
    assert_eq!(LinkKind::pull().as_str(), "pull");
}

/// A priority is a whole number from 0 to 4.
///
/// Scenario: a priority is read from JSON at each bound and past the upper one.
///
/// Expected behavior:
/// - 0 and 4 are read, say their value, and are written back as they were;
/// - 5 is refused.
#[test]
fn a_priority_is_from_0_to_4() {
    for n in [0, 4] {
        let priority: Priority = serde_json::from_value(json!(n)).unwrap();

        assert_eq!(priority.get(), n);
        assert_eq!(serde_json::to_value(priority).unwrap(), json!(n));
    }
    assert!(serde_json::from_value::<Priority>(json!(5)).is_err());
}

/// The revision that a command expects is read from decimal digits alone, as a whole number from 1 that 32 bits hold, by the one reader that the command line and the endpoint both call.
///
/// Scenario: texts at each bound of a revision and past them, with a sign, with a space, with a digit of another script, and empty.
///
/// Expected behavior:
/// - `1`, `03` and `4294967295` are the revisions 1, 3 and 4294967295;
/// - `0`, `4294967296`, `+3`, ` 3`, `3 `, `٣` and the empty text are none.
#[test]
fn a_revision_is_read_from_decimal_digits_alone() {
    let read = |text| revision(text).map(NonZeroU32::get);

    assert_eq!(read("1"), Some(1));
    assert_eq!(read("03"), Some(3));
    assert_eq!(read("4294967295"), Some(u32::MAX));
    for text in ["0", "4294967296", "+3", " 3", "3 ", "\u{663}", ""] {
        assert_eq!(read(text), None, "{text:?}");
    }
}

/// Each name's and the priority's published definition refuses what the type refuses, and admits what it reads.
///
/// Scenario: each name's definition in the commands' contract is given a text and the empty text; the arguments of `create` are given a priority at its upper bound and past it; the priority's definition is read for its values.
///
/// Expected behavior:
/// - each name's definition admits the text and refuses the empty one;
/// - the arguments admit the priority 4 and refuse 5;
/// - the priority gives 0 to 4 as its `examples`, and its description says what each means, 0 never the most urgent.
#[test]
fn each_name_and_the_priority_are_published_as_they_are_read() {
    let root = schema(COMMANDS);
    let names = [
        "BoardId",
        "CardType",
        "TagName",
        "LinkKind",
        "CheckName",
        "OptionKey",
    ];

    for name in names {
        assert!(admits(&definition(&root, name), &json!("x")), "{name}");
        assert!(!admits(&definition(&root, name), &json!("")), "{name}");
    }
    let create = |priority| json!({"id": "00000000-0000-0000-0000-000000000001", "title": "Export", "tags": [], "priority": priority});
    assert!(admits(&definition(&root, "create"), &create(4)));
    assert!(!admits(&definition(&root, "create"), &create(5)));
    let priority = &root["$defs"]["Priority"];
    let said = priority["description"].as_str().unwrap();
    assert_eq!(priority["examples"], json!([0, 1, 2, 3, 4]));
    for told in [
        "`0` says that no one has said, and is never the most urgent",
        "`1` is the most urgent",
        "`4` is the least",
    ] {
        assert!(said.contains(told), "{told}");
    }
}

/// An amount is made and read from 0 to 2^53 − 1, and refused past it and as a fraction; a sum of two stays at the greatest.
///
/// Scenario: an amount is made of 0, of 2^53 − 1 and of 2^53, and each of the last two is read from its JSON, as are `1.0` and `0.5`; 1 and 2 are added, and 1 and 2^53 − 1.
///
/// Expected behavior:
/// - 0 and 2^53 − 1 make an amount, written as the number that made it;
/// - 2^53 makes none, and its JSON is refused;
/// - 2^53 − 1 is read back from its JSON, and `1.0` and `0.5` are each refused;
/// - 1 and 2 make 3, and 1 and 2^53 − 1 make 2^53 − 1.
#[test]
fn an_amount_is_made_up_to_its_bound_and_refused_past_it() {
    let greatest = UsdMicros::new(GREATEST_EXACT).unwrap();

    assert_eq!(
        serde_json::to_value(UsdMicros::new(0).unwrap()).unwrap(),
        json!(0)
    );
    assert_eq!(
        serde_json::to_value(greatest).unwrap(),
        json!(9_007_199_254_740_991_u64)
    );
    assert_eq!(UsdMicros::new(GREATEST_EXACT + 1), None);
    assert!(serde_json::from_value::<UsdMicros>(json!(9_007_199_254_740_992_u64)).is_err());
    assert_eq!(
        serde_json::from_value::<UsdMicros>(json!(9_007_199_254_740_991_u64)).unwrap(),
        greatest
    );
    for fraction in [json!(1.0), json!(0.5)] {
        assert!(serde_json::from_value::<UsdMicros>(fraction).is_err());
    }
    assert_eq!(
        UsdMicros::new(1)
            .unwrap()
            .saturating_add(UsdMicros::new(2).unwrap()),
        UsdMicros::new(3).unwrap()
    );
    assert_eq!(
        UsdMicros::new(1).unwrap().saturating_add(greatest),
        greatest
    );
}

/// An amount less another stays at nothing, and an amount scaled is rounded down to a whole millionth and stays at the greatest.
///
/// Scenario: 2 is taken from 5, and 5 from 2; 7 is scaled by 1 over 2, by 3 over 2 and by 0 over 9; 2^53 − 1 is scaled by 2 over 1, and by 2 over 2.
///
/// Expected behavior:
/// - 5 less 2 is 3, and 2 less 5 is nothing;
/// - 7 by 1 over 2 is 3, by 3 over 2 is 10, and by 0 over 9 is nothing;
/// - 2^53 − 1 by 2 over 1 stays at 2^53 − 1, and by 2 over 2 is 2^53 − 1, the product taken whole before it is divided.
#[test]
fn an_amount_less_another_stays_at_nothing_and_one_scaled_is_rounded_down() {
    let amount = |n: u64| UsdMicros::new(n).unwrap();
    let over = |n: u64| NonZeroU64::new(n).unwrap();
    let greatest = amount(GREATEST_EXACT);

    assert_eq!(amount(5).saturating_sub(amount(2)), amount(3));
    assert_eq!(amount(2).saturating_sub(amount(5)), amount(0));
    assert_eq!(amount(7).scaled(1, over(2)), amount(3));
    assert_eq!(amount(7).scaled(3, over(2)), amount(10));
    assert_eq!(amount(7).scaled(0, over(9)), amount(0));
    assert_eq!(greatest.scaled(2, over(1)), greatest);
    assert_eq!(greatest.scaled(2, over(2)), greatest);
}

/// A turn's number is read from 1, and an attempt's next is the number after it, which stays at the greatest number once it is reached.
///
/// Scenario: a turn's number is read from 0 and from 1; the attempt after attempt 1, and after the attempt of the greatest number, is asked.
///
/// Expected behavior:
/// - 0 is refused, and 1 is read as the first turn;
/// - the attempt after attempt 1 is attempt 2;
/// - the attempt after the greatest is the greatest.
#[test]
fn a_turn_is_numbered_from_1_and_an_attempts_next_stops_at_the_greatest() {
    let greatest = AttemptNumber::new(NonZeroU32::MAX);

    assert!(serde_json::from_value::<TurnNumber>(json!(0)).is_err());
    assert_eq!(
        serde_json::from_value::<TurnNumber>(json!(1)).unwrap(),
        TurnNumber::new(NonZeroU32::MIN)
    );
    assert_eq!(
        AttemptNumber::new(NonZeroU32::MIN).next(),
        AttemptNumber::new(NonZeroU32::new(2).unwrap())
    );
    assert_eq!(greatest.next(), greatest);
}

/// A card's first turn and first session are numbered 1, and the next of each is the number after it, which stays at the greatest number once it is reached.
///
/// Scenario: the first turn and the first session are asked, and the next after each, and after the turn and the session of the greatest number.
///
/// Expected behavior:
/// - the first turn and the first session are numbered 1, and the next after each is numbered 2;
/// - the next after the greatest is the greatest.
#[test]
fn a_first_turn_and_session_are_numbered_1_and_the_next_stops_at_the_greatest() {
    let two = NonZeroU32::new(2).unwrap();

    assert_eq!(TurnNumber::FIRST, TurnNumber::new(NonZeroU32::MIN));
    assert_eq!(SessionNumber::FIRST, SessionNumber::new(NonZeroU32::MIN));
    assert_eq!(TurnNumber::FIRST.next(), TurnNumber::new(two));
    assert_eq!(SessionNumber::FIRST.next(), SessionNumber::new(two));
    assert_eq!(
        TurnNumber::new(NonZeroU32::MAX).next(),
        TurnNumber::new(NonZeroU32::MAX)
    );
    assert_eq!(
        SessionNumber::new(NonZeroU32::MAX).next(),
        SessionNumber::new(NonZeroU32::MAX)
    );
}

/// A board's prefix is one or more capitals from A to Z.
///
/// Scenario: a prefix is read from capitals, from small letters, from a capital and a digit, from capitals with a dash, and from the empty text.
///
/// Expected behavior:
/// - the capitals are read as written;
/// - each other is refused with `bad_ref`, and its refusal says what a prefix is.
#[test]
fn a_prefix_is_capitals_alone() {
    assert_eq!(Prefix::try_from("FO".to_owned()).unwrap().as_str(), "FO");
    for text in ["fo", "F1", "F-O", ""] {
        let refusal = Prefix::try_from(text.to_owned()).unwrap_err();
        assert_eq!(refusal.code(), Code::BadRef, "{text}");
        assert_eq!(
            refusal.to_string(),
            "A board's prefix is one or more capitals from A to Z.",
            "{text}"
        );
    }
}

/// The keys that a card's key is read from: a prefix of one capital and of several, the greatest number of a card, and a number of several digits.
const KEYS: &[&str] = &["FO-12", "A-1", "FO-4294967295", "ABC-1000"];

/// The texts that are no card's key: small letters, no dash, no prefix, no number, a number of 0, a zero before a number, a sign, two dashes, a space, a digit in the prefix, more after the number, white space before the key, and a space or a line feed after it.
const NO_KEYS: &[&str] = &[
    "fo-12", "FO12", "-12", "FO-", "FO-0", "FO-012", "FO-+12", "FO--12", "FO- 12", "F1-12",
    "FO-12a", " FO-12", "FO-12 ", "FO-12\n",
];

/// A card's key is its board's prefix, `-`, and its number from 1 with no zero before it, and nothing else, read from text and from JSON alike.
///
/// Scenario: a key is read from each of [`KEYS`] and [`NO_KEYS`], as text and as JSON; then from `FO-4294967296`, one past the greatest number of a card.
///
/// Expected behavior:
/// - each of [`KEYS`] is read, and written back as it was, in text and in JSON;
/// - each of [`NO_KEYS`] is refused with `bad_ref`, whose refusal names the text and says what a key is, and refused from JSON;
/// - the key past the greatest number is refused.
#[test]
fn a_cards_key_is_its_boards_prefix_and_its_number_from_one() {
    for &text in KEYS {
        let key: CardKey = text.parse().unwrap();
        assert_eq!(key.to_string(), text);
        assert_eq!(key.as_str(), text);
        assert_eq!(serde_json::to_value(&key).unwrap(), json!(text));
        assert_eq!(serde_json::from_value::<CardKey>(json!(text)).unwrap(), key);
    }
    for &text in NO_KEYS {
        let refusal = text.parse::<CardKey>().unwrap_err();
        assert_eq!(refusal.code(), Code::BadRef, "{text}");
        assert_eq!(
            refusal.to_string(),
            format!(
                "`{text}` is no card's key: a key is its board's prefix in capitals, `-`, and the card's number from 1, as `FO-12`."
            )
        );
        assert!(
            serde_json::from_value::<CardKey>(json!(text)).is_err(),
            "{text}"
        );
    }
    assert_eq!(
        "FO-4294967296".parse::<CardKey>().unwrap_err().code(),
        Code::BadRef
    );
}

/// A card's key gives its board's prefix and its card's number, as it was written.
///
/// Scenario: `FO-12`, `OPS-1` and `FO-4294967295`, the greatest number of a card, are read.
///
/// Expected behavior:
/// - each gives the prefix before its dash, and the number after it.
#[test]
fn a_cards_key_gives_its_prefix_and_its_number() {
    for (text, prefix, number) in [
        ("FO-12", "FO", 12),
        ("OPS-1", "OPS", 1),
        ("FO-4294967295", "FO", u32::MAX),
    ] {
        let key: CardKey = text.parse().unwrap();
        assert_eq!(key.prefix().as_str(), prefix, "{text}");
        assert_eq!(key.number(), NonZeroU32::new(number).unwrap(), "{text}");
    }
}

/// Two keys are equal where they are written the same, and by nothing less.
///
/// Scenario: `FO-3` is read twice, and `OPS-3` and `FO-4` once each; then all four are put into one set.
///
/// Expected behavior:
/// - the two readings of `FO-3` are equal, and `FO-3` equals neither a key of another prefix with its number nor a key of its prefix with another number;
/// - the set holds three keys.
#[test]
fn two_keys_are_equal_where_they_are_written_the_same() {
    let key = |text: &str| text.parse::<CardKey>().unwrap();

    assert_eq!(key("FO-3"), key("FO-3"));
    assert_ne!(key("FO-3"), key("OPS-3"));
    assert_ne!(key("FO-3"), key("FO-4"));
    let keys: HashSet<CardKey> = ["FO-3", "FO-3", "OPS-3", "FO-4"]
        .into_iter()
        .map(key)
        .collect();
    assert_eq!(keys.len(), 3);
}

/// The schema of a card's key admits each key that the program reads, and no text that it refuses, but a number past the greatest, which the schema does not bound.
///
/// Scenario: the schema of a key is written, and asked of each of [`KEYS`], each of [`NO_KEYS`], and a number that is no text.
///
/// Expected behavior:
/// - it admits each of [`KEYS`];
/// - it admits none of [`NO_KEYS`], and not the number.
#[test]
fn the_schema_of_a_cards_key_admits_the_keys_that_are_read() {
    let schema: Value = schemars::schema_for!(CardKey).into();

    for &text in KEYS {
        assert!(admits(&schema, &json!(text)), "{text}");
    }
    for &text in NO_KEYS {
        assert!(!admits(&schema, &json!(text)), "{text}");
    }
    assert!(!admits(&schema, &json!(12)));
}
