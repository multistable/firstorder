// SPDX-License-Identifier: Apache-2.0
//! The endpoint by which a turn sends the board's commands, each by its name, under the token of its attempt. It holds no list of what a turn may send: it takes every command that the board has, and the one check that judges a person's answers a turn's.
//!
//! A request is read as every request of a turn host is, and then as every command is, by [`command`]: its name, its key, the revision that it expects, and its body. The card and the turn that its path names are its token's own, so that a command for another card is told that alone. Its work runs to its end though the turn host goes, as a person's does: sent again under its key, it is answered as it was kept.

use axum::Router;
use axum::extract::Request;
use axum::response::Response;
use firstorder_http::{
    Asked, CommandSent, PublicAddress, Stop, answered, command, endpoint, whole,
};
use flow_application::{Acting, TurnCalls, Untold};
use wire::CONSULT_STANDS;
use wire::access::{OrganisationId, Signatures};
use wire::endpoints::TURN_COMMAND_AT;

use super::fixes::{ONE_CONSULT_STANDS, turns_fix};
use super::{IS_LIVE, entered, unread, untold};
use crate::http::unlooked;

/// The texts by which a path names an organisation, a card of its, a turn of that card, and the command that the turn sends.
type OfCommand = (String, String, String, String);

/// Returns the endpoint alone, on what `signatures`, `hosts` and `public` are to [`turn_endpoints`](super::turn_endpoints).
pub(super) fn commands<C, M, S>(signatures: S, hosts: M, public: Option<PublicAddress>) -> Router
where
    C: TurnCalls + 'static,
    M: Fn(&OrganisationId) -> C + Clone + Send + Sync + 'static,
    S: Signatures + Clone + 'static,
{
    endpoint(TURN_COMMAND_AT, unread, move |asked, named, request| {
        whole(
            asked.clone(),
            sent(asked, named, request, signatures, hosts, public),
        )
    })
}

/// Sends the command that was `asked`, with the arguments that are the body of `request`, for an attempt of the turn that the path names, on what `hosts` gives for the organisation of its token, which `signatures` knows, and returns the answer. `public` is as [`turn_endpoints`](super::turn_endpoints) says.
async fn sent<C: TurnCalls>(
    asked: Asked,
    (org, card, turn, _): OfCommand,
    request: Request,
    signatures: impl Signatures,
    hosts: impl Fn(&OrganisationId) -> C,
    public: Option<PublicAddress>,
) -> Result<Response, Stop> {
    let (head, args) = request.into_parts();
    let named = (org, card, turn);
    let entered = entered(&named, &head.headers, &signatures, hosts, public.as_ref());
    let (hosts, bearer) = entered.await?;
    let CommandSent {
        command,
        key,
        expect,
    } = command(&asked, &head, args).await?;
    let acting = Acting {
        command,
        key,
        expect,
    };
    let committed = hosts.act(&bearer, &acting).await;
    let committed = committed.map_err(|failure| unlooked(&failure, IS_LIVE))?;
    answered(&asked, committed.map_err(refused)?)
}

/// The refusal of a command that a turn sent, for the reason `why`, as [`untold`] gives it, with what a turn does about the refusal's code; and, of a consult while another stands, whose code many a command is refused by, with what the turn does about that one.
fn refused(why: Untold) -> Stop {
    let stands = match &why {
        Untold::Refused(refusal) => refusal.reason() == Some(CONSULT_STANDS),
        Untold::NotLive(_) => false,
    };
    untold(why, |code| {
        if stands {
            ONE_CONSULT_STANDS
        } else {
            turns_fix(code)
        }
    })
}
