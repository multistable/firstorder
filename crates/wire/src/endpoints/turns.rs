// SPDX-License-Identifier: Apache-2.0
//! The endpoints by which the turn host of an attempt reads the card that its turn works on, sends the board's commands for the turn, reports how the turn goes and says how it ended: where a router mounts each, and their rows of the table.
//!
//! In each path `{org}` is the id of an organisation, `{card}` the id of a card of its own, and `{turn}` the number of a turn of that card: a card's key names it in no path of a turn host's.

use std::sync::LazyLock;

use super::cards::CARDS;
use super::table::{Address, Answers, Asks, Credential, Endpoint, Method, Shape, Takes};
use crate::access::Kind;

/// The contract that publishes what a turn host says, and what it is answered.
const CONTRACT: &str = "turn-host.json";

/// Where a router mounts `card`, by which a turn host reads the card that the turn of its attempt works on.
pub const TURN_CARD_AT: Address = Address {
    method: Method::Get,
    path: "/v1/orgs/{org}/turns/{card}/{turn}/card",
};

/// Where a router mounts the board's commands as a turn sends them, one for each command that the board has, `create` too: `POST`, with the command's name in the place of `{command}`, its arguments as its body and its key in the header [`KEY`](super::KEY), as [`COMMAND`](super::COMMAND) takes them. The card that a command acts on is the path's, or, of `create`, the one that its arguments make.
pub const TURN_COMMAND_AT: Address = Address {
    method: Method::Post,
    path: "/v1/orgs/{org}/turns/{card}/{turn}/commands/{command}",
};

/// Where a router mounts `report`, by which a turn host says how its turn goes, and learns whether it goes on.
pub const REPORT_AT: Address = Address {
    method: Method::Post,
    path: "/v1/orgs/{org}/turns/{card}/{turn}/report",
};

/// Where a router mounts `end`, by which a turn host says how the attempt that it ran has ended.
pub const END_AT: Address = Address {
    method: Method::Post,
    path: "/v1/orgs/{org}/turns/{card}/{turn}/end",
};

/// What opens an endpoint of a turn host: the token of the attempt that it runs, and no other.
const AN_ATTEMPT: &[Credential] = &[Credential::Attempt];

/// What the row of a command says of who sends it where a turn is always refused it, as [`ever_a_turns`] finds.
const NEVER_A_TURNS: &str =
    "A turn is always refused it: no kind of session declares that its turns may send it.";

/// What the row of `consult` says of who sends it. Both kinds (of session) declare the permission that it asks, by which each puts an ask, so the permission does not say it.
const A_BUILDS_ALONE: &str =
    "A build's turn alone sends it: an investigation's is refused it each time, `not_yours`.";

/// What the row of `handover` says of who sends it. Both kinds (of session) declare the permission that it asks, by which each comments, so the permission does not say it.
const AN_INVESTIGATIONS_ALONE: &str =
    "An investigation's turn alone sends it: a build's is refused it each time, `not_yours`.";

/// Returns what the row of the command `act`, whose row among the cards' asks `asks`, says of who sends it: that a turn is always refused it, where no kind (of session) declares it; that a build's turn alone sends it, of a consult; that an investigation's alone does, of a hand-over; and else nothing, since the permission says it.
fn who_sends(act: &str, asks: Asks) -> Option<&'static str> {
    if ever_a_turns(asks) {
        match act {
            "consult" => Some(A_BUILDS_ALONE),
            "handover" => Some(AN_INVESTIGATIONS_ALONE),
            _ => None,
        }
    } else {
        Some(NEVER_A_TURNS)
    }
}

