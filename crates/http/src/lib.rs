// SPDX-License-Identifier: Apache-2.0
//! How a request over HTTP is read and its answer written, the same for every endpoint, whichever context's `api` it stands in. It holds the form alone: it names no context, asks no store and judges no permission.
//!
//! Each endpoint reads a request in one order, and the first step that the request breaks refuses it:
//!
//! 1. its path, whose parts are each text once its percent-encoding is read: [`unread`] answers one whose parts are not;
//! 2. the one credential that it shows, which [`shown`] returns, a token or a browser's sign-in, by its text: of a browser's, that the request comes from a page of the program's own; that the credential is one of ours, of a type that the endpoint takes, as [`Asked::opened_by`] gives them from the endpoint's row of the table; and then that it is of the organisation that the path names, but at the one endpoint that takes a credential and whose path names none, which answers for the credential's own;
//! 3. a part of its path that decides whether the credential opens the endpoint, as the id of a pool does, which the making of that pool reads here too, and as the card and the turn of a turn host's request do;
//! 4. whose the credential is, or, of a token that nothing keeps, whether it has ended, which is the first thing that a store is asked: where it did not say, a context whose caller is told what to send again refuses in its own words, and [`not_looked_up`] is the refusal of a context that has none of its own there;
//! 5. what the request asks: that it makes an object, by [`makes`], and what its query holds, by [`query`], which takes each name that the endpoint reads, a [`Named`], once at the most, and no other, and, of a read that lists a collection, by [`listed`]; of a command, its name, its key and the revision that it expects;
//! 6. its body, by [`body`], which refuses unread one that states a length past the endpoint's own limit, and reads any other up to that limit, as its bytes came, for [`BODY_SECONDS`] at most, so that what opened the request is never held open by a body that does not come; and then as what the endpoint takes, by [`json`], which says in one sentence each that a body is no JSON and that it is none of that endpoint's, as [`misshapen`] does for a context that reads the value further itself, and holds no text that was sent where none is taken; an endpoint whose body may hold a secret has it withhold, by [`Why`], whatever else the reader says.
//!
//! A command is read through the last two by [`command`], at each address whose path names one, and by [`creation`] at the one that makes a card.
//!
//! Then the context does what is asked. A part of the path that names a thing of the organisation's, as a card or a tag, where it does not decide whether the credential opens the endpoint, is no step of these: the use case reads it, after the body, beside what the store holds, so that its refusal comes last. The steps that no function here names are the context's own, and each `api` takes them in their place in this order. So nothing of a body is read, or asked for, of a caller whom the endpoint does not know, and such a caller learns nothing of what the organisation has.
//!
//! One endpoint of the table reads its body before its caller is known, since what shows who called is the signature of that body: the one that the forge sends its deliveries to, which landing's `api` serves in an order of its own, with bounds of its own on what a caller has it hold, the longest that it holds one among them. No credential opens it, and it reads none: what is said here of a credential, and of a cookie, is said of every other.
//!
//! Every other endpoint is mounted by [`endpoint`], which finds its row of the table by its address and mounts none that has no row, and that one by its own `api`, since its bounds wrap the handler. An address that is no endpoint of the table, as those of signing in are, is mounted by [`address_as`], which is told the word of its answers. The work of each ends in one of two ways, as its context chooses. Under [`whole`] it runs to its end though its caller goes, which is right where the same request sent again must be answered as the first was kept, or where a failure must be logged whoever is still there to be told. Under [`ended`] it ends with its caller, which is right where the caller's going may give the work up, as that of a call that waits.
//!
//! [`shown`] is the one place that reads who calls from a request's headers, as one of the closed set [`Shown`], and refuses a request that shows two credentials: no endpoint reads a header for it, and each is told by whoever mounts it at which address browsers reach the program, if any do, and with it which cookie signs one in there, so that no name of one stands anywhere that an endpoint could read past it. [`Cookie`] is the one that reads and writes a cookie of a person's browser, a sign-in's by the name that stands with the table of the endpoints, with the judgement of where such a request comes from, [`from_our_page`], beside it, which a [`Browser`] asks of its request before it gives what it holds. And [`whose`] says whose such a request is, for every endpoint that a person calls from a page or with a token: how each of the two is looked up is its context's to give, and what a person does whose browser is signed in as nobody there, or shows nothing, is said once, here. Where people sign in and out asks the two itself, since what it reads is no credential of a caller's. The query of an address that another program wrote, as an issuer writes that of a return, is read by [`query_among`].
//!
//! An answer is the envelope that every command answers, or lines, for a page of the feed. A refusal is a [`Stop`], whole with its fix, and is answered with the HTTP status of its class. A failure that an `api` is handed as one is refused by [`failed`]: `busy`, in the words of the endpoint that met it, where the same request may pass, and [`bug`] where it may not. Access, which sorts its failures by more sides than these two, and the board, which words them in its use cases, give [`bug`] for what may not pass. [`judged`] answers what a use case refused with what the context says to do about its code, and takes an exhaustive match wherever it is called, so that a code that is added is placed by somebody. A path or a method that no endpoint holds is answered by [`nowhere`], and [`addresses`] makes the sentence of which there are from the table's rows, there and wherever an `api` names more than one. An endpoint's answer to a request that shows a cookie is never stored, as [`unstored`] says, which [`endpoint`] sees to.
//!
//! A request that the program failed is answered as a [`bug`], by the failure's code and never by its sentence, and [`refused`] writes the one log line of it, at `error`: the organisation, the endpoint and the code. No other line is written here, and no line holds a header's value, a word of a body, or a text of the path but the id of an organisation, at any level.

mod answer;
mod browser;
mod command;
mod credential;
mod json;
mod mount;
mod read;
#[cfg(feature = "testing")]
pub mod testing;

pub use answer::{
    AGAIN, Asked, BAD_REQUEST, ELSEWHERE, EMPTY_WORDS, Failed, NOT_SIGNED_IN, REPORT, Stop,
    TOKEN_ENDED, addresses, answered, bug, failed, judged, lines, not_looked_up, nowhere, refused,
    unread, unstored,
};
pub use browser::{Cookie, PublicAddress, from_our_page};
pub use command::{BAD_KEY, CommandSent, command, creation};
pub use credential::{Browser, Shown, shown, whose};
pub use json::{Why, json, misshapen};
pub use mount::{address_as, ended, endpoint, whole};
pub use read::{BODY_SECONDS, Named, body, decoded, filter, listed, makes, query, query_among};
