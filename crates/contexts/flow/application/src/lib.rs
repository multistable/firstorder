// SPDX-License-Identifier: Apache-2.0
//! The flow's use cases, over the board's store and the flow's: the flow's store writes in a unit of the board's store, which it names as its own unit, so that what the flow keeps is kept or lost with the board's lines.
//!
//! [`hold_lease`] renews the engine's own lease where it still stands, and claims one where the last ran out; [`renew_lease`] renews it alone; [`give_back_lease`] gives it back. [`organisations_followed`] reads in which organisations of the cell an engine has a place, and [`organisations_with_work`] which have a line or an arrival past it, or a card or an effect due. The five are of the whole cell, and every other of one organisation. [`make_unsigned_due`] looks, under a lease that the engine claimed, for the offers that no engine signed, and makes the card of each due. [`take_once`] takes the next arrival of the organisation's inbox: what a pool told of an attempt, with the lines that it owes the card's log; or a delivery that the forge sent, which brings forward the reading of the pulls of each card that holds a link, of whatever kind, to the pull that it names, and which it drops, by [`Dropped`], where it names none or does not read; or what tells of a consent that a member brought back, which then owes the binding of its installation (of the forge's app), an effect. [`keep_untaken`] keeps that a taking failed, and sets aside an arrival that keeps failing. [`follow_once`] follows the log once for the engine's lease: each line after the engine's place makes its card due at the unit's time, a line that pauses the organisation or resumes it the cards that this concerns, and the place moves past the last line read. [`cards_due`] reads the cards that are due by the store's time. [`advance`] takes the one step that the flow decides of a card that is due, where nothing holds it back, a turn's offer, stop and end among them, and keeps when the card is next due, and whether it owes the reading of its pulls, an effect; no run is stored, since each advance folds the card's whole history. Neither it nor the taking waits for a card's lock that another unit holds: each passes such a card over. [`keep_failure`] keeps that a card's advance failed, since when, and when it is tried again. [`effects_due`] reads the effects, the acts owed outside, that are due by the store's time, and [`perform`] performs one by its row's id, for no lease: it begins a try in one unit, asks the outside, as the forge through landing's [`Landing`] or its [`AppExchange`], in none, and settles what came back in a second; and [`keep_untried`] keeps that no try of one could begin. [`make_pool`] makes a pool, [`register`] makes a runner (of a pool) its pool's active one, [`retire`] leaves the pool of its active one with none, [`pause`] and [`resume`] pause an organisation and resume it, each with its line (of the log), [`claim`] hands a pool the attempts that it is to run and says which it is to remove, and [`return_attempt`] takes that one is gone, each in a unit that its caller began and finishes. [`PoolMaker`] offers the making of a pool that a caller asks for, judged by access's check, with the pool's token, whose text its answer alone holds, once [`token_at`] held the caller's own to the types that open the endpoint and to its organisation, or [`sign_in_at`] the sign-in of their browser to its organisation. [`PoolCalls`] offers a pool's four calls as one value, each answered whole over those, in units of its own that keep in the inbox what the call says of an attempt, and a `claim` waits there, by what the program says it means to do, [`Means`]; [`PoolParts`] fills both. [`PoolCalls`] says too whose token a request shows, once [`token_at`] held that to the types that open the endpoint and to the organisation that the request's address names; and, of a text that is none of ours and that [`has_signed_form`] finds an issuer may have signed, what it proves of the call, by [`Proving`]. [`attempt_of`] says which attempt's token a request shows, or by [`NoAttempt`] why it shows none, from the token's own words and its signature by a key that the program knows; and [`SignedAttempt`], which it answers, says by the store's time whether that token lasts. [`TurnCalls`] offers what the turn host of an attempt asks as one value, each answered whole once the token was seen to last: the card of its turn, which the board says, where the store says after it that the attempt is live, or by [`Untold`] why it is not told; a command that its turn sends, an [`Acting`], which the board commits by the one way in that a person's takes, where the attempt was live as the board was sent it; and, in a unit of its own and whether the attempt is live or not, a report of how its turn goes, whose answer says whether it goes on, which it does not while its organisation is paused, and, while it does, gives a token anew before the one that it shows runs out, and its end; [`TurnParts`] fills it, and [`Unhidden`] is an answer as a turn is told it, with no hidden text. [`CardCalls`] offers what is asked of an organisation's cards to be read, why one waits, judged as the engine judges it on what it would read at that moment, for whoever reads the card's view, once [`token_at`] held the token that they show, or [`sign_in_at`] the sign-in of their browser, to the organisation that the request's address names; and [`CardParts`] fills it. [`OrganisationCalls`] offers how the organisation stands, the pause that stands and what it has yet to stop among it, for whoever access's check gives the read of its boards, once the credential that they show was held as that of a card's reader is; and [`CardParts`] fills it too. [`offer`] offers a turn's attempt, with the work order that its claim is to hand, and [`stop`] withdraws one that no pool claimed or asks a claimed one to go, each in a unit that its caller began and fenced. [`Engine`] offers the cell's as one value, which the engine's loop calls and [`CellParts`] fills, and which gives those of one organisation as another, [`InOrganisation`], which [`EngineParts`] fills, holding that organisation's stores and platform's actor, landing and its exchange (of a code), and keys of the engine's own, which sign each offer's work order and which the front never holds; the program makes it, as [`Organisations`]. Neither holds a policy, since each advance reads the one in force. [`make_organisation`] makes an organisation whole, in one unit of its own: what access and the board keep of it, and the engine's place in its log. It and the making of a pool that a caller asks for answer [`Unmade`], which tells a making that failed from one that may be kept. Each other answers [`Failure`], which carries the board's store's failure, the flow's or access's as it is, but a busy head of the log, which is a case of its own. The lease's types, the step, the floor of a card's reads, why the forge fails an asking, [`Failed`], the flow's [`Store`], [`Cell`], [`Pools`], [`Attempts`], [`Effects`] and [`Readers`], what they keep of a pool, of an attempt, of an effect and of a pause, and access's [`Token`] and [`NoBearer`], its [`SignInSecret`], [`NoSignIn`] and [`sign_in_at`], and its [`has_signed_form`], pass from below, so that a caller reaches them without naming those layers.

