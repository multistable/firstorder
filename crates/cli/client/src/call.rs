// SPDX-License-Identifier: Apache-2.0
//! One call of the server, what answered it, and the transport that carries it.

use std::num::NonZeroU32;

use wire::access::TokenId;
use wire::board::{CardFilter, CardId, Command, CommandKey, Create, Seq};
use wire::flow::{
    AttemptRef, ClaimCall, EndCall, RegisterCall, ReportCall, RetireCall, ReturnCall, TurnNumber,
};
use wire::object::Id;
use wire::{Code, Refusal};

use crate::credentials::Server;

/// One call of the server: an endpoint, with what it carries. The caller's token is the transport's, never the call's.
#[derive(Clone, Copy)]
pub enum Call<'a> {
    /// Creates the card that `create` names, under `key`.
    Create {
        /// The card to create.
        create: &'a Create,
        /// The command's key.
        key: &'a CommandKey,
    },
    /// Sends `command`, any but `create`, to the card that `card` names, by its id or the card's key, under `key`, the command's key, expecting the card at the revision `expect`, where it is given.
    Send {
        /// The card, by its id or its key.
        card: &'a str,
        /// The command.
        command: &'a Command,
        /// The command's key.
        key: &'a CommandKey,
        /// The revision of the card that the caller expects, where it gives one: the server refuses the command `stale` where the card is at another.
        expect: Option<NonZeroU32>,
    },
    /// Reads the card that `card` names, by its id or its key: as its caller sees it, or, where a turn calls, what that turn is told of its own, which it names by its id.
    Read {
        /// The card, by its id or its key.
        card: &'a str,
    },
    /// Reads why the card waits that `card` names, by its id or its key.
    Why {
        /// The card, by its id or its key.
        card: &'a str,
    },
    /// Reads a page of the list of the open cards, with the counts beside it.
    List {
        /// What narrows the list.
        filter: &'a CardFilter,
        /// The card after which the page begins, by the number of the line that created it; the newest where it is absent.
        after: Option<Seq>,
        /// The most cards that the page holds.
        limit: usize,
    },
    /// Reads a page of the list of the asks that wait.
    Asks {
        /// The card whose asks alone are listed, whomever they wait for, by its id, which is all that the endpoint takes; those that wait for the caller, on every card, where it is absent.
        card: Option<CardId>,
        /// The ask after which the page begins, by the number of the line that put it; the one put first where it is absent.
        after: Option<Seq>,
        /// The most asks that the page holds.
        limit: usize,
    },
    /// Reads a page of the feed.
    Feed {
        /// The line after which the page begins, by its number; the log's first where it is absent.
        after: Option<Seq>,
        /// The card whose lines alone are read, by its id, which is all that the endpoint takes; every card's where it is absent.
        card: Option<CardId>,
    },
    /// Reads the policy in force, whole.
    Policy,
    /// Reads how the organisation stands.
    State,
    /// Asks whether the server is ready, which is no endpoint of an organisation's.
    Ready,
    /// Asks whom the server takes the caller for, by the token alone.
    Caller,
    /// Reads a page of the list of the repositories.
    Repositories {
        /// The repository after which the page begins, by its id; the first by its id where it is absent.
        after: Option<&'a Id>,
        /// The most repositories that the page holds.
        limit: usize,
    },
    /// Reads one repository.
    Repository {
        /// The repository.
        repository: &'a Id,
    },
    /// Reads a page of the list of the tokens that have not ended.
    Tokens {
        /// The token after which the page begins, by its id; the first by its id where it is absent.
        after: Option<TokenId>,
        /// The most tokens that the page holds.
        limit: usize,
    },
    /// Ends a token before its time.
    EndToken {
        /// The token, by its id.
        token: TokenId,
    },
    /// Makes the call `register` of `pool`, as one of its runners does.
    Register {
        /// The pool.
        pool: &'a Id,
        /// What the call says.
        call: &'a RegisterCall,
    },
    /// Makes the call `claim` of `pool`, as one of its runners does.
    Claim {
        /// The pool.
        pool: &'a Id,
        /// What the call says.
        call: &'a ClaimCall,
    },
    /// Makes the call `return` of `pool`, as one of its runners does.
    Return {
        /// The pool.
        pool: &'a Id,
        /// What the call says.
        call: &'a ReturnCall,
    },
    /// Makes the call `retire` of `pool`, as one of its runners does.
    Retire {
        /// The pool.
        pool: &'a Id,
        /// What the call says.
        call: &'a RetireCall,
    },
    /// Makes the `report` of an attempt of `card`'s turn `turn`, as what runs that attempt does. Which attempt it is, the caller's token says.
    Report {
        /// The card.
        card: CardId,
        /// The turn.
        turn: TurnNumber,
        /// What the call says.
        call: &'a ReportCall,
    },
    /// Makes the `end` of an attempt of `card`'s turn `turn`, as what ran that attempt does. Which attempt it is, the caller's token says.
    End {
        /// The card.
        card: CardId,
        /// The turn.
        turn: TurnNumber,
        /// What the call says.
        call: &'a EndCall,
    },
}

