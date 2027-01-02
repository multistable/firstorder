// SPDX-License-Identifier: Apache-2.0
//! The census of what each command declares of its level, its reach and its undoing, and of the words that it is typed by: no answer names a command of a higher level, no command reaches outside the program's own where it declares that it does not, no command that reads declares that it cannot be undone and none that writes or destroys that it can, and no command has a flag among its words.

use std::cell::Cell;

use client::{Call, Filed, Response, Stop, Transport, found};
use firstorder_cli::{
    COMMANDS, Command, DevGuards, DevRead, Program, Refused, RunPool, Running, Serve, Serving,
    Start,
};
use serde_json::{Value, json};
use wire::landing::{ForgeFailure, GuardLine, PullFound, PullRef, RepositoryName};
use wire::{Code, Effect, PoolRan, Saying, Served, Up};

use firstorder_cli::testing::{answered_json, program, shell_words};

use super::command_of;

/// The parts of the program that reach outside its own, the forge that `dev read` and `dev guards` ask, the server, of `serve` and of `up`, whose engine acts on the forge, and the cluster that `pool run` starts sessions in, standing in for each: each notes that a command reached it, and refuses it with `bug`.
#[derive(Default)]
struct Outside {
    /// Whether a command has reached any of them.
    reached: Cell<bool>,
}

impl Outside {
    /// Notes that a command reached a part outside the program's own, and returns what that part refuses it with.
    fn reached(&self) -> Box<Refused> {
        self.reached.set(true);
        Refused::new(
            Code::Bug,
            "The census stands in for what reaches outside the program's own.",
            "Run the command against a stand-in of its own tests.",
        )
    }
}

impl DevRead for Outside {
    fn read(&self, _: &[PullRef]) -> Result<Vec<Result<PullFound, ForgeFailure>>, Box<Refused>> {
        Err(self.reached())
    }
}

impl DevGuards for Outside {
    fn guards(
        &self,
        _: &[RepositoryName],
    ) -> Result<Vec<Result<Vec<GuardLine>, ForgeFailure>>, Box<Refused>> {
        Err(self.reached())
    }
}

impl Serve for Outside {
    fn serve(
        &self,
        _: Serving,
        _: &mut dyn FnMut(&Saying) -> bool,
    ) -> Result<Served, Box<Refused>> {
        Err(self.reached())
    }
}

impl Start for Outside {
    fn up(&self, _: Option<&str>, _: &mut dyn FnMut(&Saying) -> bool) -> Result<Up, Box<Refused>> {
        Err(self.reached())
    }
}

impl RunPool for Outside {
    fn run(&self, _: Running, _: &mut dyn FnMut(&Saying) -> bool) -> Result<PoolRan, Box<Refused>> {
        Err(self.reached())
    }
}

/// The server as the program finds it where nothing names one, no variable set and no credentials file: each call is refused `not_signed_in`, with the client's own fix.
struct Unnamed;

impl Transport for Unnamed {
    fn call(&self, _: &Call<'_>) -> Result<Response, Box<Stop>> {
        Err(found(None, None, || Filed::Missing(None)).unwrap_err())
    }
}

/// Runs `line`, the words after the program's name, with `outside` standing in for the parts that reach outside the program's own and a server that nothing names, and returns the one line that it printed, read as JSON.
fn answered(line: &str, outside: &Outside) -> Value {
    let program = Program {
        transport: &Unnamed,
        dev_read: outside,
        dev_guards: outside,
        serve: outside,
        up: outside,
        pool: outside,
        ..program()
    };
    let words = shell_words(line).unwrap();
    let (_, said) = answered_json(&program, &words, std::io::empty()).unwrap();
    said
}

/// Returns each command of the list that the answer `said` names: in what it offers to run next, and in each line that its fix quotes, as `` `firstorder <words>…` `` or `` `<words>…` ``.
fn named(said: &Value) -> Vec<&'static Command> {
    let next = said["next_actions"].as_array().into_iter().flatten();
    let offered = next.filter_map(|action| action["command"].as_str());
    let fix = said["fix"].as_str().unwrap_or_default();
    let quoted = fix.split('`').skip(1).step_by(2);
    offered
        .chain(quoted)
        .map(|line| line.strip_prefix("firstorder ").unwrap_or(line))
        .filter_map(command_of)
        .collect()
}

