// SPDX-License-Identifier: Apache-2.0
//! The endpoints of the cards: the path of each and where a router mounts it, their rows of the table, the headers that each reads, the name that a command's query may hold and the one reader of its value, and the most bytes of body that each reads.
//!
//! Each path begins `/v1/orgs/{org}`, where `{org}` is the id of the organisation whose cards they are, the one that the caller's credential names.

pub(super) mod listed;

use std::num::NonZeroU32;

use super::pages::number;
use super::table::{
    Address, Answers, Asks, Endpoint, Method, PEOPLE_AND_AUTOMATIONS, Query, Shape, Takes,
};
use crate::access::Permission;
use crate::board::Command;

/// The path of the endpoint that creates a card: `POST`, with the arguments of `create` as its body.
pub const CREATE: &str = "/v1/orgs/{org}/cards";

/// The path that the endpoints of a card's commands share, one for each command that is sent to a card, which is named by its id or its key: `POST`, with the command's name in the place of `{command}` and its arguments as its body. `create` is sent to [`CREATE`].
pub const COMMAND: &str = "/v1/orgs/{org}/cards/{card}/{command}";

/// The path of the endpoint that reads a card, named by its id or its key: `GET`, with no body.
pub const CARD: &str = "/v1/orgs/{org}/cards/{card}";

/// The path of the endpoint that says why a card waits, named as [`CARD`] names it: `GET`, with no body.
pub const WHY: &str = "/v1/orgs/{org}/cards/{card}/why";

/// Where a router mounts [`CREATE`].
pub const CREATE_AT: Address = Address {
    method: Method::Post,
    path: CREATE,
};

/// Where a router mounts [`COMMAND`]: the one address that the endpoints of every command but `create` share.
pub const COMMAND_AT: Address = Address {
    method: Method::Post,
    path: COMMAND,
};

/// Where a router mounts [`CARD`].
pub const CARD_AT: Address = Address {
    method: Method::Get,
    path: CARD,
};

/// Where a router mounts [`WHY`].
pub const WHY_AT: Address = Address {
    method: Method::Get,
    path: WHY,
};

