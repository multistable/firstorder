// SPDX-License-Identifier: Apache-2.0
//! The forge tokens (of an installation), as a context above asks for them, against law 30 of `docs/spec/landing.md`.

use std::future::ready;
use std::sync::{Arc, Mutex};

use firstorder_landing_application::{
    AppTokens, CardWrites, ForgeToken, InstallationId, RepositoryId, TokenRepositories, Unminted,
    Unrevoked,
};
use landing_domain::ForgeRights;
use landing_ports::ForgeTokens;
use serde_json::json;
use wire::access::Kind;
use wire::{Open, Time};

/// What a token was asked for with.
type Asked = (InstallationId, TokenRepositories, ForgeRights, Time);

/// A stand-in for the forge that mints a made-up token once, gives no other, says of each that it is to revoke that it does not know it yet, and keeps each question.
#[derive(Clone, Default)]
struct Once {
    /// What each token was asked for with, in order.
    asked: Arc<Mutex<Vec<Asked>>>,
    /// Each token that it was asked to revoke, and when, in order.
    revoked: Arc<Mutex<Vec<(ForgeToken, Time)>>>,
}

impl ForgeTokens for Once {
    fn mint(
        &self,
        installation: InstallationId,
        repositories: &TokenRepositories,
        rights: ForgeRights,
        at: Time,
    ) -> impl Future<Output = Result<ForgeToken, Unminted>> + Send {
        let mut asked = self.asked.lock().unwrap();
        asked.push((installation, repositories.clone(), rights, at));
        ready(if asked.len() == 1 {
            Ok(made_up())
        } else {
            Err(Unminted::NotGiven)
        })
    }

    fn revoke(
        &self,
        token: &ForgeToken,
        at: Time,
    ) -> impl Future<Output = Result<(), Unrevoked>> + Send {
        self.revoked.lock().unwrap().push((token.clone(), at));
        ready(Err(Unrevoked::NotKnownYet))
    }
}

/// Returns the time that `text` writes.
fn time(text: &str) -> Time {
    serde_json::from_value(json!(text)).unwrap()
}

/// Returns a made-up token.
fn made_up() -> ForgeToken {
    let ends = time("2026-12-31T13:00:00Z");
    ForgeToken::read("made-up-token".to_owned(), ends).unwrap()
}

/// A token is asked for with the rights of its session's kind, and what the forge answers is what whoever asked is told, as it is when a token is revoked.
///
/// Scenario: a token of the installation 7 that opens the repository 11 is asked for at 12:00, for a build on a card whose tags stop no writes; for the same on a card of which a tag does; and for an investigation. The forge gives the first and no other; the first is then revoked, at 12:00 too, and the forge does not know it yet.
///
/// Expected behavior:
/// - the first is the forge's token, and each of the others is one that the forge does not give;
/// - the forge was asked for each with that installation, that repository and that time, to write for the first and to read for the others;
/// - it was asked to revoke that token at that time, and that it does not know it yet is told.
#[tokio::test]
async fn a_token_is_minted_with_the_rights_of_its_sessions_kind() {
    let forge = Once::default();
    let tokens = AppTokens::new(forge.clone());
    let installation = InstallationId::numbered(7);
    let repositories = TokenRepositories::of([RepositoryId::numbered(11)]).unwrap();
    let now = time("2026-12-31T12:00:00Z");

    let mut minted = Vec::new();
    for (kind, writes) in [
        (Kind::Build, CardWrites::Let),
        (Kind::Build, CardWrites::Stopped),
        (Kind::Investigate, CardWrites::Let),
    ] {
        let kind = Open::Known(kind);
        let answer = tokens.mint(installation, &repositories, &kind, writes, now);
        minted.push(answer.await);
    }
    let revoked = tokens.revoke(&made_up(), now).await;

    let not_given = Err(Unminted::NotGiven);
    assert_eq!(minted, [Ok(made_up()), not_given.clone(), not_given]);
    let asked = |rights| (installation, repositories.clone(), rights, now);
    assert_eq!(
        *forge.asked.lock().unwrap(),
        [
            asked(ForgeRights::Writing),
            asked(ForgeRights::Reading),
            asked(ForgeRights::Reading)
        ]
    );
    assert_eq!(*forge.revoked.lock().unwrap(), [(made_up(), now)]);
    assert_eq!(revoked, Err(Unrevoked::NotKnownYet));
}