/// Returns what is wrong with `said`, an answer of `command` after which `outside` was reached or not, against what the command declares: a command that it names of a higher level than its own, or a part outside the program's own reached by a command that declares that it reaches none.
fn misdeclared(command: &Command, said: &Value, outside: &Outside) -> Vec<&'static str> {
    let mut faults = Vec::new();
    if named(said).iter().any(|named| named.level > command.level) {
        faults.push("the answer names a command of a higher level than its own");
    }
    if outside.reached.get() && !command.external {
        faults.push("the command reaches outside the program's own, and declares that it does not");
    }
    faults
}

/// Each command of the list needs nothing of a higher level than its own, and reaches outside the program's own only where it declares that it does: no answer names a command of a higher level, to run next or in its fix, and no part outside is reached by a command that declares that it reaches none.
///
/// Scenario: each command is run by its words alone and by each of its examples, with stand-ins for the forge, the server and the cluster that note whether a command reached them, and a server that nothing names, as where no variable is set and no credentials file is found. The examples of `policy check` name the folder `policy`, which the crate does not hold; of those of `serve`, the one that names a database reaches what serves.
///
/// Expected behavior:
/// - no answer of any command has a fault of its declarations.
#[test]
fn each_command_needs_nothing_above_its_level_and_reaches_outside_only_as_it_says() {
    for command in COMMANDS {
        for line in std::iter::once(&command.words).chain(command.examples) {
            let outside = Outside::default();
            let said = answered(line, &outside);

            assert_eq!(
                misdeclared(command, &said, &outside),
                [""; 0],
                "{line}: {said}"
            );
        }
    }
}

/// The census refuses what a command answers against what it declares.
///
/// Scenario: `card show ABC-1`, of level 0 and declared to reach nothing outside, is run where nothing names a server, and is refused `not_signed_in` with a fix that quotes `up`, of level 0 too; its answer is planted with one fault at a time: a fix that quotes `firstorder dev replay`, of level 3; a next action of `dev cases`, of level 3; and a part outside reached.
///
/// Expected behavior:
/// - the answer as it came has no fault;
/// - each plant is refused for its own fault alone.
#[test]
fn a_planted_declaration_is_refused() {
    let show = COMMANDS
        .iter()
        .find(|command| command.words == "card show")
        .unwrap();
    let unreached = Outside::default();
    let good = answered("card show ABC-1", &unreached);
    assert_eq!(good["error"]["code"], "not_signed_in", "{good}");
    assert_eq!(misdeclared(show, &good, &unreached), [""; 0]);
    let mut quoting = good.clone();
    quoting["fix"] = Value::from("Run `firstorder dev replay` first.");
    let mut offering = good.clone();
    offering["next_actions"] = json!([{"command": "firstorder dev cases", "description": ""}]);
    let reached = Outside::default();
    reached.reached.set(true);
    let plants = [
        (
            quoting,
            &unreached,
            "the answer names a command of a higher level than its own",
        ),
        (
            offering,
            &unreached,
            "the answer names a command of a higher level than its own",
        ),
        (
            good,
            &reached,
            "the command reaches outside the program's own, and declares that it does not",
        ),
    ];
    for (said, outside, why) in plants {
        assert_eq!(misdeclared(show, &said, outside), [why], "{said}");
    }
}

/// What a command's entry declares of what it does to what it reaches.
struct Undoing {
    /// Its effect.
    effect: Effect,
    /// Whether what it does can be undone.
    reversible: bool,
}

impl Undoing {
    /// Returns what `command` declares.
    const fn of(command: &Command) -> Self {
        Self {
            effect: command.effect,
            reversible: command.reversible,
        }
    }
}

/// Returns what is wrong with `declared`, what a command declares of whether it can be undone: a command that reads changes nothing, so there is nothing that cannot be put back; and what one that writes or destroys did, no command of the list always puts back whole.
fn unreversible(declared: &Undoing) -> Vec<&'static str> {
    match (declared.effect, declared.reversible) {
        (Effect::Reads, false) => {
            vec!["the command reads, and declares that what it does cannot be undone"]
        }
        (Effect::Writes | Effect::Destroys, true) => {
            vec!["the command writes or destroys, and declares that what it does can be undone"]
        }
        (Effect::Reads, true) | (Effect::Writes | Effect::Destroys, false) => Vec::new(),
    }
}

