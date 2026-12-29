The built files of the program's pages, embedded when the program is built. It holds them and draws nothing: the app of `ui/app/` draws them, in a browser.

The crate `pages/`, the package `firstorder-pages`, of the row `utils`, whose [hub](../AGENTS.md) its rules join. It gives one list, `FILES`: each file of the app's bundle by its path, its media type and its bytes. The app that draws them is [`ui/app/`](../../../ui/app/AGENTS.md); at which addresses, and with which headers, a program answers them is the host's, in [`serve/pages.rs`](../../hosts/firstorder/src/serve/pages.rs).

## Rules

- **A release build with no bundle fails, and gives the commands that build one; a debug build embeds one page that gives them,** so that no program is released without its pages, and building the workspace needs no Node. Held by [`build.rs`](build.rs), and in CI by the job `program`, which builds a release with no bundle and is refused; the page, by [`embedded.rs`](tests/pages/embedded.rs).
- **A bundle whose index names a file that it lacks, or that holds a file of an ending with no media type, is refused as the crate is built,** since a browser would show an empty page. A new ending is added to [`build/bundle.rs`](build/bundle.rs) in the change that brings the file. Held by [`refused.rs`](tests/pages/refused.rs).
- **What the script judges is a function over texts, in `build/bundle.rs`, and only `build.rs` reads the disk,** so that a test plants a fault with no bundle built. Held by review.

## Map

<!-- begin generated map -->
<!-- end generated map -->
- [`src/lib.rs`](src/lib.rs): `File`, and `FILES`, the list.
- [`build.rs`](build.rs): the script, which finds the bundle and writes the list. [`build/bundle.rs`](build/bundle.rs): what it refuses, and the page of a build with no bundle.

## Language

Owns: no word.

Reads from [`ui/app/AGENTS.md`](../../../ui/app/AGENTS.md): app, page (of the app), bundle.

Never says: lane; ledger.

## Commands

```sh
cargo test --package firstorder-pages  # the crate's tests
```