/// The rows of the cards' endpoints: one for each command, in the order of the commands, and last the read of a card and why it waits.
pub(super) const CARDS: &[Endpoint] = &[
    Endpoint {
        address: CREATE_AT,
        query: &[],
        ..asking(
            "create",
            Permission::CardCreate,
            "Creates a new card. It asks `card.take` too where it takes the card, and for each tag that it names what adding that tag asks.",
        )
    },
    asking(
        "edit",
        Permission::CardEdit,
        "Changes a card's title, body, type or priority.",
    ),
    Endpoint {
        sent_by: Some(
            "An agent on an engineer's laptop that moves a closed card is refused, `person_only`, where anybody but that engineer closed it, or the program.",
        ),
        ..asking(
            "move",
            Permission::CardMove,
            "Moves a card to another role. A move that means another act, by anyone but a turn, asks that act's permission in place of `card.move`, as `permissions.json` says of it.",
        )
    },
    asking(
        "accept",
        Permission::CardAccept,
        "Accepts a card, so that its work may begin.",
    ),
    asking("decline", Permission::CardDecline, "Declines a card."),
    asking("close", Permission::CardClose, "Closes a card."),
    Endpoint {
        sent_by: Some(
            "An engineer sends it, whoever closed the card; an agent on their laptop is refused it, `person_only`, where anybody but that engineer closed it, or the program.",
        ),
        ..asking(
            "reopen",
            Permission::CardReopen,
            "Opens a closed card again.",
        )
    },
    asking(
        "split",
        Permission::CardSplit,
        "Splits a card's work among new cards. A paused card is refused `held`: it is split once it is resumed.",
    ),
    asking(
        "take",
        Permission::CardTake,
        "Takes a card, so that the program stops acting on it.",
    ),
    Endpoint {
        sent_by: Some(
            "An engineer sends it, whoever holds the card; an agent on their laptop is refused it, `person_only`, where anybody but that engineer does.",
        ),
        ..asking(
            "hand-back",
            Permission::CardTake,
            "Hands a card back to the program.",
        )
    },
    asking(
        "assign",
        Permission::CardAssign,
        "Gives a card an engineer.",
    ),
    asking(
        "set-owner",
        Permission::CardAssign,
        "Gives a card another owner.",
    ),
    asking("comment", Permission::CardComment, "Adds words to a card."),
    asking(
        "edit-comment",
        Permission::CardComment,
        "Writes a comment again.",
    ),
    asking(
        "withdraw-comment",
        Permission::CardComment,
        "Withdraws a comment.",
    ),
    asking(
        "pass",
        Permission::CardPass,
        "Passes an agent's held words on, by a comment of the caller's own. It sends them as they were held or changed, for whom the agent meant them where it does not say. The first that does settles the ask to pass them on.",
    ),
    asking(
        "note",
        Permission::CardNote,
        "Notes a step that an agent took, for people to see.",
    ),
    asking(
        "tag",
        Permission::CardTag,
        "Adds a tag to a card. A tag that the policy declares asks `card.tag_guarded` in place of `card.tag`, but of a caller whom its `set_by` names, who is no laptop. The tag `paused` asks `card.tag` of everyone, and is refused `reserved_tag` to every caller whom the check lets through: `pause` puts it on.",
    ),
    asking(
        "untag",
        Permission::CardTag,
        "Takes a tag away from a card. A tag in effect on the card, declared by the policy when it was added and declared now, asks `card.tag_guarded` in place of `card.tag`, but of a caller whom its `set_by` names, who is no laptop; and so does one that the policy declares and the card does not carry. The tag `paused` asks `card.tag` of everyone, and is refused `reserved_tag` to every caller whom the check lets through: `resume` takes it off.",
    ),
    Endpoint {
        sent_by: Some("An engineer sends it, or an agent on their laptop."),
        ..asking(
            "pause",
            Permission::CardPause,
            "Pauses a card, so that none of its turns runs until it is resumed. It puts the tag `paused` on the card, and stands beside each pause of somebody else's. It is refused `already_paused` while a pause of the same engineer's stands.",
        )
    },
    Endpoint {
        sent_by: Some(
            "An engineer sends it, whoever paused the card; an agent on their laptop is refused it, `person_only`, where anybody but that engineer paused it, alone or as well, or the program.",
        ),
        ..asking(
            "resume",
            Permission::CardPause,
            "Resumes a paused card, whose work goes on where it stood. It takes the tag `paused` off the card, and ends every pause of it.",
        )
    },
    asking(
        "link",
        Permission::CardLink,
        "Ties a card to a thing outside it, or to another card.",
    ),
    asking("unlink", Permission::CardLink, "Takes a link away."),
    asking(
        "attach",
        Permission::CardAttach,
        "Attaches a file to a card.",
    ),
    asking("ask", Permission::CardAsk, "Puts an ask to a person."),
    asking(
        "answer",
        Permission::CardAnswer,
        "Answers an ask. An answer that settles another sort of ask than a question asks that act's permission in place of `card.answer`.",
    ),
    asking("withdraw-ask", Permission::CardAsk, "Withdraws an ask."),
    sending(
        "confirm-shown",
        Asks::Connector,
        "Confirms that an ask reached its addressee.",
    ),
    asking(
        "check",
        Permission::CardCheck,
        "Sets the state of a check. The check `signoff` asks `card.signoff` in place of `card.check`.",
    ),
    asking("waive", Permission::CardWaive, "Waives a check."),
    asking(
        "proof",
        Permission::CardProof,
        "Gives a card's proof: what whoever gives it says ran on the card's change, one entry for each repository that it names.",
    ),
    Endpoint {
        sent_by: Some(
            "A build's turn sends it, of its own card and once its question before is settled, and nobody else.",
        ),
        ..asking(
            "consult",
            Permission::CardAsk,
            "Puts a build's question to an investigation of its own card. The investigation begins once the build's turn has ended.",
        )
    },
    Endpoint {
        sent_by: Some(
            "An investigation's turn sends it, of its own card and while a consult stands there, and nobody else.",
        ),
        ..asking(
            "handover",
            Permission::CardComment,
            "Answers the consult that stands on a card, by a comment. A build of the card goes on once the turn has ended and nothing holds the comment.",
        )
    },
    Endpoint {
        collection: "cards",
        act: "read",
        address: CARD_AT,
        answers_as: "card",
        asks: Asks::one(Permission::CardRead),
        opened_by: PEOPLE_AND_AUTOMATIONS,
        query: &[],
        takes: Takes::Nothing,
        answers: Answers::Envelope(Shape {
            contract: "card-view.json",
            definition: "Answered",
        }),
        says: "Reads a card.",
        sent_by: None,
    },
    Endpoint {
        collection: "cards",
        act: "why",
        address: WHY_AT,
        answers_as: "why",
        asks: Asks::one(Permission::CardRead),
        opened_by: PEOPLE_AND_AUTOMATIONS,
        query: &[],
        takes: Takes::Nothing,
        answers: Answers::Envelope(Shape {
            contract: "card-why.json",
            definition: "Answered",
        }),
        says: "Says why a card waits: what holds of it, whom it waits on, and since when; and, while an agent has the card, when it was last heard to run and what it says that it does.",
        sent_by: None,
    },
];

