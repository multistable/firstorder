// SPDX-License-Identifier: Apache-2.0
//! A consent that a member brought back (from the forge), kept as an endpoint keeps one and acted on by the engine's own loop, over landing's stand-in for the forge's exchange, on one database that holds the board's store, access's and the flow's: here what every test of one brings it back by and reads it by, as do the clauses of an effect, the order of the locks and the engine that is killed. What binds an installation, whole and once, is in `binds`; each way in which a consent ends with nothing bound in `ends`; what the unit that keeps a consent and the one that takes its arrival leave in `owes`; and what of it is logged, and that nothing but the consent's own row holds its code, in `tells`.

mod binds;
mod ends;
mod owes;
mod tells;

use std::num::NonZeroU16;

use access_application::{App, Consent, ConsentOutcome, Installation, NewConsent, Routes as _};
use access_infrastructure::PostgresRoutes;
use access_ports::suite::{actor, address_of, consent};
use access_ports::{Installations as _, Store as _};
use board_application::keep_consent;
use board_ports::{Failure, Fed, Store as _};
use flow_application::{EffectKey, KeptEffect};
use landing_application::testing::{Scripted, ScriptedExchange};
use landing_application::{AccountId, AccountSort, Covers, InstallationAccount, Owned, Unowned};
use wire::Time;
use wire::access::{At, ConsentId, GrantGiven, GrantId, InstallationBound, OrganisationId, To};
use wire::log::{Entry, Event};

use super::effects::FAR;
use super::organisations::Outside;
use super::{Both, at};

/// Keeps a row of access's for each organisation that a policy was kept in, without which it has no members.
const LISTED: &str = "INSERT INTO organisations (id, made)
    SELECT DISTINCT org, now() FROM policies ON CONFLICT DO NOTHING";

/// What the stand-in answers of one consent's code, in turn.
type Answers = Vec<Result<Owned, Unowned>>;

/// What the database keeps of a consent, and of the installation that it is of: by default nothing came of the consent, it owes nothing, and the installation is nobody's.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct Stands {
    /// What came of the consent, and when; none while it waits.
    ended: Option<(ConsentOutcome, Time)>,
    /// When the next try of its binding may begin; none where it owes none.
    next: Option<Time>,
    /// The organisation that the installation belongs to.
    bound_to: Option<OrganisationId>,
    /// How many lines of the organisation's log say that the installation is bound.
    lines: usize,
}

impl Stands {
    /// Returns what is kept of a consent that waits, whose binding may be tried next at `seconds`, and of an installation that is nobody's.
    fn waits(seconds: u32) -> Self {
        Self {
            next: Some(at(seconds)),
            ..Self::default()
        }
    }

    /// Returns what is kept of a consent that ended by `outcome` at `seconds`, and of an installation that is nobody's.
    fn ended(outcome: ConsentOutcome, seconds: u32) -> Self {
        Self {
            ended: Some((outcome, at(seconds))),
            ..Self::default()
        }
    }

    /// Returns what is kept of a consent that bound its installation to `organisation` at `seconds`, with its one line.
    fn bound(organisation: &OrganisationId, seconds: u32) -> Self {
        Self {
            bound_to: Some(organisation.clone()),
            lines: 1,
            ..Self::ended(ConsentOutcome::Bound, seconds)
        }
    }
}

impl Both {
    /// Makes the actor `n` a member of the organisation who may manage its installations, by the role `admin`, as [`Both::gives`] does.
    pub(super) async fn admits(&self, n: u8) {
        self.gives(n, "admin").await;
    }

    /// Makes the actor `n` a member of the organisation, and gives them the role `role` there, by the grant numbered `n`.
    pub(super) async fn gives(&self, n: u8, role: &str) {
        self.empty.kept(LISTED).await.unwrap();
        let (board, access, member) = (self.board(0), self.access(), actor(n));
        let given = GrantGiven {
            grant: GrantId::numbered(n.into()),
            to: To::Member(member).into(),
            role: role.parse().unwrap(),
            at: At::Organisation.into(),
        };
        let unit = board.begin().await.unwrap();
        let address = address_of(member);
        let (unit, _) = access.actor(unit, &address, member).await.unwrap();
        let unit = access.member(unit, member).await.unwrap();
        let unit = access.lock_grants(unit).await.unwrap();
        let unit = access.keep_grant(unit, &given, member).await.unwrap();
        board.finish(unit).await.unwrap();
    }