/// Each command of the list that reads declares that what it does can be undone, since it changes nothing.
///
/// Scenario: each command of the list whose effect is that it reads is read for whether it declares that it can be undone.
///
/// Expected behavior:
/// - `describe` is among them;
/// - no such command's declaration has a fault.
#[test]
fn each_command_that_reads_declares_that_it_can_be_undone() {
    let reading: Vec<&Command> = COMMANDS
        .iter()
        .filter(|command| command.effect == Effect::Reads)
        .collect();

    let held = reading.iter().any(|command| command.words == "describe");
    assert!(held, "`describe` is not among the commands that read");
    for command in reading {
        assert_eq!(
            unreversible(&Undoing::of(command)),
            [""; 0],
            "{}: a command that reads changes nothing, so give its entry `reversible: true`",
            command.words
        );
    }
}

/// What a command writes cannot be undone, and each command that writes or destroys declares so: no later command of the list always puts back whole what it did.
///
/// - Of a database: no command takes a migration back, nor an organisation, a first admin or a token that one made, nor an invitation, which a later one ends and does not undo; and each command that `serve` or `up` serves, and each move of the engine, adds lines to a log, of which none is taken back.
/// - Of a token: no command makes one good again that another ended.
/// - Of a card: no command takes one away. An edit may give it its first type, and an assignment its first engineer, and neither is taken away; a hand back gives it to the program alone, and a take to its caller alone, whoever held it before; a move may accept, decline or withdraw it or give it an engineer, which a move back leaves standing; a reopen takes it to working or intake, whichever role it left, and may give it an engineer that it had not; closed again, it is closed at a new time; and a piece split off is a card of its own, which nothing joins to its card again.
/// - Of the marks on a card: a link added again has another id; a tag may give its card a type, which an untag leaves; and one that a card carried plain may, added again, take effects.
/// - Of the words on a card: a comment withdrawn stands there as withdrawn, and no command makes it stand again; an edit back to the first words leaves it at a later revision; and an ask stays once put, and is settled for good once answered or withdrawn.
///
/// Scenario: each command of the list whose effect is not that it reads is read for whether it declares that it can be undone.
///
/// Expected behavior:
/// - `migrate`, `org create`, `serve` and `card create` are among them;
/// - no such command's declaration has a fault.
#[test]
fn what_a_command_writes_cannot_be_undone() {
    let writing: Vec<&Command> = COMMANDS
        .iter()
        .filter(|command| command.effect != Effect::Reads)
        .collect();

    for words in ["migrate", "org create", "serve", "card create"] {
        let held = writing.iter().any(|command| command.words == words);
        assert!(held, "`{words}` is not among the commands that write");
    }
    for command in writing {
        assert_eq!(
            unreversible(&Undoing::of(command)),
            [""; 0],
            "{}: no command puts back whole what another wrote, so give its entry `reversible: false`",
            command.words
        );
    }
}

/// The census refuses a command that reads and declares that it cannot be undone, and one that writes or destroys and declares that it can.
///
/// Scenario: a command that reads, one that writes and one that destroys are each declared once able to be undone and once not.
///
/// Expected behavior:
/// - the one that reads able to be undone, and the ones that write and destroy unable, have no fault;
/// - the one that reads declared unable to be undone, and the ones that write and destroy declared able, are each refused for that fault alone.
#[test]
fn a_planted_undoing_is_refused() {
    let declared = |effect, reversible| Undoing { effect, reversible };
    for good in [
        declared(Effect::Reads, true),
        declared(Effect::Writes, false),
        declared(Effect::Destroys, false),
    ] {
        assert_eq!(unreversible(&good), [""; 0], "{:?}", good.effect);
    }
    assert_eq!(
        unreversible(&declared(Effect::Reads, false)),
        ["the command reads, and declares that what it does cannot be undone"]
    );
    for effect in [Effect::Writes, Effect::Destroys] {
        assert_eq!(
            unreversible(&declared(effect, true)),
            ["the command writes or destroys, and declares that what it does can be undone"],
            "{effect:?}"
        );
    }
}

/// Returns each flag among `words`, those that a command is typed by.
fn flags_among(words: &str) -> Vec<&str> {
    words
        .split(' ')
        .filter(|word| word.starts_with("--"))
        .collect()
}

/// No command of the list has a flag among its words: a flag belongs to its form, which reads it wherever the line gives it, and the words before it are the command's or its group's.
///
/// Scenario: the words of each command of the list are read for flags; and then those of a planted one, `dev cases --all`.
///
/// Expected behavior:
/// - no command of the list has one;
/// - the planted one is refused for `--all`.
#[test]
fn no_command_has_a_flag_among_its_words() {
    for command in COMMANDS {
        assert_eq!(flags_among(command.words), [""; 0], "{}", command.words);
    }
    assert_eq!(flags_among("dev cases --all"), ["--all"]);
}