/// Returns the row of the endpoint that sends the command `act` to a card, and asks `permission`.
const fn asking(act: &'static str, permission: Permission, says: &'static str) -> Endpoint {
    sending(act, Asks::one(permission), says)
}

/// Returns the row of the endpoint that sends the command `act` to a card, whose arguments the commands' contract defines under the command's own name.
const fn sending(act: &'static str, asks: Asks, says: &'static str) -> Endpoint {
    Endpoint {
        collection: "cards",
        act,
        address: COMMAND_AT,
        answers_as: act,
        asks,
        opened_by: PEOPLE_AND_AUTOMATIONS,
        query: &[Query::Expect],
        takes: Takes::Command(Shape {
            contract: "commands.json",
            definition: act,
        }),
        answers: Answers::Envelope(Shape {
            contract: "committed.json",
            definition: "Answered",
        }),
        says,
        sent_by: None,
    }
}

/// The header that holds the caller's token, as `Bearer <token>`.
pub const TOKEN: &str = "authorization";

/// The header that holds a command's key.
pub const KEY: &str = "idempotency-key";

/// The one name that [`COMMAND`]'s query may hold: the revision of the card that the caller expects, as `?expect=<revision>`, a whole number from 1. A command sent with it is refused `stale` where the card is at another revision.
pub const EXPECT: &str = "expect";

/// Returns the revision that `text`, a value of [`EXPECT`] or of the command line's `--expect`, names: a whole number from 1, in decimal digits alone, so that neither a sign nor a space is read. None where it names none.
#[must_use]
pub fn revision(text: &str) -> Option<NonZeroU32> {
    number(text)
}

/// The most bytes of body that [`CREATE`] and [`COMMAND`] read: 256 KiB, more than the longest title and body that a command takes, written as JSON. A body past it is refused unread.
pub const LIMIT: usize = 256 * 1024;

/// Returns the name of each command that [`COMMAND`] takes, in the order of the commands: each but `create`, which [`CREATE`] takes.
#[must_use]
pub fn commands() -> Vec<&'static str> {
    Command::NAMES
        .iter()
        .copied()
        .filter(|name| *name != "create")
        .collect()
}

/// Returns the command named `name` with the arguments `args`, as the endpoint reads them: the command that the program knows by that name, with arguments that read as its own.
///
/// # Errors
///
/// The words that say why the arguments are not the command's: they are no JSON, or what of them its shape refuses.
pub fn read(name: &str, args: &[u8]) -> Result<Command, String> {
    let args: serde_json::Value =
        serde_json::from_slice(args).map_err(|error| format!("it is no JSON: {error}"))?;
    serde_json::from_value(serde_json::json!({ "command": name, "args": args }))
        .map_err(|error| error.to_string())
}