    /// Takes back at `seconds` what [`Both::admits`] gave the member `n`.
    pub(super) async fn revoked(&self, seconds: u32, n: u8) {
        let (board, access) = (self.board(seconds), self.access());
        let unit = board.begin().await.unwrap();
        let unit = access.lock_grants(unit).await.unwrap();
        let grant = GrantId::numbered(n.into());
        let unit = access.revoke_grant(unit, grant, actor(n)).await.unwrap();
        board.finish(unit).await.unwrap();
    }

    /// Has the member `n` bring back at `seconds` the consent numbered `n`, of the installation that GitHub numbers `number`, whose code is `code-<n>`, and returns the consent's id.
    pub(super) async fn brings(&self, seconds: u32, n: u8, number: u64) -> ConsentId {
        let brought = NewConsent {
            member: actor(n),
            ..consent(n, number)
        };
        self.brought(seconds, &brought).await.unwrap();
        brought.id
    }

    /// Keeps `consent` at `seconds`, with what tells the engine of it, in a unit of its own, and answers as the call does that keeps the two.
    async fn brought(&self, seconds: u32, consent: &NewConsent) -> Result<(), Failure> {
        let board = self.board(seconds);
        let unit = board.begin().await?;
        let unit = keep_consent(&board, &self.access(), unit, consent, None).await?;
        board.finish(unit).await
    }

    /// Returns the consent `id` as it is kept, once no other unit holds it.
    pub(super) async fn consent(&self, id: ConsentId) -> Consent {
        let board = self.board(0);
        let unit = board.begin().await.unwrap();
        let (unit, consent) = self.access().lock_consent(unit, id).await.unwrap();
        board.finish(unit).await.unwrap();
        consent
    }

    /// Returns what came of the consent `id`, and when, or none while it waits.
    pub(super) async fn came_of(&self, id: ConsentId) -> Option<(ConsentOutcome, Time)> {
        match self.consent(id).await {
            Consent::Waiting {
                member: _,
                installation: _,
                code: _,
                kept: _,
            } => None,
            Consent::Ended { outcome, at } => Some((outcome, at)),
        }
    }

    /// Returns each line of the organisation's log that says that an installation is bound, in order, with what it says.
    pub(super) async fn bound_lines(&self) -> Vec<(Entry, InstallationBound)> {
        let followed = self.board(0).follow(None, NonZeroU16::MAX).await.unwrap();
        let mut bound = Vec::new();
        for fed in followed.lines {
            let line = match fed {
                Fed::Line(line) => line,
                Fed::Newer {
                    seq,
                    card: _,
                    kind,
                    v: _,
                }
                | Fed::Unread { seq, card: _, kind } => panic!("{seq:?}, {kind}, does not read"),
            };
            if let Event::InstallationBound(said) = line.event.clone() {
                bound.push((*line, said));
            }
        }
        bound
    }

    /// Returns the organisation that the installation that GitHub numbers `number` belongs to, or none.
    async fn routed(&self, number: u64) -> Option<OrganisationId> {
        let routes = PostgresRoutes::new(self.empty.database().clone());
        let installation = Installation::numbered(App::GitHub, number);
        routes.route(&installation).await.unwrap()
    }

    /// Returns what is kept of the consent `id`, which the organisation keeps, and of the installation that GitHub numbers `number`, which it is of.
    async fn stands(&self, id: ConsentId, number: u64) -> Stands {
        let owed = self.owed(FAR).await;
        let key = EffectKey::BindInstallation(id);
        let installation = number.to_string();
        let lines = self.bound_lines().await;
        let of_it = lines
            .iter()
            .filter(|(_, said)| said.installation == installation);
        Stands {
            ended: self.came_of(id).await,
            next: owed
                .iter()
                .find(|kept| kept.key == key)
                .map(KeptEffect::next),
            bound_to: self.routed(number).await,
            lines: of_it.count(),
        }
    }
}

/// Returns what the stand-in says of an installation that is the person's.
pub(super) fn theirs() -> Owned {
    Owned {
        account: InstallationAccount {
            id: AccountId::numbered(42),
            name: "octo-org".parse().unwrap(),
            sort: AccountSort::Organisation,
        },
        covers: Covers::Chosen,
    }
}

/// Returns an outside whose exchange answers the code of each consent numbered in `answers` with each of its answers in turn, and then that the code is lost; and whose forge holds no pull.
pub(super) fn exchanging(answers: impl IntoIterator<Item = (u8, Answers)>) -> Outside {
    let exchange = ScriptedExchange::default();
    for (n, each) in answers {
        exchange.script(&format!("code-{n}"), each);
    }
    Outside {
        forge: Scripted::default(),
        exchange: Some(exchange),
    }
}