/// Returns whether a turn of some kind (of session) may send the command whose row among the cards' asks `asks`: where that is a permission, whether a kind declares it, as the one table of what each declares says; and never where a connector alone sends it. Whether one turn may is judged when it sends it, as a person's command is.
fn ever_a_turns(asks: Asks) -> bool {
    match asks {
        Asks::Permissions { first: _, also: _ } => Kind::ALL.into_iter().any(|kind| {
            let declared = kind.declares();
            let asked = asks.permissions();
            asked.iter().all(|permission| declared.contains(permission))
        }),
        Asks::OwnOr(_)
        | Asks::Connector
        | Asks::Pool
        | Asks::Attempt
        | Asks::Themselves
        | Asks::Signature => false,
    }
}

/// The rows of the commands that a turn sends: one for each command that the cards' rows hold, in their order, which takes and answers what that one does, so that a command that is added is a turn's to send too. Each says who sends it in words of a turn's, as [`who_sends`] gives them.
static SENT: LazyLock<Vec<Endpoint>> = LazyLock::new(|| {
    let of_a_card = CARDS.iter().copied();
    let commands = of_a_card.filter(|row| match row.takes {
        Takes::Command(_) => true,
        Takes::Nothing | Takes::Call(_) | Takes::Make(_) | Takes::Delivery => false,
    });
    commands
        .map(|row| Endpoint {
            collection: "turns",
            address: TURN_COMMAND_AT,
            asks: Asks::Attempt,
            opened_by: AN_ATTEMPT,
            sent_by: who_sends(row.act, row.asks),
            ..row
        })
        .collect()
});

/// Returns the rows of the commands that a turn sends.
pub(super) fn sent() -> &'static [Endpoint] {
    &SENT
}

/// The rows of a turn host's endpoints but those of a command, in the order in which it first asks them.
pub(super) const ROWS: &[Endpoint] = &[
    asked(
        "card",
        TURN_CARD_AT,
        Takes::Nothing,
        "CardAnswered",
        "Answers the card that the turn works on, as the turn may read it, with the people whom it names and the number of its last line, as often as it is asked while the attempt whose token the request shows is live. Private words for somebody else are left out. Every text is told without the characters that hide text, by the one list that the crate `hidden-text` holds: a character that shows nothing and is not on it is told as it stands. The title, the body, a comment, a consult's question and an ask, with what settled it, each stand beside a mark where the text held some as it was given; any other text has no mark. It keeps nothing. It is refused `not_live` once the program asked the attempt to go, or holds that its claim lapsed, or that it is gone.",
    ),
    asked(
        "report",
        REPORT_AT,
        taken("ReportCall"),
        "ReportAnswered",
        "Keeps what the turn does now, but words that hold a credential, and what the attempt whose token the request shows has spent so far, and that the attempt was heard to run, the first time. It answers whether the attempt is to stop, and does so too once the attempt is not live, where another endpoint refuses. While the attempt goes on, it gives a token anew once less than half of the life of the one that is shown is left. A spend that is less than an earlier report's leaves that one as it was.",
    ),
    asked(
        "end",
        END_AT,
        taken("EndCall"),
        "EndAnswered",
        "Says how the attempt whose token the request shows has ended, with what it spent, once nothing of it runs. It is taken once the attempt is not live too. Sent again it is answered the same, and nothing more is kept.",
    ),
];

/// Returns what an endpoint takes whose body is the definition `definition` of the turn hosts' contract.
const fn taken(definition: &'static str) -> Takes {
    Takes::Call(Shape {
        contract: CONTRACT,
        definition,
    })
}

/// Returns the row of the act `act` at `address`, which `takes` its body, `says` what it does, and answers the definition `answered` of the turn hosts' contract.
const fn asked(
    act: &'static str,
    address: Address,
    takes: Takes,
    answered: &'static str,
    says: &'static str,
) -> Endpoint {
    Endpoint {
        collection: "turns",
        act,
        address,
        answers_as: act,
        asks: Asks::Attempt,
        opened_by: AN_ATTEMPT,
        query: &[],
        takes,
        answers: Answers::Envelope(Shape {
            contract: CONTRACT,
            definition: answered,
        }),
        says,
        sent_by: None,
    }
}
