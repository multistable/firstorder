# The app at the forge

[`manifest.json`](manifest.json) is the app through which firstorder is to reach repositories on GitHub: the rights that it asks for, the events that it hears, and the two addresses of the program's that GitHub calls. Whoever runs firstorder registers an app of their own from it, by the five steps below.

**An app does nothing yet,** and [what is not built](#what-is-not-built-yet) says what is missing: the program can take the deliveries of one that is registered today, and keeps none of them. This page says what each right is asked for.

Every team that installs an app approves its whole list of rights, and is asked again when a right is added, so the list stands in this one file. **The list may still grow before the first release,** and an app that was registered by then would have to ask for the new right too.

A test holds the events of the file to those that [the program reads](../../crates/contexts/landing/infrastructure/src/deliveries/events.rs), and each other field to a value written by hand. So an event that the program comes to read, and that the file does not ask for, fails that test.

## Registering one

An owner of the organisation at GitHub does this. Someone who may manage all of its apps can do the first four steps; the fifth may need an owner. The second step needs `jq`.

1. **Make a secret for the deliveries.** Make a long random text in your secret store. GitHub signs each delivery with it, so that the program can tell GitHub's deliveries from anyone else's.
2. **Print the address, and open it.** Between the quotes of the first line, write the host at which your firstorder is reached, as `firstorder.example.org`, with no `https://` and no `/`; and the name of your organisation at GitHub, as the address of its page there has it. Run both commands from the repository's root:

   ```sh
   host='' organisation=''
   jq --raw-output --arg host "$host" --arg organisation "$organisation" '
     def asks($name; $value): "\($name)=\($value | tostring | @uri)";
     def yours: sub("^https://firstorder\\.example/"; "https://\($host)/");
     if $host | test("\\A[A-Za-z0-9.-]+(:[0-9]+)?\\z") | not then
       "Write your host alone between its quotes, as firstorder.example.org: no https://, no slash and no space.\n" | halt_error(1)
     elif $organisation | test("\\A[A-Za-z0-9-]+\\z") | not then
       "Write the name of your organisation at GitHub alone between its quotes, and not the address of its page.\n" | halt_error(1)
     else
       [ asks("url"; .url), asks("public"; .public),
         asks("webhook_active"; .hook_attributes.active),
         asks("webhook_url"; .hook_attributes.url | yours),
         asks("callback_urls%5B%5D"; .callback_urls[] | yours),
         asks("request_oauth_on_install"; .request_oauth_on_install),
         (.default_permissions | to_entries[] | asks(.key; .value)),
         asks("events%5B%5D"; .default_events[]) ]
       | "https://github.com/organizations/\($organisation)/settings/apps/new?\(join("&"))"
     end' packaging/app/manifest.json
   ```

   The address opens GitHub's form for a new app, filled in. It holds no secret.
3. **Create the app.** Give it a name, and paste the secret of the first step as its webhook secret. Untick *Allow wildcard matching* under the callback, which GitHub's form ticks by itself: with it, the code of a consent could be sent to any path or subdomain that matches, and not to the callback alone. Before you create it, compare the rights with [the table below](#what-each-right-is-for), and both addresses, whole, with these, where `<host>` is yours:
   - the callback: `https://<host>/v1/installations/callback/github`;
   - the webhook: `https://<host>/v1/deliveries/github`.
4. **Keep its keys.** On the app's own page, make a private key and a client secret. Put both in your secret store, and then delete the file that GitHub downloaded with the key. Write down the app's id and its client id, which are no secrets.
5. **Install it** on the repositories that you choose, and authorise it: GitHub asks for both by one button.

**What the program is then given.** The secret of the deliveries goes to the front, which checks each delivery with it, and the client secret to the engine, which trades a consent's code with it: [the chart of a cell](../../charts/firstorder/README.md#the-keys-by-holder) names the value of each. The private key is to go to the engine alone, through a key service. The front takes the first today, once [the chart's page](../../charts/firstorder/README.md#the-keys-by-holder) says that it may be given, and the engine the second, with the app's client id beside it. Nothing takes the private key yet, as [the last section](#what-is-not-built-yet) says, so keep it in your secret store.

## What each right is for

| Right | It is asked for so that firstorder can | What to know of it |
|---|---|---|
| **Actions**, read | let an agent that builds a card read the log of a job that failed on that card's change | It opens the log of every run of the repository, and the files that a run keeps. It never starts, stops or runs one again |
| **Checks**, read | read what CI found of a commit | It writes no check, and runs none again |
| **Commit statuses**, write | read the statuses that your rules require, and set its own [mark](../../docs/spec/landing.md#language) on a commit that may merge | GitHub limits it to no name, so the app could also set a status that your CI is to set. **In a rule that requires a status, name the app that sets it.** No agent is given this right to write |
| **Contents**, write | push an agent's work to the branch of its card, and merge | GitHub limits it to no branch and no tag. It also makes, changes and deletes tags and releases, and starts each workflow that listens for `repository_dispatch`. **Protect your default branch, and the tags that release too.** A rule of yours binds the app, unless the rule lets the app pass it by; the first point below says which rule on approvals does |
| **Deployments**, read | see what is deployed where | It deploys nothing |
| **Issues**, read | hear the comments on a pull request, which GitHub counts as an issue's | It opens every issue of the repository to reading. It writes to none, and acts on none |
| **Members**, read | ask whether whoever gave a consent owns the organisation that the app was installed on, before an installation counts as theirs | One question alone uses it, about the person who gave the consent, asked as that person. It opens the list of everyone in the organisation too, which firstorder never asks for. No agent is given this right, and on a person's own account it opens nothing. Where an organisation does not let the app have it, firstorder cannot tell whose the installation is, and takes it for nobody's |
| **Metadata**, read | read the rules of your branches, and whether an account may write | It changes neither |
| **Pull requests**, write | open one, comment on it and label it | It also approves a pull request, and dismisses a review. firstorder does neither. Of the agents, only one that builds a card is to have this right to write |

- **Which rule on approvals binds the app.** One that only counts them takes the app's own for one, on a pull request that a person opened: so one that asks for a single approval does not bind it. One that asks for the approval of a code owner, or of a team that it names, over every path does: a code owner is a person or a team, and an app is neither. Have it dismiss an approval once a later push changes what was approved, since the app can push to a pull request after a person approved it.
- **What an agent is given.** In the design an agent never holds the app's key. Each of its turns has a token of its own, for its card's repositories alone and with fewer rights than the app's: only one that builds may write, or read a log. In a cluster, [an agent's one way out](../../docs/security/architecture.md#the-egress-one-way-out) adds that token to its calls, and lets through only those on a list, which are fewer than the token allows. [The threat model](../../docs/security/threat-model.md) says what whoever took the app's key could reach.
- **What is not asked for.** Without `Workflows`, GitHub refuses a push that changes a workflow's file, an agent's too. Without `Administration`, the app changes no setting of a repository and no rule.
- **Two events are not in the file:** `installation` and `installation_repositories`. GitHub sends both to every app, and no app can ask for them.

## The other four fields

- **`url`** is the page that GitHub shows as the app's home: this repository.
- **`public`** is false, so that the app can be installed only on the account that owns it. Where repositories of another account are to be reached through it too, make it public on its own page: anyone at GitHub may then install it and authorise it.
- **`active`,** in `hook_attributes`, is true, so that GitHub sends the app's deliveries.
- **`request_oauth_on_install`** is true, so that at the fifth step GitHub asks you, and not only your organisation, to authorise the app. firstorder is to ask GitHub one thing with it: whether the installation is yours, [as law 36 says](../../docs/spec/landing.md#laws). GitHub then sends your browser back to the callback with a code, the installation's number, and the state that your browser came with: one of 400 characters comes back whole. Where the app is installed already, its install address brings nobody back.

## What is not built yet

- **No delivery is kept.** A front that was given the secret answers at `/v1/deliveries/github`, and tells GitHub's deliveries by it. But nothing says yet which organisation of the program's an installation of the app is for. So each delivery that names an installation is answered with the status 503 and the code `no_route`, and GitHub's page of the app shows it as failed. A front that was given no secret answers each with 404 and `no_object`. [The answers](../../docs/spec/landing.md#laws) stand in one table, under law 24.
- **Nothing takes a consent.** None answers at `/v1/installations/callback/github` either. So the fifth step ends at a refusal of the program's, with the status 422 and the words "No endpoint answers `GET /v1/installations/callback/github`." The app is installed all the same, and you did nothing wrong.
- **Nothing acts as the app.** The program holds the code that mints a token, and nothing that runs calls it: it takes neither the app's private key nor the app's id. An engine that was given the client id and the client secret asks GitHub whose an installation is, once a consent is kept, and nothing keeps one yet: so it has nothing to ask.
