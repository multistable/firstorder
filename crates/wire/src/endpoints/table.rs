// SPDX-License-Identifier: Apache-2.0
//! The table of the endpoints: one row for each that the program answers, for an organisation or to a forge that tells it something, which its path names, but for the one that tells a caller who they are; with its method, its path, what a caller needs to call it, which credentials open it, the word that its answer goes by, and the shapes that it reads and answers.
//!
//! What mounts an endpoint, judges who calls it, publishes it or calls it reads its row, and declares nothing of it again. Each collection states its rows in a file beside this one, as [`CARDS`] are the cards', and [`declared`] joins them. A row holds texts, permissions, credentials and the names of contracts, so that no row brings a part's code here.

use std::fmt::{self, Display, Formatter};

use super::access::caller::{self, CALLER_AT};
use super::access::tokens;
use super::cards::{CARDS, listed};
use super::deliveries::{self, DELIVERY_AT};
use super::pools::{self, runners};
use super::{asked, boards, feed, policy, repositories, settings, state, tags, turns};
use crate::access::Permission;

/// The rows of the table that stand written, by the collection that they are of; those of a turn's commands, which are worked out from the cards' own, come after them, as [`declared`] gives them. Who the caller is stands first, since a caller may ask it before they know anything else. The list of the cards stands before the rest of theirs, beside the create, the first of them, since the two share one path.
const TABLE: &[&[Endpoint]] = &[
    caller::ROWS,
    listed::ROWS,
    CARDS,
    asked::ROWS,
    feed::ROWS,
    settings::ROWS,
    boards::ROWS,
    tags::ROWS,
    repositories::ROWS,
    policy::ROWS,
    state::ROWS,
    tokens::ROWS,
    pools::ROWS,
    runners::ROWS,
    turns::ROWS,
    deliveries::ROWS,
];

/// Returns every endpoint of the table, each once, in the table's order.
pub fn declared() -> impl Iterator<Item = &'static Endpoint> {
    TABLE.iter().copied().flatten().chain(turns::sent())
}

/// One endpoint, as the table declares it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Endpoint {
    /// The collection that it is of, as its path says it: `caller`, `cards`, `asks`, `feed`, `settings`, `boards`, `tags`, `repositories`, `policy`, `state`, `tokens`, `pools`, `turns` or `deliveries`.
    pub collection: &'static str,
    /// What it does there: a command's name, `read`, `why`, `list`, `make`, `runner-` and the name of a call that a pool's runner (of a pool) makes, or, of a turn host's, `card`, `report`, `end` or the name of a command that its turn sends, `end` again of a token, or `receive`. No two rows of a collection have one act.
    pub act: &'static str,
    /// Where a router mounts it, which the endpoints of a card's commands share, and those of a turn's.
    pub address: Address,
    /// The word by which the envelope of its answer says what was asked, its `command`.
    pub answers_as: &'static str,
    /// What a caller needs to call it.
    pub asks: Asks,
    /// What opens it: each credential that it takes, and it refuses every other. Whoever reads a token that the program keeps holds its type to this list. A browser's sign-in and an attempt's token are each read by code of its own, which the tests that ask every endpoint hold to it. Empty where a signature opens it, as [`Asks::Signature`] says: such an endpoint reads no credential, whatever its request shows.
    pub opened_by: &'static [Credential],
    /// The names that its query may hold, each at most once.
    pub query: &'static [Query],
    /// What it takes beside its path and its query.
    pub takes: Takes,
    /// What it answers where it did what was asked. Where it did not, its answer is the definition [`REFUSED`] of the same contract.
    pub answers: Answers,
    /// What it does, in sentences that its contract publishes.
    pub says: &'static str,
    /// Who sends it, and who is refused it, where the permission does not say the whole of that: sentences that its contract publishes after [`says`](Self::says). None where the permission says all.
    pub sent_by: Option<&'static str>,
}

/// The name under which each contract that an endpoint answers by defines its answer where it did not do what was asked.
pub const REFUSED: &str = "Refused";

impl Endpoint {
    /// Returns its name, which no other endpoint has: its collection and its act, as `cards.edit`.
    #[must_use]
    pub fn name(&self) -> String {
        format!("{}.{}", self.collection, self.act)
    }

    /// Returns its path as a caller fills it: its address's, with its act in the place of `{command}`.
    #[must_use]
    pub fn path(&self) -> String {
        self.address.path.replace("{command}", self.act)
    }

