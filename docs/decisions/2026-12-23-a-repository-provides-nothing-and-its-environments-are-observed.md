# A repository is worked on as it is: it provides nothing, it is read from its default branch, and its environments are observed and never driven

Status: accepted

## Context

- **What the policy says of a repository today.** The file `repositories.toml` lists the repositories that a change may touch, each with its name, the statuses that it requires, how it merges and the statuses that report its apply. The order of its entries is the order in which a change lands: landing's law 5, in [`docs/spec/landing.md`](../spec/landing.md), and [`crates/wire/src/policy/repositories.rs`](../../crates/wire/src/policy/repositories.rs).
- **Configuration becomes objects of one API,** which have no order of their own: [`2026-12-23-one-api-with-three-faces-and-one-shape-of-object.md`](2026-12-23-one-api-with-three-faces-and-one-shape-of-object.md).
- **The forge already holds most facts about a repository:** its description, its default branch, that branch's required statuses and its deployments. A fact typed again beside the forge's is a second copy that drifts.
- **Opening a checkout is not safe.** Settings, hooks, tool servers and a model's address that a repository holds can run code, or send a key elsewhere, as soon as an agent's tools load them, before anyone is asked to trust them. A build file that a repository names is code that runs on whatever builds it, from a branch that an agent may have written.
- **A card may touch several repositories in one checkout,** and a team's delivery pipeline is its own.

## Decision

- **A repository is an object of the API,** connected by a person's act, on a screen, by command or by the provider; never by the forge's events, since the engine writes no policy. It needs its id, and its name at the forge where the id is not it. Every other field has a default, and where the forge holds the fact, the default is to read it there when it is needed:

  | Field | Left out, it is |
  |---|---|
  | `about`: one sentence, for an agent that has never seen the repository | the forge's description of it |
  | `rank`: its place in the landing order; lower lands first | after every repository that has one, in the order of connecting |
  | `agents`: whether an agent may open pull requests there: `write`, `read` or `none` | `write` |
  | `required`: the statuses that a change must have before it lands | the named statuses that the default branch itself requires, read at each landing |
  | `merge`: `direct`, or `queue` | `direct` |
  | `method`: `squash`, `merge` or `rebase`. A rebase is refused where the branch asks for signed commits | `squash` |
  | `applied_by`: the beginning of the name of the status that reports an apply | absent: a change has landed at its merge |
  | `environments`: an entry where one needs more than the forge says | the environments that the forge's deployments report |

- **`rank` replaces the file's order,** since an object has none. A folder that is applied keeps its order, and its applier derives each rank from it, so that nobody types the order twice. Two repositories of one rank land in the order of their ids.
- **Access is given twice, on purpose.** Whoever owns the forge's organisation consents in a browser to what the program's app may reach, which no API can do on a team's behalf; the organisation then says which of those repositories its boards work on. A repository that the app no longer covers is shown so, and its turns are refused with that reason. The app's permissions are settled before its first installation, since one added later needs every installation's approval again.
- **A repository provides nothing,** and names no image or build file. A turn's environment is found, rung by rung, each used only where the one before falls short:
  0. the pool's image, with git, a shell and the common toolchains, and the commands found in the checkout;
  1. that, at the versions that the repository already pins in its version files, a development container's features read as hints and never run;
  2. that, after the repository's own `setup` command, run inside the turn's sandbox with the turn's reach and no more;
  3. an image of the pool's own, built from the release's.
- **A repository may say what belongs to it** in one optional file, `.firstorder/repository.toml`: the paths that a person must approve or merge, or that no agent may touch; its `setup` and `prove` commands; and where its guides are. It is read from the default branch alone. It may tighten what the organisation's policy asks and never loosen it. A pull request that edits it is judged by the copy already on the default branch. Only the forge's plain answer that there is no such file means the defaults; a read that fails in any other way waits and is tried again; and a file that does not parse means that a person merges.
- **A checkout is input.** A turn starts its agent with nothing loaded from the checkout: no settings, hooks, tool servers, rules files or model address. The repository's guides are told to the session as they stand on the default branch, at one commit. Hidden text from outside the team (Unicode's tag characters and direction controls) is flagged and kept in the record as it was given. A forge's metadata never reaches a shell: branch names, titles and paths are passed as arguments.
- **Environments are observed, never driven.** An environment is whatever the forge's deployments name. An entry adds `observed_by` (another named status that reports it), `reach` (how a person opens it) or `keeps`: `later`, where it keeps the repositories ranked after this one from landing until it passes, or `done`, where it keeps the card from closing until it passes. A deployment is a check on the card, `deployed/<repository>/<environment>`, set pending in the unit that records its repository's landing, and passed when a deployment of that commit is observed. An environment of pull requests' heads is a preview, recognised and not declared. The program never applies infrastructure and never starts a deployment or a promotion.
- **An agent is told the system it works in.** A turn's briefing carries a map of the organisation's repositories, generated from their objects: each one's `about`, rank and environments, and which of them the card may touch.

## Alternatives

- **The order of a file.** Refused: an object of an API has no file order, and a list kept beside the objects would be a second copy of the order.
- **A path to a build file in each repository.** Refused: it runs code from a branch on whatever builds it, images for several repositories in one checkout cannot be combined, and the ladder above needs nothing typed.
- **A repository that must hold a file before it can be worked on.** Refused: every team would write a file before its first card, to say what the defaults say.
- **Guides and settings read from the checkout.** Refused: a branch that one agent wrote would change what the next agent is told, and what its tools run.
- **Connecting every repository that an installation covers.** Refused: the forge's owner and the organisation each say what they allow, and an event of the forge would otherwise write policy.
- **Deploying or promoting.** Refused: a team's pipeline is its own, and a program that drives it must hold the credentials to every environment.

## Consequences

- Landing's law 5 changes: the order becomes `rank`, and the file keeps its order only as the source from which an applier derives it.
- A team whose `setup` is slow pays for it on every turn. Each turn records how long its setup took, and a cache of a prepared checkout is built when that number says that it pays.
- A repository's own services, such as a database for its tests, are started inside its sandbox by `setup`, or beside it by a pool's chart, and asked of nothing else.
- Not built yet: the object, `rank`, `about`, `agents`, `method`, environments, the repository's file, the ladder, the checkout's rules and the map of repositories. The change that brings each writes its rule where it is judged: the order, the method and the environments into landing's page, [`docs/spec/landing.md`](../spec/landing.md); the repository's file, the ladder and the checkout's rules into the hub of the crate that starts a turn. Each points here.