impl Call<'_> {
    /// Returns what to do about this call where nothing answered it, or where what answered stood for a server that did not: a read is read again, and asks for no key; a create or a send is sent again under the same key, which it names, so that the server answers it from its receipt and writes it once; a token is ended again, since one that has ended is answered as it stands; a call of a pool or of a turn is made again as it was, and has no key, since the server tells it by what it says.
    pub(crate) fn again(&self) -> String {
        match *self {
            Self::Read { card: _ } => "Read the card again once the server answers.".to_owned(),
            Self::Why { card: _ } => {
                "Ask again why the card waits once the server answers.".to_owned()
            }
            Self::List {
                filter: _,
                after: _,
                limit: _,
            } => "List the cards again once the server answers.".to_owned(),
            Self::Asks {
                card: _,
                after: _,
                limit: _,
            } => "List the asks again once the server answers.".to_owned(),
            Self::Feed { after: _, card: _ } => {
                "Read the feed again once the server answers.".to_owned()
            }
            Self::Policy => "Read the policy again once the server answers.".to_owned(),
            Self::State => {
                "Ask again how the organisation stands once the server answers.".to_owned()
            }
            Self::Ready => "Ask again once the server answers.".to_owned(),
            Self::Caller => "Ask again who you are once the server answers.".to_owned(),
            Self::Repositories { after: _, limit: _ } => {
                "List the repositories again once the server answers.".to_owned()
            }
            Self::Repository { repository: _ } => {
                "Read the repository again once the server answers.".to_owned()
            }
            Self::Tokens { after: _, limit: _ } => {
                "List the tokens again once the server answers.".to_owned()
            }
            Self::EndToken { token: _ } => {
                "End the token again once the server answers: one that has ended is answered as it stands, and where it was the one that you call by, the refusal `token_ended` says that it was ended."
                    .to_owned()
            }
            Self::Create { create: _, key }
            | Self::Send {
                card: _,
                command: _,
                key,
                expect: _,
            } => format!(
                "Send the command again under the same key, `{}`, once the server answers: it is then answered from its receipt, and written once.",
                key.as_str()
            ),
            Self::Register { pool: _, call: _ }
            | Self::Claim { pool: _, call: _ }
            | Self::Return { pool: _, call: _ }
            | Self::Retire { pool: _, call: _ }
            | Self::Report {
                card: _,
                turn: _,
                call: _,
            }
            | Self::End {
                card: _,
                turn: _,
                call: _,
            } => "Make the same call again once the server answers: nothing is kept of it twice."
                .to_owned(),
        }
    }
}

/// What to do about a refusal `bug`, a fault that the program met in itself, wherever the program words it: the client and the host alike.
pub const REPORT: &str = "Report the refusal, with the line that ran the program.";

/// The `reason` of the client's `away` where nothing took the call: the connection was refused, no way leads to the address, or its name was not found.
pub const NO_CONNECTION: &str = "no_connection";

/// The `reason` of the client's `away` where no answer came within the time that the call was given, whether or not anything took it.
pub const LATE: &str = "late";

/// Why a caller, the command line, a pool's runner or what runs a turn, did not get what it asked: a refusal and what to do about it, as the server wrote them, or as the client says them where the server wrote none.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Stop {
    /// The refusal.
    pub refusal: Box<Refusal>,
    /// What to do about it, as instructions; absent where the server that refused wrote none.
    pub fix: Option<String>,
}

impl Stop {
    /// Returns the refusal `code`, with its `message`, and `fix`, what to do about it, as the client says them: the one way that the client and the command line's stand-ins make a stop, beside [`of`](Self::of) and [`bug`](Self::bug). The command line's `Refused` is made the same way, of the same parts.
    #[must_use]
    pub fn new(code: Code, message: &str, fix: &str) -> Self {
        Self::of(Refusal::new(code, message), fix)
    }

    /// Returns `refusal`, as it was made, its details among it, with `fix`.
    #[must_use]
    pub fn of(refusal: Refusal, fix: &str) -> Self {
        Self {
            refusal: Box::new(refusal),
            fix: Some(fix.to_owned()),
        }
    }

    /// Returns the refusal `bug`, with its `message`, whose fix is [`REPORT`]: a fault that the client met in itself.
    #[must_use]
    pub fn bug(message: &str) -> Self {
        Self::new(Code::Bug, message, REPORT)
    }

    /// Returns whether the same call may pass if it is made again, unchanged: where the refusal says so, and where it is a `bug`, which says nothing of whether the program would fail so again. Any other, a person must mend.
    #[must_use]
    pub fn may_pass(&self) -> bool {
        self.refusal.retryable() || self.refusal.code() == Code::Bug
    }
}

/// What answered a call: its status, its body, and what the client says where that body is no envelope and, where the feed was read, no page of it either, which the transport alone can word, since it knows its door.
#[derive(Clone, PartialEq, Eq)]
pub struct Response {
    /// The status of the answer, which the client reads of readiness alone.
    pub status: u16,
    /// The body of the answer, as it came.
    pub body: Vec<u8>,
    /// What the client says where the body is neither: `away` where trying again may help, as where a gateway answered for the server, and `usage` where it cannot.
    pub unread: Stop,
}

/// What carries a call to the server, and brings back what answered it.
pub trait Transport {
    /// Carries `call` to the server once, and returns what answered it. It never tries a second time, and follows no answer elsewhere.
    ///
    /// # Errors
    ///
    /// Where nothing answered the call, `away`: no connection, as its `reason` says, [`NO_CONNECTION`]; no answer within its time, [`LATE`]; or a connection that failed otherwise or ended before an answer, which gives no reason. Where the call could not be made, as where no server is named, the refusal that says why.
    fn call(&self, call: &Call<'_>) -> Result<Response, Box<Stop>>;

    /// Returns the server that it calls. One that says none, as a test's that no command asks for it, refuses with `bug`.
    ///
    /// # Errors
    ///
    /// Where it calls none, as where no server is named, the refusal that says why, as each call of it is refused.
    fn server(&self) -> Result<&Server, Box<Stop>> {
        Err(Box::new(Stop::bug(
            "The transport does not say which server it calls.",
        )))
    }

    /// Returns the attempt whose token each call is made with, where a turn calls; none where anybody else does.
    fn attempt(&self) -> Option<AttemptRef> {
        None
    }
}
