# Nothing enters a board except through one of its channels, and a desk is a channel at an outside system

Status: accepted

## Context

- **Who creates a card today.** A person, from a page, the command line or a connector; an extension; a turn; a laptop's session; and the program itself: the command table and the word **accept** of the board's page, [`docs/spec/board.md`](../spec/board.md). Two connectors are known to the caller, in [`crates/wire/src/access.rs`](../../crates/wire/src/access.rs), and the map holds a row for providers, `desks`, in [`crates/map.toml`](../../crates/map.toml).
- **What a tag does with what comes in.** A tag's **route** sends the cards that it brings to its lead, and its **cap** says how many it may bring to a board a day: the board's page. A route is about a tag's cards, whichever way they came in.
- **Nothing says where a request came from,** how much may come from one place, or who owns what comes from there. A team cannot count which of its ways in brings work worth doing, nor which brings failure demand: work caused by something that was not done right.
- **Work comes from more than people.** A routine that looks at an error tracker each morning, or a program that creates a card for what it finds, makes demand as a person does.
- **What waits on a person is a fact, and no timer reminds them of it:** [`2026-12-20-a-wait-on-a-person-is-a-fact-and-no-timer.md`](2026-12-20-a-wait-on-a-person-is-a-fact-and-no-timer.md). This record narrows it, as the last point of its Decision says.

## Decision

- **Nothing enters a board except through one of its channels.** A channel is an object of its board that says where demand comes from, what that demand becomes, how much of it there may be, and who owns it. It is one of four kinds:
  - `direct`: the board's own people and their agents, on a screen, by command or by the API; every board is made with it;
  - `desk`: a place at an outside system, such as a chat's channel, a tracker's team or an error tracker's project;
  - `routine`: an agent that looks for work on a calendar;
  - `program`: an extension or an automation that creates cards by the API.
- **A channel says** its `owner`, who is a maintainer of its board; who owns a card that comes through it (the requester, where they may own, or the channel's owner); what a request becomes; whether it is failure demand; how the same request is known again (a key and a window: by default the outside system's own key, for 48 hours); and its limits, cards a day and money a month.
- **Every card names its channel, from its first line and for life,** and is counted by it: what came in, what share was accepted, declined or the same again, what share was failure demand, what it cost and how long it took.
- **An extension or an automation must be named.** One that creates a card is refused unless a `program` channel of that board names it. A turn creates cards through its own card's channel.
- **Qualifying is the board's, not the channel's.** A request lands at intake, and its acceptance is the commitment; declining it, with the reason, is an ordinary outcome. A channel only sets the defaults.
- **The same request twice is one card.** Under the board's lock, a new request's key is looked up among the channel's open cards; a match inside the window is recorded on that card and makes none. A reply in a card's own place is its conversation, and never a new request.
- **A full channel refuses, and says so.** Over its cards for a day it tells the requester in their place. At its money for a month no turn begins for the cards that it brought, it takes nothing more, and its owner is asked to raise the limit.
- **Reporting back is owed to whoever asked,** in the place where they asked: an acknowledgement at once, then the status at acceptance, at a decline and at done, then the result.
- **A routine's run is a card,** made once for each scheduled time and accepted as it is made, since a maintainer declared the routine. It is an investigation. For what it finds it creates cards through the same channel, one card for each finding. A routine's next time is a due row that flow keeps, as it keeps a card's due time, and no clock polls. A time that comes while a run is open is skipped, and a second skip in a row tells the channel's owner.
- **A channel can be paused and resumed.** Work that it already brought goes on.
- **A desk is a channel through a provider:** an outside system that the program can hear and tell, a chat, a tracker or an error tracker, with Slack, Linear and Sentry the first. An **installation** is the program's app installed at a provider for one organisation, consented to in a browser, and bound to the organisation whose member began the consent and to no other. A **place** is where one card lives at a desk, and an **identity** is a person's account at a provider.
- **A provider has no rights of its own.** What a person did outside becomes one of the board's commands, as that person, judged like anyone's. A provider does five acts and states two facts:
  - `verify` that a delivery came from the provider, `hear` a kept delivery into commands, `acknowledge` the person at once, `tell` one line of the log to one place, exactly once, and `observe` a place as it stands;
  - its `capabilities`, which a desk's behaviours are checked against when it is made, and its `limits`, its rates and the time within which a delivery must be answered.
- **The log is the record.** A provider is never read to learn what is true. A delivery is verified, kept and acknowledged within the provider's limit, and judged afterwards. An echo of the program's own act changes nothing. A refused edit outside is set back, with the reason. A place is compared with its card and told again, by code that every provider shares, at four moments: when the engine starts, when a write that failed can be made again, when a delivery cannot be applied as it stands, and when someone asks. No timer repairs.
- **A person is never guessed.** An account is matched to a member by an address that the provider verified, only within the installation's own workspace, and then bound to the provider's own id. Anyone else is answered once with a link that connects their account after they sign in. Someone unknown is a guest where the desk admits guests, and nobody elsewhere.
- **Words from outside are data.** What a stranger writes reaches no session that can change code until an engineer has accepted the card, and gives a session no right, whatever it asks for.
- **A person with a desk is told once each working day what waits on them,** through their desk: the list of what waits on them, which the record of 20 December keeps. An admin is told, in the same telling, what only an admin can mend. The telling is the same list at a set time: it does not climb in steps, tells nobody else and changes no card's engineer. Until an organisation has a desk, nothing is pushed. This narrows that record in one thing: a person with a desk is told this list at a set time each working day. Its decision that no step reminds a person after a count of working days, and that no clock changes a card's engineer, stands whole.

## Alternatives

- **Cards from anywhere, with a tag's route as the only sorting.** Refused: a route says where a tag's cards go, and cannot say who owns a way in, how much it may bring, or what it cost.
- **A general inbound webhook with a mapping.** Refused: a program channel and an extension do it, and the extension maps what it likes.
- **The outside system as the record,** with the program reading it to learn what is true. Refused: two records disagree, and the program's own log could no longer explain a card.
- **Repair on a timer,** a daily catch-up of every place. Refused: it repairs what is not broken and waits a day for what is. Repair is by level, at the moments when a place can be wrong.
- **Matching people by any address.** Refused: an account's address in another workspace is set by that workspace's administrator, and a match on it would let them speak as a member.
- **A ladder of reminders at a desk.** Refused, as the record of 20 December refused it: a person is told the list, and the list does not escalate.

## Consequences

- A create gains a channel, and a card's first line names it; a line with none reads as `direct`. A routine's run is a second amendment of the board's law that the program's own create never accepts.
- A desk that admits guests keeps each guest to a few cards a day, and a channel's limits hold beside a tag's cap.
- The pages' word **connector** and the caller's variant stay as they are until the change that brings the first desk. Where a provider's crates stand in the map is the map's to decide, and this record decides nothing of it.
- Not built yet: channels, their kinds and limits, routines, the providers' interface, installations, places, identities and the daily telling. The change that brings each writes its rule into the page of the context that owns it: the channel and the same request into the board's page, [`docs/spec/board.md`](../spec/board.md); a routine's due row and a channel's money into flow's page, [`docs/spec/flow.md`](../spec/flow.md); installations and identities into access's page, [`docs/spec/access.md`](../spec/access.md). Each points here.
