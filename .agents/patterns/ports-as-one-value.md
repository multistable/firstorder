# Ports as one value

Code that decides is handed what it needs from outside: as plain values where the outside is only data, and as one value of a port where the outside has to be asked. The program makes the real value once and passes it down as a parameter. Nothing looks a port up, and no global holds one.

## Without it

A function that reads the time, a file or a service in place can be tested only where that hour, that file and that service are. Its tests are slow, they differ from one machine to the next, and a failure does not repeat. A global that a test fills mends the speed and nothing else: the function's signature no longer says what it reaches, a value that nobody set is found on the first real call, and two tests that run at once share the global.

## Where the outside is only data

Most code needs no port. `run`, in [`crates/cli/cli/src/answers.rs`](../../crates/cli/cli/src/answers.rs), takes the program's parts as one value, the words of the command line and the output to write to. `main`, in [`crates/hosts/firstorder/src/main.rs`](../../crates/hosts/firstorder/src/main.rs), makes the parts once, its own version among them, and hands them, the process's words and the standard output; a test hands its own.

The time is data too. Code that needs it takes it as a value, and nothing sleeps: [`clippy.toml`](../../clippy.toml) lists the calls that are refused, each with what to do in its place.

## When a port is earned

A port is a trait that a context's `application` calls and its `infrastructure` implements. It is earned by one of three reasons, or, for a context's store, by the map, as the sentence after them says:

1. two real implementations of it exist;
2. a second one is decided;
3. the outside world stands behind it, and a test needs a stand-in for that world.

A context's store is the one port that the map itself earns: `application` may not import `infrastructure`, so a use case reaches the database through its store's trait, however many stores there are.

Anything else is called directly. Where a test wants to stand in for a part and none of the three holds, split the function into one that decides and one that applies, as [`decide-apart-from-apply.md`](decide-apart-from-apply.md) says, and test the first.

## The parts of a port

- **The trait says what the application needs, in the context's own words.** It is never a copy of a driver's interface: it takes and returns the context's types, and fails in the context's own way.
- **The real value is thin.** It is an adapter: the code of `infrastructure` that implements the port for one outside system. It translates, and decides nothing.
- **A suite says what every implementation must do,** and each one passes it, the stand-in that tests use among them. So a test against the stand-in says something of the real one.
- **The stand-in answers from what the test gave it, and keeps what it was asked,** so that a test asserts what was asked of the outside without the outside.

## How the value arrives

1. The host makes each real value, once.
2. It hands each application its ports: one value for each port, as a parameter.
3. A test calls the same function with the stand-in.

## The rules

- **One value for each port, received and never looked up.** No static, no setter, and nothing that a start-up fills.
- **A need that the trait lacks is a method added to it,** with the stand-in's answer and the suite's case in the same change. It is never a call to the outside in place.
- **The subject is never replaced.** The stand-in stands for the outside world. The code under test is the real code.
- **A context's hub, its `AGENTS.md`, names each port, and which of the three reasons earned it, or that the map earns it.**
- **Policy and settings arrive the same way.** A `domain` reads no file, no setting and no clock: each is a value that its caller passes.

## What holds it

- `disallowed_methods`, whose list is in [`clippy.toml`](../../clippy.toml): the clock, sleep and the two standard streams are refused wherever they are called, and lifted in the one place that owns each.
- MAP-006: a driver is named only by the crates that [`deny.toml`](../../deny.toml) lists on its line.
- MAP-001: the layer `ports` imports `domain` and `wire` alone, and `domain` imports no layer at all.
- That a port is earned, that it arrives as one value, and that no global holds one: held by review.
