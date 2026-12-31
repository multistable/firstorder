# The front reads two columns of the fleet's row, and says at `/metrics` how the engine stands

Status: narrowed by 2026-12-31-the-front-says-since-when-the-oldest-work-is-due.md

## Context

- **Nothing reaches the engine, so nothing can ask it how it stands.** The control plane is two parts. The front answers requests. The engine advances cards and acts outside, and it alone holds the key of the forge's app: [`2026-12-23-two-planes-and-work-pulled-by-a-pool.md`](2026-12-23-two-planes-and-work-pulled-by-a-pool.md). This record keeps all of that.
- **The engine's work can stop in two ways.** No engine has the lease. Or one has it, and its beats fail: where a beat cannot read which organisations have work, the lease was renewed all the same, so the engine that stands by does not take over. Flow's page states the fleet, the lease and a beat, and its law 17 says when a beat fails: [`docs/spec/flow.md`](../spec/flow.md).
- **The database holds when the lease runs out.** It is in the fleet's row, which no organisation owns. An engine that is gone says nothing, and the row still does. On the day of this record, the row holds nothing of a failed beat.
- **On the day of this record, the front may read nothing of that row.** It logs in as the callers' database role, as [`2026-12-29-each-part-logs-in-as-its-own-database-role.md`](2026-12-29-each-part-logs-in-as-its-own-database-role.md) decides. Flow's law 33 says what that role is granted.
- **An earlier record lists what reaches a database that is bound to no organisation:** "the migrations, the engine's lease and its reads of what moved and what is due, routing a delivery to its organisation, readiness, and the operator's commands", and nothing else: [`2026-12-23-organisations-are-native-in-shared-tables.md`](2026-12-23-organisations-are-native-in-shared-tables.md). This record narrows that sentence: the front's read of the fleet's row is one more.

## Decision

On 30 December 2026 the maintainer decided it.

- **The callers' database role may read two columns of the fleet's row:** when the engine's lease runs out, and how many of the engine's beats have failed, one after another. The grant is `SELECT` on those two columns by name, and none on the table. So the front writes nothing there and reads no other column.
- **The front answers `GET /metrics` with the two,** on a listener of its own, at an address that its line gives it. It reads the two columns each time it is scraped.
- **The first is the gauge `firstorder_engine_lease_end_timestamp_seconds`:** the time at which the lease runs out, in seconds since the start of 1970 in UTC, by the database's clock. It is a time, and never the seconds since. It is 0 where no engine ever had the lease.
- **The second is the gauge `firstorder_engine_failed_beats`.** The engine writes the count with the renewal of its lease. A whole beat takes it back to 0, and a claim of the lease begins it at 0.
- **The engine gets no listener.** Nothing reaches it, as before.
- **`/metrics` asks no token.** What protects it is the front's network policy in the cell's chart, which lets in at that port what scrapes the metrics and nothing else: [the chart's page](../../charts/firstorder/README.md#who-reaches-what).
- **Where the database does not answer, `/metrics` answers 503 and no number,** so that the scrape itself fails. The last known number would hide what an alert is for.

## Alternatives

- **The engine answers `/metrics` itself.** For it: it is the usual form, in which each part says its own numbers, and it needs no grant. Refused: it would open the one part that nothing reaches. And an engine that is gone answers nothing, so a scrape that fails would not say whether another engine has the lease.
- **The engine keeps a row of its own for the front.** For it: the front would read nothing of the fleet's row. Refused: the time at which the lease runs out would be kept twice, and the two could disagree. The engine would also write once more in each beat.
- **The engine sends its numbers out.** For it: nothing would reach the engine, and the front would need no grant. Refused: the engine would gain one more way out, to a place that each cell would have to name.
- **The alerts read the program's log lines.** For it: the program would not change. Refused: each cell would then need a store of log lines.
- **The first number is the seconds since the lease ran out.** For it: one clock would judge, the database's. Refused: an age is as old as the scrape that read it, and it has no value where no engine ever had the lease. A time stays true however late it is read, and whoever reads it works out the age.
- **The second number is a time too:** since when the beats fail, or when the last whole one ended. For it: both numbers would be read in one way. Refused: a whole beat may take minutes. One failed beat before a long whole one would read as minutes of failing, and the end of the last whole beat would need a bound longer than the longest beat.
- **A failed beat is written as it fails.** For it: the count would never be late. Refused: it would be one more write, which can itself fail.
- **`/metrics` asks a token.** For it: a network policy does not say who calls. Refused: the two numbers name no organisation, no card and no person.

## Consequences

- **Whoever runs a cell makes two alerts of the two numbers,** and chooses the bound of each. Where the first lies in the past by more than the bound, as three minutes, no engine has the lease. Where the second reaches its bound, as 3, an engine has the lease and its beats fail. A scrape that fails says neither: the front or its database does not answer.
- **On a new cell the first number is 0 until an engine first claims the lease.** An alert on it fires until then, unless its rule waits.
- **Two clocks are compared.** The first number is by the database's clock, and an alert's rule reads it by its own, so its bound has to be longer than the two may differ.
- **The second number is one beat late.** It does not move while the renewals themselves fail, and the first number shows that.
- **What neither number shows:**
  - An engine that claims the lease and ends, again and again. The lease's end keeps moving, and each claim begins the count at 0. The cluster's own count of restarts shows it.
  - A beat that is whole, and in which a card, an arrival or one organisation's work failed. The engine's log lines say it.
  - Whether another engine stands by.
  - An engine that is alone and in one slow act outside. Its lease may run out while it works, by 145 seconds at the most.
- **By this grant, a front that was taken over learns when the lease runs out and how many beats failed,** and nothing of any organisation, card or person. It can change neither in the row. But it can answer `/metrics` with false numbers, so that an alert stays silent: whoever runs a cell hears of the engine through the part that the internet reaches.
- **Where a cluster enforces no network policy, nothing protects `/metrics`.**
- **The two names are read outside this repository,** in the rules of each cell's alerts. A later change of a name breaks those rules, and nothing here would show it.
- Its home is flow's page, [`docs/spec/flow.md`](../spec/flow.md), whose law 33 says what each database role may read, and which names what holds it.
