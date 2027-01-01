// SPDX-License-Identifier: Apache-2.0
//! The parameters of the contract whose values have a form: each against what the endpoints read, and what each list takes as the place where a page begins.

use firstorder_wire::board::{ActorId, Holder};
use firstorder_wire::endpoints::holder;
use firstorder_wire::flow::TurnNumber;
use serde_json::json;

use crate::contracts::{API, admits, schema};

/// A turn is named in a path by its number as the program writes it, which alone its endpoints take, and the contract admits that form alone.
///
/// Scenario: the numbers 1, 10 and 4294967295 of a turn are written as the program writes them, and given to the parameter's schema; and then texts that the program writes of no turn.
///
/// Expected behavior:
/// - each number is admitted;
/// - zero, a number with a zero or a sign before it, a fraction, an empty text and a word are not.
#[test]
fn a_turn_is_named_in_a_path_by_its_number_as_it_is_written() {
    let turn = schema(API)["components"]["parameters"]["turn"]["schema"].clone();

    for number in [1, 10, u32::MAX] {
        let written: TurnNumber = serde_json::from_value(json!(number)).unwrap();
        assert!(admits(&turn, &json!(written.to_string())), "{number}");
    }
    for other in ["0", "01", "+1", "1.0", "", " 1", "first"] {
        assert!(!admits(&turn, &json!(other)), "{other:?}");
    }
}

/// The contract admits a holder in every form in which the list of the cards reads one, and refuses what the list does.
///
/// Scenario: the two words, and a person's id in each form in which an id is read, each in small letters and in capitals where it has letters, are given to the schema of the parameter and to the reader; and then texts that name no holder.
///
/// Expected behavior:
/// - the program, no one, and the id with its hyphens, without them, in braces and as a URN are each read, and admitted;
/// - a word of another case, the word `person`, an empty text, an id that is a digit short or long, one in braces without its hyphens, one in parentheses and one with a hyphen out of its place are refused by both.
#[test]
fn a_holder_is_admitted_in_every_form_that_is_read() {
    let schema = schema(API)["components"]["parameters"]["of-holder"]["schema"].clone();
    let id = "6f9619ff-8b86-4011-b42d-00c04fc964ff";
    let simple = id.replace('-', "");
    let actor: ActorId = id.parse().unwrap();
    let person = Holder::Person { actor };

    let forms = [
        id.to_owned(),
        id.to_uppercase(),
        simple.clone(),
        simple.to_uppercase(),
        format!("{{{id}}}"),
        format!("urn:uuid:{id}"),
        format!("URN:UUID:{id}"),
    ];
    let words = [("program", Holder::Program), ("no_one", Holder::NoOne)];
    let read = forms.iter().map(|form| (form.as_str(), person));
    for (text, named) in words.into_iter().chain(read) {
        assert_eq!(holder(text), Some(named), "{text}");
        assert!(admits(&schema, &json!(text)), "{text}");
    }
    for text in [
        "Program".to_owned(),
        "person".to_owned(),
        String::new(),
        "f9619ff-8b86-4011-b42d-00c04fc964ff".to_owned(),
        format!("{id}0"),
        format!("{{{simple}}}"),
        format!("({id})"),
        "6f9619ff8-b86-4011-b42d-00c04fc964ff".to_owned(),
    ] {
        assert_eq!(holder(&text), None, "{text}");
        assert!(!admits(&schema, &json!(text)), "{text}");
    }
}

/// `after` names another thing in the feed than in each sort of list, and each says first what it is there, so that whoever reads one takes it for no other.
///
/// Scenario: the description of each parameter that goes by the name `after` is read, in the contract's order.
///
/// Expected behavior:
/// - in the feed it is a line's number; in a list of a collection's objects, an object's id; in a list of cards, a card, and in one of asks, an ask, each by the number of a line, and never by its id.
#[test]
fn each_list_says_what_after_names_in_it() {
    let api = schema(API);
    let parameters = api["components"]["parameters"].as_object().unwrap();

    let first: Vec<&str> = parameters
        .values()
        .filter(|parameter| parameter["name"] == "after")
        .map(|parameter| {
            let says = parameter["description"].as_str().unwrap();
            says.split(" The page begins").next().unwrap()
        })
        .collect();

    assert_eq!(
        first,
        [
            "In the feed, `after` is the number of a line, its `seq`.",
            "In a list of the objects of a collection, `after` is an object's id.",
            "In a list of cards, `after` is a card, by the number of the line that created it, and never by its id.",
            "In a list of asks, `after` is an ask, by the number of the line that put it, and never by its id.",
        ]
    );
}
