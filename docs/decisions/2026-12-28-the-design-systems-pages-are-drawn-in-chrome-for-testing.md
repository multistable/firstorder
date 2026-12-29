# The design system's pages are drawn and measured in one browser, Chrome for Testing's headless shell

Status: accepted

## Context

- **What the rules of the design system need.** Some of them say how a page looks once a browser has laid it out: whether a line wraps, how high a row stands, whether a focus ring is cut off. Reading the sheets does not answer them. A check of such a rule needs a browser's own layout, and the same browser on every machine.
- **The browser's terms.** Chrome for Testing is the build of Chrome that Google publishes for automated tests and browser automation, and its headless shell is the program of it that opens no window. In the archive of version 153.0.8010.12 that [`tools/xtask/tools.toml`](../../tools/xtask/tools.toml) pins, the file `ABOUT` names the program Google Chrome, reserves all rights to Google and points at Chrome's terms of service; the file is outside this repository. Those are terms of service for the program as Google builds it, and not an open-source licence. The program is built from Chromium, which is open source, and the archive's file `LICENSE.headless_shell` gives the licences of its parts.
- **What the program needs of it.** The program needs no such browser to operate. This browser is a tool of the door, as Terraform and the formatters are.

## Decision

- **The member `ui` draws and measures its pages in Chrome for Testing's headless shell alone,** pinned in [`tools/xtask/tools.toml`](../../tools/xtask/tools.toml) by its version, by the hash of each machine's archive, by the hash of the program in it, and by a digest of the program's whole folder, since the program reads the files beside it.
- **The door fetches Google's own build.** Every contributor's set-up, `cargo xtask doctor --install`, fetches it from its maker's own store, and this repository holds none of it.
- **The door only runs it.** It draws this repository's own pages with it, gives no copy of it to anyone and changes nothing in it.
- **A contributor whose rules allow only open-source tools cannot run the member `ui`,** nor `doctor --install`, which installs every pinned tool.

## Alternatives

- **Firefox.** Its licence is the Mozilla Public License 2.0, an open-source one. Refused for now: the maintainers chose the engine that Chrome has, and a check in Firefox alone would leave the people whose browser has that engine to find its faults.
- **Both at once.** Refused: a second drawing of every page is a cost paid before anyone has reported a page that differs between the two.
- **Chromium, as its own project builds it.** It is the open-source project that Chrome is built from. Refused: its project gives builds of single revisions, on a best-effort basis by its own word, and none of a release.

## Consequences

- Every contributor's set-up fetches one more program that is not open source, after Terraform ([the record](2026-12-25-the-modules-are-checked-with-terraform-alone.md)).
- A page may be right in this browser and wrong in another: no check sees it.
- What holds the decision: the pin in [`tools/xtask/tools.toml`](../../tools/xtask/tools.toml), with its comment, and the member `ui` in [`members.toml`](../../members.toml).
