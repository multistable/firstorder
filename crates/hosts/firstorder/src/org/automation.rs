// SPDX-License-Identifier: Apache-2.0
//! What `automation create` does on an organisation's database: it has access judge the organisation and the id, and make the automation with its token, in one unit of the board's store, and writes the token to its new file before that unit is finished, and nowhere else.

use access_application::{Unmakeable, make_automation};
use board_application::{Failure, Store, begin, finish};
use cli::{AUTOMATION_CREATE, Automating, FirstToken, Refused};
use pg::{Address, Bound, Transaction};
use serde_json::Value;
use wire::access::AutomationMade;
use wire::{Code, Credentials};

use crate::credentials::{self, Held, removed};
use crate::machine::{drawn, random};
use crate::refusals::{unkept, unstored};

#[cfg(test)]
mod tests;

/// What a refusal of a store's failure calls that which was asked of it.
const DOING: &str = "The automation's making";

/// Makes the automation that `automating` says on `bound`, its organisation's database, which `address` names, in one unit of the board's store that `board` builds. The organisation is judged first, the id after it, and the file last, so that neither of the first two makes a file, and a file that is there says that nothing of the id is kept. The file is on the disk before the unit is finished, so that no token is kept that nobody was given.
///
/// # Errors
///
/// `no_organisation` where the organisation is not there or was removed; `already_exists` where it has an automation of the id; `usage` where the file exists or cannot be made, or its folder cannot be synced; `bug` where randomness is not given or the file is not written or not removed; what [`unkept`] and [`unstored`] read of a store's failure; and what [`unfinished`] says of a unit that did not end as kept. In each case but a lost answer, nothing is kept.
pub(super) async fn made<B: Store<Unit = Transaction>>(
    bound: Bound,
    address: &Address,
    automating: &Automating,
    board: impl FnOnce(Bound) -> B,
) -> Result<AutomationMade, Box<Refused>> {
    let command = AUTOMATION_CREATE.words;
    let Automating {
        organisation,
        id,
        first_token: FirstToken { file, server },
    } = automating;
    let access = access_infrastructure::PostgresStore::new(bound.clone());
    let board = board(bound);
    let actor = drawn()?;
    let random = random()?;

    let unit = begin(&board)
        .await
        .map_err(|failure| unstored(failure, address, DOING, command))?;
    let answer = make_automation(&access, unit, organisation, id, actor, &random).await;
    let (unit, token) = match answer.map_err(|failure| unkept(failure, address, DOING, command))? {
        Ok(made) => made,
        Err(Unmakeable::NoOrganisation) => return Err(nowhere(automating, address)),
        Err(Unmakeable::Taken) => return Err(taken(automating, address)),
    };
    let credentials = Credentials {
        url: server.clone(),
        token: token.written().to_owned(),
    };
    let held = Held::FirstToken(&credentials);
    credentials::given(file, held, || there(automating, address))?;
    finish(&board, unit)
        .await
        .map_err(|failure| unfinished(failure, automating, address))?;
    Ok(AutomationMade {
        organisation: organisation.clone(),
        id: id.clone(),
        actor,
    })
}

/// Returns why the automation of `automating` is not known to be made, whose unit ended on the database at `address` with `failure`. A lost answer leaves it unknown whether it was kept, and leaves the file, as [`unknown`] says; after any other failure it is known that nothing was, and the file is removed.
fn unfinished(failure: Failure, automating: &Automating, address: &Address) -> Box<Refused> {
    match failure {
        Failure::Lost => unknown(automating, address),
        Failure::Busy(_)
        | Failure::Raced
        | Failure::Misused(_)
        | Failure::Unread(_)
        | Failure::Corrupt(_) => match removed(&automating.first_token.file) {
            Ok(()) => unstored(failure, address, DOING, AUTOMATION_CREATE.words),
            Err(left) => left,
        },
    }
}

