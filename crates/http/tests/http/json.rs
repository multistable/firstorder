// SPDX-License-Identifier: Apache-2.0
//! The one reader of a body of JSON: what it gives, and what it says of a body that does not read.

use std::collections::BTreeMap;

use axum::http::Uri;
use firstorder_http::{Asked, Stop, Why, json, misshapen};
use wire::Code;
use wire::endpoints::COMMAND_AT;

/// What the endpoint of these tests says to send.
const FIX: &str = "Send numbers by their names.";

/// Returns what the endpoint of these tests reads of `body`, numbers under 256 by their names, as it is asked by the command `edit`, and tells of one that does not read what `why` says.
fn read(body: &str, why: Why) -> Result<BTreeMap<String, u8>, Stop> {
    let uri = Uri::from_static("/v1/orgs/acme/cards/1/edit");
    json(
        &Asked::new("edit", COMMAND_AT, &uri),
        body.as_bytes(),
        why,
        FIX,
    )
}

/// A body is read as what its endpoint takes, and each way in which it is none is refused in one sentence, which names the command, with the endpoint's own fix.
///
/// Scenario: an endpoint that takes numbers under 256 by their names reads `{"size":7}`, `{"size"`, which breaks off, and `{"size":300}`, which is JSON and holds no such number; and tells what the reader says.
///
/// Expected behavior:
/// - the first gives the size 7;
/// - the second is refused `bad_request` as no JSON, and the third as what `edit` does not take, each with why and where.
#[test]
fn a_body_that_does_not_read_is_refused_in_the_sentence_of_its_fault() {
    let size = read(r#"{"size":7}"#, Why::Told);
    let broken = read(r#"{"size""#, Why::Told);
    let other = read(r#"{"size":300}"#, Why::Told);

    let refused = |message| Err(Stop::new(Code::BadRequest, message, FIX));
    assert_eq!(size, Ok(BTreeMap::from([("size".to_owned(), 7)])));
    assert_eq!(
        broken,
        refused(
            "The body of the `edit` is no JSON: EOF while parsing an object at line 1 column 7."
        )
    );
    assert_eq!(
        other,
        refused(
            "The body is not what `edit` takes: invalid value: integer `300`, expected u8 at line 1 column 11."
        )
    );
}

/// An endpoint whose body may hold a secret has nothing told of what the reader says, whichever way the body is wrong: where it breaks off would say how long the secret is, and a name in a field's place may be the secret itself.
///
/// Scenario: the same endpoint reads the same two bodies that are none of its own, and has why withheld.
///
/// Expected behavior:
/// - both are refused `bad_request` in one sentence, which says that it is not what `edit` takes and no more, with the endpoint's own fix.
#[test]
fn why_a_body_does_not_read_is_withheld_where_its_endpoint_says_so() {
    let bodies = [r#"{"size""#, r#"{"size":300}"#];

    let refused = bodies.map(|body| read(body, Why::Withheld));

    let said = Stop::new(
        Code::BadRequest,
        "The body is not what `edit` takes.",
        "Send numbers by their names.",
    );
    assert_eq!(refused, [Err(said.clone()), Err(said)]);
}

/// No refusal of a body holds what was sent in it that is somebody's to keep: a token, a command's key, the code of an invitation or words of a card, wherever in the body they stand but in a name's own place, and, where why is withheld, there too.
///
/// Scenario: a laptop's token, a command's key, an invitation's code, and words of a card that hold a quotation mark and a backslash, are each sent to an endpoint that takes numbers by their names: alone, as no JSON; as the whole body, a text; as the value of `size`; and, to one that has why withheld, as no JSON, as that value, and as the name of a value that is no number.
///
/// Expected behavior:
/// - each of the twenty-four is refused, and no refusal holds what was sent, or the words after the mark and the backslash;
/// - a text in a number's place is refused in the sentence that this test writes out, which says that a text was there and where.
#[test]
fn no_refusal_of_a_body_says_back_a_secret_or_words_that_it_holds() {
    let token = "fo_laptop_acme_abcdefghijklmnopqrstuvwxyz";
    let code = "an-invitation-abcdefghijklmnopqrstuvwxyz";
    let words = r#"Grace said "no" to C:\\rates"#;
    let sent = [token, "create-1", code, words];

    for (sent, held) in sent.into_iter().zip([token, "create-1", code, "rates"]) {
        let text = serde_json::to_string(sent).unwrap();
        let (value, name) = (format!(r#"{{"size":{text}}}"#), format!("{{{text}:[]}}"));
        let told = [sent, &text, &value].map(|body| read(body, Why::Told));
        let withheld = [sent, &value, &name].map(|body| read(body, Why::Withheld));

        for refused in told.into_iter().chain(withheld) {
            let refused = format!("{:?}", refused.unwrap_err());
            assert!(!refused.contains(sent), "{refused}");
            assert!(!refused.contains(held), "{refused}");
        }
    }

    let uri = Uri::from_static("/v1/orgs/acme/cards/1/edit");
    let asked = Asked::new("edit", COMMAND_AT, &uri);
    let why = r#"invalid type: string "a \"b\" c\\", expected u8 at line 1 column 20"#;
    let refused = misshapen(&asked, why, FIX);
    let said = r#"The body is not what `edit` takes: invalid type: string "…", expected u8 at line 1 column 20."#;
    assert_eq!(refused, Stop::new(Code::BadRequest, said, FIX));
}
