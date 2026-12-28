# Look before you act

An act on the outside world first looks at what is there, as it acts, and is judged on that look. So an act that is asked twice is done once, and no decision is carried out on facts that have changed since it was made.

## Without it

A program that acts on what it read a while ago acts on a world that has moved: the tests went red, a person took the work over, a newer commit was pushed. A program that stops between acting and recording that it acted does the act again when it wakes. And a command that destroys at once leaves a caller who only wanted to know what it would do with no way to ask.

## Three forms

### An act that may be asked again

Whatever starts an act may start it twice: a retry after a lost answer, a second program that took over from a frozen one. So the act is written to be asked twice.

1. Look outside for what an earlier try did.
2. Judge again, on that look.
3. Act once, under a key or a name that follows from what is being done, so that the outside answers a second request with the first one's result.
4. Record what came of it.

### A decision that leans on outside facts

Read every fact first, then judge, and list every reason, never only the first. Then pin the act to exactly what was judged: the commit, the version, the bytes. Where what is there is no longer what was judged, the act is void. It is never adjusted to fit.

### A command that destroys

A command that destroys takes `--yes`. Without it, the command answers with what it would do, and does nothing. So a caller looks before the program acts.

## In the tree

The repository's own tool keeps all three for the programs that its checks run.

- **Asked again.** `cargo xtask doctor --install` looks at what the checkout holds, and fetches only a tool that is not there as it is pinned. Each archive's program, or the whole folder that it is in where its row gives a `tree`, stands in a folder that is named by the archive's hash, and nothing else of the archive is written, so two installs at once, and one after them, come to the same place: [`tools/xtask/src/doctor.rs`](../../tools/xtask/src/doctor.rs).
- **Pinned to what was judged.** [`tools/xtask/tools.toml`](../../tools/xtask/tools.toml) pins each tool by the hash of its archive, by the hash of the program in it, and by that of the program's whole folder where its row gives a `tree`. An archive of other bytes is not unpacked, and the bytes of the program, and of that folder, are read before each use, so that what runs is what was pinned.
- **Said before it is done.** `cargo xtask doctor` alone says what is out of place, and changes nothing.

## The rules

- **The look and the act are done together.** No fact that the act relies on was read before the act began.
- **The act names what was judged,** so that the outside refuses it when that has changed.
- **An act is safe to repeat.** Its key, or its name, follows from what is being done, never from when.
- **A notice says where to look, and never what is true.** What a webhook or a message announces is read from its source before anything is done about it.
- **The look is the outside's own answer,** never the program's memory of what it asked for.

## What holds it

- PIN-001, for the tool's pinned programs. Its test is `the_checks_run_the_pinned_tool`, which runs two installs at once.
- Everywhere else: held by review.