    /// Returns whether its path names the organisation that it answers for, as `/v1/orgs/{org}`, to which the credential of each request is then held. Every row's does but two's: [`CALLER_AT`] answers for the organisation that the credential itself names, and no credential opens [`DELIVERY_AT`], which finds whose a delivery is by what the forge signed. Whoever walks the table by an organisation asks this of each row, and nothing else leaves a row out of such a walk. A test holds that no path says otherwise, so another row whose path names no organisation is written here too, by whoever has read what then holds its credential to one.
    #[must_use]
    pub fn names_its_organisation(&self) -> bool {
        self.address != CALLER_AT && self.address != DELIVERY_AT
    }
}

/// Where a router mounts an endpoint: a method and a path, whose parts in braces a caller fills. It is written `POST /v1/orgs/{org}/cards`, as a refusal names it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Address {
    /// The method.
    pub method: Method,
    /// The path.
    pub path: &'static str,
}

impl Address {
    /// Returns the row that the address is of: the first of them where several share it, as the commands to a card do, which one list of credentials opens, as a test holds. None where the table has no endpoint at the address.
    #[must_use]
    pub fn row(self) -> Option<&'static Endpoint> {
        declared().find(|endpoint| endpoint.address == self)
    }
}

impl Display for Address {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        let method = match self.method {
            Method::Get => "GET",
            Method::Post => "POST",
            Method::Put => "PUT",
            Method::Delete => "DELETE",
        };
        write!(formatter, "{method} {}", self.path)
    }
}

/// The method of an endpoint.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Method {
    /// `GET`: it reads, and changes nothing.
    Get,
    /// `POST`: it sends a command.
    Post,
    /// `PUT`: it writes the object that its path names.
    Put,
    /// `DELETE`: it ends what its path names.
    Delete,
}

/// What a caller needs to call an endpoint: each permission that it asks whatever its caller sends, or to be the one sort of caller that sends it, or, for who they are themselves, nothing but a credential that opens it. Each command is judged by it, and so is each write of an object, and each read but a caller's of themselves, the feed's line by line: access's page says what else judges who may act. By which credentials a caller may show who they are is said beside it, as [`Endpoint::opened_by`]; the one that a forge calls takes none.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Asks {
    /// Permissions, in the order in which they are asked. A caller that lacks one is refused by it, but where the row says that another is asked in its place, or that a person who lacks one is answered with what they may read. An endpoint that sends a command asks the one of the act that the command's name says. Where what a caller sends means another act, that act's permission is asked in its place, so that a caller may hold that one alone, and a create asks others beside it, as the row of each says.
    Permissions {
        /// The one that is asked first. It stands apart so that no row asks nothing by mistake.
        first: Permission,
        /// Those that are asked after it.
        also: &'static [Permission],
    },
    /// Nothing for what is the caller's own, and this permission for anything else. A caller who lacks it reaches what is their own alone, and is told the same of another's as of what is not there.
    OwnOr(Permission),
    /// No permission: a connector alone sends it, for the person whom it reached, or the platform.
    Connector,
    /// No permission: a pool's runner (of a pool) alone sends it, and shows the token of the pool that its path names.
    Pool,
    /// No permission that a token holds: a turn host alone sends it, and shows the token of the attempt that it runs, of the turn that its path names. A command that it sends is judged as the same command to a card is, by the permission that the card's row gives, and it is the kind (of session) of the turn that holds that one or not.
    Attempt,
    /// No permission: whoever calls asks of themselves alone, and is told nothing of anybody else.
    Themselves,
    /// No permission, and no credential opens it: a forge alone sends it, and signs it with the secret of the app that its path names. It is the one way in that nobody signs in to.
    Signature,
}

impl Asks {
    /// Returns what an endpoint asks that asks `permission` and no other.
    pub(super) const fn one(permission: Permission) -> Self {
        Self::Permissions {
            first: permission,
            also: &[],
        }
    }

    /// Returns the permissions that are asked, in the order in which they are, that of [`OwnOr`](Self::OwnOr) among them; none where who calls is known by something else.
    #[must_use]
    pub fn permissions(self) -> Vec<Permission> {
        match self {
            Self::Permissions { first, also } => {
                [first].into_iter().chain(also.iter().copied()).collect()
            }
            Self::OwnOr(permission) => vec![permission],
            Self::Connector | Self::Pool | Self::Attempt | Self::Themselves | Self::Signature => {
                Vec::new()
            }
        }
    }
}

/// What a request shows to say who calls: a token of one type, or the sign-in of a person's browser. A request shows one, and one that shows two is refused at each endpoint that one opens.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Credential {
    /// A laptop's token.
    Laptop,
    /// An automation's token.
    Automation,
    /// A pool's token; or, of a pool that is kept with an issuer, a token that this one signs for the pool's runner (of a pool).
    Pool,
    /// An attempt's token.
    Attempt,
    /// The sign-in (of a browser) of a person, by the cookie that their browser holds. A request by it is taken from a page of the program's own alone.
    SignIn,
}

