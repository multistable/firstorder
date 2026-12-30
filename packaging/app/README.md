# The app at the forge

[`manifest.json`](manifest.json) is the app through which firstorder is to reach repositories on GitHub: the rights that it asks for, the events that it hears, and the two addresses of the program's that GitHub calls. Whoever runs firstorder registers an app of their own from it, by the five steps below.

**Nothing uses an app yet,** and [what is not built](#what-is-not-built-yet) says what is missing: one that is registered today can be looked at, and does nothing. This page says what each right is asked for.

Every team that installs an app approves its whole list of rights, and is asked again when a right is added, so the list stands in this one file. A test holds it to a list written by hand, and holds the events to those that [the program reads](../../crates/contexts/landing/infrastructure/src/deliveries/events.rs).

## Registering one

An owner of the organisation at GitHub does this, or someone who may manage all of its apps. The second step needs `jq`.

1. **Make a secret for the deliveries.** Make a long random text in your secret store. GitHub signs each delivery with it, so that the program can tell GitHub's deliveries from anyone else's.
2. **Print the address, and open it.** Write the host at which your firstorder is reached, and the name of your organisation at GitHub, between the quotes of the first line. Run both commands from the repository's root:

   ```sh
   host='' organisation=''
   jq --raw-output --arg host "$host" --arg organisation "$organisation" '
     def asks($name; $value): "\($name)=\($value | tostring | @uri)";
     def yours: sub("^https://firstorder\\.example/"; "https://\($host)/");
     if $host == "" or $organisation == "" then
       "Write your host and your organisation at GitHub, each between its quotes.\n" | halt_error(1)
     else
       [ asks("url"; .url), asks("public"; .public),
         asks("webhook_active"; .hook_attributes.active),
         asks("webhook_url"; .hook_attributes.url | yours),
         asks("callback_urls[]"; .callback_urls[] | yours),
         asks("request_oauth_on_install"; .request_oauth_on_install),
         (.default_permissions | to_entries[] | asks(.key; .value)),
         asks("events[]"; .default_events[]) ]
       | "https://github.com/organizations/\($organisation | @uri)/settings/apps/new?\(join("&"))"
     end' packaging/app/manifest.json
   ```

   The address opens GitHub's form for a new app, filled in. It holds no secret.
3. **Create the app.** Give it a name, and paste the secret of the first step as its webhook secret. Before you create it, compare the rights with [the table below](#what-each-right-is-for), and see that the callback address and the webhook's are both on your host.
4. **Keep its keys.** On the app's own page, make a private key and a client secret. Put both in your secret store, and then delete the file that GitHub downloaded with the key. Write down the app's id and its client id, which are no secrets.
5. **Install it** on the repositories that you choose, and authorise it where GitHub asks.

An app that is not public, as this one is not, can be installed only on the account that owns it: make it public, on its own page, where repositories of another account are to be reached through it too.

**What the program is then given.** The secret of the deliveries goes to the front, which checks each delivery with it, and the client secret to the engine, which trades a consent's code with it: [the chart of a cell](../../charts/firstorder/README.md#the-keys-by-holder) names the value of each. The private key is to go to the engine alone, through a key service. None of this is taken yet, as [the last section](#what-is-not-built-yet) says, so keep them in your secret store.

## What each right is for

| Right | It is asked for so that firstorder can | What to know of it |
|---|---|---|
| **Actions**, read | let an agent that builds a card read the log of a job that failed on that card's change | It opens the log of every run of the repository to that agent, and the files that a run keeps. It never starts, stops or runs one again |
| **Checks**, read | read what CI found of a commit | It writes no check, and runs none again |
| **Commit statuses**, write | read the statuses that your rules require, and set its own [mark](../../docs/spec/landing.md#language) on a commit that may merge | No agent is given this right to write |
| **Contents**, write | push an agent's work to the branch of its card, and merge | GitHub cannot limit it to some branches, so **protect your default branch**: a rule of yours binds the app too, unless the rule lets the app pass it by |
| **Deployments**, read | see what is deployed where | It deploys nothing |
| **Issues**, read | hear the comments on a pull request, which GitHub counts as an issue's | It opens every issue of the repository to reading. It writes to none, and acts on none |
| **Metadata**, read | read the rules of your branches, and whether an account may write | It changes neither |
| **Pull requests**, write | open one, comment on it and label it | GitHub counts an approval under it as well. firstorder gives none |

- **What an agent is given.** In the design an agent never holds the app's key. Each of its turns is given a token of its own, for its card's repositories alone and with fewer rights than the app's: only one that builds may write, or read a log. [The threat model](../../docs/security/threat-model.md) says what whoever took the app's key could reach.
- **What is not asked for.** Without `Workflows`, GitHub refuses a push that changes a workflow's file, an agent's too. Without `Administration`, the app changes no setting of a repository and no rule.
- **What your authorisation is for.** At the fifth step GitHub asks you, and not only your organisation, to authorise the app. firstorder is to ask GitHub one thing with it: whether the installation is yours.
- **Two events are not in the file:** `installation` and `installation_repositories`. GitHub sends both to every app, and no app can ask for them.

## What is not built yet

- **Nothing takes a delivery.** No endpoint answers at `/v1/deliveries/github`, so each delivery fails, and GitHub's page of the app says so.
- **Nothing takes a consent.** None answers at `/v1/installations/callback/github` either, so the fifth step ends at an address of yours that is not found. The app is installed all the same.
- **Nothing acts as the app.** The program takes neither its key nor its ids. `serve` takes neither of the two secrets, so a part to which the chart passes one does not start.
