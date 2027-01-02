// SPDX-License-Identifier: Apache-2.0
//! The board's use cases: a command committed under its key, and what a context above does inside a unit of the board's store that it opened.
//!
//! [`commit`] takes who sends a command, a [`Sender`], and what they sent, a [`Sent`]: the command, its card as they name it, an [`Addressed`], its key and the revision of the card that they expect. It answers what it committed, or its refusal, the same each time that the key is given again with the same command, and it is the one way in for a command that a caller sends: access's check judges each one inside its unit, before the board does, but a connector's word that an ask was shown, which asks no permission; and before that, before the store is asked anything, a command that holds a credential is refused, whoever sends it. [`leaks`] says whether a text holds one, for a context above that keeps a text of an agent's in no command. [`act`] is what the platform does, over a unit that a context above opened, with no key and no check: the platform's own commands enter there, as do what it found of a card's pulls, the lines of a card's turn, each a [`TurnLine`], and the line of an effect that keeps failing; it hands back the card as its lines left it, [`Acted`], for the next act on the card in that unit. [`tell_of_organisation`] appends in such a unit a line about the organisation, an [`OrganisationLine`], which names no card, as its caller's act, and answers its number. The calls of the store that such a context makes besides, [`begin`], [`finish`], [`lock`], [`lock_if_free`], which waits for no other unit and answers a [`Locking`], [`now`], [`lines`] and [`turn_begun`], and the inbox's three, [`keep_arrivals`], [`next_arrival`] and [`take_arrival`], pass to the board's store, whose unit another context's store shares by a bound on the types: its store's unit is the board's [`Store::Unit`]. Its reads outside any unit, [`read_card`], [`follow`] and [`replay`], pass to it too, so that a door reaches them without naming the port, and [`card`] finds a card by its key and [`linked`] the cards that hold a link to an address. [`first_broken`] reads an organisation's whole log and holds each line to its chain, and the log's head to the last, for a replay to say whether the log is as it was written. [`heads`] passes to the store's cell's side, [`Cell`], which is bound to no organisation, and answers the head of every organisation's log, so that a context above finds the logs that moved in one read; and [`newest_arrivals`] the newest number of every organisation's inbox, so that it finds the inboxes that moved in another.
//!
//! [`first_token`] keeps the first token whole in one unit of the board's store, asking access's use case inside it, and answers what became of it, or [`Unkept`]. [`platform`] keeps the platform's actor so, in a unit of its own, asking access's store inside it, and answers the actor that access keeps; and [`agent`] the actor of the agents of one kind (of session), alike. [`make_organisation`] makes an organisation, as [`Making`] says it, with its log, its policy and, where its maker gives one, its first admin's first token, in a unit that its caller began and finishes, asking access's use cases inside it, and answers what became of it, [`MadeWhole`]. [`BrowserParts`] is the two stores of an organisation as signing in from a browser writes in them: each call of access's `Browsers` is one whole unit of the board's store, in which access's use case writes, and the line that a member's first sign-in is owed is appended in the unit that keeps it. [`end_token`] ends a token by its id before its time, asking access's use case of that name, and appends the line that says so, in one such unit; and [`TokenParts`] is those two stores as access's endpoints of the tokens ask that end of them, and the list of the tokens. [`keep_consent`] keeps a consent of access's with the arrival that tells the engine of it, both or neither; and [`append_bound`] appends the line of an installation that one bound, in the unit that binds it. [`PolicyNames`] is what the policy in force calls an organisation and one of its people, for access to tell a caller who asks who they are.
//!
//! [`keep_policy_files`] keeps a folder's policy files as the next policy, where they differ from the last kept. [`Judging`] is the policy that judges a command, its people by their ids, and [`judging`] reads the one in force for each request, with each person by the actor that access keeps for them; [`read_judging`] reads it so for a caller that answers the store's failure, not a refusal, as the engine does. [`still_in_force`] says whether a policy read so is still the last kept in a unit, which a caller asks of the unit that it acts in, as [`commit`] does, so that a policy kept between the read and the unit is the one that judges what the unit writes, and the earlier judges nothing. [`token_at`] holds the token that a request shows, a laptop's or an automation's, to the organisation that its address names, before any store is asked, [`bearer`] reads whose token it is, [`SignedIn`], and [`person_at_a_page`] whom a browser is signed in as, each before the board is touched, and [`caller`] is who that is under that policy; a store that fails either answers in the words of what the request does, [`Doing`]. [`card_addressed`] finds by its id or its key the card that a command is sent to, which [`commit`] takes whether a card has the key or not, [`acted_on`] says which card a command acts on where its sender works on one, as a turn does, and [`view`] is what a door answers of the card that is named so, to whoever access's check lets read it, as [`opened`] opens the card to them, with its lines, in a unit that reads one moment, an [`Opened`], for a context above too that tells something else of the card, and that asks by [`shown_doing`] whether the reader is shown what a turn that runs on it does, as [`Words`] says; [`turn_card`] is what a turn is told of its own card, that view with whom it names and the number of its last line; [`read_object`] is what a door answers of one object of an organisation's configuration, its settings or a tag, to whoever that check lets read it, and [`list_objects`] of a page of a collection, the one that a [`PageAsked`] names, each collection being what its spec says of it as [`Collected`]; [`whole_policy`] is what it answers of the policy in force, its number and its files as they were written, to whoever that check gives each permission that such a read asks; [`etag`] is an object's, which a context above works out for its own objects too; [`write_settings`] judges and keeps a write of the settings, a [`SentWrite`], or keeps nothing of it, as its [`Then`] says; [`unpermitted`] is the refusal of whoever may not act on what is no card and no board, for a context above that asks access's check of such an act; [`list_cards`] is a page of the open cards that a [`CardsAsked`] names, of those that its reader reads, with the count of each column beside it; [`list_asks`] is a page, which an [`AsksAsked`] names, of the asks that wait for their reader, or of a card's; and [`feed`] is a page of the log's lines, each as its reader may see it. A door reaches access's store through [`access`], since it reaches no other context. The card is the domain's fold of its lines, [`Card`], whose role, holder, decision, links and tags a context above reads, with [`gate`] and [`in_effect`]; [`platform_moves_open`] gives the platform's moves that the board would make of a card now, each whole.