/// The name of the cookie by which a browser shows its sign-in, at every address at which people's browsers reach the program but one machine's own. By its opening a browser keeps it for the host that gave it alone.
pub const SIGN_IN_COOKIE: &str = "__Host-firstorder";

/// What the name of that cookie is in place of it where the program listens at its own machine's address alone, as `up` does: this, and then the number of the port.
pub const SIGN_IN_COOKIE_HERE: &str = "firstorder-";

/// What opens an endpoint that a person calls, from their laptop or from a page, and an automation too.
pub(super) const PEOPLE_AND_AUTOMATIONS: &[Credential] = &[
    Credential::Laptop,
    Credential::Automation,
    Credential::SignIn,
];

/// A name that an endpoint's query may hold.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Query {
    /// [`EXPECT`](super::EXPECT): the revision of the card that the caller expects.
    Expect,
    /// [`AFTER`](super::AFTER): the line of the log after which a page of the feed begins.
    After,
    /// [`OF_CARD`](super::OF_CARD): the card whose lines alone a page of the feed holds.
    OfCard,
    /// [`PAGE_LIMIT`](super::PAGE_LIMIT): the most objects that a page of a collection holds.
    Limit,
    /// [`AFTER`](super::AFTER): the id after which a page of a collection begins.
    AfterId,
    /// [`AFTER`](super::AFTER): the card after which a page of a list of cards begins, by the number of the line that created it.
    AfterCard,
    /// [`OF_BOARD`](super::OF_BOARD): the board whose cards alone a list holds.
    OfBoard,
    /// [`OF_ROLE`](super::OF_ROLE): the role whose columns' cards alone a page of a list holds.
    OfRole,
    /// [`OF_OWNER`](super::OF_OWNER): the person whose cards alone, by their owner, a list holds.
    OfOwner,
    /// [`OF_HOLDER`](super::OF_HOLDER): the holder whose cards alone a list holds.
    OfHolder,
    /// [`OF_TAG`](super::OF_TAG): the tag whose cards alone a list holds.
    OfTag,
    /// [`OF_TYPE`](super::OF_TYPE): the type whose cards alone a list holds.
    OfType,
    /// [`OF_CARD`](super::OF_CARD): the card whose asks alone, whomever they wait for, a list of asks holds.
    AsksOfCard,
    /// [`AFTER`](super::AFTER): the ask after which a page of a list of asks begins, by the number of the line that put it.
    AfterAsk,
}

/// What an endpoint takes beside its path and its query.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Takes {
    /// Nothing.
    Nothing,
    /// A command: its arguments as the body, of [`LIMIT`](super::LIMIT) bytes at most, and its key in the header [`KEY`](super::KEY).
    Command(Shape),
    /// A call of a pool's runner (of a pool), or what a turn host says: its body, of [`LIMIT`](super::LIMIT) bytes at most, with no key, since a call made again is told apart by what it says.
    Call(Shape),
    /// The making of the object that its path names: its body, of [`LIMIT`](super::LIMIT) bytes at most, and [`ABSENT`] in the header [`IF_NONE_MATCH`]; with no key, since the object's id tells whether it was made, and with no query, any name of which is refused.
    Make(Shape),
    /// A delivery of a forge: its body, of [`DELIVERY_LIMIT`](super::DELIVERY_LIMIT) bytes at most, in the forge's own form, so that no contract of the program's states its shape. The forge says in headers of its own which delivery it is, of what event, and how it signed it.
    Delivery,
}

/// The header by which a request says that it makes an object, and replaces none.
pub const IF_NONE_MATCH: &str = "if-none-match";

/// The one value of [`IF_NONE_MATCH`] that an endpoint takes: that there is no object of the id that the path names.
pub const ABSENT: &str = "*";

/// What an endpoint answers. Its refusal is the envelope's, one object of JSON, whichever its result is, and the contract publishes it as [`REFUSED`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Answers {
    /// The envelope of a result, one object of JSON, of this shape.
    Envelope(Shape),
    /// Lines, each one object of JSON, of [`LINES`]: each is of this shape.
    Lines(Shape),
}

impl Answers {
    /// Returns the contract that the answer is read by, as a file of `contracts/`.
    #[must_use]
    pub const fn contract(self) -> &'static str {
        match self {
            Self::Envelope(shape) | Self::Lines(shape) => shape.contract,
        }
    }
}

/// The media type of an answer that is lines: one object of JSON a line, each ended by a line feed.
pub const LINES: &str = "application/x-ndjson";

/// A shape that a contract publishes under a name.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Shape {
    /// The contract, as a file of `contracts/`.
    pub contract: &'static str,
    /// The name of its definition there.
    pub definition: &'static str,
}
