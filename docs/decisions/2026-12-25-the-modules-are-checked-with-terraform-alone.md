# The modules are checked with Terraform alone, and written in the language that Terraform and OpenTofu both read

Status: accepted

## Context

- **What the modules need.** The Terraform modules under [`terraform/`](../../terraform/AGENTS.md) are checked by a member of the door, which formats, validates, lints and tests each one with no cloud and no registry. Those checks need a program that reads the modules' language: Terraform, or OpenTofu, the fork of it that began from Terraform's last release under the Mozilla Public License 2.0.
- **Terraform's licence.** Terraform from version 1.6.0 is under the Business Source License 1.1, as the file `LICENSE.txt` in the archive of Terraform 1.17.3 that [`tools/xtask/tools.toml`](../../tools/xtask/tools.toml) pins says; the file is outside this repository. That licence is source-available, and not an open-source licence. It grants the right to copy, modify, redistribute and make non-production use of the program, and its Additional Use Grant allows production use that does not offer the program to third parties, hosted or embedded, in order to compete with its maker's paid versions. Each version changes to the Mozilla Public License 2.0 four years after it is published.
- **What the program needs of it.** The program needs no Terraform to operate. Terraform is a tool of the door, as the formatters, the linters and the checkers of the other members are.
- **Who writes a module.** A team that hosts the program in its own cloud account runs the modules with the tool that it has, which may be Terraform or OpenTofu.

## Decision

- **The door checks the modules with Terraform alone,** pinned in [`tools/xtask/tools.toml`](../../tools/xtask/tools.toml) by its version, by the hash of each release's archive, and by the hash of the program in it.
- **The door fetches HashiCorp's own program.** Every contributor's set-up, `cargo xtask doctor --install`, fetches it from its maker's releases, and this repository holds none of it.
- **That use is within the licence's grant.** The program is run to check this repository's own modules, which is no offering of it to anyone.
- **The modules' linter comes under the same licence.** The member also lints the modules with tflint, which the set-up fetches from its maker's releases. Its README says that some files of the project are under the Business Source License 1.1, and that its released programs are bound by that licence and by the Mozilla Public License 2.0. It is run to lint this repository's own modules, which is no offering of it to anyone.
- **A contributor whose rules allow only open-source tools cannot run the member `terraform`,** nor `doctor --install`, which installs every pinned tool. Of the other members, `ui` alone needs a tool that is not open source: [its browser](2026-12-28-the-design-systems-pages-are-drawn-in-chrome-for-testing.md).
- **The modules are written in the language that Terraform and OpenTofu both read.** A module uses nothing that one of the two reads and the other does not.
- **OpenTofu is not checked yet.** A report from one of its users that a module does not work with it is a fault, and it is mended. OpenTofu becomes a second check of the member when a user asks for one.

## Alternatives

- **OpenTofu alone.** Its licence is the Mozilla Public License 2.0, an open-source one. Refused for now: the maintainers chose Terraform, and a check with OpenTofu alone would leave the users of Terraform to find its faults.
- **Both at once, from the first module.** Refused: a second check of every module is a cost paid before any user of OpenTofu has asked for it. The language that both read keeps it a check to add, and not a rewrite.
- **Terraform at its last release under the Mozilla Public License 2.0, 1.5.7.** Refused: it lacks `terraform test`, which came in 1.6.0, and with it the tests that plan a module in the door.

## Consequences

- Every contributor's set-up fetches two programs that are not open source, Terraform and the modules' linter, and a contributor bound to open-source tools alone cannot run every check of a change.
- A module may work with Terraform and fail with OpenTofu until a user says so: no check sees it.
- What holds the decision: the pin in [`tools/xtask/tools.toml`](../../tools/xtask/tools.toml), with its comment; the member `terraform` in [`members.toml`](../../members.toml); and the rule of [`terraform/AGENTS.md`](../../terraform/AGENTS.md) that points here. That a module uses only the language that both read is held by review.
