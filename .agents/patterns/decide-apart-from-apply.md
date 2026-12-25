# Decide apart from apply

A function that decides returns what it decided, as a value, and does nothing else. One place applies the decision: it writes, it calls outside, it ends the process. The command line is the exemplar in the tree, and a context is built the same way, with a layer for each half.

## Without it

A function that judges and writes in one breath can be tested only by catching what it wrote. Two of them cannot run at once, since their lines would mix. Nothing can sort what they found, drop a repeat, print it in another form or work out one exit status, because by then the lines are out. And a decision that also acts cannot be asked a second time: to ask it is to act.

## In the command line: the commands answer, and the program writes

| Step | Where | What comes back |
|---|---|---|
| answer the words | `answered`, in [`crates/cli/cli/src/answers.rs`](../../crates/cli/cli/src/answers.rs), and the leaf that it runs | an `Envelope`: the result, or the refusal with its fix, and what can be run next |
| write the answer | `run`, in the same file, to the output that it is handed | the status to exit with, which the envelope gives |
| open the output, and end the process | `main`, in [`crates/hosts/firstorder/src/main.rs`](../../crates/hosts/firstorder/src/main.rs) | the status |

What this buys:

- **An answer is tested as a value,** with no process started: the command line's tests hand `run` a buffer.
- **The status is worked out once,** from the answer. A refusal's code gives it, and the writer chooses nothing.
- **The host's tests run the built program** for what it prints, the status that it exits with, and what its commands and its endpoints answer, refusals among them. Beside them stand the use cases over two contexts' stores, the tests of the client's transport against a listener of the test's own, and unit tests under `src/`: [`kinds-and-places.md`](../skills/writing-tests/references/kinds-and-places.md#a-hosts-tests-run-the-built-program) says where each stands.

## In the tool: a check finds, and one place prints

Each check of [`tools/xtask/src/checks/`](../../tools/xtask/src/checks/map.rs) returns its findings, or the failure of a tool that could not judge. `judged`, in [`tools/xtask/src/main.rs`](../../tools/xtask/src/main.rs), prints each finding in the form that was asked for and returns the exit status, and `main` opens the two streams and returns that status. So one finding has three forms, made from the same fields, and a tool that failed is a value of its own, never taken for a pass.

## In a context: the domain decides, and the application applies

[`crates/map.toml`](../../crates/map.toml) gives each half a layer, and says so in the sentence of each.

- `domain` is the pure core. It takes what it needs as values, the time among them, and returns what is to happen: the new facts, or a refusal.
- `application` applies what the domain decided, and talks to ports.
- `api` adapts a transport, and never decides. A host puts the parts together, and decides nothing.

## The rules

- **The value holds the whole decision.** Whoever applies it asks nothing more and chooses nothing: what to write, what to call and the status are all in it.
- **Each thing that is applied has one place that applies it.** One writer of the output, and one place that ends the process.
- **What did not happen is said in the value,** with its reason: a refusal, or a check that could not judge. It is never left out.
- **The decision is tested as a value, and the applier at the edge.** Most tests call the function that decides. A few run the program.
- **A stream goes no further down than the one place that prints.** A function that has something to say returns it; one that goes on after it has something to say is handed the way to say it by the one place that prints, and learns whether it went out.

## What holds it

- OUT-001: the lints `print_stdout`, `print_stderr` and `dbg_macro` refuse a print anywhere.
- `disallowed_methods`, whose list is in [`clippy.toml`](../../clippy.toml), refuses the opening of a standard stream. The one `main` that opens it lifts the lint there, with its reason.
- The lint `clippy/exit` refuses a call that ends the process outside a `main`, which returns its status.
- MAP-001 holds a `domain` crate to importing no other layer, so that it cannot reach a port.
- A function that decides and also writes a file, or calls outside, is held by review.