mod advance;
mod attempt;
mod claim;
mod due;
mod engine;
mod failing;
mod failure;
mod follow;
mod lease;
mod organisation;
mod pause;
mod perform;
mod pool;
mod working;

pub use access_application::{
    NoBearer, NoSignIn, SignInSecret, Token, has_signed_form, sign_in_at, token_at,
};
pub use advance::{
    Advanced, CardCalls, CardParts, Dropped, Looking, Taking, Turned, Unable, advance,
    keep_untaken, make_unsigned_due, take_once,
};
pub use attempt::{
    Acting, AfterStop, Offering, TurnCalls, TurnParts, Unhidden, Untold, offer, stop,
};
/// The board's number of an arrival, by which a taking names one that it did not take.
pub use board_application::ArrivalNumber;
pub use claim::{Claiming, Handed, Judged, Returning, claim, return_attempt};
pub use due::{cards_due, effects_due};
pub use engine::{CellParts, Engine, EngineParts, InOrganisation, Organisations};
pub use failing::{Failing, keep_failure, keep_untried};
pub use failure::{Failure, read_code};
pub use flow_domain::{
    Attempt, Begin, ClaimedAttempt, DELIVERIES_GATHER_SECONDS, EffectId, EffectKey, EffectKind,
    GoneAttempt, KeptAttempt, KeptEffect, KeptPool, LEASE_SECONDS, Lease, LeaseNumber, NotLive,
    Pause, Pool, Proof, READ_EVERY_MINUTES, RENEW_SECONDS, Runner, Slots, Step, TRY_SECONDS,
};
pub use flow_ports::{
    Attempts, Cell, Effects, OfferTo, Place, Pools, Readers, Store, Taken, TurnHosts,
};
pub use follow::{Following, follow_once};
pub use landing_application::{AppExchange, Failed, Landing};
pub use lease::{give_back_lease, hold_lease, renew_lease};
pub use organisation::{OrganisationCalls, Unmade, make_organisation};
pub use pause::{Pausing, Resuming, pause, resume};
pub use perform::{Performed, REST_SECONDS, Rest, perform, rest_until};
pub use pool::{
    ATTEMPT_TOKEN_SECONDS, AttemptBearer, LONGEST_WAIT_SECONDS, Making, MakingAsked, Means,
    NoAttempt, PoolCalls, PoolMaker, PoolParts, Proving, Registering, Retiring, SignedAttempt,
    Waited, attempt_of, make_pool, register, retire,
};
pub use working::{organisations_followed, organisations_with_work};