mod act;
mod caller;
mod commit;
mod failed;
mod first_token;
mod in_force;
mod judging;
mod lookups;
mod named;
mod objects;
mod platform;
mod policy;
mod unit;
mod view;

/// Access's store, as a door hands it to [`bearer`], [`person_at_a_page`], [`judging`] and [`commit`]: its port, the part of it that reads a member's grants in a unit, the part that keeps a browser's sign-in, and its failure; the token that [`token_at`] returns; and the sign-in that a browser shows, by its secret, as access's `sign_in_at` holds it to the organisation that a request's address names, or why the browser is signed in as nobody there; why a request has no bearer; and the part of the store that ends a token, with what [`end_token`] answers. The files of [`make_organisation`], of [`BrowserParts`], of [`keep_consent`], and of [`end_token`] and [`TokenParts`] stand in `src/access/`, since this folder holds as many files as a folder may.
pub mod access {
    pub(crate) mod caller;
    pub(crate) mod installation;
    pub(crate) mod organisation;
    pub(crate) mod sign_in;
    pub(crate) mod tokens;

    pub use access_application::{
        Ended, Failure, Grants, NoBearer, NoSignIn, NotEnded, SignInSecret, SignIns, Store, Token,
        Tokens, sign_in_at,
    };
}

pub use access::caller::PolicyNames;
pub use access::installation::{append_bound, keep_consent};
pub use access::organisation::{MadeWhole, Making, make_organisation};
pub use access::sign_in::BrowserParts;
pub use access::tokens::{TokenParts, end_token};
/// Who a request is known to come from: access's type, which [`caller`] takes.
pub use access_application::SignedIn;
pub use act::permitted::unpermitted;
pub use act::{Act, Acted, OrganisationLine, TurnLine, act, tell_of_organisation};
pub use board_domain::chain::{Broken, How};
pub use board_domain::{
    Acceptance, Card, Decision, Declared, Engineer, Gate, MayRead, Presence, etag, in_effect,
    platform_moves_open,
};
pub use board_ports::{
    Arrival, ArrivalKind, ArrivalNumber, Busy, Cell, Failure, Fed, Followed, Inbox, KeptArrival,
    Locking, Read, Replay, Store, TraceContext, Unread, UnreadLine,
};
pub use caller::{bearer, caller, person_at_a_page, token_at};
pub use commit::{Addressed, Sender, Sent, commit, leaks};
pub use failed::Doing;
pub use first_token::{Unkept, first_token};
pub use in_force::{access_failed, judging, read_judging, still_in_force};
pub use judging::{Judging, gate};
pub use lookups::chain::first_broken;
pub use lookups::{card, linked};
pub use named::acted_on;
pub use objects::{
    Collected, On, PageAsked, SentWrite, Then, list_objects, read_object, write_settings,
};
pub use platform::{agent, platform};
pub use policy::{keep_policy_files, whole_policy};
pub use unit::{
    begin, finish, follow, heads, keep_arrivals, lines, lock, lock_if_free, newest_arrivals,
    next_arrival, now, read_card, replay, take_arrival, turn_begun,
};
pub use view::{
    AsksAsked, CardsAsked, Opened, Words, card_addressed, feed, list_asks, list_cards, opened,
    shown_doing, turn_card, view,
};
