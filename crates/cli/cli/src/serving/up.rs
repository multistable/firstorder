// SPDX-License-Identifier: Apache-2.0
//! `up`: the program brought up on one machine, on a database that is named, or on a Postgres that the program runs itself where none is, until a signal stops it.
//!
//! This crate reads the database's address, where one is named, and refuses what it gets wrong before anything connects. It knows no server and no database: the [`Start`] that it is handed does each step.

use wire::{Effect, Envelope, Level, Saying, Up};

use crate::answers::{Answer, Program};
use crate::commands::Command;
use crate::database::{ended, named};
use crate::refused::Refused;
use crate::words::{Flag, Form, Given, Places};

/// The program brought up on one machine, with an organisation and its first admin, and served until a signal stops it.
pub const UP: Command = Command {
    words: "up",
    says: "Bring the program up on this machine, in a git repository, on the database that `--database` or `FIRSTORDER_DATABASE` names, whose role there may make tables, and roles where the program's two are missing, and where those two log in as that role does, with its password or with none; or, where neither names one, on a Postgres of the program's own, a build that it fetches once, checks and runs while it serves, whose data it keeps for this repository alone, in a folder of `firstorder` in `~/Library/Application Support`, or on Linux in `XDG_DATA_HOME` or `~/.local/share`: make those two and the tables, make the organisation `local` with the default policy and you as its first admin where it is not there, and serve the API to this machine alone, running the engine beside, on a port that it says once it serves, until a signal stops it, or its engine's loop ends, which is a fault. It leaves you a token, with the server's address, first in your credentials file, `firstorder/credentials.toml` in the folder `XDG_CONFIG_HOME` or in `~/.config`, where the card commands read both. Run again, it finds what it made and changes none of it, listens on the port that your file holds for it where that is free, and gives another token only where your file holds no live one. Where a terminal reads its output, it says, right after where it listens, an address that signs you in to its pages from a browser of this machine, once and within a minute; run it again for another.",
    effect: Effect::Writes,
    reversible: false,
    external: true,
    level: Level::Zero,
    examples: &["up", "up --database postgresql://db.example/firstorder"],
    given: "and at most `--database` with its address",
    form: Form {
        places: Places::These(&[]),
        flags: &[Flag::valued("--database").withheld()],
        either: None,
    },
    run: |program, given, _, say| Answer::of(&answer(program, given, say)),
};

/// The part that the program hands `up`, which the host fills: how the program comes up on one machine. The host hands it to [`run`](crate::run), as it hands what serves.
pub trait Start {
    /// Makes on the database whose address is `database`, which the program's reader read, or, where none is named, on a Postgres that it starts itself and ends last, each thing that it lacks: the program's two database roles, its tables, and one organisation, with the default policy and the person who runs the program as its first admin; leaves that person a live token, with the server's address, in their credentials file, and no part of it in a line or a refusal; then serves on the loopback until a signal stops it, and answers where it listened, the organisation and that person. It hands each line that it says before to `saying`, as [`Serve::serve`](crate::Serve::serve) does: the first, once it can serve, says those three, and the second, where a terminal reads what the program says, and only there, the address at which that person signs in from a browser, once; and where either did not go out it ends at once.
    ///
    /// # Errors
    ///
    /// Why it did not start, or why it stopped before a signal, with what to do about it. What it made before stays made, and the same run again does the rest.
    fn up(
        &self,
        database: Option<&str>,
        saying: &mut dyn FnMut(&Saying) -> bool,
    ) -> Result<Up, Box<Refused>>;
}

/// Answers `up` with what its form read of the words after its own: once a signal stops it, where it listened, and whom it served; or the refusal that says why it did not serve, or, where it served and then ended by a fault of its own, as where its engine's loop ended before its stop, the refusal that says so. Each line that it says before, it hands to `saying`. An address that is wrong is refused before anything connects, and never taken for none.
fn answer(
    program: &Program<'_>,
    given: &Given<'_>,
    saying: &mut dyn FnMut(&Saying) -> bool,
) -> Envelope<Up> {
    let served = named(given.value("--database"), program.database)
        .and_then(|database| program.up.up(database.as_deref(), saying));
    ended(&UP, given, served, |_| Vec::new())
}
