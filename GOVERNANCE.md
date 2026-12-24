# Governance

## Who holds firstorder

firstorder is owned and published by the organisation that holds its repository on GitHub. It has one maintainer today.

The holder of the name firstorder is the maintainer who started firstorder, until this page names a body that holds it. [`TRADEMARKS.md`](TRADEMARKS.md) says how the name may be used.

## Who decides what

- **The maintainer** approves firstorder's intent, which [the charter](docs/charter.md) states, its public contracts, each release and each change to who may approve one.
- **The open-source project's agents** write changes and merge them, as below. [`CONTRIBUTING.md`](CONTRIBUTING.md) says how a reader tells what an agent wrote.
- **Whoever administers the repository,** the maintainer today, can change the rules that guard `main`.

## The rules that guard `main`

- A change arrives by pull request, and is squashed when it merges. Deletion and force pushes are refused.
- Review threads are resolved before a change merges.
- A change to a held path waits for the maintainer's approval on GitHub where someone else opened it. The held paths are the files that judge a change, the page of the contexts and the licences: [`.github/CODEOWNERS`](.github/CODEOWNERS) lists them.
- The maintainer, as the repository's administrator, can merge a pull request past the rule on reviews, its open threads included. The open-source project's agents work under the same account, so for them it is this page that forbids it, and not GitHub. Deletion and force pushes are refused to everyone.

## Who merges

The maintainer has authorised the open-source project's agents to merge a change once its checks pass and someone who did not write it has read it. They open and merge their changes under the maintainer's account. An agent approves no review. Every release waits for the maintainer in person.

## How to propose a change

A proposal is an issue. It says the problem, the principle of [the charter](docs/charter.md) that it serves, and what it removes: a mechanism, an option or a word is added only if it removes more than it adds. A maintainer decides, says the decision on the issue, and writes its reason in a [record](docs/decisions/README.md) where a reader will ask why.

## How someone becomes a maintainer

The maintainers may ask a person whose changes and reviews have been taken over time to become one. An invitation that is accepted is written in a record, and this page says how many maintainers there are.

## firstorder stays open source

firstorder's own code is licensed under Apache-2.0, and stays under an open-source licence: one that the Open Source Initiative approves. Every release of firstorder, and every file of firstorder's own in the path of a request or a turn, is published under one open-source licence, which today is Apache-2.0, with no enterprise edition and no second licence of firstorder's own. What a release carries of other authors stays under its authors' licences, which the release's notices list.

Apache-2.0 would permit firstorder's own code to be relicensed. This statement is the commitment not to: firstorder's owner and its maintainers will not relicense firstorder's own code, or any part of it, under a licence that the Open Source Initiative does not approve, and will not publish a version of firstorder under one. No contributor is asked to sign any agreement beyond Apache-2.0 and the Developer Certificate of Origin.