/// The refusal `answer_lost` of the making of `automating`, which was sent to the database at `address` and whose answer was lost. It is not `away`, since the same line does not make the automation while its file is there, whatever the database kept; and it says what each of the two refusals of that line, [`taken`] and [`there`], then means.
fn unknown(automating: &Automating, address: &Address) -> Box<Refused> {
    let shown = automating.first_token.file.display();
    let refused = Refused::new(
        Code::AnswerLost,
        &format!(
            "The making of the {} was sent to the database at `{address}`, and its answer was lost: the automation and its token may both have been kept, or neither, and which it was is not known. The file `{shown}`, which holds that token, is left.",
            said(automating)
        ),
        &format!(
            "Run the same line again, with that file where it is, once this machine reaches the database: it makes nothing, and says whether the automation is there. Refused `usage` for the file, it is not, and nothing was kept: remove the file, and run the line once more. Refused `already_exists`, it is: call the server with the token in `{shown}`, which is the automation's own unless the server does not know it, as where another run has made the automation since, with another file."
        ),
    );
    with_file(refused, automating, address)
}

/// The refusal `no_organisation` of `automating`, whose organisation the database at `address` does not keep, or keeps as removed.
fn nowhere(automating: &Automating, address: &Address) -> Box<Refused> {
    let refused = Refused::new(
        Code::NoOrganisation,
        &format!(
            "The database at `{address}` keeps no organisation `{}`, or it was removed, so no automation is made.",
            automating.organisation
        ),
        "Run `org list` on the same database, and name an organisation that it lists and does not say is removed.",
    );
    refused.told(of(automating, address))
}

/// The refusal `already_exists` of `automating`, whose id its organisation, on the database at `address`, has given already. It says that the automation is made, and not by which run, since no file is looked in: a run whose answer was lost, or that was cut short, may have made it, or another one since; and the server tells whether the token that the first of these left is its own.
fn taken(automating: &Automating, address: &Address) -> Box<Refused> {
    let refused = Refused::new(
        Code::AlreadyExists,
        &format!(
            "The {} is there already, and an id is given once, so no other is made.",
            said(automating)
        ),
        &format!(
            "Where an earlier run that was to make it was refused `answer_lost`, or was cut short, that run may have made it: call the server with the token in the file that it wrote, which is `{}` where it was this same line. Where it wrote none, or the server does not know that token, another run made the automation, and the file of that one holds its token. Where you have no file that holds its token, make the automation under another id.",
            automating.first_token.file.display()
        ),
    );
    with_file(refused, automating, address)
}

/// The refusal `usage` of the new file of `automating`, which exists already. It comes once the id was judged, so nothing of the id is kept on the database at `address`, and a token that an earlier run of the same line left in the file opens nothing. The file is not looked in, so another line may have written it, with a token that is good.
fn there(automating: &Automating, address: &Address) -> Box<Refused> {
    let shown = automating.first_token.file.display();
    let refused = Refused::usage(
        &format!(
            "The file `{shown}` exists already, and a first token goes to a new file alone, so no automation is made, and the organisation `{}` has none `{}`.",
            automating.organisation, automating.id
        ),
        "Where an earlier run of this same line, on the same database, wrote that file, and was then refused `answer_lost` or cut short, the token in it opens nothing: remove the file, and run the line again. Where another line wrote it, or you do not know which did, leave it as it is, since it may be the only copy of a token that is good, and give `--first-token` a file that does not exist.",
    );
    with_file(refused, automating, address)
}

/// Returns the automation that `automating` says, as a refusal's sentence names it after its article.
fn said(automating: &Automating) -> String {
    let Automating {
        organisation,
        id,
        first_token: _,
    } = automating;
    format!("automation `{id}` of the organisation `{organisation}`")
}

/// Returns the details of a refusal of `automating` on the database at `address`.
fn of(automating: &Automating, address: &Address) -> [(&'static str, Value); 3] {
    [
        ("database", Value::from(address.to_string())),
        (
            "organisation",
            Value::from(automating.organisation.to_string()),
        ),
        ("automation", Value::from(automating.id.to_string())),
    ]
}

/// Returns `refused`, whose fix speaks of the token's file, with the details that [`of`] gives and that file.
fn with_file(refused: Box<Refused>, automating: &Automating, address: &Address) -> Box<Refused> {
    let [database, organisation, automation] = of(automating, address);
    let shown = automating.first_token.file.display().to_string();
    refused.told([
        database,
        organisation,
        automation,
        ("file", Value::from(shown)),
    ])
}
